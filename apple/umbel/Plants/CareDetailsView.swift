import SwiftUI
import UmbelKit

/// Care details (as chosen in T028): the values in use, each tagged Yours or Library and
/// editable; toxicity per animal with a call to a vet or poison service; the sources
/// (spec FR-028, FR-029).
struct CareDetailsView: View {
    @Environment(AppModel.self) private var model
    let plantId: String
    @State private var values: CareValues?
    @State private var entry: LibraryEntry?
    @State private var plans: [PlanInfo] = []
    @State private var feeding: Schedule?

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Metrics.lg) {
                if let values { watering(values) }
                if !plans.isEmpty { seasons }
                if let entry {
                    toxicity(entry)
                    sources(entry)
                }
            }
            .padding(Metrics.md)
        }
        .background(Palette.ground)
        .navigationTitle("Care details")
        .navigationBarTitleDisplayModeInline()
        .task(id: model.revision) { await load() }
    }

    private func watering(_ v: CareValues) -> some View {
        RuledBlock(title: "Watering") {
            Menu {
                Picker("Light", selection: lightBinding) {
                    Text("Library's value").tag(Optional<LightGroup>.none)
                    ForEach([LightGroup.low, .medium, .high], id: \.self) { Text(Words.light($0)).tag(Optional($0)) }
                }
            } label: {
                ValueRow(name: "Light", value: Words.light(v.lightGroup), origin: v.lightOrigin)
            }
            Menu {
                Picker("Let it dry", selection: drynessBinding) {
                    Text("Library's value").tag(Optional<DrynessTarget>.none)
                    ForEach([DrynessTarget.top, .half, .full], id: \.self) { Text(Words.dryness($0)).tag(Optional($0)) }
                }
            } label: {
                ValueRow(name: "Let it dry", value: Words.dryness(v.drynessTarget), origin: v.drynessOrigin)
            }
            ValueRow(name: "First check after watering", value: "\(v.firstCheckMin) to \(v.firstCheckMax) days", origin: .library)
            ValueRow(name: "After “still damp”", value: "\(v.recheckMin) to \(v.recheckMax) days", origin: .library)
            Text("A starting guess from the care library. umbel learns this plant's rhythm from your checks, between \(v.minDays) and \(v.maxDays) days.")
                .font(.footnote)
                .foregroundStyle(Palette.inkSecondary)
        }
    }

    /// Seasons and feeding (as chosen in T028; FR-022, FR-023).
    private var seasons: some View {
        RuledBlock(title: "Seasons") {
            Toggle(isOn: seasonalBinding) {
                VStack(alignment: .leading, spacing: 2) {
                    Text("Adjust for the seasons").foregroundStyle(Palette.ink)
                    Text("Checks a little later in winter").font(.footnote).foregroundStyle(Palette.inkSecondary)
                }
            }
            .tint(Palette.leafFill)
            .padding(.vertical, 4)
            Divider().overlay(Palette.rule)
            Toggle(isOn: feedingBinding) {
                VStack(alignment: .leading, spacing: 2) {
                    Text("Feeding").foregroundStyle(Palette.ink)
                    Text("Every \(feedDays) days while it grows").font(.footnote).foregroundStyle(Palette.inkSecondary)
                }
            }
            .tint(Palette.leafFill)
            .padding(.vertical, 4)
            if let feeding {
                Divider().overlay(Palette.rule)
                LabeledContent("Now") {
                    Text(feedingNow(feeding)).foregroundStyle(Palette.inkSecondary).multilineTextAlignment(.trailing)
                }
                .foregroundStyle(Palette.ink)
                .padding(.vertical, 6)
            }
        }
    }

    private var feed: PlanInfo? { plans.first { $0.task == .fertilise } }

    private var feedDays: Int { Int(feed?.pinnedDays ?? 21) }

    private func feedingNow(_ s: Schedule) -> String {
        let today = Day.string(Date())
        if case .resting = s.reason.reason { return ReasonText.text(.resting, today: today) }
        if s.nextCheckOn <= today { return String(localized: "Feed today") }
        return String(localized: "Next feed \(Day.spoken(s.nextCheckOn, from: today))")
    }

    private var seasonalBinding: Binding<Bool> {
        Binding(get: { plans.first { $0.task == .water }?.seasonal ?? true },
                set: { on in let id = plantId; Task { await model.change { kit throws(UmbelKitError) in try await kit.setSeasonal(id, on) } } })
    }

    private var feedingBinding: Binding<Bool> {
        Binding(get: { feed?.active ?? false },
                set: { on in let id = plantId; Task { await model.change { kit throws(UmbelKitError) in try await kit.setTaskActive(id, .fertilise, on) } } })
    }

    private func toxicity(_ entry: LibraryEntry) -> some View {
        RuledBlock(title: "Toxicity") {
            ForEach(entry.toxicity, id: \.animal) { t in
                VStack(alignment: .leading, spacing: 3) {
                    HStack {
                        Text(ToxicityText.who(t.animal, plural: false))
                        Spacer()
                        Text(ToxicityText.status(t.status)).fontWeight(.semibold)
                    }
                    if let effects = t.effects { Text(effects).font(.subheadline).foregroundStyle(Palette.inkSecondary) }
                    if t.status == "unknown" {
                        Text("No source we use covers this. Treat it as possibly toxic.")
                            .font(.subheadline).foregroundStyle(Palette.inkSecondary)
                    }
                }
                .foregroundStyle(Palette.ink)
                .accessibilityElement(children: .combine)
                Divider().overlay(Palette.rule)
            }
            VStack(alignment: .leading, spacing: 6) {
                Text("Think a pet or person ate some?").fontWeight(.semibold)
                Text("Call a vet or a poison service now; don't wait for symptoms. This is not medical advice.")
                Link("Pets: ASPCA Animal Poison Control", destination: URL(string: "https://www.aspca.org/pet-care/animal-poison-control")!)
                    .tappable()
                Link("People: Poison Control", destination: URL(string: "https://www.poison.org")!)
                    .tappable()
            }
            .font(.subheadline)
            .foregroundStyle(Palette.ink)
            .padding(14)
            .overlay(RoundedRectangle(cornerRadius: Metrics.buttonCorner).stroke(Palette.ink, lineWidth: 1))
        }
    }

    private func sources(_ entry: LibraryEntry) -> some View {
        RuledBlock(title: "Sources") {
            ForEach(Array(entry.sources.enumerated()), id: \.offset) { _, source in
                VStack(alignment: .leading, spacing: 2) {
                    Text(Words.field(source.field)).font(.footnote.weight(.semibold))
                    if let url = source.url.flatMap(URL.init(string:)) {
                        Link(source.citation, destination: url).font(.footnote).tappable()
                    } else {
                        Text(source.citation).font(.footnote)
                    }
                    if let evidence = source.evidence {
                        Text("Evidence: \(evidence)").font(.caption).foregroundStyle(Palette.inkSecondary)
                    }
                }
                .foregroundStyle(Palette.ink)
            }
            Text(entry.sources.first?.reviewedOn.map { "Reviewed \($0) · umbel care library, CC0" }
                 ?? "Not yet reviewed · umbel care library, CC0")
                .font(.caption)
                .foregroundStyle(Palette.inkSecondary)
        }
    }

    private var lightBinding: Binding<LightGroup?> {
        Binding(get: { values?.lightOrigin == .yours ? values?.lightGroup : nil },
                set: { value in let id = plantId; Task { await model.change { kit throws(UmbelKitError) in try await kit.setLightGroup(id, value) } } })
    }

    private var drynessBinding: Binding<DrynessTarget?> {
        Binding(get: { values?.drynessOrigin == .yours ? values?.drynessTarget : nil },
                set: { value in let id = plantId; Task { await model.change { kit throws(UmbelKitError) in try await kit.setDrynessTarget(id, value) } } })
    }

    private func load() async {
        guard let kit = model.kit else { return }
        let values = try? await kit.careValues(plantId)
        let plans = (try? await kit.plans(plantId)) ?? []
        var feeding: Schedule?
        if let feed = plans.first(where: { $0.task == .fertilise && $0.active }) {
            feeding = try? await kit.schedule(feed.id)
        }
        var entry: LibraryEntry?
        if let species = values?.speciesId { entry = try? await kit.libraryEntry(species) }
        guard !Task.isCancelled else { return }
        self.values = values
        self.plans = plans
        self.feeding = feeding
        if let entry { self.entry = entry }
    }

}

