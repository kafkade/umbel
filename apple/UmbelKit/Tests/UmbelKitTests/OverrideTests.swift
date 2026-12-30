import Foundation
import KafkadeTestSupport
import SQLite3
import Testing
@testable import UmbelKit

/// Your values win over the care library and survive its update (tasks T032, spec FR-029).
struct OverrideTests {
    let folder = FileManager.default.temporaryDirectory
        .appending(path: "umbelkit-\(UUID().uuidString)", directoryHint: .isDirectory)
    let keychain = KeychainDouble()

    /// The care library the build scripts make from `library/*.yaml`.
    static var builtLibrary: URL {
        URL(filePath: #filePath).deletingLastPathComponent()
            .appending(path: "../../../umbel/Resources/care-library.db").standardized
    }

    func kit(_ careLibrary: URL) -> UmbelKit {
        UmbelKit(UmbelKitConfiguration(folder: folder, keychain: keychain, accessGroup: "test.umbel",
                                       careLibrary: careLibrary),
                 clock: { Now(utcMs: 1_798_600_000_000, tz: "Europe/London") })
    }

    /// A copy of the care library with Monstera's light and dryness changed, as an update might.
    func updatedLibrary() throws -> URL {
        let copy = folder.appending(path: "updated.db")
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try FileManager.default.copyItem(at: Self.builtLibrary, to: copy)
        var db: OpaquePointer?
        #expect(sqlite3_open(copy.path(percentEncoded: false), &db) == SQLITE_OK)
        defer { sqlite3_close(db) }
        let sql = "UPDATE entry SET light_group = 'high', dryness_target = 'full' WHERE species_id = 'wfo-0000245734'"
        #expect(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK)
        return copy
    }

    @Test func overridesSurviveLibraryUpdate() async throws {
        try #require(FileManager.default.fileExists(atPath: Self.builtLibrary.path(percentEncoded: false)),
                     "run scripts/build-library.sh first")
        let first = kit(Self.builtLibrary)
        try await first.open()
        let monstera = try await first.addPlant(name: "Monstera", speciesId: "wfo-0000245734")
        var values = try await first.careValues(monstera)
        #expect(values.lightGroup == .medium && values.lightOrigin == .library)

        try await first.setLightGroup(monstera, .low)
        values = try await first.careValues(monstera)
        #expect(values.lightGroup == .low && values.lightOrigin == .yours)
        await first.close()

        let updated = kit(try updatedLibrary())
        try await updated.open()
        values = try await updated.careValues(monstera)
        #expect(values.lightGroup == .low && values.lightOrigin == .yours, "yours survives the update")
        #expect(values.dryness_target_is(.full), "the library's own value follows the update")

        try await updated.setLightGroup(monstera, nil)
        #expect(try await updated.careValues(monstera).lightGroup == .high)
    }

    @Test func searchOffersEveryMatchingKind() async throws {
        try #require(FileManager.default.fileExists(atPath: Self.builtLibrary.path(percentEncoded: false)))
        let kit = kit(Self.builtLibrary)
        try await kit.open()
        let found = try await kit.searchLibrary("devil’s ivy")
        #expect(found.first?.acceptedName == "Epipremnum aureum")
        #expect(found.first?.toxicity.map(\.animal) == ["cat", "dog", "human"])
        await #expect(throws: UmbelKitError.library(.Invalid(field: "Plant.species_id"))) {
            try await kit.addPlant(name: "Mystery", speciesId: "wfo-9999999999")
        }
    }
}

private extension CareValues {
    func dryness_target_is(_ target: DrynessTarget) -> Bool {
        drynessTarget == target && drynessOrigin == .library
    }
}
