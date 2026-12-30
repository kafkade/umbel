import Testing
@testable import UmbelKit

@Test func bindingsReachRust() {
    #expect(UmbelCore.version.wholeMatch(of: /[0-9]+\.[0-9]+\.[0-9]+/) != nil)
}
