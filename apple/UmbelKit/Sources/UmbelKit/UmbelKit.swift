import Foundation
import KafkadeKeychain
import KafkadeProtection
import Security

/// The version of umbel's Rust code.
public enum UmbelCore {
    public static var version: String { coreVersion() }
}

/// What can stop UmbelKit, beyond the library's own errors (contracts/core-api.md "Errors").
/// Carries no plant names, notes or keys.
public enum UmbelKitError: Error, Equatable, Sendable {
    /// The library refused or failed.
    case library(UmbelError)
    /// The library exists but its key isn't in the Keychain. Nothing is created over it.
    case keyMissing
    /// The device hasn't been unlocked since it started, so the key can't be read yet.
    case deviceLocked
    /// The Keychain reported another result, as its status number only.
    case keychain(Int32)
    /// A file operation failed, as its error code only.
    case file(Int)
    /// No library is open.
    case notOpen
}

/// Where the library lives and how its key is kept.
public struct UmbelKitConfiguration: Sendable {
    /// The folder for `library.db`, its key check and `library.id`.
    public var folder: URL
    public var keychain: any KeychainStore
    public var service: String
    /// The app's Keychain access group (KafkadeKeychain requires one).
    public var accessGroup: String
    /// The bundled, read-only care library (`care-library.db`).
    public var careLibrary: URL?

    public init(folder: URL, keychain: any KeychainStore, service: String = "com.kafkade.umbel",
                accessGroup: String, careLibrary: URL? = nil) {
        self.folder = folder
        self.keychain = keychain
        self.service = service
        self.accessGroup = accessGroup
        self.careLibrary = careLibrary
    }
}

