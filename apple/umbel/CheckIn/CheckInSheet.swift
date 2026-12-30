import SwiftUI
import UmbelKit

/// The watering check-in (spec US3; DESIGN.md "Check-in choices"): how the soil feels, and
/// optional symptoms. "Dry enough" waters in the same step; the other answers name the day
/// of the next check before you choose.
struct CheckInSheet: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let planId: String
    let plantName: String
    let today: String
    let record: (Soil, [Symptom]) -> Void
    @State private var symptoms: [Symptom] = []
    @State private var damp: String?
    @State private var unsure: String?

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Metrics.md) {
                HStack(alignment: .top) {
                    VStack(alignment: .leading, spacing: 2) {
                        Text(plantName)
                            .displayFont(.cardName)
                            .foregroundStyle(Palette.ink)
                            .accessibilityAddTraits(.isHeader)
                        Text("How does the soil feel, about 5 cm down?")
                            .foregroundStyle(Palette.inkSecondary)
                    }
                    Spacer()
                    CloseButton { dismiss() }
                }
                VStack(spacing: 10) {
                    ChoiceButton(title: String(localized: "Dry enough"), detail: String(localized: "Water now"),
                                 primary: true) { choose(.dryEnough) }
                    ChoiceButton(title: String(localized: "Still damp"), detail: damp ?? " ") { choose(.stillDamp) }
                    ChoiceButton(title: String(localized: "Not sure"), detail: unsure ?? " ") { choose(.notSure) }
                }
                Text("Anything else? Optional")
                    .font(.subheadline)
                    .foregroundStyle(Palette.inkSecondary)
                    .padding(.top, Metrics.xs)
                Chips(symptoms: $symptoms)
            }
            .padding(Metrics.md)
            .padding(.top, Metrics.xs)
        }
        .background(Palette.ground)
        .presentationDetents([.medium, .large])
        .presentationBackground(Palette.ground)
        .presentationContentInteraction(.resizes)
        .task(id: symptoms) { await preview() }
    }

    private func choose(_ soil: Soil) {
        record(soil, symptoms)
        dismiss()
    }

    /// "Check again Thursday", "Check tomorrow": what the answer would do.
    private func preview() async {
        guard let kit = model.kit else { return }
        damp = await phrase(kit, .stillDamp)
        unsure = await phrase(kit, .notSure)
    }

    private func phrase(_ kit: UmbelKit, _ soil: Soil) async -> String? {
        guard let next = try? await kit.previewCheckIn(planId, soil: soil, symptoms: symptoms) else { return nil }
        let day = Day.spoken(next.nextCheckOn, from: today)
        if !symptoms.isEmpty, next.nextCheckOn == today { return String(localized: "Check again today") }
        return soil == .stillDamp && symptoms.isEmpty
            ? String(localized: "Check again \(day)")
            : String(localized: "Check \(day)")
    }
}

/// The optional symptoms, as toggles: a 1-pt rule outline, filled when chosen.
private struct Chips: View {
    @Binding var symptoms: [Symptom]

    var body: some View {
        FlowLayout(spacing: Metrics.sm) {
            ForEach([Symptom.droopy, .yellowLeaves, .brownTips, .pests], id: \.self) { symptom in
                let on = symptoms.contains(symptom)
                Button {
                    if on { symptoms.removeAll { $0 == symptom } } else { symptoms.append(symptom) }
                } label: {
                    Text(Self.title(symptom))
                        .font(.body)
                        .foregroundStyle(Palette.ink)
                        .padding(.horizontal, Metrics.md)
                        .frame(minHeight: 44)
                        .background(on ? Palette.leafTint : .clear, in: Capsule())
                        .overlay(Capsule().stroke(on ? Palette.ink : Palette.rule, lineWidth: 1))
                }
                .buttonStyle(.plain)
                .accessibilityAddTraits(on ? .isSelected : [])
            }
        }
    }

    static func title(_ symptom: Symptom) -> String {
        switch symptom {
        case .droopy: String(localized: "Droopy")
        case .yellowLeaves: String(localized: "Yellow leaves")
        case .brownTips: String(localized: "Brown tips")
        case .pests: String(localized: "Pests")
        }
    }
}

/// Lays its views out in rows, wrapping when the next one doesn't fit.
struct FlowLayout: Layout {
    var spacing: CGFloat

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let rows = arrange(width: proposal.width ?? .infinity, subviews)
        let height = rows.last.map { $0.y + $0.height } ?? 0
        let width = rows.map(\.width).max() ?? 0
        return CGSize(width: proposal.width ?? width, height: height)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        for row in arrange(width: bounds.width, subviews) {
            var x = bounds.minX
            for index in row.items {
                let size = subviews[index].sizeThatFits(.unspecified)
                subviews[index].place(at: CGPoint(x: x, y: bounds.minY + row.y), proposal: ProposedViewSize(size))
                x += size.width + spacing
            }
        }
    }

    private struct Row { var items: [Int] = []; var y: CGFloat = 0; var width: CGFloat = 0; var height: CGFloat = 0 }

    private func arrange(width: CGFloat, _ subviews: Subviews) -> [Row] {
        var rows = [Row()]
        for index in subviews.indices {
            let size = subviews[index].sizeThatFits(.unspecified)
            if !rows[rows.count - 1].items.isEmpty, rows[rows.count - 1].width + spacing + size.width > width {
                let last = rows[rows.count - 1]
                rows.append(Row(y: last.y + last.height + spacing))
            }
            var row = rows[rows.count - 1]
            row.width += (row.items.isEmpty ? 0 : spacing) + size.width
            row.height = max(row.height, size.height)
            row.items.append(index)
            rows[rows.count - 1] = row
        }
        return rows
    }
}
