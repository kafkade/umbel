import SwiftUI

/// The ruled list look (DESIGN.md "Layout"): paper ground, hairline separators, no cards.
struct UmbelListStyle: ViewModifier {
    func body(content: Content) -> some View {
        content
            .listStyle(.plain)
            .scrollContentBackground(.hidden)
            .background(Palette.ground)
            .listRowSeparatorTint(Palette.rule)
            .tint(Palette.leafStroke)
    }
}

/// A primary button: leaf fill, ink label, 4-pt corners, 48 pt tall.
struct PrimaryButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(.body.weight(.semibold))
            .foregroundStyle(Palette.onLeaf)
            .frame(maxWidth: .infinity, minHeight: Metrics.buttonHeight)
            .background(Palette.leafFill, in: RoundedRectangle(cornerRadius: Metrics.buttonCorner))
            .opacity(configuration.isPressed ? 0.8 : 1)
    }
}

/// A secondary button: transparent with a 1-pt ink outline.
struct SecondaryButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(.body)
            .foregroundStyle(Palette.ink)
            .frame(maxWidth: .infinity, minHeight: Metrics.buttonHeight)
            .overlay(RoundedRectangle(cornerRadius: Metrics.buttonCorner).stroke(Palette.ink, lineWidth: 1))
            .opacity(configuration.isPressed ? 0.6 : 1)
    }
}

extension View {
    /// Lists and forms as ruled rows on paper, never grouped cards (DESIGN.md "Layout").
    func umbelList() -> some View { modifier(UmbelListStyle()) }

    /// Puts a section's rows on the paper ground.
    func onPaper() -> some View { listRowBackground(Palette.ground) }
}