/// The only Swift that talks to Rust (ADR 0001). Every call runs on this actor, off the main
/// actor; each write in Rust is one transaction.
public actor UmbelKit {
    private let configuration: UmbelKitConfiguration
    private let clock: @Sendable () -> Now
    private var library: UmbelLibrary?

    public init(_ configuration: UmbelKitConfiguration,
                clock: @escaping @Sendable () -> Now = UmbelKit.deviceNow) {
        self.configuration = configuration
        self.clock = clock
    }

    /// The device's clock and time zone.
    public static func deviceNow() -> Now {
        Now(utcMs: Int64((Date().timeIntervalSince1970 * 1000).rounded()), tz: TimeZone.current.identifier)
    }

    private var databaseURL: URL { configuration.folder.appending(path: "library.db") }
    private var idURL: URL { configuration.folder.appending(path: "library.id") }

    // MARK: Library lifecycle

    /// Opens the library, creating it only where there is none. Never repairs and never
    /// creates over an existing library.
    @discardableResult
    public func open() throws(UmbelKitError) -> Opening {
        try open(repairing: false)
    }

    /// Opens the library repairing its journal. Only after `open` reported `NeedsRepair` and
    /// the person chose to repair.
    @discardableResult
    public func repair() throws(UmbelKitError) -> Opening {
        try open(repairing: true)
    }

    public func close() {
        library = nil
    }

    private func open(repairing: Bool) throws(UmbelKitError) -> Opening {
        try prepareFolder()
        var key = try databaseKey()
        defer { key.resetBytes(in: 0..<key.count) }
        let path = databaseURL.path(percentEncoded: false)
        do {
            let opened = repairing
                ? try UmbelLibrary.repair(path: path, key: key, now: clock())
                : try UmbelLibrary.open(path: path, key: key, now: clock())
            if let careLibrary = configuration.careLibrary {
                try opened.attachCareLibrary(path: careLibrary.path(percentEncoded: false))
            }
            library = opened
            protect()
            return opened.opening()
        } catch let error as UmbelError {
            throw .library(error)
        } catch {
            throw .library(.Internal(what: "unexpected"))
        }
    }

    func clockNow() -> Now { clock() }

    /// The local person's id.
    public func me() throws(UmbelKitError) -> String {
        try call { try $0.me() }
    }

    // MARK: Settings

    public func settings() throws(UmbelKitError) -> Settings {
        try call { try $0.settings() }
    }

    public func setHemisphere(_ hemisphere: Hemisphere) throws(UmbelKitError) {
        let now = clock()
        try call { try $0.setHemisphere(hemisphere: hemisphere, now: now) }
    }

    /// The hemisphere confirmed in the first run (spec 002; contracts/core-api.md).
    public func chooseFirstRunHemisphere(_ hemisphere: Hemisphere) throws(UmbelKitError) {
        let now = clock()
        try call { try $0.chooseFirstRunHemisphere(hemisphere: hemisphere, now: now) }
    }

    /// Finishes the first run, after the first plant or "Not now".
    public func finishFirstRun() throws(UmbelKitError) {
        let now = clock()
        try call { try $0.finishFirstRun(now: now) }
    }

    /// The hemisphere the device's region code suggests, or nil. Pure; nothing is stored.
    public nonisolated static func suggestedHemisphere(region: String) -> Hemisphere? {
        regionHemisphere(region)
    }

    public func setReminders(on: Bool, time: String) throws(UmbelKitError) {
        let now = clock()
        try call { try $0.setReminders(on: on, time: time, now: now) }
    }

    // MARK: Helpers

    func call<T>(_ body: (UmbelLibrary) throws -> T) throws(UmbelKitError) -> T {
        guard let library else { throw .notOpen }
        do {
            return try body(library)
        } catch let error as UmbelError {
            throw .library(error)
        } catch {
            throw .library(.Internal(what: "unexpected"))
        }
    }

    private func prepareFolder() throws(UmbelKitError) {
        do {
            try FileManager.default.createDirectory(at: configuration.folder, withIntermediateDirectories: true)
        } catch {
            throw .file((error as NSError).code)
        }
        protect()
    }

    /// File protection and backup exclusion for the folder: defence in depth on top of
    /// SQLCipher. The Keychain item never leaves the device, so a backup of the library
    /// couldn't be opened elsewhere; backups come from kafkade-core in 1.0.
    private func protect() {
        let protector = FileProtector()
        _ = protector.protect(configuration.folder, with: .completeUntilFirstUserAuthentication)
        _ = protector.excludeFromBackup(configuration.folder)
    }

    /// The library's id: 16 random bytes in `library.id`, made with the first key. Not secret;
    /// it names the Keychain item.
    private func libraryID(databaseExists: Bool) throws(UmbelKitError) -> LibraryID {
        if let bytes = try? Data(contentsOf: idURL), let id = LibraryID(bytes: bytes) {
            return id
        }
        if databaseExists { throw .keyMissing }
        let bytes = try randomBytes(16)
        do {
            try bytes.write(to: idURL, options: [.withoutOverwriting])
        } catch {
            throw .file((error as NSError).code)
        }
        guard let id = LibraryID(bytes: bytes) else { throw .file(0) }
        return id
    }

    /// The database key, made and saved before the library is created, so a library never
    /// exists without its key (research R2).
    private func databaseKey() throws(UmbelKitError) -> Data {
        let databaseExists = FileManager.default.fileExists(atPath: databaseURL.path(percentEncoded: false))
        let item = KeychainItem.databaseKey(
            library: try libraryID(databaseExists: databaseExists),
            service: configuration.service,
            accessGroup: configuration.accessGroup,
            availability: .afterFirstUnlock)
        for _ in 0..<2 {
            switch configuration.keychain.read(item, prompt: nil) {
            case .found(let key):
                return key
            case .missing:
                if databaseExists { throw .keyMissing }
                var key = try randomBytes(32)
                defer { key.resetBytes(in: 0..<key.count) }
                switch configuration.keychain.save(key, as: item, replacing: false) {
                case .saved:
                    return Data(key)
                case .alreadyExists:
                    continue
                case .passcodeNotSet:
                    throw .keychain(errSecAuthFailed)
                case .failed(let status):
                    throw .keychain(status)
                }
            case .notAvailableNow:
                throw .deviceLocked
            case .cancelled, .authenticationFailed, .noLongerUsable:
                throw .keychain(errSecAuthFailed)
            case .failed(let status):
                throw .keychain(status)
            }
        }
        throw .keychain(errSecDuplicateItem)
    }

    private func randomBytes(_ count: Int) throws(UmbelKitError) -> Data {
        var bytes = Data(count: count)
        let status = bytes.withUnsafeMutableBytes { buffer in
            SecRandomCopyBytes(kSecRandomDefault, count, buffer.baseAddress!)
        }
        guard status == errSecSuccess else { throw .keychain(status) }
        return bytes
    }
}

// MARK: Fixtures

extension UmbelKit {
    /// Loads a test fixture into an empty library as of `today` (`YYYY-MM-DD`). Works only
    /// with a debug UmbelFFI (`build-umbelkit.sh --debug`); otherwise `.library(.NotFound)`.
    public func loadFixture(_ name: String, today: String) throws(UmbelKitError) {
        let now = UmbelKit.deviceNow()
        try call { try $0.loadFixture(name: name, today: today, now: now) }
    }
}

/// The generated lookup, outside the actor so its name doesn't resolve to the static method.
private func regionHemisphere(_ region: String) -> Hemisphere? {
    suggestedHemisphere(region: region)
}
