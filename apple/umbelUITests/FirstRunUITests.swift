import XCTest

/// Spec 002's first run (tasks T014, T025; contracts/first-run-ui.md): a new library opens on
/// the welcome, then the hemisphere, then the first plant, and lands on Today.
final class FirstRunUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    static let privacy = "No account needed: your plants are encrypted on your device and never sold or shared."

    /// A new library, with the device's region set by `-AppleLocale`.
    @MainActor
    private func launch(region: String? = nil, fresh: Bool = true) -> XCUIApplication {
        let app = XCUIApplication()
        if fresh { app.launchArguments += ["-umbel-fresh"] }
        if let region { app.launchArguments += ["-AppleLocale", region] }
        app.launch()
        return app
    }

    @MainActor
    private func step(_ app: XCUIApplication, _ id: String) -> XCUIElement {
        app.descendants(matching: .any)[id].firstMatch
    }

    /// Nothing about reminders, and no system prompt, on any step (FR-012, FR-013).
    @MainActor
    private func quiet(_ app: XCUIApplication, file: StaticString = #filePath, line: UInt = #line) {
        let reminders = app.descendants(matching: .any)
            .matching(NSPredicate(format: "label CONTAINS[c] 'remind' OR label CONTAINS[c] 'notification'"))
        XCTAssertEqual(reminders.count, 0, "no reminder step", file: file, line: line)
        let springboard = XCUIApplication(bundleIdentifier: "com.apple.springboard")
        XCTAssertFalse(springboard.alerts.firstMatch.exists, "no permission prompt", file: file, line: line)
    }

    @MainActor
    private func hemisphere(_ app: XCUIApplication, _ name: String) -> XCUIElement {
        app.buttons.matching(NSPredicate(format: "label BEGINSWITH %@", "\(name) hemisphere")).firstMatch
    }

    /// Waits for the step's preselection, which is set once the step appears.
    @MainActor
    private func selected(_ element: XCUIElement) -> Bool {
        element.waitForExistence(timeout: 5)
            && XCTWaiter.wait(for: [XCTNSPredicateExpectation(predicate: NSPredicate(format: "selected == true"),
                                                              object: element)], timeout: 5) == .completed
    }

    @MainActor
    private func toHemisphere(_ app: XCUIApplication) {
        XCTAssertTrue(step(app, "firstRun.welcome").waitForExistence(timeout: 15), "the welcome first")
        XCTAssertTrue(app.staticTexts[Self.privacy].exists, "the privacy promise")
        quiet(app)
        app.buttons["Get started"].tap()
        XCTAssertTrue(step(app, "firstRun.hemisphere").waitForExistence(timeout: 5))
        quiet(app)
    }

    @MainActor
    func testFirstPlantFromTheLibraryLandsOnToday() throws {
        let app = launch(region: "en_US")
        toHemisphere(app)
        XCTAssertTrue(selected(hemisphere(app, "Northern")))
        app.buttons["Continue"].tap()
        XCTAssertTrue(step(app, "firstRun.addPlant").waitForExistence(timeout: 5))
        quiet(app)
        let search = app.labelled("Search the care library")
        XCTAssertTrue(search.waitForExistence(timeout: 5))
        search.tap()
        search.typeText("devil's ivy")
        let match = app.buttons.matching(NSPredicate(format: "label CONTAINS 'Epipremnum aureum'")).firstMatch
        XCTAssertTrue(match.waitForExistence(timeout: 5))
        match.tap()
        app.buttons["Add"].tap()
        XCTAssertTrue(app.tabBars.buttons["Today"].waitForExistence(timeout: 10))
        XCTAssertTrue(app.tabBars.buttons["Today"].isSelected)
        XCTAssertTrue(app.row("Devil's ivy").waitForExistence(timeout: 5), "the plant on Today")
        quiet(app)

        // Never again for this library.
        app.terminate()
        let again = launch(fresh: false)
        XCTAssertTrue(again.tabBars.buttons["Today"].waitForExistence(timeout: 15))
        XCTAssertFalse(step(again, "firstRun.welcome").exists)
    }

    @MainActor
    func testANameOnlyPlantGoesToHome() throws {
        let app = launch(region: "en_US")
        toHemisphere(app)
        app.buttons["Continue"].tap()
        XCTAssertTrue(app.buttons["Add without a kind"].waitForExistence(timeout: 5))
        app.buttons["Add without a kind"].tap()
        let name = app.textFields["Name"]
        XCTAssertTrue(name.waitForExistence(timeout: 5))
        name.tap()
        name.typeText("Fern")
        app.buttons["Add"].tap()
        XCTAssertTrue(app.row("Fern").waitForExistence(timeout: 10), "the plant on Today")
        app.tabBars.buttons["Plants"].tap()
        XCTAssertTrue(app.card("Fern, ").label.contains("Home"), "in a new room, Home")
        quiet(app)
    }

    /// SC-007: the region suggests a hemisphere, or nothing; what's saved is what the person
    /// confirmed.
    @MainActor
    func testTheRegionSuggestsAHemisphere() throws {
        for (region, suggested) in [("en_AU", "Southern"), ("en_US", "Northern"), ("es_EC", nil), ("en_001", nil)] {
            let app = launch(region: region)
            toHemisphere(app)
            let note = app.staticTexts["Suggested from your region setting"]
            if let suggested {
                XCTAssertTrue(selected(hemisphere(app, suggested)), region)
                XCTAssertTrue(note.exists, region)
                XCTAssertTrue(app.buttons["Continue"].isEnabled, region)
            } else {
                XCTAssertTrue(hemisphere(app, "Northern").waitForExistence(timeout: 5))
                // Give the step the moment a preselection would take.
                _ = app.staticTexts["never appears"].waitForExistence(timeout: 1.5)
                XCTAssertFalse(hemisphere(app, "Northern").isSelected, region)
                XCTAssertFalse(hemisphere(app, "Southern").isSelected, region)
                XCTAssertFalse(note.exists, region)
                XCTAssertFalse(app.buttons["Continue"].isEnabled, "Continue waits for a choice in \(region)")
                hemisphere(app, "Southern").tap()
                XCTAssertTrue(app.buttons["Continue"].isEnabled, region)
            }
            app.terminate()
        }
    }

    /// Closed partway, the first run starts again at the welcome with the saved choice; the
    /// changed suggestion is what was saved.
    @MainActor
    func testClosingPartwayKeepsTheChoice() throws {
        let app = launch(region: "en_AU")
        toHemisphere(app)
        hemisphere(app, "Northern").tap()
        app.buttons["Continue"].tap()
        XCTAssertTrue(step(app, "firstRun.addPlant").waitForExistence(timeout: 5))
        app.terminate()

        let again = launch(region: "en_AU", fresh: false)
        toHemisphere(again)
        XCTAssertTrue(selected(hemisphere(again, "Northern")), "the saved choice, not the suggestion")
        XCTAssertFalse(again.staticTexts["Suggested from your region setting"].exists)
    }

    /// US3 (T025): "Not now" lands on Today's empty state, for good.
    @MainActor
    func testNotNowLandsOnTodayForGood() throws {
        let app = launch(region: "en_US")
        toHemisphere(app)
        app.buttons["Continue"].tap()
        XCTAssertTrue(app.buttons["Not now"].waitForExistence(timeout: 5))
        app.buttons["Not now"].tap()
        XCTAssertTrue(app.staticTexts["Add your first plant"].waitForExistence(timeout: 10), "Today's empty state")
        XCTAssertEqual(app.buttons.matching(NSPredicate(format: "label == 'Add a plant'")).count, 1,
                       "one way to add a plant")
        quiet(app)
        app.terminate()

        let again = launch(fresh: false)
        XCTAssertTrue(again.staticTexts["Add your first plant"].waitForExistence(timeout: 15))
        XCTAssertFalse(step(again, "firstRun.welcome").exists)
    }

    /// US3 (T025): deleting the only plant doesn't bring the first run back (SC-006).
    @MainActor
    func testDeletingEveryPlantDoesNotBringItBack() throws {
        let app = launch(region: "en_US")
        toHemisphere(app)
        app.buttons["Continue"].tap()
        XCTAssertTrue(app.buttons["Add without a kind"].waitForExistence(timeout: 5))
        app.buttons["Add without a kind"].tap()
        app.textFields["Name"].tap()
        app.textFields["Name"].typeText("Fern")
        app.buttons["Add"].tap()
        XCTAssertTrue(app.row("Fern").waitForExistence(timeout: 10))
        app.tabBars.buttons["Plants"].tap()
        app.card("Fern, ").tap()
        app.plantMenu("Edit")
        XCTAssertTrue(app.buttons["Delete"].waitForExistence(timeout: 5))
        app.buttons["Delete"].tap()
        let confirm = app.buttons["Delete plant, history and photos"]
        XCTAssertTrue(confirm.waitForExistence(timeout: 5))
        confirm.tap()
        XCTAssertTrue(app.staticTexts["No plants yet"].waitForExistence(timeout: 5))
        app.terminate()

        let again = launch(fresh: false)
        XCTAssertTrue(again.tabBars.buttons["Today"].waitForExistence(timeout: 15))
        XCTAssertFalse(step(again, "firstRun.welcome").exists)
    }

    /// A fixture's library existed before: no first run.
    @MainActor
    func testAnExistingLibraryOpensOnToday() throws {
        let app = XCUIApplication.umbel(fixture: "today-mixed")
        XCTAssertTrue(app.tabBars.buttons["Plants"].exists)
        XCTAssertFalse(step(app, "firstRun.welcome").exists)
    }
}
