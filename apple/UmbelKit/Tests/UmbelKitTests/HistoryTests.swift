import Foundation
import KafkadeTestSupport
import Testing
@testable import UmbelKit

/// The care log through the bindings (tasks T071).
struct HistoryTests {
    let folder = FileManager.default.temporaryDirectory
        .appending(path: "umbelkit-\(UUID().uuidString)", directoryHint: .isDirectory)
    let keychain = KeychainDouble()

    func kit(day: Int64) -> UmbelKit {
        UmbelKit(UmbelKitConfiguration(folder: folder, keychain: keychain, accessGroup: "test.umbel",
                                       careLibrary: OverrideTests.builtLibrary),
                 clock: { Now(utcMs: 1_799_582_400_000 + day * 86_400_000, tz: "Europe/London") })
    }

    @Test func logNewestFirst() async throws {
        try #require(FileManager.default.fileExists(atPath: OverrideTests.builtLibrary.path(percentEncoded: false)),
                     "run scripts/build-library.sh first")
        let first = kit(day: 0)
        _ = try await first.open()
        let fern = try await first.addPlant(name: "Fern")
        let plan = try #require(try await first.plans(fern).first { $0.task == .water })
        let watered = try await first.checkIn(plan.id, soil: .dryEnough)
        let later = kit(day: 2)
        _ = try await later.open()
        try await later.addNote(fern, text: "New leaf")

        var log = try await later.log(fern)
        #expect(log.first?.what == .note(text: "New leaf", photoId: nil))
        #expect(log.map(\.on) == ["2027-01-12", "2027-01-10", "2027-01-10"])

        // "It was yesterday": the watering moves and the original is marked.
        try await later.correct(watered.eventIds[1], to: "2027-01-09")
        log = try await later.log(fern)
        #expect(log.contains { $0.status == .corrected(to: "2027-01-09") })
        #expect(log.contains { $0.on == "2027-01-09" && $0.status == .current })
    }
}
