import XCTest

/// US1: keeping plants in umbel (tasks T034).
final class PlantFormUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    private func launch(fixture: String? = nil) -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments += ["-umbel-fresh"]
        if let fixture { app.launchArguments += ["-umbel-fixture", fixture] }
        app.launch()
        XCTAssertTrue(app.buttons["Continue"].waitForExistence(timeout: 15))
        app.buttons["Continue"].tap()
        XCTAssertTrue(app.tabBars.buttons["Plants"].waitForExistence(timeout: 10))
        app.tabBars.buttons["Plants"].tap()
        return app
    }

    @MainActor
    private func card(_ app: XCUIApplication, _ name: String) -> XCUIElement {
        app.buttons.matching(NSPredicate(format: "label BEGINSWITH %@", name)).firstMatch
    }

    @MainActor
    private func addWithoutKind(_ app: XCUIApplication, name: String) {
        app.buttons["Add a plant"].firstMatch.tap()
        XCTAssertTrue(app.buttons["Add without a kind"].waitForExistence(timeout: 5))
        app.buttons["Add without a kind"].tap()
        let field = app.textFields["Name"]
        XCTAssertTrue(field.waitForExistence(timeout: 5))
        field.tap()
        field.typeText(name)
        app.buttons["Add"].tap()
        XCTAssertTrue(card(app, name).waitForExistence(timeout: 5))
    }

    @MainActor
    func testAddWithNameOnly() throws {
        let app = launch()
        XCTAssertTrue(app.staticTexts["No plants yet"].waitForExistence(timeout: 5))
        try app.audit()
        addWithoutKind(app, name: "Fern")
        XCTAssertTrue(app.staticTexts["1 plant in 1 room"].exists)
        XCTAssertTrue(card(app, "Fern").label.contains("Home"), "a name-only plant lands in Home")
        try app.audit()
    }

    @MainActor
    func testAddFromTheLibraryShowsItsCare() throws {
        let app = launch()
        app.buttons["Add a plant"].firstMatch.tap()
        // The search field wraps at large text sizes, so find it by label, whatever its type.
        let search = app.descendants(matching: .any)
            .matching(NSPredicate(format: "label == 'Search the care library'")).firstMatch
        XCTAssertTrue(search.waitForExistence(timeout: 5))
        search.tap()
        search.typeText("devil's ivy")
        let match = app.buttons.matching(NSPredicate(format: "label CONTAINS 'Epipremnum aureum'")).firstMatch
        XCTAssertTrue(match.waitForExistence(timeout: 5))
        try app.audit()
        match.tap()
        XCTAssertEqual(app.textFields["Name"].value as? String, "Devil's ivy", "the common name fills in")
        app.buttons["Add"].tap()

        card(app, "Devil's ivy").tap()
        XCTAssertTrue(app.staticTexts["Toxic to cats and dogs"].waitForExistence(timeout: 5))
        app.buttons["Care details"].tap()
        XCTAssertTrue(app.staticTexts["Toxicity"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.descendants(matching: .any)
            .matching(NSPredicate(format: "label == 'Pets: ASPCA Animal Poison Control'")).firstMatch.exists)
        XCTAssertTrue(app.staticTexts["Sources"].exists)
        XCTAssertTrue(app.buttons.matching(NSPredicate(format: "label CONTAINS 'Light' AND label CONTAINS 'Medium'")).firstMatch.exists)
        try app.audit()
    }

    @MainActor
    func testArchiveAndDeleteAskFirst() throws {
        let app = launch()
        addWithoutKind(app, name: "Fern")
        addWithoutKind(app, name: "Ivy")

        card(app, "Fern").tap()
        app.buttons["Edit"].tap()
        app.buttons["Archive"].tap()
        XCTAssertTrue(app.staticTexts["1 plant in 1 room"].waitForExistence(timeout: 5))
        XCTAssertFalse(card(app, "Fern").exists, "archived plants leave the list")

        card(app, "Ivy").tap()
        app.buttons["Edit"].tap()
        XCTAssertTrue(app.buttons["Delete"].waitForExistence(timeout: 5))
        try app.audit()
        app.buttons["Delete"].tap()
        let confirm = app.buttons["Delete plant, history and photos"]
        XCTAssertTrue(confirm.waitForExistence(timeout: 5), "delete asks first")
        confirm.tap()
        XCTAssertTrue(app.staticTexts["No plants yet"].waitForExistence(timeout: 5))
    }

    @MainActor
    func testMovingAsksWhetherTheLightChanged() throws {
        let app = launch(fixture: "today-mixed")
        let fern = card(app, "Fern")
        XCTAssertTrue(fern.waitForExistence(timeout: 10))
        fern.tap()
        app.buttons["Edit"].tap()
        XCTAssertTrue(app.textFields["Name"].waitForExistence(timeout: 5))
        try app.audit()
        app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Room'")).firstMatch.tap()
        app.buttons["Bedroom"].firstMatch.tap()
        app.buttons["Save"].tap()

        let yes = app.buttons["Yes, the light changed"]
        XCTAssertTrue(yes.waitForExistence(timeout: 5))
        XCTAssertTrue(app.buttons["No, same light"].exists)
        yes.tap()
        XCTAssertTrue(app.staticTexts["Bedroom"].waitForExistence(timeout: 5))
    }
}
