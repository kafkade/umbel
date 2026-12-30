import SwiftUI
import UmbelKit

/// The first launch's one question (spec FR-021): which half of the world, so umbel knows
/// when winter is. Never location.
struct FirstLaunchView: View {
    @Environment(AppModel.self) private var model
    @State private var choice: Hemisphere = .north
    @Environment(\.dynamicTypeSize) private var dynamicTypeSize

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Metrics.md) {
                LeafLobe()
                    .fill(Palette.leafFill.opacity(0.55))
                    .frame(width: 120, height: 68)
                    .frame(maxWidth: .infinity, alignment: .trailing)
                    .accessibilityHidden(true)
                Text("Where are your plants?")
                    .displayFont(.display)
                    .foregroundStyle(Palette.ink)
                    .accessibilityAddTraits(.isHeader)
                Text("umbel shifts its checks a little with the seasons. Choose your half of the world so it knows when winter is.")
                    .foregroundStyle(Palette.inkSecondary)
                let layout = dynamicTypeSize >= .xxLarge
                    ? AnyLayout(VStackLayout(spacing: 12))
                    : AnyLayout(HStackLayout(alignment: .top, spacing: 12))
                layout { options }
                    .padding(.top, Metrics.sm)
                Text("umbel never asks for your location, and nothing leaves this iPhone. You can change this in Settings.")
                    .font(.footnote)
                    .foregroundStyle(Palette.inkSecondary)
                Button("Continue") {
                    Task { await model.chooseHemisphere(choice) }
                }
                .buttonStyle(PrimaryButtonStyle())
                .padding(.top, Metrics.md)
            }
            .padding(Metrics.md)
        }
        .background(Palette.ground)
    }

    @ViewBuilder private var options: some View {
        option(.north, title: "Northern", detail: "Winter in December")
        option(.south, title: "Southern", detail: "Winter in June")
    }

    private func option(_ hemisphere: Hemisphere, title: String, detail: String) -> some View {
        let selected = choice == hemisphere
        return Button {
            choice = hemisphere
        } label: {
            VStack(alignment: .leading, spacing: 4) {
                Image(systemName: hemisphere == .north ? "globe.europe.africa" : "globe.asia.australia")
                    .font(.title)
                    .foregroundStyle(Palette.ink)
                Text(title).font(.headline).foregroundStyle(Palette.ink)
                    .fixedSize(horizontal: false, vertical: true)
                Text(detail).font(.footnote).foregroundStyle(Palette.inkSecondary)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(14)
            .overlay(
                RoundedRectangle(cornerRadius: Metrics.buttonCorner)
                    .stroke(selected ? Palette.ink : Palette.rule, lineWidth: selected ? 2 : 1)
            )
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel("\(title) hemisphere, \(detail)")
        .accessibilityAddTraits(selected ? .isSelected : [])
    }
}
