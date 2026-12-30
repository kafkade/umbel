import XCTest

/// US2: Today (tasks T046). The fixture `today-mixed` has Fern and Pothos due today (first
/// guess, watered 4 days ago), Monstera overdue since 3 days ago, and Snake plant later.
final class TodayUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    private func today(_ arguments: [String] = [], dark: Bool = false) -> XCUIApplication {
        let app = XCUIApplication.umbel(fixture: "today-mixed", arguments: arguments, dark: dark)
        app.tabBars.buttons["Today"].tap()
        XCTAssertTrue(app.row("Fern").waitForExistence(timeout: 10))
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
    func testSectionsAndOverdueStyling() throws {
        let app = today()
        XCTAssertTrue(app.containing("3 to check").exists)
        XCTAssertTrue(app.labelled("Due").exists)
        XCTAssertTrue(app.labelled("Earlier").exists)
        XCTAssertTrue(app.row("Fern").label.contains("Check soil: first guess, watered 4 days ago"))
        XCTAssertTrue(app.row("Pothos").exists)
        let monstera = app.row("Monstera")
        XCTAssertTrue(monstera.label.contains("Check soil: due since"), monstera.label)
        XCTAssertFalse(app.row("Snake plant").exists, "later plants stay off Today")
        // Overdue is neutral: no counts of days late, no warning words.
        for word in ["overdue", "late", "missed", "!"] {
            XCTAssertFalse(app.containing(word).exists, "no \"\(word)\" on Today")
        }
        snapshot(app, "today-light")
        try app.audit()
    }

    @MainActor
    func testDarkAppearance() throws {
        let app = today(dark: true)
        snapshot(app, "today-dark")
        try app.audit()
    }

    @MainActor
    func testLargeText() throws {
        let app = today(["-UIPreferredContentSizeCategoryName", "UICTContentSizeCategoryAccessibilityL"])
        snapshot(app, "today-ax")
        try app.audit()
    }

    @MainActor
    func testSwipeToSnoozeThenUndo() throws {
        let app = today()
        app.row("Fern").swipeLeft()
        app.buttons["Snooze"].firstMatch.tap()
        XCTAssertTrue(app.staticTexts["Its rhythm doesn't change. umbel just asks again later."].waitForExistence(timeout: 5))
        snapshot(app, "snooze-dialog")
        app.buttons["Tomorrow"].tap()
        XCTAssertTrue(app.row("Fern").waitForNonExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["Fern: snoozed until tomorrow"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.containing("2 to check").exists)
        snapshot(app, "toast")
        try app.audit()

        app.buttons["Undo"].tap()
        XCTAssertTrue(app.row("Fern").waitForExistence(timeout: 5), "Undo brings it back")
        XCTAssertTrue(app.containing("3 to check").exists)
    }

    @MainActor
    func testSwipeToSkip() throws {
        let app = today()
        app.row("Pothos").swipeLeft()
        app.buttons["Skip"].firstMatch.tap()
        XCTAssertTrue(app.row("Pothos").waitForNonExistence(timeout: 5))
        XCTAssertTrue(app.containing("Pothos: skipped: next check about").waitForExistence(timeout: 5))
    }

    /// The row menu is the route that needs no swipe.
    @MainActor
    func testRowMenuSnoozesToAChosenDayAndSkips() throws {
        let app = today()
        app.row("Monstera").press(forDuration: 1.2)
        XCTAssertTrue(app.buttons["Check in"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.buttons["Check in"].isEnabled)
        app.buttons["Snooze"].firstMatch.tap()
        app.buttons["Choose a day…"].tap()
        XCTAssertTrue(app.navigationBars["Snooze until"].waitForExistence(timeout: 5))
        snapshot(app, "snooze-day")
        // The graphical calendar is the system's: its day numbers don't scale.
        try app.audit(except: .dynamicType)
        app.navigationBars["Snooze until"].buttons["Snooze"].tap()
        XCTAssertTrue(app.row("Monstera").waitForNonExistence(timeout: 5))
        XCTAssertFalse(app.labelled("Earlier").exists)

        app.row("Fern").press(forDuration: 1.2)
        app.buttons["Skip"].firstMatch.tap()
        XCTAssertTrue(app.row("Fern").waitForNonExistence(timeout: 5))
    }

    @MainActor
    func testAllDoneShowsTheNextCheck() throws {
        let app = today()
        for name in ["Fern", "Pothos", "Monstera"] {
            app.row(name).swipeLeft()
            app.buttons["Skip"].firstMatch.tap()
            XCTAssertTrue(app.row(name).waitForNonExistence(timeout: 5))
        }
        XCTAssertTrue(app.staticTexts["All your plants are looked after"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.containing("all checked").exists)
        XCTAssertTrue(app.containing("Next check").exists)
        snapshot(app, "all-done")
        try app.audit()
    }

    @MainActor
    func testANewPlantShowsAtOnceAndAnArchivedOneLeaves() throws {
        let app = XCUIApplication.umbel()
        app.tabBars.buttons["Today"].tap()
        XCTAssertTrue(app.staticTexts["Add your first plant"].waitForExistence(timeout: 5))
        snapshot(app, "no-plants")
        app.buttons["Add a plant"].firstMatch.tap()
        XCTAssertTrue(app.buttons["Add without a kind"].waitForExistence(timeout: 5))
        app.buttons["Add without a kind"].tap()
        let field = app.textFields["Name"]
        XCTAssertTrue(field.waitForExistence(timeout: 5))
        field.tap()
        field.typeText("Ivy")
        app.buttons["Add"].tap()

        let ivy = app.row("Ivy")
        XCTAssertTrue(ivy.waitForExistence(timeout: 5), "a new plant is on Today at once")
        XCTAssertTrue(ivy.label.contains("Check soil: a first look at a new plant"))

        ivy.tap()
        app.plantMenu("Edit")
        app.buttons["Archive"].tap()
        XCTAssertTrue(app.staticTexts["Add your first plant"].waitForExistence(timeout: 5),
                      "an archived plant leaves Today")
    }
}

extension XCUIApplication {
    /// A row on Today, by its plant's name.
    @MainActor
    func row(_ name: String) -> XCUIElement {
        buttons.matching(NSPredicate(format: "label BEGINSWITH %@", "\(name), ")).firstMatch
    }
}
