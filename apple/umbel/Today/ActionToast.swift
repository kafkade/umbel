import SwiftUI

/// What an action did, with Undo (DESIGN.md "Gestures"): ink on paper's opposite, one line,
/// above the tab bar. Stays longer while VoiceOver is on, and is announced.
struct ActionToast: View {
    let message: String
    let undo: () -> Void

    var body: some View {
        HStack(spacing: Metrics.md) {
            Text(message)
                .font(.subheadline)
                .foregroundStyle(Palette.ground)
                .frame(maxWidth: .infinity, alignment: .leading)
            Button("Undo", action: undo)
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(Palette.toastAction)
                .tappable()
        }
        .padding(.leading, Metrics.md)
        .padding(.trailing, Metrics.sm)
        .padding(.vertical, Metrics.xs)
        .background(Palette.ink, in: RoundedRectangle(cornerRadius: Metrics.choiceCorner))
        .padding(.horizontal, Metrics.md)
        .padding(.bottom, Metrics.sm)
        .accessibilityElement(children: .contain)
    }
}