private struct ValueRow: View {
    let name: String
    let value: String
    let origin: Origin

    var body: some View {
        HStack(alignment: .firstTextBaseline) {
            Text(name).foregroundStyle(Palette.ink)
            Spacer()
            Text(value).foregroundStyle(Palette.inkSecondary)
            Text(origin == .yours ? "Yours" : "Library")
                .font(.caption)
                .foregroundStyle(origin == .yours ? Palette.ink : Palette.inkSecondary)
                .padding(.horizontal, 5)
                .overlay(RoundedRectangle(cornerRadius: Metrics.hairlineCorner)
                    .stroke(origin == .yours ? Palette.ink : Palette.rule, lineWidth: 1))
        }
        .padding(.vertical, 6)
        .accessibilityElement(children: .combine)
        .accessibilityValue(origin == .yours ? "your value" : "from the library")
    }
}

extension View {
    /// At least 44 points tall to tap, whatever the text size.
    func tappable() -> some View {
        frame(minHeight: 44, alignment: .leading).contentShape(Rectangle())
    }
}

enum Words {
    static func light(_ g: LightGroup) -> String {
        switch g { case .low: "Low"; case .medium: "Medium"; case .high: "High" }
    }

    static func dryness(_ d: DrynessTarget) -> String {
        switch d { case .top: "Top 5 cm"; case .half: "Half the pot"; case .full: "All the way" }
    }

    static func field(_ f: String) -> String {
        switch f {
        case "light_group": "Light"
        case "dryness_target": "Let it dry"
        case "first_check": "First check"
        case "recheck": "After “still damp”"
        case "limits": "Rhythm limits"
        case "rest": "Rest"
        case "names": "Names"
        case "toxicity.cat": "Toxicity to cats"
        case "toxicity.dog": "Toxicity to dogs"
        case "toxicity.human": "Toxicity to people"
        default: f
        }
    }
}
