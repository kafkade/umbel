import XCTest

/// US6: photos, notes and the care log (tasks T072). `two-hundred-plants` gives its first
/// plant, Fern, 50 photos over two years; `today-mixed` has Fern watered 4 days ago.
final class PhotoTimelineUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    private func snapshot(_ app: XCUIApplication, _ name: String) {
        let shot = XCTAttachment(screenshot: app.screenshot())
        shot.name = name
        shot.lifetime = .keepAlways
        add(shot)
    }

    @MainActor
    func testTimelineAndCaption() throws {
        let app = XCUIApplication.umbel(fixture: "two-hundred-plants")
        XCTAssertTrue(app.staticTexts["200 plants in 8 rooms"].waitForExistence(timeout: 20))
        let fern = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Fern, '")).firstMatch
        XCTAssertTrue(app.scrollTo(fern), "Fern in the catalogue")
        fern.tap()
        let all = app.buttons["All photos"]
        XCTAssertTrue(all.waitForExistence(timeout: 10))
        XCTAssertTrue(app.scrollTo(all))
        all.tap()
        XCTAssertTrue(app.navigationBars["Photos"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.containing("New leaf").waitForExistence(timeout: 5), "captions show on their photos")
        snapshot(app, "photos")
        try app.audit()

        let first = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Photo, '")).firstMatch
        first.tap()
        let caption = app.labelled("Caption")
        XCTAssertTrue(caption.waitForExistence(timeout: 5))
        caption.tap()
        caption.typeText("Repotted in spring")
        app.navigationBars["Photo"].buttons["Save"].tap()
        XCTAssertTrue(app.containing("Photo, ", "Repotted in spring").waitForExistence(timeout: 5))
    }

    @MainActor
    func testAddAPhoto() throws {
        let app = XCUIApplication.umbel(fixture: "today-mixed")
        app.card("Fern").tap()
        app.buttons["Photo"].firstMatch.tap()
        // The system's photo picker, with the simulator's sample photos.
        let image = app.images.matching(NSPredicate(format: "label BEGINSWITH 'Photo'")).firstMatch
        XCTAssertTrue(image.waitForExistence(timeout: 10), "the picker shows photos")
        // The picker runs in its own process: its photos are tapped where they are.
        image.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        let strip = app.labelled("1 photo")
        XCTAssertTrue(strip.waitForExistence(timeout: 10), "the page shows the new photo")
    }

    @MainActor
    func testNoteAndCorrections() throws {
        let app = XCUIApplication.umbel(fixture: "today-mixed")
        app.card("Fern").tap()
        app.buttons["Note"].firstMatch.tap()
        let note = app.labelled("Note")
        XCTAssertTrue(note.waitForExistence(timeout: 5))
        note.typeText("New leaf unfurling")
        app.navigationBars.buttons["Save"].tap()
        XCTAssertTrue(app.containing("Fern: note added").waitForExistence(timeout: 5))

        app.buttons["All entries"].tap()
        XCTAssertTrue(app.navigationBars["Care log"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.containing("Note", "New leaf unfurling").exists, "newest first")
        snapshot(app, "care-log")
        try app.audit()

        // The last watering was a day earlier than recorded.
        let watered = app.cells.containing(NSPredicate(format: "label CONTAINS 'Watered'")).firstMatch
        watered.swipeLeft()
        app.buttons["Correct"].firstMatch.tap()
        XCTAssertTrue(app.navigationBars["Correct the day"].waitForExistence(timeout: 5))
        let earlier = Calendar.current.date(byAdding: .day, value: -5, to: Date())!
        let label = earlier.formatted(.dateTime.month(.wide).day())
        let day = app.buttons.matching(NSPredicate(format: "label CONTAINS %@", label)).firstMatch
        XCTAssertTrue(day.waitForExistence(timeout: 5), label)
        day.tap()
        app.navigationBars["Correct the day"].buttons["Save"].tap()
        XCTAssertTrue(app.containing("Corrected: it was").waitForExistence(timeout: 5))

        // Removing the note keeps it, marked.
        let noted = app.cells.containing(NSPredicate(format: "label CONTAINS 'New leaf unfurling'")).firstMatch
        noted.swipeLeft()
        app.buttons["Remove"].firstMatch.tap()
        app.buttons["Remove"].firstMatch.tap()
        XCTAssertTrue(app.containing("Removed").waitForExistence(timeout: 5))
        try app.audit()
    }
}
