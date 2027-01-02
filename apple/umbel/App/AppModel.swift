import Foundation
import KafkadeKeychain
import Observation
import UmbelKit

/// What the app shows before and around the tabs.
enum AppState: Equatable {
    case opening
    /// The library's first run isn't finished (spec 002 FR-001).
    case firstRun
    /// The first run is finished but no hemisphere is chosen: asked alone (research R4).
    case hemisphereOnly
    case ready
    /// The library didn't open; nothing was created over it.
    case failed(UmbelKitError)
}

/// Opens the library at launch and holds UmbelKit for the screens (tasks T029).
@MainActor @Observable
final class AppModel {
    private(set) var state: AppState = .opening
    private(set) var settings: Settings?
    /// Goes up after every change, so screens reload what they show.
    private(set) var revision = 0
    let kit: UmbelKit?
    private let reminders: ReminderScheduler?

    init() {
        guard let group = KeychainGroup.appDefault(),
              let support = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
        else {
            kit = nil
            reminders = nil
            state = .failed(.keychain(errSecMissingEntitlement))
            return
        }
        let folder = support.appending(path: "Library", directoryHint: .isDirectory)
        #if DEBUG
        if ProcessInfo.processInfo.arguments.contains("-umbel-fresh") {
            try? FileManager.default.removeItem(at: folder)
        }
        #endif
        let careLibrary = Bundle.main.url(forResource: "care-library", withExtension: "db")
        let kit = UmbelKit(UmbelKitConfiguration(folder: folder, keychain: SystemKeychain(), accessGroup: group,
                                                 careLibrary: careLibrary))
        self.kit = kit
        reminders = ReminderScheduler(source: kit, center: SystemReminderCenter())
        Task { [weak self] in
            // A new time zone moves every reminder (research R7).
            for await _ in NotificationCenter.default.notifications(named: .NSSystemTimeZoneDidChange) {
                self?.rebuildReminders()
            }
        }
    }

    func start() async {
        await open(repairing: false)
    }

    func repair() async {
        #if DEBUG
        Self.simulationRepaired = true
        #endif
        await open(repairing: true)
    }

    private func open(repairing: Bool) async {
        guard let kit else { return }
        state = .opening
        #if DEBUG
        // UI tests reach each error screen without damaging a real library:
        // `-umbel-simulate needs-repair` (until Repair), `damaged` or `locked`.
        if let simulated = Self.simulatedError(repairing: repairing) {
            state = .failed(simulated)
            return
        }
        #endif
        do {
            if repairing { try await kit.repair() } else { try await kit.open() }
            #if DEBUG
            await FixtureLoader.loadIfRequested(into: kit)
            #endif
            let settings = try await kit.settings()
            self.settings = settings
            state = if !settings.firstRunFinished { .firstRun }
                else if settings.hemisphere == nil { .hemisphereOnly }
                else { .ready }
            rebuildReminders()
        } catch {
            state = .failed(error)
        }
    }

    #if DEBUG
    private static var simulation: String? { UserDefaults.standard.string(forKey: "umbel-simulate") }

    private static func simulatedError(repairing: Bool) -> UmbelKitError? {
        switch simulation {
        case "needs-repair" where !repairing && !simulationRepaired: .library(.NeedsRepair)
        case "damaged": .library(.WrongKeyOrDamaged)
        case "locked": .deviceLocked
        default: nil
        }
    }

    private static var simulationRepaired = false
    #endif

    func chooseHemisphere(_ hemisphere: Hemisphere) async {
        guard let kit else { return }
        do {
            try await kit.setHemisphere(hemisphere)
            settings = try await kit.settings()
            state = .ready
        } catch {
            state = .failed(error)
        }
    }

    /// The hemisphere confirmed in the first run; the first run goes on. Returns the error,
    /// if any, for the step to show.
    func chooseFirstRunHemisphere(_ hemisphere: Hemisphere) async -> UmbelKitError? {
        guard let kit else { return .notOpen }
        do {
            try await kit.chooseFirstRunHemisphere(hemisphere)
            settings = try await kit.settings()
            return nil
        } catch {
            return error
        }
    }

    /// Finishes the first run, after the first plant or "Not now", and shows Today. A plant
    /// already finishes it, so a failed write after one still goes on (data-model.md).
    func finishFirstRun() async -> UmbelKitError? {
        guard let kit else { return .notOpen }
        var failure: UmbelKitError?
        do {
            try await kit.finishFirstRun()
        } catch {
            failure = error
        }
        guard let settings = try? await kit.settings(), settings.firstRunFinished else {
            return failure ?? .notOpen
        }
        self.settings = settings
        revision += 1
        state = .ready
        rebuildReminders()
        return nil
    }

    /// The hemisphere the device's region setting suggests: not location, and never stored
    /// or logged (spec 002 FR-006).
    var suggestedHemisphere: Hemisphere? {
        UmbelKit.suggestedHemisphere(region: Locale.current.region?.identifier ?? "")
    }

    /// Runs a change through UmbelKit, then tells every screen to reload. Returns the error,
    /// if any, for the screen to show.
    @discardableResult
    func change<T: Sendable>(_ body: @Sendable (UmbelKit) async throws(UmbelKitError) -> T) async -> Result<T, UmbelKitError> {
        guard let kit else { return .failure(.notOpen) }
        do {
            let value = try await body(kit)
            revision += 1
            rebuildReminders()
            return .success(value)
        } catch {
            return .failure(error)
        }
    }

    /// Every schedule follows the hemisphere, so screens reload after it changes.
    func setHemisphere(_ hemisphere: Hemisphere) async {
        guard let kit else { return }
        try? await kit.setHemisphere(hemisphere)
        settings = try? await kit.settings()
        revision += 1
        rebuildReminders()
    }

    /// Turns the daily reminder on or off at `time` (`HH:MM`). Permission is asked only when
    /// it's turned on (FR-031); refused, the reminder stays off. Returns whether it's on.
    @discardableResult
    func setReminders(on: Bool, time: String) async -> Bool {
        guard let kit else { return false }
        // Writes go in the order they were asked for, so the last time chosen is the one
        // kept, however quickly a wheel turns.
        let previous = reminderWrite
        let write = Task { @MainActor in
            await previous?.value
            var on = on
            if on, !Self.skipsPermission { on = await SystemReminderCenter.authorize() }
            try? await kit.setReminders(on: on, time: time)
            self.settings = try? await kit.settings()
            self.rebuildReminders()
            return on
        }
        reminderWrite = Task { _ = await write.value }
        return await write.value
    }

    private var reminderWrite: Task<Void, Never>?

    /// Replaces the pending reminders in the background; rebuilds run one after another.
    func rebuildReminders() {
        guard let reminders else { return }
        Task { try? await reminders.rebuild() }
    }

    /// UI tests that aren't about the permission skip the system's prompt.
    private static var skipsPermission: Bool {
        #if DEBUG
        ProcessInfo.processInfo.arguments.contains("-umbel-skip-permission")
        #else
        false
        #endif
    }
}
