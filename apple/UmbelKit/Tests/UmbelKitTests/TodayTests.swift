import Foundation
import KafkadeTestSupport
import Testing
@testable import UmbelKit

/// Today, snooze, skip and undo through the bindings (tasks T050).
struct TodayTests {
    let folder = FileManager.default.temporaryDirectory
        .appending(path: "umbelkit-\(UUID().uuidString)", directoryHint: .isDirectory)
    let keychain = KeychainDouble()

    func kit() -> UmbelKit {
        UmbelKit(UmbelKitConfiguration(folder: folder, keychain: keychain, accessGroup: "test.umbel",
                                       careLibrary: OverrideTests.builtLibrary),
                 // 2027-01-10 12:00 in London.
                 clock: { Now(utcMs: 1_799_582_400_000, tz: "Europe/London") })
    }

    @Test func snoozeSkipAndUndo() async throws {
        try #require(FileManager.default.fileExists(atPath: OverrideTests.builtLibrary.path(percentEncoded: false)),
                     "run scripts/build-library.sh first")
        let kit = kit()
        _ = try await kit.open()
        let fern = try await kit.addPlant(name: "Fern")

        var today = try await kit.today()
        #expect(today.date == "2027-01-10")
        let row = try #require(today.rows.first)
        #expect(row.plant.id == fern)
        #expect(row.section == .due)
        #expect(row.reason == .newPlant)
        #expect(row.task == .water)

        let snoozed = try await kit.snooze(row.planId, until: "2027-01-12")
        #expect(snoozed.message == .snoozed(until: "2027-01-12"))
        today = try await kit.today()
        #expect(today.rows.isEmpty)
        #expect(today.nextUp == "2027-01-12")

        try await kit.undo(snoozed)
        #expect(try await kit.today().rows.first?.reason == .newPlant)

        let skipped = try await kit.skip(row.planId, reason: "rained")
        if case .skipped = skipped.message {} else { Issue.record("expected skipped, got \(skipped.message)") }

        await #expect(throws: UmbelKitError.self) { try await kit.snooze(row.planId, until: "2027-01-10") }
    }

    @Test func checkInWatersOnlyWhenDry() async throws {
        try #require(FileManager.default.fileExists(atPath: OverrideTests.builtLibrary.path(percentEncoded: false)),
                     "run scripts/build-library.sh first")
        let kit = kit()
        _ = try await kit.open()
        _ = try await kit.addPlant(name: "Fern")
        let row = try #require(try await kit.today().rows.first)

        let damp = try await kit.checkIn(row.planId, soil: .stillDamp, symptoms: [.droopy])
        #expect(damp.message == .checkRoots)
        try await kit.undo(damp)

        let watered = try await kit.checkIn(row.planId, soil: .dryEnough)
        #expect(watered.eventIds.count == 2)
        #expect(watered.message == .watered(nextOn: watered.after.nextCheckOn))
        #expect(try await kit.today().rows.first?.section == .doneToday)
    }

    @Test func pinChangeAndChart() async throws {
        try #require(FileManager.default.fileExists(atPath: OverrideTests.builtLibrary.path(percentEncoded: false)),
                     "run scripts/build-library.sh first")
        let kit = kit()
        _ = try await kit.open()
        let fern = try await kit.addPlant(name: "Fern")
        let water = try #require(try await kit.plans(fern).first { $0.task == .water })
        #expect(water.pinnedDays == nil)
        _ = try await kit.checkIn(water.id, soil: .dryEnough)

        try await kit.pinSchedule(water.id, days: 7)
        #expect(try await kit.schedule(water.id)?.confidence == .pinned)
        try await kit.pinSchedule(water.id, days: nil)
        #expect(try await kit.schedule(water.id)?.confidence == .firstGuess)

        let moved = try await kit.recordChange(fern, .moved)
        #expect(moved.after.confidence == .learning)
        let chart = try await kit.rhythmChart(fern)
        #expect(chart.waterings == ["2027-01-10"])
        #expect(chart.windows.count == 1)
    }
}
