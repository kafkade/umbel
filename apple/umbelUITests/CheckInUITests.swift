import XCTest

/// US3: check-ins (tasks T055). `today-mixed` has Fern and Pothos due, Monstera overdue;
/// `care-due` has a Monstera whose watering, feed and root check are all due.
final class CheckInUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    private func today(_ fixture: String, first: String) -> XCUIApplication {
        let app = XCUIApplication.umbel(fixture: fixture)
        app.tabBars.buttons["Today"].tap()
        XCTAssertTrue(app.row(first).waitForExistence(timeout: 10))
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
    func testChoices() throws {
        let app = today("today-mixed", first: "Fern")
        app.row("Fern").swipeRight()
        app.buttons["Check in"].firstMatch.tap()
        app.waitForCheckInSheet()
        let damp = app.buttons["Still damp"]
        XCTAssertTrue(damp.exists)
        XCTAssertTrue((damp.value as? String)?.hasPrefix("Check again") == true, "\(damp.value ?? "")")
        XCTAssertEqual(app.buttons["Not sure"].value as? String, "Check tomorrow")
        XCTAssertEqual(app.buttons["Dry enough"].value as? String, "Water now")
        for chip in ["Droopy", "Yellow leaves", "Brown tips", "Pests"] {
            XCTAssertTrue(app.buttons[chip].exists, chip)
        }
        snapshot(app, "check-in")
        try app.auditSheet(app.staticTexts["How does the soil feel, about 5 cm down?"])

        damp.tap()
        XCTAssertTrue(app.containing("Fern: still damp: next check").waitForExistence(timeout: 5))
        XCTAssertTrue(app.labelled("Done today").waitForExistence(timeout: 5))
        XCTAssertTrue(app.containing("Fern, Kitchen. Still damp: next check").waitForExistence(timeout: 5))

        // The row menu opens it too; "dry enough" waters in the same step.
        app.row("Pothos").press(forDuration: 1.2)
        app.buttons["Check in"].firstMatch.tap()
        app.waitForCheckInSheet()
        app.buttons["Dry enough"].tap()
        XCTAssertTrue(app.containing("Pothos: watered: next check about").waitForExistence(timeout: 5))
        XCTAssertTrue(app.containing("Pothos, Living room. Watered: next check about").waitForExistence(timeout: 10))
        snapshot(app, "after-check-ins")
        try app.audit()

        app.buttons["Undo"].tap()
        XCTAssertTrue(app.containing("Pothos, Living room. Check soil: first guess").waitForExistence(timeout: 5),
                      "undo takes back the check and the watering together")
    }

    @MainActor
    func testDroopyWithDampSoilShowsTheRootsAdvice() throws {
        let app = today("today-mixed", first: "Monstera")
        app.row("Monstera").swipeRight()
        app.buttons["Check in"].firstMatch.tap()
        app.waitForCheckInSheet()
        app.buttons["Droopy"].tap()
        XCTAssertTrue(app.buttons["Droopy"].isSelected)
        XCTAssertEqual(app.buttons["Still damp"].value as? String, "Check again today")
        app.buttons["Still damp"].tap()
        XCTAssertTrue(app.containing("Monstera: damp and droopy: check drainage and the roots").waitForExistence(timeout: 5))
        XCTAssertTrue(app.containing("Monstera, Living room. Damp and droopy: check drainage and the roots")
            .waitForExistence(timeout: 5))
        let monstera = app.row("Monstera")
        XCTAssertFalse(monstera.label.lowercased().contains("water now"), "a symptom never says to water")
        snapshot(app, "roots-advice")
        try app.audit()
    }

    @MainActor
    func testNonWaterCareAsksNoSoilQuestion() throws {
        let app = today("care-due", first: "Monstera")
        let feed = app.containing("Monstera, ", "Feed:")
        XCTAssertTrue(feed.exists)
        feed.swipeRight()
        app.buttons["Mark done"].firstMatch.tap()
        XCTAssertTrue(app.staticTexts["Feed the Monstera"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.staticTexts["How does the soil feel, about 5 cm down?"].exists)
        app.buttons["Slow-release"].tap()
        app.buttons["Quarter"].tap()
        snapshot(app, "feed")
        try app.auditSheet(app.staticTexts["Feed the Monstera"])
        app.buttons["Done"].tap()
        XCTAssertTrue(app.containing("Monstera: fed, next").waitForExistence(timeout: 5))

        let roots = app.containing("Monstera, ", "Check the roots:")
        XCTAssertTrue(roots.waitForExistence(timeout: 5))
        roots.press(forDuration: 1.2)
        app.buttons["Mark done"].firstMatch.tap()
        XCTAssertTrue(app.staticTexts["Check the roots of the Monstera"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.staticTexts["How does the soil feel, about 5 cm down?"].exists)
        try app.auditSheet(app.staticTexts["Check the roots of the Monstera"])
        app.buttons["Done"].tap()
        XCTAssertTrue(app.containing("Monstera: roots checked, next").waitForExistence(timeout: 5))
    }
}

extension XCUIApplication {
    /// Waits until the check-in sheet has settled: its days are named once it's in place.
    @MainActor
    func waitForCheckInSheet() {
        XCTAssertTrue(staticTexts["How does the soil feel, about 5 cm down?"].waitForExistence(timeout: 5))
        let named = NSPredicate(format: "value == %@", "Check tomorrow")
        let wait = XCTNSPredicateExpectation(predicate: named, object: buttons["Not sure"])
        XCTAssertEqual(XCTWaiter().wait(for: [wait], timeout: 5), .completed, "the sheet names the days")
        _ = buttons["Dry enough"].waitForNonExistence(timeout: 0.6)
    }

    /// Audits a sheet at its medium detent with every check but clipped text: iOS 26 draws
    /// a medium sheet slightly scaled, so each line measures a little short of its font and
    /// reads as clipped, and the rows behind it are cut off by the sheet.
    @MainActor
    func auditSheet(_ inside: XCUIElement) throws {
        XCTAssertTrue(inside.exists)
        try audit(except: .textClipped)
    }
}
