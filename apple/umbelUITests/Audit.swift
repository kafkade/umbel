import XCTest

extension XCUIApplication {
    /// The accessibility audit for umbel's own views; run it with no system dialog showing.
    /// Skipped, because the system draws them: Dynamic Type on its bar buttons (Cancel,
    /// Back, Edit), and contrast for text that happens to be scrolled under its tab bar.
    @MainActor
    func audit() throws {
        let screenHeight = windows.firstMatch.frame.height
        try performAccessibilityAudit { issue in
            // Every finding is recorded in the result bundle with its element, for diagnosis.
            let element = issue.element
            XCTContext.runActivity(named: "Audit: \(issue.compactDescription): \(element?.label ?? "no element") at \(element.map { "\($0.frame)" } ?? "?")") { _ in }
            guard let element else { return false }
            switch issue.auditType {
            case .dynamicType:
                // A button in the top bar of the screen or of a sheet: the system's bar buttons.
                return element.elementType == .button && element.frame.minY < 140
            case .contrast:
                // Text scrolled into the tab bar and its fading scroll edge (iOS 26).
                return element.frame.maxY > screenHeight - 120
            default:
                return false
            }
        }
    }
}
