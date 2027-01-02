import XCTest

/// The app shell (tasks T029): the first run's hemisphere, the tabs, Settings, each with its
/// accessibility audit.
final class LaunchUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    private func launch(fresh: Bool) -> XCUIApplication {
        let app = XCUIApplication()
        if fresh { app.launchArguments += ["-umbel-fresh"] }
        app.launch()
        return app
    }

    @MainActor
    func testFirstLaunchAsksForTheHemisphereOnce() throws {
        let app = launch(fresh: true)
        XCTAssertTrue(app.buttons["Get started"].waitForExistence(timeout: 15))
        try app.audit()
        app.buttons["Get started"].tap()
        XCTAssertTrue(app.staticTexts["Where are your plants?"].waitForExistence(timeout: 5))
        try app.audit()

        app.buttons["Southern hemisphere, Winter in June"].tap()
        app.buttons["Continue"].tap()
        XCTAssertTrue(app.buttons["Not now"].waitForExistence(timeout: 5))
        app.buttons["Not now"].tap()
        XCTAssertTrue(app.tabBars.buttons["Today"].waitForExistence(timeout: 10))
        XCTAssertTrue(app.staticTexts["Add your first plant"].exists)
        try app.audit()

        app.terminate()
        let again = launch(fresh: false)
        XCTAssertTrue(again.tabBars.buttons["Today"].waitForExistence(timeout: 15))
        XCTAssertFalse(again.staticTexts["Where are your plants?"].exists)

        again.tabBars.buttons["Plants"].tap()
        again.more("Settings")
        XCTAssertTrue(again.staticTexts["Where your plants are"].waitForExistence(timeout: 5))
        XCTAssertTrue(again.segmentedControls.buttons["South"].isSelected)
        try again.audit()
    }
}
