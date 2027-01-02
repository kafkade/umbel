import SwiftUI
import UmbelKit

/// "Where are your plants?" (spec 001 FR-021; spec 002 FR-006): which half of the world, so
/// umbel knows when winter is. Never location: the device's region setting only suggests.
/// The first run's second step, or asked alone when a finished library has none.
struct HemisphereStep: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dynamicTypeSize) private var dynamicTypeSize
    /// Saves the choice; returns the error to show, or nil to go on.
    let confirm: (Hemisphere) async -> UmbelKitError?
    /// Back to the welcome, in the first run.
    var back: (() -> Void)?
    @State private var choice: Hemisphere?
    @State private var suggestion: Hemisphere?
    @State private var loaded = false
    @State private var saving = false
    @State private var problem: String?
    @AccessibilityFocusState private var titleFocused: Bool

    private static let intro = "umbel shifts its checks a little with the seasons. Choose your half of the world so it knows when winter is."
    private static let suggested = "Suggested from your region setting"

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Metrics.md) {
                HStack {
                    if let back {
                        Button(action: back) {
                            Image(systemName: "chevron.left").font(.title3)
                                .frame(minWidth: 44, minHeight: 44, alignment: .leading)
                        }
                        .accessibilityLabel("Back")
                        .foregroundStyle(Palette.leafStroke)
                    }
                    Spacer()
                    LeafLobe()
                        .fill(Palette.leafFill.opacity(0.55))
                        .frame(width: 120, height: 68)
                        .accessibilityHidden(true)
                }
                Text("Where are your plants?")
                    .displayFont(.display)
                    .foregroundStyle(Palette.ink)
                    .accessibilityAddTraits(.isHeader)
                    .accessibilityFocused($titleFocused)
                Text(Self.intro)
                    .foregroundStyle(Palette.inkSecondary)
                let layout = dynamicTypeSize >= .xxLarge
                    ? AnyLayout(VStackLayout(spacing: 12))
                    : AnyLayout(HStackLayout(alignment: .top, spacing: 12))
                layout { options }
                    .padding(.top, Metrics.sm)
                if showsSuggestion {
                    Label(Self.suggested, systemImage: "info.circle")
                        .font(.footnote)
                        .foregroundStyle(Palette.inkSecondary)
                }
                Text("umbel never asks for your location, and nothing leaves this iPhone. You can change this in Settings.")
                    .font(.footnote)
                    .foregroundStyle(Palette.inkSecondary)
                if let problem {
                    Text(problem).font(.footnote).foregroundStyle(Palette.ink)
                }
            }
            .padding(Metrics.md)
        }
        .safeAreaInset(edge: .bottom) {
            Button("Continue") {
                guard let choice else { return }
                saving = true
                Task {
                    if let error = await confirm(choice) { problem = ErrorText.message(error) }
                    saving = false
                }
            }
            .buttonStyle(PrimaryButtonStyle())
            .disabled(choice == nil || saving)
            .padding(Metrics.md)
            .background(Palette.ground)
        }
        .background(Palette.ground)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("firstRun.hemisphere")
        .task {
            guard !loaded else { return }
            loaded = true
            // The person's own choice, if one is saved; else the region's suggestion.
            if let saved = model.settings?.hemisphere {
                choice = saved
            } else {
                suggestion = model.suggestedHemisphere
                choice = suggestion
            }
            titleFocused = true
        }
    }

    private var showsSuggestion: Bool { suggestion != nil && choice == suggestion }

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
                HStack(alignment: .top) {
                    Image(systemName: hemisphere == .north ? "globe.europe.africa" : "globe.asia.australia")
                        .font(.title)
                        .foregroundStyle(Palette.ink)
                    Spacer()
                    if selected {
                        Image(systemName: "checkmark.circle.fill")
                            .foregroundStyle(Palette.ink)
                            .accessibilityHidden(true)
                    }
                }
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
