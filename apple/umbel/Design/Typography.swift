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

private extension Font.TextStyle {
    #if os(iOS)
    var uiTextStyle: UIFont.TextStyle {
        switch self {
        case .largeTitle: .largeTitle
        case .title: .title1
        case .title2: .title2
        case .title3: .title3
        case .headline: .headline
        case .subheadline: .subheadline
        case .callout: .callout
        case .footnote: .footnote
        case .caption: .caption1
        case .caption2: .caption2
        default: .body
        }
    }
    #endif
}

/// Sets a display role's font, scaled for the current Dynamic Type size.
private struct DisplayFont: ViewModifier {
    let role: Typography.Role
    @Environment(\.dynamicTypeSize) private var dynamicTypeSize

    func body(content: Content) -> some View {
        let size = scaledSize
        content
            .font(Font(font(size: size)))
            .tracking(role.tracking * size)
    }

    private var scaledSize: CGFloat {
        #if os(iOS)
        let traits = UITraitCollection(preferredContentSizeCategory: UIContentSizeCategory(dynamicTypeSize))
        return UIFontMetrics(forTextStyle: role.style.uiTextStyle)
            .scaledValue(for: role.size, compatibleWith: traits)
        #else
        return role.size
        #endif
    }

    /// The variable font at this weight, with its optical size following the point size.
    private func font(size: CGFloat) -> CTFont {
        let wght = 0x7767_6874, opsz = 0x6F70_737A
        let attributes: [CFString: Any] = [
            kCTFontFamilyNameAttribute: Typography.family,
            kCTFontVariationAttribute: [wght: role.weight, opsz: min(max(size, 12), 96)],
        ]
        let descriptor = CTFontDescriptorCreateWithAttributes(attributes as CFDictionary)
        return CTFontCreateWithFontDescriptor(descriptor, size, nil)
    }
}

#if os(iOS)
private extension UIContentSizeCategory {
    init(_ size: DynamicTypeSize) {
        switch size {
        case .xSmall: self = .extraSmall
        case .small: self = .small
        case .medium: self = .medium
        case .large: self = .large
        case .xLarge: self = .extraLarge
        case .xxLarge: self = .extraExtraLarge
        case .xxxLarge: self = .extraExtraExtraLarge
        case .accessibility1: self = .accessibilityMedium
        case .accessibility2: self = .accessibilityLarge
        case .accessibility3: self = .accessibilityExtraLarge
        case .accessibility4: self = .accessibilityExtraExtraLarge
        case .accessibility5: self = .accessibilityExtraExtraExtraLarge
        @unknown default: self = .large
        }
    }
}
#endif

extension View {
    /// One of Bricolage Grotesque's display roles.
    func displayFont(_ role: Typography.Role) -> some View {
        modifier(DisplayFont(role: role))
    }
}
