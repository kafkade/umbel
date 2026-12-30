import SwiftUI

/// A full-width check-in or feed choice (DESIGN.md "Check-in choices"): a 52-pt row on leaf
/// tint, the answer on the left and what follows on the right; the primary one on Leaf.
struct ChoiceButton: View {
    let title: String
    let detail: String
    var primary = false
    var selected = false
    let action: () -> Void
    @Environment(\.dynamicTypeSize) private var dynamicTypeSize

    var body: some View {
        Button(action: action) {
            layout
                .padding(.horizontal, Metrics.md)
                .padding(.vertical, 10)
                .frame(maxWidth: .infinity, minHeight: Metrics.choiceHeight, alignment: .leading)
                .background(primary || selected ? Palette.leafFill : Palette.leafTint,
                            in: RoundedRectangle(cornerRadius: Metrics.choiceCorner))
                .contentShape(RoundedRectangle(cornerRadius: Metrics.choiceCorner))
        }
        .buttonStyle(.plain)
        .accessibilityLabel(title)
        .accessibilityValue(detail)
        .accessibilityAddTraits(selected ? .isSelected : [])
    }

    @ViewBuilder private var layout: some View {
        let label = Text(title).font(.body.weight(.semibold)).foregroundStyle(Palette.onLeaf)
        let note = Text(detail).font(.subheadline)
            .foregroundStyle(primary || selected ? Palette.onLeaf : Palette.inkSecondary)
        if dynamicTypeSize.isAccessibilitySize {
            VStack(alignment: .leading, spacing: 2) { label; note }
        } else {
            HStack { label; Spacer(minLength: Metrics.sm); note.multilineTextAlignment(.trailing) }
        }
    }
}

/// A sheet's close button: a round, quiet x.
struct CloseButton: View {
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            Image(systemName: "xmark")
                .font(.body.weight(.semibold))
                .foregroundStyle(Palette.ink)
                .frame(width: 44, height: 44)
                .background(Palette.leafTint, in: Circle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel("Close")
    }
}
