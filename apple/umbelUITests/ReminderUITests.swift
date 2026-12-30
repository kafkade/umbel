import XCTest

/// US7: the daily reminder's controls (tasks T076). The scheduling rules are in
/// umbelTests/ReminderSchedulerTests.
final class ReminderUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    private func settings(_ app: XCUIApplication) {
        app.more("Settings")
        XCTAssertTrue(app.staticTexts["Reminder"].waitForExistence(timeout: 5))
    }

    @MainActor
    func testNoPromptUntilOn() throws {
        let app = XCUIApplication.umbel()
        let springboard = XCUIApplication(bundleIdentifier: "com.apple.springboard")
        settings(app)
        let reminder = app.switches["Daily reminder"].firstMatch
        XCTAssertEqual(reminder.value as? String, "0", "off by default")
        XCTAssertFalse(springboard.alerts.firstMatch.exists, "no prompt until it's turned on")
        XCTAssertFalse(app.datePickers.firstMatch.exists)
        try app.audit()

        reminder.switches.firstMatch.tap()
        let prompt = springboard.alerts.firstMatch
        XCTAssertTrue(prompt.waitForExistence(timeout: 10), "turning it on asks permission")
        prompt.buttons["Allow"].tap()
        let on = NSPredicate(format: "value == '1'")
        XCTAssertEqual(XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: on, object: reminder)], timeout: 5), .completed)
        let time = app.datePickers.firstMatch
        XCTAssertTrue(time.waitForExistence(timeout: 5))
        XCTAssertTrue(app.timeValue.contains("9:00"), "9:00 by default, not \(app.timeValue)")
        try app.audit()
    }

    @MainActor
    func testTheChosenTimeIsKept() throws {
        let app = XCUIApplication.umbel(arguments: ["-umbel-skip-permission"])
        settings(app)
        app.switches["Daily reminder"].firstMatch.switches.firstMatch.tap()
        let time = app.datePickers.firstMatch.buttons.firstMatch
        XCTAssertTrue(time.waitForExistence(timeout: 5))
        time.tap()
        let hours = app.pickerWheels.element(boundBy: 0)
        XCTAssertTrue(hours.waitForExistence(timeout: 5))
        hours.adjust(toPickerWheelValue: "6")
        // Close the popover; the compact picker is the first again.
        app.staticTexts["Reminder"].coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        XCTAssertTrue(app.pickerWheels.firstMatch.waitForNonExistence(timeout: 5))
        let six = NSPredicate { _, _ in app.timeValue.contains("6:00") }
        XCTAssertEqual(XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: six, object: nil)], timeout: 5), .completed,
                       "the chosen time: \(app.timeValue)")

        // Kept after a relaunch, once the save has had a moment.
        _ = app.pickerWheels.firstMatch.waitForExistence(timeout: 1)
        app.terminate()
        let again = XCUIApplication()
        again.launchArguments += ["-umbel-skip-permission"]
        again.launch()
        XCTAssertTrue(again.tabBars.buttons["Plants"].waitForExistence(timeout: 15))
        again.tabBars.buttons["Plants"].tap()
        settings(again)
        XCTAssertEqual(again.switches["Daily reminder"].firstMatch.value as? String, "1")
        XCTAssertTrue(again.datePickers.firstMatch.waitForExistence(timeout: 5))
        XCTAssertTrue(again.timeValue.contains("6:00"), "kept: \(again.timeValue)")
    }
}

extension XCUIApplication {
    /// The reminder time the picker shows, such as "9:00 AM".
    @MainActor
    var timeValue: String {
        datePickers.firstMatch.buttons.firstMatch.value as? String ?? ""
    }
}
