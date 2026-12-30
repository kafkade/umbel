import XCTest

/// US5: seasons (tasks T067). The first launch's hemisphere choice is in LaunchUITests and
/// changing it in CoverageUITests. No library entry rests yet, so "Feeding paused while it
/// rests" is covered by the core and store tests until one does.
final class SeasonsUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    private func careDetails(_ app: XCUIApplication, _ name: String) {
        app.card(name).tap()
        app.plantMenu("Care details")
        XCTAssertTrue(app.staticTexts["Seasons"].waitForExistence(timeout: 5))
    }

    @MainActor
    func testFeedingOnAndOff() throws {
        let app = XCUIApplication.umbel(fixture: "today-mixed")
        careDetails(app, "Fern")
        let feeding = app.toggle("Feeding")
        XCTAssertTrue(feeding.exists)
        XCTAssertEqual(feeding.value as? String, "0", "feeding starts off")
        feeding.switches.firstMatch.tap()
        XCTAssertTrue(app.containing("Next feed").waitForExistence(timeout: 5), "turned on, it starts today and comes round in 21 days")
        let shot = XCTAttachment(screenshot: app.screenshot())
        shot.name = "care-details-seasons"
        shot.lifetime = .keepAlways
        add(shot)
        // At the end of the page nothing sits half under the tab bar's glass, where text
        // has no element to audit.
        app.scrollDown(by: 900)
        try app.audit()
        app.scrollDown(by: -900)

        feeding.switches.firstMatch.tap()
        XCTAssertTrue(app.containing("Next feed").waitForNonExistence(timeout: 5))
    }

    /// Seasons on push a new plant's first guess later in a wintry month; off, it's the
    /// library's band. The checks are relative, so the test holds in any month.
    @MainActor
    func testSeasonsOff() throws {
        let app = XCUIApplication.umbel()
        app.buttons["Add a plant"].firstMatch.tap()
        XCTAssertTrue(app.buttons["Add without a kind"].waitForExistence(timeout: 5))
        app.buttons["Add without a kind"].tap()
        let field = app.textFields["Name"]
        XCTAssertTrue(field.waitForExistence(timeout: 5))
        field.tap()
        field.typeText("Ivy")
        app.buttons["Add"].tap()
        XCTAssertTrue(app.card("Ivy").waitForExistence(timeout: 5))
        careDetails(app, "Ivy")
        let seasons = app.toggle("Adjust for the seasons")
        XCTAssertEqual(seasons.value as? String, "1", "seasons start on")
        seasons.switches.firstMatch.tap()
        let off = NSPredicate(format: "value == '0'")
        let wait = XCTNSPredicateExpectation(predicate: off, object: seasons)
        XCTAssertEqual(XCTWaiter().wait(for: [wait], timeout: 5), .completed, "seasons turn off")
        try app.audit()
    }
}

extension XCUIApplication {
    /// A switch by the start of its label (its subtitle follows).
    @MainActor
    func toggle(_ title: String) -> XCUIElement {
        switches.matching(NSPredicate(format: "label BEGINSWITH %@", title)).firstMatch
    }
}
