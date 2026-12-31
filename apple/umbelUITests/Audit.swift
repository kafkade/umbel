import XCTest

extension XCUIApplication {
    /// The accessibility audit for umbel's own views; run it with no system dialog showing.
    /// Skipped, because the system draws or covers them: Dynamic Type on navigation-bar
    /// buttons (Cancel, Back, Pin), and findings for text in the fading scroll edges under the
    /// tab bar and the navigation bar, including text showing through them with no element.
    /// `except` leaves out whole checks, for screens the system draws (the graphical
    /// calendar's day numbers don't scale, and its grid is text with no element).
    @MainActor
    func audit(except: XCUIAccessibilityAuditType = []) throws {
        let screenHeight = windows.firstMatch.frame.height
        let bar = navigationBars.firstMatch
        let topEdge = bar.exists ? bar.frame.maxY + 30 : 0
        try performAccessibilityAudit(for: XCUIAccessibilityAuditType.all.subtracting(except)) { issue in
            // Every finding is recorded in the result bundle with its element, for diagnosis.
            let element = issue.element
            XCTContext.runActivity(named: "Audit: \(issue.compactDescription) [\(issue.auditType.rawValue)]: \(element?.label ?? "no element") at \(element.map { "\($0.frame)" } ?? "?")") { _ in }
            // iOS 26's glass bars show the text scrolled under them, which the audit finds as
            // text with no element to tie it to: as missing elements, and as low contrast,
            // since the glass softens it. Findings with an element still fail.
            guard let element else { return [.elementDetection, .contrast].contains(issue.auditType) }
            // Text in the band above the tab bar, where iOS 26's scroll-edge effect fades
            // content, misreads for contrast, Dynamic Type and clipping. The same views pass
            // higher up, and testDarkAppearanceAndLargeTextOnEveryScreen covers scaling.
            // Text scrolled up under the navigation bar and its soft edge misreads the same way.
            let underBars = element.frame.maxY > screenHeight - 180 || element.frame.minY < topEdge
            switch issue.auditType {
            case .dynamicType:
                // Also the system's own bar buttons (Back, Cancel, Pin), on a screen or a sheet.
                let barButton = element.elementType == .button
                    && self.navigationBars.buttons.matching(NSPredicate(format: "label == %@", element.label)).count > 0
                return underBars || barButton
            case .contrast, .textClipped:
                return underBars
            default:
                return false
            }
        }
    }
}
