import CoreText
import SwiftUI

/// The two voices (DESIGN.md "Typography"): Bricolage Grotesque for titles, headings and
/// numbers; the system font for all reading and every control. Every role scales with
/// Dynamic Type.
enum Typography {
    static let family = "Bricolage Grotesque"

    /// Registers the bundled font for this process. Call once at launch.
    static func registerFonts() {
        guard let url = Bundle.main.url(forResource: "BricolageGrotesque", withExtension: "ttf") else { return }
        CTFontManagerRegisterFontsForURL(url as CFURL, .process, nil)
    }

    /// A display role: its size at the default text size, its weight on the font's axis,
    /// and the text style it scales with.
    struct Role: Sendable {
        let size: CGFloat
        let weight: CGFloat
        let tracking: CGFloat
        let style: Font.TextStyle

        /// The large title: about 40 pt, 650.
        static let display = Role(size: 40, weight: 650, tracking: -0.04, style: .largeTitle)
        /// The plant's name on its page: 36 pt, 650.
        static let plantName = Role(size: 36, weight: 650, tracking: -0.04, style: .largeTitle)
        /// A plant's name in the catalogue: 19 pt, 650.
        static let cardName = Role(size: 19, weight: 650, tracking: -0.02, style: .headline)
        /// Section headings: 15 pt, 650.
        static let heading = Role(size: 15, weight: 650, tracking: 0, style: .subheadline)
        /// Spec numerals on the ruler and the plant page: 22 pt, 600.
        static let spec = Role(size: 22, weight: 600, tracking: -0.03, style: .title2)
    }
}


/// Sets a display role's font. `relativeTo:` lets the system scale it with Dynamic Type,
/// which accessibility checks recognise; the variable font's weight axis follows
/// `fontWeight`. SwiftUI's nearest weight to the design's 650 is SemiBold, 600.
private struct DisplayFont: ViewModifier {
    let role: Typography.Role
    @ScaledMetric private var scale: CGFloat = 1

    func body(content: Content) -> some View {
        content
            .font(.custom(Typography.family, size: role.size, relativeTo: role.style))
            .fontWeight(.semibold)
            .tracking(role.tracking * role.size * scale)
    }
}


extension View {
    /// One of Bricolage Grotesque's display roles.
    func displayFont(_ role: Typography.Role) -> some View {
        modifier(DisplayFont(role: role))
    }
}
