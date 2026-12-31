import XCTest

/// SC-005's delivery on the simulator (tasks T084): the reminder arrives with the app closed,
/// says a count and no names, and changing the time after it fired adds no second one that
/// day. Takes about six minutes, so it runs only when asked:
/// `TEST_RUNNER_UMBEL_DELIVERY=1 bash scripts/test-ui.sh -only-testing:umbelUITests/ReminderDeliveryUITests`.
/// Days in a row need a real clock: `cargo test -p umbel-core --test reminders`,
/// ReminderSchedulerTests, and the device run.
final class ReminderDeliveryUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    private static var reminder: NSPredicate {
        NSPredicate(format: "label CONTAINS 'plant to check' OR label CONTAINS 'plants to check'")
    }

    @MainActor
    func testOneReminderWithTheAppClosed() throws {
        try XCTSkipUnless(ProcessInfo.processInfo.environment["UMBEL_DELIVERY"] == "1",
                          "set TEST_RUNNER_UMBEL_DELIVERY=1 to run")
        let springboard = XCUIApplication(bundleIdentifier: "com.apple.springboard")
        // `care-due`: Monstera, with watering, a root check and a feed all due today.
        let app = XCUIApplication.umbel(fixture: "care-due")
        settings(app)
        app.switches["Daily reminder"].firstMatch.switches.firstMatch.tap()
        let prompt = springboard.alerts.firstMatch
        XCTAssertTrue(prompt.waitForExistence(timeout: 10))
        prompt.buttons["Allow"].tap()
        let first = setTime(app, minutesAhead: 2)
        app.terminate()

        let banner = springboard.descendants(matching: .any).matching(Self.reminder).firstMatch
        XCTAssertTrue(banner.waitForExistence(timeout: first.timeIntervalSinceNow + 60), "the reminder, with the app closed")
        XCTAssertTrue(banner.label.contains("1 plant to check"), banner.label)
        XCTAssertFalse(banner.label.contains("Monstera"), "a count, never names")
        let shot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        shot.name = "reminder"
        shot.lifetime = .keepAlways
        add(shot)
        XCTAssertTrue(banner.waitForNonExistence(timeout: 30), "the banner goes")

        // After it fired, a later time the same day adds nothing.
        let again = XCUIApplication()
        again.launch()
        XCTAssertTrue(again.tabBars.buttons["Plants"].waitForExistence(timeout: 15))
        again.tabBars.buttons["Plants"].tap()
        settings(again)
        let second = setTime(again, minutesAhead: 2)
        again.terminate()
        let until = second.timeIntervalSinceNow + 45
        let seen = springboard.descendants(matching: .any).matching(Self.reminder).firstMatch.waitForExistence(timeout: until)
        XCTAssertFalse(seen, "no second reminder after the time changed")
    }

    @MainActor
    private func settings(_ app: XCUIApplication) {
        app.more("Settings")
        XCTAssertTrue(app.staticTexts["Reminder"].waitForExistence(timeout: 5))
    }

    /// Sets the reminder to the start of a minute at least `minutesAhead - 1` from now, and
    /// returns that time.
    @MainActor
    private func setTime(_ app: XCUIApplication, minutesAhead: Int) -> Date {
        let calendar = Calendar.current
        let now = Date()
        let target = calendar.date(byAdding: .minute, value: minutesAhead,
                                   to: calendar.date(bySetting: .second, value: 0, of: now) ?? now) ?? now
        let start = calendar.dateInterval(of: .minute, for: target)?.start ?? target
        let c = calendar.dateComponents([.hour, .minute], from: start)
        let hour = c.hour ?? 0, minute = c.minute ?? 0

        let picker = app.datePickers.firstMatch.buttons.firstMatch
        XCTAssertTrue(picker.waitForExistence(timeout: 5))
        picker.tap()
        let wheels = app.pickerWheels
        XCTAssertTrue(wheels.firstMatch.waitForExistence(timeout: 5))
        if wheels.count == 3 {
            wheels.element(boundBy: 0).adjust(toPickerWheelValue: String(hour % 12 == 0 ? 12 : hour % 12))
            wheels.element(boundBy: 1).adjust(toPickerWheelValue: String(format: "%02d", minute))
            wheels.element(boundBy: 2).adjust(toPickerWheelValue: hour < 12 ? "AM" : "PM")
        } else {
            wheels.element(boundBy: 0).adjust(toPickerWheelValue: String(format: "%02d", hour))
            wheels.element(boundBy: 1).adjust(toPickerWheelValue: String(format: "%02d", minute))
        }
        app.staticTexts["Reminder"].coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        XCTAssertTrue(app.pickerWheels.firstMatch.waitForNonExistence(timeout: 5))
        let shown = String(format: ":%02d", minute)
        let set = NSPredicate { _, _ in app.timeValue.contains(shown) }
        XCTAssertEqual(XCTWaiter().wait(for: [XCTNSPredicateExpectation(predicate: set, object: nil)], timeout: 5), .completed,
                       "the time set: \(app.timeValue)")
        // Let the save and the rebuild finish before the app quits.
        _ = app.staticTexts["never appears"].waitForExistence(timeout: 3)
        XCTAssertGreaterThan(start.timeIntervalSinceNow, 20, "time to close the app before it fires")
        return start
    }
}
