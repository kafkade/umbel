import Foundation
import KafkadeKeychain
import Observation
import UmbelKit

/// What the app shows before and around the tabs.
enum AppState: Equatable {
    case opening
    /// The hemisphere hasn't been chosen yet (spec FR-021).
    case firstLaunch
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

    init() {
        guard let group = KeychainGroup.appDefault(),
              let support = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
        else {
            kit = nil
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
        kit = UmbelKit(UmbelKitConfiguration(folder: folder, keychain: SystemKeychain(), accessGroup: group,
                                             careLibrary: careLibrary))
    }

    func start() async {
        await open(repairing: false)
    }

    func repair() async {
        await open(repairing: true)
    }

    private func open(repairing: Bool) async {
        guard let kit else { return }
        state = .opening
        do {
            if repairing { try await kit.repair() } else { try await kit.open() }
            #if DEBUG
            await FixtureLoader.loadIfRequested(into: kit)
            #endif
            let settings = try await kit.settings()
            self.settings = settings
            state = settings.hemisphere == nil ? .firstLaunch : .ready
        } catch {
            state = .failed(error)
        }
    }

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

    /// Runs a change through UmbelKit, then tells every screen to reload. Returns the error,
    /// if any, for the screen to show.
    @discardableResult
    func change<T: Sendable>(_ body: @Sendable (UmbelKit) async throws(UmbelKitError) -> T) async -> Result<T, UmbelKitError> {
        guard let kit else { return .failure(.notOpen) }
        do {
            let value = try await body(kit)
            revision += 1
            return .success(value)
        } catch {
            return .failure(error)
        }
    }

    func setHemisphere(_ hemisphere: Hemisphere) async {
        guard let kit else { return }
        try? await kit.setHemisphere(hemisphere)
        settings = try? await kit.settings()
    }
}
