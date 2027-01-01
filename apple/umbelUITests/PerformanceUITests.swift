import XCTest

/// SC-007 on the simulator (tasks T082): `two-hundred-plants` has 200 plants with two years of
/// history, and Fern, the first, has 50 photos. A baseline to catch slowdowns, read from the
/// result bundle; the 400 ms and 500 ms targets are for the maintainer's iPhone, timed there.
final class PerformanceUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    /// Today's count, whether anything is left to check or not.
    private static var todayCount: NSPredicate { NSPredicate(format: "label CONTAINS 'to check' OR label CONTAINS 'all checked'") }

    /// The fixture in a new library, Today shown once so its cache is valid, then quit. The
    /// returned app reopens that library.
    @MainActor
    private func prepared() -> XCUIApplication {
        let app = XCUIApplication.umbel(fixture: "two-hundred-plants")
        XCTAssertTrue(app.staticTexts["200 plants in 8 rooms"].waitForExistence(timeout: 30))
        app.tabBars.buttons["Today"].tap()
        XCTAssertTrue(app.descendants(matching: .any).matching(Self.todayCount).firstMatch.waitForExistence(timeout: 10))
        app.terminate()
        return XCUIApplication()
    }

    /// Launch to an interactive Today with the cache valid.
    @MainActor
    func testLaunchToToday() throws {
        let app = prepared()
        let options = XCTMeasureOptions()
        options.invocationOptions = [.manuallyStop]
        measure(metrics: [XCTApplicationLaunchMetric(waitUntilResponsive: true), XCTClockMetric()], options: options) {
            app.launch()
            let count = app.descendants(matching: .any).matching(Self.todayCount).firstMatch
            XCTAssertTrue(count.waitForExistence(timeout: 10), "Today with its count")
            XCTAssertTrue(app.tabBars.buttons["Today"].isSelected)
            stopMeasuring()
            app.terminate()
        }
    }

    /// The tap on the plant with 50 photos to its page, photos included.
    @MainActor
    func testOpenThePlantWithFiftyPhotos() throws {
        let app = prepared()
        app.launch()
        app.tabBars.buttons["Plants"].tap()
        let fern = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Fern, '")).firstMatch
        XCTAssertTrue(app.staticTexts["200 plants in 8 rooms"].waitForExistence(timeout: 10))
        reveal(fern, in: app)
        let place = fern.frame
        let options = XCTMeasureOptions()
        options.invocationOptions = [.manuallyStop]
        measure(metrics: [XCTClockMetric()], options: options) {
            fern.tap()
            XCTAssertTrue(app.labelled("50 photos").waitForExistence(timeout: 10), "the page with its photos")
            stopMeasuring()
            app.navigationBars.buttons["Plants"].firstMatch.tap()
            // The catalogue keeps its place (#76).
            XCTAssertTrue(fern.waitForExistence(timeout: 5), "Fern in the catalogue")
            XCTAssertEqual(fern.frame.minY, place.minY, accuracy: 1, "the catalogue where it was")
        }
    }

    /// Scrolls the catalogue with slow drags, no momentum, until `element` can be tapped.
    @MainActor
    private func reveal(_ element: XCUIElement, in app: XCUIApplication) {
        for _ in 0..<40 where !(element.exists && element.isHittable) {
            app.scrollDown(by: 400)
        }
        XCTAssertTrue(element.exists && element.isHittable, "Fern in the catalogue")
    }
}
