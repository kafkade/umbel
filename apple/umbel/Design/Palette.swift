import SwiftUI

/// umbel's colours (DESIGN.md "Colors"), light and dark. Leaf is a fill, never text on
/// paper; ember marks a symptom and nothing else.
enum Palette {
    /// The design tokens as sRGB hex, so tests can check their contrast (SC-006).
    enum Hex {
        static let paper = 0xFFFCF0
        static let ink = 0x282726
        static let inkSecondary = 0x5C5A54
        static let rule = 0xE3DCC6
        static let leaf = 0x8FB573
        static let leafDark = 0x4F6B3B
        static let leafTint = 0xEEF1E2
        static let ember = 0xAF3029
        static let night = 0x1C1B1A
        static let nightInk = 0xEDEBE3
        static let nightInkSecondary = 0xA8A59D
        static let nightRule = 0x33322F
        static let nightLeafFill = 0x4F6B3B
        static let nightLeafTint = 0x2C3326
        static let emberBright = 0xD14D41
        /// Destructive actions (Delete): darker than the system red, so it reads on paper.
        static let destructive = 0xA82820
        static let nightDestructive = 0xFF7A70
    }

    /// The ground: paper, or night in dark appearance.
    static let ground = Color(light: Hex.paper, dark: Hex.night)
    /// Text and the ruler's stroke.
    static let ink = Color(light: Hex.ink, dark: Hex.nightInk)
    static let inkSecondary = Color(light: Hex.inkSecondary, dark: Hex.nightInkSecondary)
    /// Hairlines and section rules.
    static let rule = Color(light: Hex.rule, dark: Hex.nightRule)
    /// The primary fill (buttons, the leaf lobe, heading markers). Always with `onLeaf` on it.
    static let leafFill = Color(light: Hex.leaf, dark: Hex.nightLeafFill)
    /// Text and icons on a leaf fill.
    static let onLeaf = Color(light: Hex.ink, dark: Hex.nightInk)
    /// Strokes and links: the check window, the selected tab.
    static let leafStroke = Color(light: Hex.leafDark, dark: Hex.leaf)
    /// Check-in choices and chips.
    static let leafTint = Color(light: Hex.leafTint, dark: Hex.nightLeafTint)
    /// Destructive actions only (Delete), never a state.
    static let destructive = Color(light: Hex.destructive, dark: Hex.nightDestructive)
    /// The symptom dot, and nothing else.
    static let ember = Color(light: Hex.ember, dark: Hex.emberBright)
    /// The toast's Undo, on the toast's ink ground: Leaf on ink (6.4 : 1), dark leaf on
    /// night ink (4.9 : 1).
    static let toastAction = Color(light: Hex.leaf, dark: Hex.leafDark)
}

extension Color {
    /// A colour that follows the light or dark appearance.
    init(light: Int, dark: Int) {
        #if os(iOS)
        self.init(uiColor: UIColor { traits in
            UIColor(hex: traits.userInterfaceStyle == .dark ? dark : light)
        })
        #else
        self.init(nsColor: NSColor(name: nil) { appearance in
            let isDark = appearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua
            return NSColor(hex: isDark ? dark : light)
        })
        #endif
    }
}

#if os(iOS)
extension UIColor {
    convenience init(hex: Int) {
        self.init(red: CGFloat((hex >> 16) & 0xFF) / 255, green: CGFloat((hex >> 8) & 0xFF) / 255,
                  blue: CGFloat(hex & 0xFF) / 255, alpha: 1)
    }
}
#else
extension NSColor {
    convenience init(hex: Int) {
        self.init(srgbRed: CGFloat((hex >> 16) & 0xFF) / 255, green: CGFloat((hex >> 8) & 0xFF) / 255,
                  blue: CGFloat(hex & 0xFF) / 255, alpha: 1)
    }
}
#endif

/// WCAG contrast between two sRGB colours, for the token checks.
enum Contrast {
    static func ratio(_ a: Int, _ b: Int) -> Double {
        let (la, lb) = (luminance(a), luminance(b))
        return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)
    }

    private static func luminance(_ hex: Int) -> Double {
        func channel(_ value: Int) -> Double {
            let c = Double(value) / 255
            return c <= 0.040_45 ? c / 12.92 : pow((c + 0.055) / 1.055, 2.4)
        }
        return 0.2126 * channel((hex >> 16) & 0xFF) + 0.7152 * channel((hex >> 8) & 0xFF)
            + 0.0722 * channel(hex & 0xFF)
    }
}
