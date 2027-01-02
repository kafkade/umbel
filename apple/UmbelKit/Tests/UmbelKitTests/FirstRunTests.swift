import Foundation
import KafkadeTestSupport
import Testing
@testable import UmbelKit

/// The first run through UmbelKit (spec 002 tasks T012; contracts/core-api.md).
struct FirstRunTests {
    let folder = FileManager.default.temporaryDirectory
        .appending(path: "umbelkit-\(UUID().uuidString)", directoryHint: .isDirectory)
    let keychain = KeychainDouble()

    func kit() -> UmbelKit {
        UmbelKit(UmbelKitConfiguration(folder: folder, keychain: keychain, accessGroup: "test.umbel"),
                 clock: { Now(utcMs: 1_798_600_000_000, tz: "Australia/Sydney") })
    }

    @Test func aNewLibraryHasNotFinished() async throws {
        let kit = kit()
        _ = try await kit.open()
        let settings = try await kit.settings()
        #expect(settings.hemisphere == nil)
        #expect(!settings.firstRunFinished)
    }

    @Test func theFirstPlantFinishesItEvenWithoutTheLastWrite() async throws {
        let kit = kit()
        _ = try await kit.open()
        try await kit.chooseFirstRunHemisphere(.south)
        #expect(try await kit.settings().hemisphere == .south)
        #expect(try await !kit.settings().firstRunFinished)
        _ = try await kit.addPlant(name: "Fern")
        #expect(try await kit.settings().firstRunFinished)
    }

    @Test func notNowFinishesIt() async throws {
        let kit = kit()
        _ = try await kit.open()
        try await kit.chooseFirstRunHemisphere(.north)
        try await kit.finishFirstRun()
        #expect(try await kit.settings().firstRunFinished)
        await kit.close()
        let again = self.kit()
        _ = try await again.open()
        #expect(try await again.settings().firstRunFinished)
    }

    @Test func theRegionSuggestsAHemisphere() {
        #expect(UmbelKit.suggestedHemisphere(region: "AU") == .south)
        #expect(UmbelKit.suggestedHemisphere(region: "US") == .north)
        #expect(UmbelKit.suggestedHemisphere(region: "EC") == nil)
        #expect(UmbelKit.suggestedHemisphere(region: "419") == nil)
        #expect(UmbelKit.suggestedHemisphere(region: "") == nil)
    }
}
