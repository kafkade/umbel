import SwiftUI
import UmbelKit

/// Spec 002's first run (docs/design/README.md "First run"): the welcome, the hemisphere,
/// then the first plant, landing on Today. Shown until the library's first run is finished.
struct FirstRunView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var step = Step.welcome
    @State private var forward = true

    enum Step { case welcome, hemisphere, addPlant }

    var body: some View {
        ZStack {
            switch step {
            case .welcome:
                WelcomeStep { go(.hemisphere) }
                    .transition(transition)
            case .hemisphere:
                HemisphereStep(confirm: { hemisphere in
                    if let error = await model.chooseFirstRunHemisphere(hemisphere) { return error }
                    go(.addPlant)
                    return nil
                }, back: { go(.welcome, forward: false) })
                .transition(transition)
            case .addPlant:
                AddPlantFlow(firstRun: .init(
                    notNow: { await model.finishFirstRun() },
                    added: { await model.finishFirstRun() }
                ))
                .accessibilityElement(children: .contain)
                .accessibilityIdentifier("firstRun.addPlant")
                .transition(transition)
            }
        }
        .background(Palette.ground)
    }

    /// A push, or a cross-fade with Reduce Motion; nothing moves on its own (FR-015, FR-016).
    private var transition: AnyTransition {
        reduceMotion ? .opacity : .push(from: forward ? .trailing : .leading)
    }

    private func go(_ next: Step, forward: Bool = true) {
        self.forward = forward
        withAnimation(reduceMotion ? .easeInOut(duration: 0.2) : .smooth(duration: 0.35)) { step = next }
    }
}

/// What umbel is, and its privacy promise in one sentence (FR-002, FR-003).
struct WelcomeStep: View {
    let start: () -> Void
    @Environment(\.dynamicTypeSize) private var dynamicTypeSize
    @AccessibilityFocusState private var titleFocused: Bool

    static let about = "umbel helps you look after your house plants. It learns each one's rhythm from what you notice."
    static let privacy = "No account needed: your plants are encrypted on your device and never sold or shared."

    var body: some View {
        ScrollView {
            VStack(spacing: Metrics.lg) {
                LeafLobe()
                    .fill(Palette.leafFill.opacity(0.55))
                    .frame(width: 120, height: 68)
                    .frame(maxWidth: .infinity, alignment: .trailing)
                    .accessibilityHidden(true)
                Image("Lockup")
                    .resizable()
                    .scaledToFit()
                    // Smaller at accessibility sizes, so the privacy promise stays near the top.
                    .frame(maxWidth: dynamicTypeSize.isAccessibilitySize ? 120 : 220)
                    .accessibilityLabel("umbel")
                    .accessibilityAddTraits(.isHeader)
                    .accessibilityFocused($titleFocused)
                Text(Self.about)
                    .font(.title3)
                    .multilineTextAlignment(.center)
                    .foregroundStyle(Palette.ink)
                    .fixedSize(horizontal: false, vertical: true)
                VStack(alignment: .leading, spacing: Metrics.md) {
                    Rectangle().fill(Palette.rule).frame(height: 1).accessibilityHidden(true)
                    HStack(alignment: .firstTextBaseline, spacing: Metrics.sm) {
                        Image(systemName: "lock").accessibilityHidden(true)
                        Text(Self.privacy).fixedSize(horizontal: false, vertical: true)
                    }
                    .font(.subheadline)
                    .foregroundStyle(Palette.inkSecondary)
                }
            }
            .padding(Metrics.md)
        }
        .safeAreaInset(edge: .bottom) {
            Button("Get started", action: start)
                .buttonStyle(PrimaryButtonStyle())
                .padding(Metrics.md)
                .background(Palette.ground)
        }
        .background(Palette.ground)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("firstRun.welcome")
        .onAppear { titleFocused = true }
    }
}
