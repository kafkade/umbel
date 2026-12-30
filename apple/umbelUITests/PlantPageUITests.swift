import XCTest

/// US4: the plant page (tasks T062). `today-mixed` has Fern due today and Snake plant
/// watered yesterday, each with 30 days of waterings every 5 days.
final class PlantPageUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    private func page(_ name: String, dark: Bool = false) -> XCUIApplication {
        let app = XCUIApplication.umbel(fixture: "today-mixed", dark: dark)
        app.card(name).tap()
        XCTAssertTrue(app.staticTexts[name].waitForExistence(timeout: 5))
        return app
    }

    @MainActor
    private func snapshot(_ app: XCUIApplication, _ name: String) {
        let shot = XCTAttachment(screenshot: app.screenshot())
        shot.name = name
        shot.lifetime = .keepAlways
        add(shot)
    }

    @MainActor
    func testNextCheckAndWhy() throws {
        let app = page("Fern")
        XCTAssertTrue(app.staticTexts["Check the soil today"].exists)
        XCTAssertTrue(app.containing("About every", "days", "Next window").exists)
        let chart = app.labelled("Drying rhythm").firstMatch
        XCTAssertTrue(chart.exists)
        XCTAssertTrue(app.descendants(matching: .any).matching(NSPredicate(format: "value BEGINSWITH 'Watered '")).firstMatch.exists,
                      "the chart has a plain summary")
        XCTAssertTrue(app.containing("A sketch of your checks, not a measurement.").exists)
        snapshot(app, "plant-page")
        try app.audit()
        app.scrollDown()
        snapshot(app, "plant-page-chart")
        try app.audit()
    }

    @MainActor
    func testDarkAppearance() throws {
        let app = page("Fern", dark: true)
        app.scrollDown()
        snapshot(app, "plant-page-dark")
        try app.audit()
    }

    @MainActor
    func testPinAndUnpin() throws {
        let app = page("Fern")
        app.plantMenu("Pin a schedule…")
        XCTAssertTrue(app.navigationBars["Pin a schedule"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.containing("Counting from", "Last watered").exists)
        app.steppers.firstMatch.buttons["Increment"].tap()
        snapshot(app, "pin")
        try app.auditSheet(app.navigationBars["Pin a schedule"])
        app.navigationBars["Pin a schedule"].buttons["Pin"].tap()
        XCTAssertTrue(app.containing("Every", "days, pinned.").waitForExistence(timeout: 5))

        app.plantMenu("Unpin")
        XCTAssertTrue(app.containing("a first guess from its kind").waitForExistence(timeout: 5))
    }

    @MainActor
    func testRecordChanges() throws {
        let app = page("Snake plant")
        for (item, said) in [("Moved", "moved"), ("Repotted", "repotted"), ("New light", "new light")] {
            app.plantMenu(item)
            XCTAssertTrue(app.containing("Snake plant: \(said), next check by").waitForExistence(timeout: 5), item)
        }
        XCTAssertTrue(app.containing("relearning after a change").exists)
        try app.audit()
        app.buttons["Undo"].tap()
        XCTAssertTrue(app.buttons["Undo"].waitForNonExistence(timeout: 5))
    }

    /// The page's Check in opens the same sheet as Today's.
    @MainActor
    func testCheckInFromThePage() throws {
        let app = page("Fern")
        app.buttons["Check in"].tap()
        app.waitForCheckInSheet()
        app.buttons["Dry enough"].tap()
        XCTAssertTrue(app.containing("Fern: watered: next check about").waitForExistence(timeout: 5))
        XCTAssertTrue(app.containing("Next check").waitForExistence(timeout: 5))
    }
}
