import SwiftUI
import Testing
@testable import umbel

/// The design tokens keep their contrast (DESIGN.md, SC-006), and the display font is
/// bundled and registers.
struct DesignTests {
    @Test(arguments: [
        ("ink on paper", Palette.Hex.ink, Palette.Hex.paper, 4.5),
        ("secondary ink on paper", Palette.Hex.inkSecondary, Palette.Hex.paper, 4.5),
        ("ink on leaf", Palette.Hex.ink, Palette.Hex.leaf, 4.5),
        ("dark leaf on paper", Palette.Hex.leafDark, Palette.Hex.paper, 4.5),
        ("ink on leaf tint", Palette.Hex.ink, Palette.Hex.leafTint, 4.5),
        ("night ink on night", Palette.Hex.nightInk, Palette.Hex.night, 4.5),
        ("night secondary on night", Palette.Hex.nightInkSecondary, Palette.Hex.night, 4.5),
        ("night ink on dark leaf fill", Palette.Hex.nightInk, Palette.Hex.nightLeafFill, 4.5),
        ("leaf stroke on night", Palette.Hex.leaf, Palette.Hex.night, 3.0),
        ("ember dot on paper", Palette.Hex.ember, Palette.Hex.paper, 3.0),
        ("destructive on paper", Palette.Hex.destructive, Palette.Hex.paper, 4.5),
        ("destructive on night", Palette.Hex.nightDestructive, Palette.Hex.night, 4.5),
        ("bright ember dot on night", Palette.Hex.emberBright, Palette.Hex.night, 3.0),
    ])
    func contrast(_ name: String, _ foreground: Int, _ background: Int, _ minimum: Double) {
        #expect(Contrast.ratio(foreground, background) >= minimum, "\(name)")
    }

    @Test func leafIsNeverTextOnPaper() {
        // The Leaf Is a Fill Rule: too faint for text or thin strokes.
        #expect(Contrast.ratio(Palette.Hex.leaf, Palette.Hex.paper) < 3)
    }

    @Test func theDisplayFontIsBundledAndRegisters() throws {
        #expect(Bundle.main.url(forResource: "OFL-BricolageGrotesque", withExtension: "txt") != nil)
        Typography.registerFonts()
        #if os(iOS)
        #expect(!UIFont.fontNames(forFamilyName: Typography.family).isEmpty)
        #endif
    }
}
