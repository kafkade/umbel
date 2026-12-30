import Foundation
import KafkadeKeychain
import KafkadeTestSupport
import Testing
@testable import UmbelKit

/// The library lifecycle through UmbelKit, with an in-memory Keychain (tasks T025).
struct LifecycleTests {
    let folder: URL
    let keychain = KeychainDouble()

    init() throws {
        folder = FileManager.default.temporaryDirectory
            .appending(path: "umbelkit-\(UUID().uuidString)", directoryHint: .isDirectory)
    }

    func kit() -> UmbelKit {
        UmbelKit(UmbelKitConfiguration(folder: folder, keychain: keychain, accessGroup: "test.umbel"),
                 clock: { Now(utcMs: 1_798_600_000_000, tz: "Europe/London") })
    }

    func files() -> [String: Data] {
        let names = (try? FileManager.default.contentsOfDirectory(atPath: folder.path(percentEncoded: false))) ?? []
        return Dictionary(uniqueKeysWithValues: names.map {
            ($0, (try? Data(contentsOf: folder.appending(path: $0))) ?? Data())
        })
    }

    func keyItem() throws -> KeychainItem {
        let id = try #require(LibraryID(bytes: try Data(contentsOf: folder.appending(path: "library.id"))))
        return .databaseKey(library: id, service: "com.kafkade.umbel", accessGroup: "test.umbel",
                            availability: .afterFirstUnlock)
    }

    @Test func createsThenReopensWithTheSamePerson() async throws {
        let first = kit()
        #expect(try await first.open() == .created)
        let me = try await first.me()
        #expect(UUID(uuidString: me) != nil)
        #expect(me == me.lowercased(), "ids cross the boundary in lowercase")
        await first.close()

        let second = kit()
        #expect(try await second.open() == .opened)
        #expect(try await second.me() == me)
    }

    @Test func aWrongKeyIsRefusedAndNothingChanges() async throws {
        try await kit().open()
        let item = try keyItem()
        _ = keychain.save(Data(repeating: 9, count: 32), as: item, replacing: true)
        let before = files()

        await #expect(throws: UmbelKitError.library(.WrongKeyOrDamaged)) { try await kit().open() }
        #expect(files() == before)
    }

    @Test func aMissingKeyNeverReplacesTheLibrary() async throws {
        try await kit().open()
        _ = keychain.delete(try keyItem())
        let before = files()

        await #expect(throws: UmbelKitError.keyMissing) { try await kit().open() }
        #expect(files() == before)
    }

    @Test func aLockedDeviceIsReportedAsSuch() async throws {
        try await kit().open()
        keychain.failNextRead(with: .notAvailableNow)
        await #expect(throws: UmbelKitError.deviceLocked) { try await kit().open() }
    }

    @Test func settingsAreKeptAndTheFileIsEncrypted() async throws {
        let kit = kit()
        try await kit.open()
        try await kit.setHemisphere(.south)
        try await kit.setReminders(on: true, time: "06:45")
        await #expect(throws: UmbelKitError.library(.Invalid(field: "Setting.value"))) {
            try await kit.setReminders(on: true, time: "6.45")
        }
        let settings = try await kit.settings()
        #expect(settings.hemisphere == .south)
        #expect(settings.remindersOn)
        #expect(settings.reminderTime == "06:45")

        let database = try Data(contentsOf: folder.appending(path: "library.db"))
        #expect(!database.starts(with: Data("SQLite format 3".utf8)))
        #expect(database.range(of: Data("06:45".utf8)) == nil)
        #expect(database.range(of: Data("reminder_time".utf8)) == nil)
    }

    @Test func callsBeforeOpeningAreRefused() async {
        await #expect(throws: UmbelKitError.notOpen) { try await kit().settings() }
    }
}
