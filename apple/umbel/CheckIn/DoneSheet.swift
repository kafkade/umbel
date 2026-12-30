import SwiftUI
import UmbelKit

/// Care other than watering, done (spec US3.6): no soil question. A feed asks what was used
/// and how strong; a root check or a turn just records that it was done.
struct DoneSheet: View {
    @Environment(\.dismiss) private var dismiss
    let row: TodayRow
    let record: (Feed?) -> Void
    @State private var product: Product = .liquid
    @State private var strength: Strength = .half

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Metrics.md) {
                HStack(alignment: .top) {
                    VStack(alignment: .leading, spacing: 2) {
                        Text(TaskWords.title(row.task, plant: row.plant.name))
                            .displayFont(.cardName)
                            .foregroundStyle(Palette.ink)
                            .accessibilityAddTraits(.isHeader)
                        if let note = TaskWords.note(row.task) {
                            Text(note).foregroundStyle(Palette.inkSecondary)
                        }
                    }
                    Spacer()
                    CloseButton { dismiss() }
                }
                if row.task == .fertilise { feedChoices }
                Button("Done") {
                    record(row.task == .fertilise ? Feed(product: product, strength: strength) : nil)
                    dismiss()
                }
                .buttonStyle(PrimaryButtonStyle())
                .padding(.top, Metrics.xs)
            }
            .padding(Metrics.md)
            .padding(.top, Metrics.xs)
        }
        .background(Palette.ground)
        .presentationDetents(row.task == .fertilise ? [.medium, .large] : [.medium, .large])
        .presentationBackground(Palette.ground)
        .presentationContentInteraction(.resizes)
    }

    @ViewBuilder private var feedChoices: some View {
        Text("What did you use?").font(.subheadline).foregroundStyle(Palette.inkSecondary)
        VStack(spacing: 10) {
            ChoiceButton(title: String(localized: "Liquid feed"), detail: String(localized: "Mixed into water"),
                         selected: product == .liquid) { product = .liquid }
            ChoiceButton(title: String(localized: "Slow-release"), detail: String(localized: "Granules or sticks"),
                         selected: product == .slowRelease) { product = .slowRelease }
        }
        Text("How strong?").font(.subheadline).foregroundStyle(Palette.inkSecondary)
        Picker("How strong?", selection: $strength) {
            Text("Half").tag(Strength.half)
            Text("Quarter").tag(Strength.quarter)
            Text("As the label says").tag(Strength.label)
        }
        .pickerStyle(.segmented)
    }
}

/// How each kind of care is named.
enum TaskWords {
    /// "Feed the Monstera".
    static func title(_ task: CareTask, plant: String) -> String {
        switch task {
        case .water: String(localized: "Water the \(plant)")
        case .fertilise: String(localized: "Feed the \(plant)")
        case .rootCheck: String(localized: "Check the roots of the \(plant)")
        case .rotate: String(localized: "Turn the \(plant)")
        case .mist: String(localized: "Mist the \(plant)")
        }
    }

    /// The row's lead: "Feed", "Check the roots".
    static func short(_ task: CareTask) -> String {
        switch task {
        case .water: String(localized: "Water")
        case .fertilise: String(localized: "Feed")
        case .rootCheck: String(localized: "Check the roots")
        case .rotate: String(localized: "Turn it")
        case .mist: String(localized: "Mist")
        }
    }

    /// What a done toast says: "fed", "roots checked".
    static func done(_ task: CareTask) -> String {
        switch task {
        case .water: String(localized: "watered")
        case .fertilise: String(localized: "fed")
        case .rootCheck: String(localized: "roots checked")
        case .rotate: String(localized: "turned")
        case .mist: String(localized: "misted")
        }
    }

    static func note(_ task: CareTask) -> String? {
        switch task {
        case .fertilise: String(localized: "Only while it grows; umbel pauses feeding in its rest.")
        case .rootCheck: String(localized: "Look for roots circling the pot or coming out of the drainage holes.")
        case .rotate: String(localized: "A quarter turn, so it grows evenly toward the light.")
        default: nil
        }
    }
}
