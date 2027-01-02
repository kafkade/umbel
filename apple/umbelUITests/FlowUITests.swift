import XCTest

/// SC-001 and SC-002 on the simulator (tasks T084): each path works, and how long the
/// automation took, as an attachment. The timed runs by a person stay with the device runs.
final class FlowUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    private func record(_ name: String, since start: Date, steps: Int) -> TimeInterval {
        let seconds = Date().timeIntervalSince(start)
        let note = XCTAttachment(string: String(format: "%@: %.1f s, %d steps", name, seconds, steps))
        note.name = name
        note.lifetime = .keepAlways
        add(note)
        return seconds
    }

    /// SC-001: from a new install to the first plant, from the library, on Today.
    @MainActor
    func testFirstPlantFromTheLibrary() throws {
        let start = Date()
        let app = XCUIApplication.umbel(firstLaunch: false)
        // Spec 002: the welcome, the hemisphere (suggested from the region), then the search.
        XCTAssertTrue(app.buttons["Get started"].waitForExistence(timeout: 15))
        app.buttons["Get started"].tap()
        let northern = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Northern hemisphere'")).firstMatch
        XCTAssertTrue(northern.waitForExistence(timeout: 5))
        if !app.buttons["Continue"].isEnabled { northern.tap() }
        app.buttons["Continue"].tap()
        let search = app.labelled("Search the care library")
        XCTAssertTrue(search.waitForExistence(timeout: 5))
        search.tap()
        search.typeText("devil's ivy")
        let match = app.buttons.matching(NSPredicate(format: "label CONTAINS 'Epipremnum aureum'")).firstMatch
        XCTAssertTrue(match.waitForExistence(timeout: 5))
        match.tap()
        app.buttons["Add"].tap()
        XCTAssertTrue(app.row("Devil's ivy").waitForExistence(timeout: 5), "on Today at once")

        // Get started, Continue, the search, typing, the match, Add.
        let seconds = record("SC-001 first plant", since: start, steps: 6)
        XCTAssertLessThan(seconds, 60)
    }

    /// SC-002: the morning round with 20 plants, 5 due: open Today, then check in, snooze or
    /// skip each with one gesture and its choice.
    @MainActor
    func testMorningRound() throws {
        let setup = XCUIApplication.umbel(fixture: "twenty-plants")
        XCTAssertTrue(setup.staticTexts["20 plants in 4 rooms"].waitForExistence(timeout: 15))
        setup.terminate()

        let start = Date()
        let app = XCUIApplication()
        app.launch()
        app.tabBars.buttons["Today"].tap()
        XCTAssertTrue(app.containing("5 to check").waitForExistence(timeout: 10))

        checkIn(app, "Fern", "Still damp")
        checkIn(app, "Pothos", "Dry enough")
        app.row("Monstera").swipeLeft()
        app.buttons["Snooze"].firstMatch.tap()
        app.buttons["Tomorrow"].tap()
        XCTAssertTrue(app.row("Monstera").waitForNonExistence(timeout: 5))
        app.row("Snake plant").swipeLeft()
        app.buttons["Skip"].firstMatch.tap()
        XCTAssertTrue(app.row("Snake plant").waitForNonExistence(timeout: 5))
        checkIn(app, "Peace lily", "Not sure")
        XCTAssertTrue(app.containing("all checked").waitForExistence(timeout: 5))

        // Each plant: a swipe, the action and its choice.
        let seconds = record("SC-002 morning round", since: start, steps: 15)
        XCTAssertLessThan(seconds, 120)
    }

    @MainActor
    private func checkIn(_ app: XCUIApplication, _ name: String, _ choice: String) {
        app.row(name).swipeRight()
        app.buttons["Check in"].firstMatch.tap()
        app.waitForCheckInSheet()
        app.buttons[choice].tap()
        XCTAssertTrue(app.containing("\(name): ").waitForExistence(timeout: 5), "\(name) checked in")
    }
}
