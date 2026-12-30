import SwiftUI
import UmbelKit

/// The care log (spec FR-024, FR-025; mockup "Care log"): every entry newest first. Swipe
/// an entry to correct its day or remove it; the original stays, marked, and the schedule
/// follows.
struct CareLogView: View {
    @Environment(AppModel.self) private var model
    let plantId: String
    @State private var entries: [LogEntry] = []
    @State private var correcting: LogEntry?
    @State private var removing: LogEntry?
    @State private var problem: String?

    var body: some View {
        List {
            Section {
                SectionHeading(title: "Newest first").listRowSeparator(.hidden)
                ForEach(entries, id: \.eventId) { entry in
                    LogRow(entry: entry)
                        .swipeActions(edge: .trailing, allowsFullSwipe: false) {
                            if entry.status == .current {
                                Button("Remove", systemImage: "trash") { removing = entry }
                                    .tint(Palette.destructive)
                                Button("Correct", systemImage: "calendar") { correcting = entry }
                                    .tint(Palette.leafStroke)
                            }
                        }
                        .accessibilityActions {
                            if entry.status == .current {
                                Button("Correct") { correcting = entry }
                                Button("Remove") { removing = entry }
                            }
                        }
                }
            } footer: {
                Text("Swipe an entry to correct or remove it. The original stays, marked as corrected, and the schedule follows the change.")
                    .font(.footnote)
                    .foregroundStyle(Palette.inkSecondary)
            }
            .onPaper()
            if let problem {
                Text(problem).font(.footnote).foregroundStyle(Palette.ink).onPaper()
            }
        }
        .umbelList()
        .navigationTitle("Care log")
        .navigationBarTitleDisplayModeInline()
        .sheet(item: $correcting) { entry in
            CorrectDaySheet(entry: entry) { day in Task { await correct(entry, to: day) } }
        }
        .confirmationDialog("Remove this entry?", isPresented: removingShown, titleVisibility: .visible,
                            presenting: removing) { entry in
            Button("Remove", role: .destructive) { Task { await correct(entry, to: nil) } }
        } message: { _ in
            Text("It stays in the log, marked as removed, and the schedule follows.")
        }
        .task(id: model.revision) { await load() }
    }

    private var removingShown: Binding<Bool> {
        Binding(get: { removing != nil }, set: { if !$0 { removing = nil } })
    }

    private func load() async {
        guard let kit = model.kit else { return }
        let entries = (try? await kit.log(plantId)) ?? []
        guard !Task.isCancelled else { return }
        self.entries = entries
    }

    private func correct(_ entry: LogEntry, to day: String?) async {
        let id = entry.eventId
        if case .failure(let error) = await model.change({ kit throws(UmbelKitError) in
            try await kit.correct(id, to: day)
        }) {
            problem = ErrorText.message(error)
        }
    }
}

extension LogEntry: @retroactive Identifiable {
    public var id: String { eventId }
}

/// One entry: its day, what happened, and what became of it.
struct LogRow: View {
    let entry: LogEntry
    @Environment(\.dynamicTypeSize) private var dynamicTypeSize

    var body: some View {
        let layout = dynamicTypeSize.isAccessibilitySize
            ? AnyLayout(VStackLayout(alignment: .leading, spacing: 4))
            : AnyLayout(HStackLayout(alignment: .firstTextBaseline, spacing: Metrics.md))
        layout {
            Text(LogWords.day(entry.on))
                .foregroundStyle(Palette.inkSecondary)
                .frame(minWidth: dynamicTypeSize.isAccessibilitySize ? nil : 104, alignment: .leading)
            VStack(alignment: .leading, spacing: 2) {
                Text(LogWords.what(entry))
                    .foregroundStyle(entry.status == .current ? Palette.ink : Palette.inkSecondary)
                    .strikethrough(entry.status != .current)
                if let detail = LogWords.detail(entry) {
                    Text(detail).font(.subheadline).foregroundStyle(Palette.inkSecondary)
                }
            }
        }
        .padding(.vertical, 6)
        .accessibilityElement(children: .combine)
    }
}

/// How the log words each entry.
enum LogWords {
    static func day(_ day: String) -> String {
        let today = Day.string(Date())
        if day == today { return String(localized: "Today") }
        guard let date = Day.parse(day) else { return day }
        return date.formatted(.dateTime.weekday(.abbreviated).day().month(.abbreviated))
    }

    static func what(_ entry: LogEntry) -> String {
        switch entry.what {
        case .checked(let soil, _):
            return String(localized: "Checked · \(ReasonText.soilWord(soil))")
        case .done(let product, let strength):
            guard let task = entry.task, task != .water else { return String(localized: "Watered") }
            if task == .fertilise, let product {
                let used = product == .liquid ? String(localized: "liquid") : String(localized: "slow-release")
                let how = strength.map { strengthWord($0) } ?? ""
                return String(localized: "Fed · \(used)") + (how.isEmpty ? "" : ", \(how)")
            }
            return TaskWords.done(task).prefix(1).uppercased() + TaskWords.done(task).dropFirst()
        case .snoozed(let until):
            return String(localized: "Snoozed to \(Day.spoken(until, from: entry.on))")
        case .skipped:
            return String(localized: "Skipped")
        case .changed(let what):
            switch what {
            case .moved: return String(localized: "Moved")
            case .repotted: return String(localized: "Repotted")
            case .newLight: return String(localized: "New light")
            }
        case .note:
            return String(localized: "Note")
        }
    }

    static func detail(_ entry: LogEntry) -> String? {
        switch entry.status {
        case .corrected(let to):
            let date = Day.parse(to)?.formatted(.dateTime.day().month(.wide)) ?? to
            return String(localized: "Corrected: it was \(date)")
        case .removed:
            return String(localized: "Removed")
        case .current:
            break
        }
        switch entry.what {
        case .checked(_, let symptoms) where !symptoms.isEmpty:
            let noticed = ListFormatter.localizedString(byJoining: symptoms.map(ReasonText.symptomText))
            return noticed.prefix(1).uppercased() + noticed.dropFirst()
        case .skipped(let reason):
            return reason
        case .changed:
            return String(localized: "Checking sooner for a while")
        case .note(let text, _):
            return text
        default:
            return nil
        }
    }

    static func strengthWord(_ s: Strength) -> String {
        switch s {
        case .half: String(localized: "half strength")
        case .quarter: String(localized: "quarter strength")
        case .label: String(localized: "as the label says")
        }
    }
}

/// "When did it happen?": a day up to today.
private struct CorrectDaySheet: View {
    @Environment(\.dismiss) private var dismiss
    let entry: LogEntry
    let choose: (String) -> Void
    @State private var day = Date()

    var body: some View {
        NavigationStack {
            VStack(alignment: .leading, spacing: Metrics.md) {
                Text("When did it really happen? umbel keeps the original, marked as corrected.")
                    .foregroundStyle(Palette.inkSecondary)
                    .fixedSize(horizontal: false, vertical: true)
                DatePicker("Day", selection: $day, in: ...Date(), displayedComponents: .date)
                    .datePickerStyle(.graphical)
                    .tint(Palette.leafStroke)
                Spacer(minLength: 0)
            }
            .padding(.horizontal, Metrics.md)
            .padding(.top, Metrics.md)
            .background(Palette.ground)
            .navigationTitle("Correct the day")
            .navigationBarTitleDisplayModeInline()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") {
                        choose(Day.string(day))
                        dismiss()
                    }
                }
            }
        }
        .presentationBackground(Palette.ground)
        .onAppear { day = Day.parse(entry.on) ?? Date() }
    }
}
