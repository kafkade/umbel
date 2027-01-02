import XCTest

/// Every current screen and feature, beyond the US1 flows in PlantFormUITests: rooms,
/// filters, archived plants, your own values, editing, the error screens, dark appearance
/// and large text. The fixture `today-mixed` has Fern (Kitchen), Pothos and Monstera
/// (Living room) and Snake plant (Bedroom).
final class CoverageUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testRoomsAddRenameAndRemove() throws {
        let app = XCUIApplication.umbel(fixture: "today-mixed")
        XCTAssertTrue(app.card("Fern").waitForExistence(timeout: 10))
        app.more("Rooms")
        XCTAssertTrue(app.containing("Kitchen", "1 plant").waitForExistence(timeout: 5))
        try app.audit()

        app.buttons["Add a room"].tap()
        let field = app.alerts.textFields.firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 5))
        field.typeText("Study")
        app.alerts.buttons["Save"].tap()
        XCTAssertTrue(app.containing("Study", "0 plants").waitForExistence(timeout: 5))

        app.containing("Study", "0 plants").tap()
        let rename = app.alerts.textFields.firstMatch
        XCTAssertTrue(rename.waitForExistence(timeout: 5))
        rename.doubleTap()
        rename.typeText(XCUIKeyboardKey.delete.rawValue + "Office")
        app.alerts.buttons["Save"].tap()
        let office = app.containing("Office", "0 plants")
        XCTAssertTrue(office.waitForExistence(timeout: 5))

        office.swipeLeft()
        app.buttons["Delete"].firstMatch.tap()
        XCTAssertTrue(office.waitForNonExistence(timeout: 5), "an empty room can be removed")

        let kitchen = app.containing("Kitchen", "1 plant")
        kitchen.swipeLeft()
        app.buttons["Delete"].firstMatch.tap()
        XCTAssertTrue(app.alerts["Can't remove this room"].waitForExistence(timeout: 5), "a room with plants can't")
        app.alerts.buttons["OK"].tap()
        XCTAssertTrue(kitchen.exists)
    }

    @MainActor
    func testRoomChipsFilterTheCatalogue() throws {
        let app = XCUIApplication.umbel(fixture: "today-mixed")
        XCTAssertTrue(app.staticTexts["4 plants in 3 rooms"].waitForExistence(timeout: 10))
        app.buttons["Bedroom"].firstMatch.tap()
        XCTAssertTrue(app.card("Snake plant").waitForExistence(timeout: 5))
        XCTAssertFalse(app.card("Fern").exists)
        try app.audit()
        app.buttons["All"].tap()
        XCTAssertTrue(app.card("Fern").waitForExistence(timeout: 5))
    }

    @MainActor
    func testArchivedPlantsCanBeShownAndRestored() throws {
        let app = XCUIApplication.umbel(fixture: "today-mixed")
        app.card("Fern").tap()
        app.plantMenu("Edit")
        app.buttons["Archive"].tap()
        XCTAssertTrue(app.staticTexts["3 plants in 2 rooms"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.card("Fern").exists)

        app.more("Show archived")
        let fern = app.card("Fern")
        XCTAssertTrue(fern.waitForExistence(timeout: 5))
        XCTAssertTrue(fern.label.contains("Archived"))
        try app.audit()

        fern.tap()
        XCTAssertTrue(app.staticTexts["Archived: not on Today"].waitForExistence(timeout: 5))
        app.plantMenu("Edit")
        app.buttons["Restore"].tap()
        XCTAssertTrue(app.staticTexts["Archived: not on Today"].waitForNonExistence(timeout: 5))
        app.navigationBars.buttons.firstMatch.tap()
        app.more("Hide archived")
        XCTAssertTrue(app.staticTexts["4 plants in 3 rooms"].waitForExistence(timeout: 5))
    }

    @MainActor
    func testYourValuesAreMarkedAndCanBeReset() throws {
        let app = XCUIApplication.umbel()
        app.buttons["Add a plant"].firstMatch.tap()
        let search = app.labelled("Search the care library")
        XCTAssertTrue(search.waitForExistence(timeout: 5))
        search.tap()
        search.typeText("swiss cheese")
        app.containing("Monstera deliciosa").tap()
        app.buttons["Add"].tap()
        app.card("Swiss cheese plant").tap()
        app.buttons["Care details"].tap()

        let light = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Light'")).firstMatch
        XCTAssertTrue(light.waitForExistence(timeout: 5))
        XCTAssertTrue(light.label.contains("Medium"))
        light.tap()
        app.buttons["Low"].firstMatch.tap()
        XCTAssertTrue(app.containing("Light", "Low").waitForExistence(timeout: 5))
        XCTAssertTrue(app.containing("Light", "Low").value as? String == "your value"
                      || app.containing("Light", "Yours").exists)
        try app.audit()

        app.containing("Light", "Low").tap()
        app.buttons["Library's value"].firstMatch.tap()
        XCTAssertTrue(app.containing("Light", "Medium").waitForExistence(timeout: 5))
    }

    @MainActor
    func testEditingNameNotesAndKind() throws {
        let app = XCUIApplication.umbel(fixture: "today-mixed")
        app.card("Fern").tap()
        app.plantMenu("Edit")
        let name = app.textFields["Name"]
        XCTAssertTrue(name.waitForExistence(timeout: 5))
        try app.audit()
        name.tap()
        name.typeText(" plant")
        let notes = app.labelled("Notes")
        notes.tap()
        notes.typeText("By the window")
        app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Kind'")).firstMatch.tap()
        let search = app.labelled("Search the care library")
        XCTAssertTrue(search.waitForExistence(timeout: 5))
        search.tap()
        search.typeText("spider plant")
        app.containing("Chlorophytum comosum").tap()
        XCTAssertTrue(app.containing("Kind", "Chlorophytum comosum").waitForExistence(timeout: 5))
        app.buttons["Save"].tap()

        XCTAssertTrue(app.staticTexts["Fern plant"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.containing("Chlorophytum comosum").exists)
        XCTAssertTrue(app.containing("Not known to be toxic to cats and dogs").exists)
    }

    @MainActor
    func testTheErrorScreensNeverOfferToStartOver() throws {
        let repair = XCUIApplication.umbel(arguments: ["-umbel-simulate", "needs-repair"], firstLaunch: false)
        XCTAssertTrue(repair.staticTexts["umbel stopped in the middle of saving"].waitForExistence(timeout: 15))
        try repair.audit()
        repair.buttons["Repair and open"].tap()
        // The simulated library is new, so it opens on the first run (spec 002).
        XCTAssertTrue(repair.buttons["Get started"].waitForExistence(timeout: 10), "repairing opens the library")
        repair.terminate()

        let damaged = XCUIApplication.umbel(arguments: ["-umbel-simulate", "damaged"], firstLaunch: false)
        XCTAssertTrue(damaged.staticTexts["umbel can't open your plants"].waitForExistence(timeout: 15))
        XCTAssertFalse(damaged.buttons["Repair and open"].exists)
        XCTAssertTrue(damaged.buttons["Try again"].exists)
        XCTAssertTrue(damaged.staticTexts["Keep umbel installed: deleting it removes the key."].exists)
        try damaged.audit()
        damaged.terminate()

        let locked = XCUIApplication.umbel(arguments: ["-umbel-simulate", "locked"], firstLaunch: false)
        XCTAssertTrue(locked.staticTexts["Unlock your iPhone to see your plants"].waitForExistence(timeout: 15))
        try locked.audit()
    }

    @MainActor
    func testDarkAppearanceAndLargeTextOnEveryScreen() throws {
        let app = XCUIApplication()
        app.launchArguments += ["-umbel-fresh", "-umbel-fixture", "today-mixed", "-umbel-appearance", "dark",
                                "-UIPreferredContentSizeCategoryName", "UICTContentSizeCategoryAccessibilityL"]
        app.launch()
        // A fixture's library opens on Today (spec 002); the first run's screens are audited
        // in ScreensUITests.
        XCTAssertTrue(app.tabBars.buttons["Today"].waitForExistence(timeout: 15))
        try app.audit()

        let shot = XCTAttachment(screenshot: app.screenshot())
        shot.name = "today-dark-ax"
        shot.lifetime = .keepAlways
        add(shot)

        app.tabBars.buttons["Plants"].tap()
        XCTAssertTrue(app.card("Fern").waitForExistence(timeout: 5))
        try app.audit()
        app.card("Fern").tap()
        XCTAssertTrue(app.buttons["Care details"].waitForExistence(timeout: 5))
        try app.audit()
        app.buttons["Care details"].tap()
        XCTAssertTrue(app.staticTexts["Toxicity"].waitForExistence(timeout: 5))
        try app.audit()
        app.navigationBars.buttons.firstMatch.tap()
        app.navigationBars.buttons.firstMatch.tap()

        app.more("Settings")
        XCTAssertTrue(app.staticTexts["Where your plants are"].waitForExistence(timeout: 5))
        try app.audit()
    }

    @MainActor
    func testTheHemisphereCanBeChangedLater() throws {
        let app = XCUIApplication.umbel()
        app.more("Settings")
        let south = app.segmentedControls.buttons["South"]
        XCTAssertTrue(south.waitForExistence(timeout: 5))
        XCTAssertTrue(app.segmentedControls.buttons["North"].isSelected)
        south.tap()
        app.terminate()

        let again = XCUIApplication()
        again.launch()
        XCTAssertTrue(again.tabBars.buttons["Plants"].waitForExistence(timeout: 15))
        again.tabBars.buttons["Plants"].tap()
        again.more("Settings")
        XCTAssertTrue(again.segmentedControls.buttons["South"].waitForExistence(timeout: 5))
        XCTAssertTrue(again.segmentedControls.buttons["South"].isSelected)
    }
}
