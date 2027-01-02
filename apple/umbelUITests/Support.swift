import XCTest

extension XCUIApplication {
    /// umbel from an empty library (or a fixture's), past the first run, on the Plants tab.
    @MainActor
    static func umbel(fixture: String? = nil, arguments: [String] = [], firstLaunch: Bool = true,
                      dark: Bool = false) -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments += ["-umbel-fresh"] + arguments
        if dark { app.launchArguments += ["-umbel-appearance", "dark"] }
        if let fixture { app.launchArguments += ["-umbel-fixture", fixture] }
        app.launch()
        if firstLaunch {
            // A fixture's library has its hemisphere and a finished first run (spec 002); a new
            // one goes through the first run: the welcome, Northern, and "Not now".
            if fixture == nil {
                XCTAssertTrue(app.buttons["Get started"].waitForExistence(timeout: 15))
                app.buttons["Get started"].tap()
                let northern = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Northern hemisphere'")).firstMatch
                XCTAssertTrue(northern.waitForExistence(timeout: 5))
                northern.tap()
                app.buttons["Continue"].tap()
                XCTAssertTrue(app.buttons["Not now"].waitForExistence(timeout: 5))
                app.buttons["Not now"].tap()
            }
            XCTAssertTrue(app.tabBars.buttons["Plants"].waitForExistence(timeout: 15))
            app.tabBars.buttons["Plants"].tap()
        }
        return app
    }

    /// A plant's card in the catalogue, by the start of its name.
    @MainActor
    func card(_ name: String) -> XCUIElement {
        buttons.matching(NSPredicate(format: "label BEGINSWITH %@", name)).firstMatch
    }

    /// Any element by its exact label, whatever its type.
    @MainActor
    func labelled(_ label: String) -> XCUIElement {
        descendants(matching: .any).matching(NSPredicate(format: "label == %@", label)).firstMatch
    }

    /// Any element whose label contains all of `parts`.
    @MainActor
    func containing(_ parts: String...) -> XCUIElement {
        let predicates = parts.map { NSPredicate(format: "label CONTAINS %@", $0) }
        return descendants(matching: .any).matching(NSCompoundPredicate(andPredicateWithSubpredicates: predicates)).firstMatch
    }

    /// Opens an item from the Plants tab's More menu.
    @MainActor
    func more(_ item: String) {
        buttons["More"].firstMatch.tap()
        let button = buttons[item].firstMatch
        XCTAssertTrue(button.waitForExistence(timeout: 5), "\(item) in the More menu")
        button.tap()
    }

    /// Opens an item from a plant page's "…" menu.
    @MainActor
    func plantMenu(_ item: String) {
        let more = navigationBars.buttons["More"].firstMatch
        XCTAssertTrue(more.waitForExistence(timeout: 5), "the plant page's menu")
        more.tap()
        let button = buttons[item].firstMatch
        XCTAssertTrue(button.waitForExistence(timeout: 5), "\(item) in the plant menu")
        button.tap()
    }

    /// Scrolls the content up by `points` with a slow drag (no momentum), then lets it
    /// settle, so audits read where things rest.
    @MainActor
    func scrollDown(by points: CGFloat = 260) {
        let start = windows.firstMatch.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.7))
        let end = start.withOffset(CGVector(dx: 0, dy: -points))
        start.press(forDuration: 0.05, thenDragTo: end, withVelocity: .slow, thenHoldForDuration: 0.3)
        _ = windows.firstMatch.waitForNonExistence(timeout: 1)
    }

    /// Scrolls until `element` exists, for lazy lists and grids.
    @MainActor
    func scrollTo(_ element: XCUIElement, attempts: Int = 15) -> Bool {
        for _ in 0..<attempts {
            if element.exists && element.isHittable { return true }
            swipeUp()
        }
        return element.exists
    }
}
