import XCTest

/// The data for the plaintext scan (scripts/privacy-scan.sh; spec FR-034, FR-035, SC-008):
/// a room, a plant and its notes named with the scan's markers, and reminders on, so the scan
/// can look for those names in the container, the app's logs and its pending notifications.
/// Runs only when the script passes the markers.
final class PrivacyUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testWriteTheMarkers() throws {
        let markers = (ProcessInfo.processInfo.environment["UMBEL_PRIVACY_MARKERS"] ?? "")
            .split(separator: " ").map(String.init)
        try XCTSkipUnless(markers.count == 4, "run through scripts/privacy-scan.sh")
        let (room, plant, notes, note) = (markers[0], markers[1], markers[2], markers[3])

        let app = XCUIApplication.umbel()
        app.more("Rooms")
        app.buttons["Add a room"].tap()
        let roomName = app.alerts.textFields.firstMatch
        XCTAssertTrue(roomName.waitForExistence(timeout: 5))
        roomName.typeText(room)
        app.alerts.buttons["Save"].tap()
        XCTAssertTrue(app.containing(room).waitForExistence(timeout: 5), "the room, as typed")
        app.navigationBars.buttons["Plants"].firstMatch.tap()

        app.buttons["Add a plant"].firstMatch.tap()
        XCTAssertTrue(app.buttons["Add without a kind"].waitForExistence(timeout: 5))
        app.buttons["Add without a kind"].tap()
        let name = app.textFields["Name"]
        XCTAssertTrue(name.waitForExistence(timeout: 5))
        name.tap()
        name.typeText(plant)
        let notesField = app.labelled("Notes")
        notesField.tap()
        notesField.typeText(notes)
        app.buttons["Add"].tap()
        let card = app.card(plant)
        XCTAssertTrue(card.waitForExistence(timeout: 5), "the plant, as typed")

        card.tap()
        app.buttons["Note"].firstMatch.tap()
        let noteField = app.labelled("Note")
        XCTAssertTrue(noteField.waitForExistence(timeout: 5))
        noteField.typeText(note)
        app.navigationBars.buttons["Save"].tap()
        XCTAssertTrue(app.containing("\(plant): note added").waitForExistence(timeout: 5))
        app.navigationBars.buttons["Plants"].firstMatch.tap()

        // Reminders on: the new plant is due, so requests are pending.
        let springboard = XCUIApplication(bundleIdentifier: "com.apple.springboard")
        app.more("Settings")
        app.switches["Daily reminder"].firstMatch.switches.firstMatch.tap()
        let prompt = springboard.alerts.firstMatch
        XCTAssertTrue(prompt.waitForExistence(timeout: 10))
        prompt.buttons["Allow"].tap()
        XCTAssertTrue(app.datePickers.firstMatch.waitForExistence(timeout: 5), "reminders on")
        // Let the rebuild and the saves finish before the app quits.
        _ = app.staticTexts["never appears"].waitForExistence(timeout: 3)
        app.terminate()
    }
}
