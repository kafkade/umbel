import XCTest

/// The accessibility regression pass (tasks T081): every screen in light, dark and at the
/// largest accessibility text size, audited, with a screenshot of each kept for
/// docs/design/screens/ (scripts/screens.sh copies them).
final class ScreensUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    private func shot(_ app: XCUIApplication, _ look: String, _ name: String) {
        let shot = XCTAttachment(screenshot: app.screenshot())
        shot.name = "screen-\(look)-\(name)"
        shot.lifetime = .keepAlways
        add(shot)
    }

    @MainActor
    private func walk(look: String, arguments: [String], dark: Bool = false) throws {
        let app = XCUIApplication.umbel(fixture: "today-mixed", arguments: arguments, dark: dark)
        app.tabBars.buttons["Today"].tap()
        XCTAssertTrue(app.row("Fern").waitForExistence(timeout: 10))
        shot(app, look, "today")
        try app.audit()

        app.row("Fern").swipeRight()
        app.buttons["Check in"].firstMatch.tap()
        app.waitForCheckInSheet()
        shot(app, look, "check-in")
        try app.auditSheet(app.staticTexts["How does the soil feel, about 5 cm down?"])
        app.buttons["Close"].tap()

        app.tabBars.buttons["Plants"].tap()
        XCTAssertTrue(app.card("Fern").waitForExistence(timeout: 5))
        shot(app, look, "plants")
        try app.audit()

        app.card("Fern").tap()
        XCTAssertTrue(app.staticTexts["Check the soil today"].waitForExistence(timeout: 5))
        shot(app, look, "plant")
        try app.audit()

        app.plantMenu("Care details")
        XCTAssertTrue(app.staticTexts["Seasons"].waitForExistence(timeout: 5))
        shot(app, look, "care-details")
        try app.audit()
        app.navigationBars.buttons.firstMatch.tap()

        let log = app.buttons["All entries"]
        XCTAssertTrue(app.scrollTo(log))
        log.tap()
        XCTAssertTrue(app.navigationBars["Care log"].waitForExistence(timeout: 5))
        shot(app, look, "care-log")
        try app.audit()
        app.navigationBars.buttons.firstMatch.tap()
        app.navigationBars.buttons.firstMatch.tap()

        app.more("Settings")
        XCTAssertTrue(app.staticTexts["Reminder"].waitForExistence(timeout: 5))
        shot(app, look, "settings")
        try app.audit()
    }

    @MainActor
    func testLight() throws {
        try walk(look: "light", arguments: [])
    }

    @MainActor
    func testDark() throws {
        try walk(look: "dark", arguments: [], dark: true)
    }

    @MainActor
    func testLargestText() throws {
        try walk(look: "ax5", arguments: ["-UIPreferredContentSizeCategoryName", "UICTContentSizeCategoryAccessibilityXXXL"])
    }
}
