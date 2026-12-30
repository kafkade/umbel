import SwiftUI
import UmbelKit

/// Today (spec US2; DESIGN.md "Layout"): the date and how many plants to check, then Due,
/// Earlier (overdue, never red) and Done today. Swipe or the row menu to snooze or skip;
/// every action shows what moved, with Undo.
struct TodayView: View {
    @Environment(AppModel.self) private var model
    @State private var list: TodayList?
    @State private var hasPlants = true
    @State private var opened: String?
    @State private var snoozing: TodayRow?
    @State private var checkingIn: TodayRow?
    @State private var choosingDay: TodayRow?
    @State private var toast: Toast?
    @State private var problem: String?
    @State private var adding = false
    @Environment(\.accessibilityVoiceOverEnabled) private var voiceOver

    struct Toast: Equatable {
        let id = UUID()
        let message: String
        let outcome: Outcome
    }

    var body: some View {
        content
            .background(Palette.ground)
            .navigationTitle("Today")
            .navigationDestination(item: $opened) { id in PlantPageView(plantId: id) }
            .safeAreaInset(edge: .bottom) {
                if let toast {
                    ActionToast(message: toast.message) { Task { await undo(toast) } }
                        .transition(.opacity)
                        .id(toast.id)
                }
            }
            .animation(.easeOut(duration: 0.2), value: toast)
            .confirmationDialog(snoozeTitle, isPresented: snoozeShown, titleVisibility: .visible,
                                presenting: snoozing) { row in
                Button("Tomorrow") { Task { await snooze(row, days: 1) } }
                Button(inTwoDays) { Task { await snooze(row, days: 2) } }
                Button("Choose a day…") { choosingDay = row }
                Button("Cancel", role: .cancel) {}
            } message: { _ in
                Text("Its rhythm doesn't change. umbel just asks again later.")
            }
            .sheet(item: $choosingDay) { row in
                SnoozeDaySheet(plantName: row.plant.name, today: today) { day in
                    Task { await act(row) { kit throws(UmbelKitError) in try await kit.snooze(row.planId, until: day) } }
                }
            }
            .sheet(item: $checkingIn) { row in
                if row.task == .water {
                    CheckInSheet(planId: row.planId, plantName: row.plant.name, today: today) { soil, symptoms in
                        Task {
                            await act(row) { kit throws(UmbelKitError) in
                                try await kit.checkIn(row.planId, soil: soil, symptoms: symptoms)
                            }
                        }
                    }
                } else {
                    DoneSheet(row: row) { feed in
                        Task {
                            await act(row, saying: { outcome in
                                let next = Day.spoken(outcome.after.nextCheckOn, from: today)
                                return String(localized: "\(row.plant.name): \(TaskWords.done(row.task)), next \(next)")
                            }) { kit throws(UmbelKitError) in try await kit.done(row.planId, feed: feed) }
                        }
                    }
                }
            }
            .alert("Couldn't save", isPresented: problemShown) {
                Button("OK", role: .cancel) {}
            } message: {
                Text(problem ?? "")
            }
            .sheet(isPresented: $adding) { AddPlantFlow() }
            .task(id: model.revision) { await load() }
            .task(id: toast?.id) {
                guard toast != nil else { return }
                // A newer toast cancels this wait; only an uninterrupted one clears it.
                guard (try? await Task.sleep(for: .seconds(voiceOver ? 20 : 8))) != nil else { return }
                toast = nil
            }
    }

    @ViewBuilder private var content: some View {
        if let list, hasPlants {
            List {
                Section {
                    Text(summary(list))
                        .font(.subheadline)
                        .foregroundStyle(Palette.inkSecondary)
                        .listRowSeparator(.hidden)
                }
                .onPaper()
                if checking(list).isEmpty {
                    Section { AllDone(nextUp: list.nextUp, today: list.date) }
                        .onPaper()
                        .listRowSeparator(.hidden)
                }
                section("Due", .due, list)
                section("Earlier", .earlier, list)
                section("Done today", .doneToday, list)
            }
            .umbelList()
        } else if list != nil {
            NoPlantsYet { adding = true }
        } else {
            Color.clear
        }
    }

    @ViewBuilder
    private func section(_ title: LocalizedStringKey, _ kind: TodaySection, _ list: TodayList) -> some View {
        let rows = list.rows.filter { $0.section == kind }
        if !rows.isEmpty {
            // The heading is a row, not a sticky header: the sections read as one ruled page.
            Section {
                SectionHeading(title: title)
                    .padding(.top, Metrics.sm)
                    .listRowSeparator(.hidden)
                ForEach(rows, id: \.planId) { row in
                    TodayRowView(row: row, today: list.date,
                                 open: { opened = row.plant.id },
                                 checkIn: { checkingIn = row },
                                 snooze: { snoozing = row },
                                 skip: { Task { await act(row) { kit throws(UmbelKitError) in try await kit.skip(row.planId) } } })
                }
            }
            .onPaper()
        }
    }

    private var today: String { list?.date ?? Day.string(Date()) }

    private func checking(_ list: TodayList) -> [TodayRow] {
        list.rows.filter { $0.section != .doneToday }
    }

    /// "Tuesday 29 December · 4 to check", or "· all checked".
    private func summary(_ list: TodayList) -> String {
        let n = checking(list).count
        let count = n == 0 ? String(localized: "all checked") : String(localized: "\(n) to check")
        return "\(Day.heading(list.date)) · \(count)"
    }

    private var snoozeTitle: String {
        snoozing.map { String(localized: "Snooze the \($0.plant.name)") } ?? ""
    }

    private var inTwoDays: String {
        let day = Day.adding(2, to: today).map { Day.spoken($0, from: today) } ?? ""
        return String(localized: "In 2 days, \(day)")
    }

    private var snoozeShown: Binding<Bool> {
        Binding(get: { snoozing != nil }, set: { if !$0 { snoozing = nil } })
    }

    private var problemShown: Binding<Bool> {
        Binding(get: { problem != nil }, set: { if !$0 { problem = nil } })
    }

    private func load() async {
        guard let kit = model.kit else { return }
        do {
            let loaded = try await kit.today()
            let any = try await !kit.plants().isEmpty
            // A newer change started another load: this one's results are already stale.
            guard !Task.isCancelled else { return }
            hasPlants = any
            list = loaded
        } catch {
            list = list ?? TodayList(date: Day.string(Date()), rows: [], nextUp: nil)
        }
    }

    private func snooze(_ row: TodayRow, days: Int) async {
        guard let until = Day.adding(days, to: today) else { return }
        await act(row) { kit throws(UmbelKitError) in try await kit.snooze(row.planId, until: until) }
    }

    private func act(_ row: TodayRow, saying: ((Outcome) -> String)? = nil,
                     _ body: @escaping @Sendable (UmbelKit) async throws(UmbelKitError) -> Outcome) async {
        switch await model.change(body) {
        case .success(let outcome):
            let message = saying?(outcome) ?? ReasonText.toast(plant: row.plant.name, outcome.message, today: today)
            toast = Toast(message: message, outcome: outcome)
            AccessibilityNotification.Announcement(message).post()
        case .failure(let error):
            problem = Self.message(error)
        }
    }

    private func undo(_ shown: Toast) async {
        toast = nil
        let outcome = shown.outcome
        if case .failure(let error) = await model.change({ kit throws(UmbelKitError) in try await kit.undo(outcome) }) {
            problem = Self.message(error)
        }
    }

    static func message(_ error: UmbelKitError) -> String {
        switch error {
        case .library(.StorageFull):
            String(localized: "Your iPhone's storage is full, so this wasn't recorded. Nothing changed. Free some space and try again.")
        default:
            String(localized: "Something went wrong, so this wasn't recorded. Nothing changed.")
        }
    }
}

extension TodayRow: @retroactive Identifiable {
    public var id: String { planId }
}

/// Nothing left to check today: a short confirmation and the next check. No streaks,
/// counts or praise (DESIGN.md "All done").
private struct AllDone: View {
    let nextUp: String?
    let today: String

    var body: some View {
        VStack(spacing: Metrics.sm) {
            Image(systemName: "checkmark")
                .font(.title2.weight(.bold))
                .foregroundStyle(Palette.onLeaf)
                .frame(width: 56, height: 56)
                .background(Palette.leafFill, in: Circle())
                .accessibilityHidden(true)
            Text("All your plants are looked after")
                .displayFont(.spec)
                .foregroundStyle(Palette.ink)
                .multilineTextAlignment(.center)
            Text("Nothing else needs a check today.")
                .foregroundStyle(Palette.inkSecondary)
                .multilineTextAlignment(.center)
            if let nextUp {
                Text("Next check \(Day.spoken(nextUp, from: today))")
                    .font(.subheadline)
                    .foregroundStyle(Palette.ink)
                    .padding(.horizontal, Metrics.md)
                    .padding(.vertical, 10)
                    .overlay(Capsule().stroke(Palette.rule, lineWidth: 1))
                    .padding(.top, Metrics.sm)
            }
        }
        .frame(maxWidth: .infinity)
        .padding(.vertical, Metrics.lg)
        .accessibilityElement(children: .combine)
    }
}

/// Until there are plants: a short welcome and one way to add a plant (spec edge case
/// "No plants yet").
private struct NoPlantsYet: View {
    let add: () -> Void

    var body: some View {
        ScrollView {
            VStack(spacing: Metrics.md) {
                LeafLobe()
                    .fill(Palette.leafFill)
                    .frame(width: 64, height: 40)
                    .accessibilityHidden(true)
                Text("Add your first plant")
                    .displayFont(.spec)
                    .foregroundStyle(Palette.ink)
                Text("Give it a name; a photo, a room and its kind are optional. umbel takes a first look today and learns its rhythm from there.")
                    .multilineTextAlignment(.center)
                    .foregroundStyle(Palette.inkSecondary)
                Button("Add a plant", action: add)
                    .buttonStyle(PrimaryButtonStyle())
                    .padding(.top, Metrics.sm)
            }
            .padding(.horizontal, Metrics.lg)
            .padding(.top, 70)
        }
    }
}
