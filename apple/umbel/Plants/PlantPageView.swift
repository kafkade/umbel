import PhotosUI
import SwiftUI
import UmbelKit

/// A plant's page (spec US4; docs/design/README.md "Plant page"): photo; name, place,
/// kind and toxicity; the next check and why, with Check in and Photo; the drying rhythm;
/// care details. The "…" menu edits, pins a schedule, records a change, archives or
/// deletes. US6 adds notes, the photo timeline and the care log.
struct PlantPageView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let plantId: String
    @State private var plant: PlantSummary?
    @State private var entry: LibraryEntry?
    @State private var water: PlanInfo?
    @State private var schedule: Schedule?
    @State private var chart: DryingChart?
    @State private var photos: [PhotoRef] = []
    @State private var log: [LogEntry] = []
    @State private var noting = false
    @State private var editing = false
    @State private var careDetails = false
    @State private var checkingIn = false
    @State private var pinning = false
    @State private var confirmDelete = false
    @State private var photoItem: PhotosPickerItem?
    @State private var toast: TodayView.Toast?
    @State private var problem: String?
    @Environment(\.accessibilityVoiceOverEnabled) private var voiceOver
    @Environment(\.dynamicTypeSize) private var dynamicTypeSize

    var body: some View {
        ScrollView {
            if let plant {
                VStack(alignment: .leading, spacing: Metrics.md) {
                    PlantPhoto(photoId: plant.coverPhotoId, thumbnail: false)
                        .frame(height: 280)
                        .frame(maxWidth: .infinity)
                        .clipped()
                    VStack(alignment: .leading, spacing: Metrics.lg) {
                        identity(plant)
                        if !plant.archived, let schedule { next(schedule) }
                        if let chart, !chart.waterings.isEmpty || !chart.checks.isEmpty {
                            VStack(alignment: .leading, spacing: Metrics.sm) {
                                Rule()
                                SectionHeading(title: "Drying rhythm")
                                RhythmChart(chart: chart)
                            }
                        }
                        if !photos.isEmpty { photoStrip }
                        if !log.isEmpty { logPreview }
                        VStack(alignment: .leading, spacing: 0) {
                            Rule()
                            NavigationLink { CareDetailsView(plantId: plantId) } label: {
                                HStack {
                                    Text("Care details").foregroundStyle(Palette.ink)
                                    Spacer()
                                    Text("Light, water, toxicity").foregroundStyle(Palette.inkSecondary)
                                    Image(systemName: "chevron.right").foregroundStyle(Palette.inkSecondary)
                                        .accessibilityHidden(true)
                                }
                                .frame(minHeight: 52)
                                .contentShape(Rectangle())
                            }
                            .buttonStyle(.plain)
                            .accessibilityLabel("Care details")
                            .accessibilityValue("Light, water, toxicity")
                        }
                        if let problem { Text(problem).font(.footnote).foregroundStyle(Palette.ink) }
                    }
                    .padding(.horizontal, Metrics.md)
                    .padding(.bottom, Metrics.xl)
                }
            }
        }
        .background(Palette.ground)
        .navigationBarTitleDisplayModeInline()
        .toolbar { ToolbarItem(placement: .primaryAction) { menu } }
        .safeAreaInset(edge: .bottom) {
            if let toast {
                ActionToast(message: toast.message) { Task { await undo(toast) } }
                    .transition(.opacity)
            }
        }
        .animation(.easeOut(duration: 0.2), value: toast)
        .sheet(isPresented: $editing) {
            if let plant {
                NavigationStack { EditPlantView(plant: plant) { dismiss() } }
                    .tint(Palette.leafStroke)
            }
        }
        .navigationDestination(isPresented: $careDetails) { CareDetailsView(plantId: plantId) }
        .sheet(isPresented: $noting) {
            if let plant {
                NoteSheet(plantName: plant.name) { text in
                    let id = plantId
                    Task {
                        await act { kit throws(UmbelKitError) in try await kit.addNote(id, text: text) } saying: { _ in
                            String(localized: "\(plant.name): note added")
                        }
                    }
                }
            }
        }
        .sheet(isPresented: $checkingIn) {
            if let plant, let water {
                CheckInSheet(planId: water.id, plantName: plant.name, today: today) { soil, symptoms in
                    Task {
                        await act { kit throws(UmbelKitError) in
                            try await kit.checkIn(water.id, soil: soil, symptoms: symptoms)
                        } saying: { outcome in
                            ReasonText.toast(plant: plant.name, outcome.message, today: today)
                        }
                    }
                }
            }
        }
        .sheet(isPresented: $pinning) {
            if let water {
                PinSheet(plan: water, schedule: schedule, lastWatered: chart?.waterings.last, today: today) { days in
                    Task { await pin(days) }
                }
            }
        }
        .confirmationDialog("Delete \(plant?.name ?? "")?", isPresented: $confirmDelete, titleVisibility: .visible) {
            Button("Delete plant, history and photos", role: .destructive) { Task { await delete() } }
        } message: {
            Text("This can't be undone. Archive it instead to keep its history.")
        }
        .task(id: model.revision) { await load() }
        .task(id: photoItem) { await addPhoto() }
        .task(id: toast?.id) {
            guard toast != nil else { return }
            guard (try? await Task.sleep(for: .seconds(voiceOver ? 20 : 8))) != nil else { return }
            toast = nil
        }
    }

    // MARK: Parts

    @ViewBuilder
    private func identity(_ plant: PlantSummary) -> some View {
        VStack(alignment: .leading, spacing: Metrics.sm) {
            Text(plant.name)
                .displayFont(.plantName)
                .foregroundStyle(Palette.ink)
                .accessibilityAddTraits(.isHeader)
            Text("\(plant.place)\(Text(plant.acceptedName.map { " · \($0)" } ?? "").italic())")
                .foregroundStyle(Palette.inkSecondary)
            if plant.archived {
                Text("Archived: not on Today").font(.subheadline).foregroundStyle(Palette.inkSecondary)
            }
            if let entry { ToxicityPill(toxicity: entry.toxicity) }
        }
    }

    @ViewBuilder
    private func next(_ schedule: Schedule) -> some View {
        VStack(alignment: .leading, spacing: Metrics.sm) {
            Rule()
            Text(NextCheck.heading(schedule, today: today))
                .displayFont(.spec)
                .foregroundStyle(Palette.ink)
                .accessibilityAddTraits(.isHeader)
            Text(NextCheck.explanation(schedule, today: today))
                .foregroundStyle(Palette.inkSecondary)
                .fixedSize(horizontal: false, vertical: true)
            // Check in on its own row; Photo and Note side by side, stacked at accessibility
            // sizes. Three across truncated as text grew.
            VStack(spacing: Metrics.sm) {
                checkInButton
                let row = dynamicTypeSize.isAccessibilitySize
                    ? AnyLayout(VStackLayout(spacing: Metrics.sm))
                    : AnyLayout(HStackLayout(spacing: Metrics.sm))
                row { photoButton; noteButton }
            }
            .padding(.top, Metrics.xs)
        }
    }

    private var checkInButton: some View {
        Button { checkingIn = true } label: { Label("Check in", systemImage: "drop") }
            .buttonStyle(PrimaryButtonStyle())
    }

    private var photoButton: some View {
        PhotosPicker(selection: $photoItem, matching: .images) {
            Label("Photo", systemImage: "camera")
        }
        .buttonStyle(SecondaryButtonStyle())
    }

    private var noteButton: some View {
        Button { noting = true } label: { Label("Note", systemImage: "square.and.pencil") }
            .buttonStyle(SecondaryButtonStyle())
    }

    /// The newest photos, then the way to all of them.
    private var photoStrip: some View {
        VStack(alignment: .leading, spacing: Metrics.sm) {
            Rule()
            HStack {
                SectionHeading(title: "Photos")
                Spacer()
                NavigationLink("All photos") { PhotoTimelineView(plantId: plantId) }
                    .foregroundStyle(Palette.leafStroke)
                    .tappable()
            }
            ScrollView(.horizontal, showsIndicators: false) {
                LazyHStack(spacing: 6) {
                    ForEach(photos.sorted { $0.takenAtMs > $1.takenAtMs }.prefix(12), id: \.id) { photo in
                        PlantPhoto(photoId: photo.id)
                            .frame(width: 96, height: 96)
                            .accessibilityHidden(true)
                    }
                }
            }
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(photos.count == 1 ? "1 photo" : "\(photos.count) photos")
        }
    }

    /// The last few log entries, then the whole log.
    private var logPreview: some View {
        VStack(alignment: .leading, spacing: Metrics.xs) {
            Rule()
            HStack {
                SectionHeading(title: "Care log")
                Spacer()
                NavigationLink("All entries") { CareLogView(plantId: plantId) }
                    .foregroundStyle(Palette.leafStroke)
                    .tappable()
            }
            ForEach(log.prefix(3), id: \.eventId) { entry in
                LogRow(entry: entry)
                Rectangle().fill(Palette.rule).frame(height: 1).accessibilityHidden(true)
            }
        }
    }

    private var menu: some View {
        Menu {
            Button("Edit", systemImage: "pencil") { editing = true }
            Button("Care details", systemImage: "leaf") { careDetails = true }
            if let water {
                if water.pinnedDays == nil {
                    Button("Pin a schedule…", systemImage: "pin") { pinning = true }
                } else {
                    Button("Change the pin…", systemImage: "pin") { pinning = true }
                    Button("Unpin", systemImage: "pin.slash") { Task { await pin(nil) } }
                }
            }
            Section("Record a change") {
                Button("Moved") { Task { await change(.moved) } }
                Button("Repotted") { Task { await change(.repotted) } }
                Button("New light") { Task { await change(.newLight) } }
            }
            Section {
                if plant?.archived == true {
                    Button("Restore", systemImage: "arrow.uturn.backward") { Task { await archive(false) } }
                } else {
                    Button("Archive", systemImage: "archivebox") { Task { await archive(true) } }
                }
                Button("Delete…", systemImage: "trash", role: .destructive) { confirmDelete = true }
            }
        } label: {
            Label("More", systemImage: "ellipsis")
        }
        .disabled(plant == nil)
    }

    private var today: String { chart?.today ?? Day.string(Date()) }

    // MARK: Actions

    private func load() async {
        guard let kit = model.kit else { return }
        do {
            let plant = try await kit.plant(plantId)
            let entry = try? await kit.libraryEntry(plant.speciesId ?? "general")
            let water = try await kit.plans(plantId).first { $0.task == .water }
            let schedule: Schedule? = if let water { try await kit.schedule(water.id) } else { nil }
            let chart = try? await kit.rhythmChart(plantId)
            let photos = (try? await kit.photos(plantId)) ?? []
            let log = (try? await kit.log(plantId, limit: 3)) ?? []
            // A newer change started another load: this one's results are already stale.
            guard !Task.isCancelled else { return }
            self.plant = plant
            self.entry = entry
            self.water = water
            self.schedule = schedule
            self.chart = chart
            self.photos = photos
            self.log = log
        } catch {
            if error == .library(.NotFound) { dismiss() }
        }
    }

    private func act(_ body: @escaping @Sendable (UmbelKit) async throws(UmbelKitError) -> Outcome,
                     saying: @escaping (Outcome) -> String) async {
        switch await model.change(body) {
        case .success(let outcome):
            let message = saying(outcome)
            toast = TodayView.Toast(message: message, outcome: outcome)
            AccessibilityNotification.Announcement(message).post()
        case .failure(let error):
            problem = ErrorText.message(error)
        }
    }

    private func change(_ what: ChangeKind) async {
        guard let plant else { return }
        let id = plantId
        await act { kit throws(UmbelKitError) in try await kit.recordChange(id, what) } saying: { outcome in
            let next = Day.spoken(outcome.after.nextCheckOn, from: today)
            let said = switch what {
            case .moved: String(localized: "moved")
            case .repotted: String(localized: "repotted")
            case .newLight: String(localized: "new light")
            }
            return String(localized: "\(plant.name): \(said), next check by \(next)")
        }
    }

    private func undo(_ shown: TodayView.Toast) async {
        toast = nil
        let outcome = shown.outcome
        if case .failure(let error) = await model.change({ kit throws(UmbelKitError) in try await kit.undo(outcome) }) {
            problem = ErrorText.message(error)
        }
    }

    private func pin(_ days: UInt32?) async {
        guard let water else { return }
        let id = water.id
        if case .failure(let error) = await model.change({ kit throws(UmbelKitError) in
            try await kit.pinSchedule(id, days: days)
        }) {
            problem = ErrorText.message(error)
        }
    }

    private func archive(_ on: Bool) async {
        let id = plantId
        if case .failure(let error) = await model.change({ kit throws(UmbelKitError) in
            if on { try await kit.archivePlant(id) } else { try await kit.restorePlant(id) }
        }) {
            problem = ErrorText.message(error)
        } else if on {
            dismiss()
        }
    }

    private func delete() async {
        let id = plantId
        if case .failure(let error) = await model.change({ kit throws(UmbelKitError) in try await kit.deletePlant(id) }) {
            problem = ErrorText.message(error)
        } else {
            dismiss()
        }
    }

    private func addPhoto() async {
        guard let photoItem, let data = try? await photoItem.loadTransferable(type: Data.self) else { return }
        let id = plantId
        if case .failure(let error) = await model.change({ kit throws(UmbelKitError) in
            try await kit.addPhoto(id, imageData: data)
        }) {
            problem = ErrorText.message(error)
        }
        self.photoItem = nil
    }
}

/// A note on the plant.
struct NoteSheet: View {
    @Environment(\.dismiss) private var dismiss
    let plantName: String
    let save: (String) -> Void
    @State private var text = ""
    @FocusState private var focused: Bool

    var body: some View {
        NavigationStack {
            VStack(alignment: .leading, spacing: Metrics.md) {
                TextField("What did you notice?", text: $text, axis: .vertical)
                    .lineLimit(4...10)
                    .textFieldStyle(.roundedBorder)
                    .focused($focused)
                    .accessibilityLabel("Note")
                Spacer(minLength: 0)
            }
            .padding(Metrics.md)
            .background(Palette.ground)
            .navigationTitle("Note on the \(plantName)")
            .navigationBarTitleDisplayModeInline()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") {
                        save(text)
                        dismiss()
                    }
                    .disabled(text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                }
            }
        }
        .presentationDetents([.medium, .large])
        .presentationBackground(Palette.ground)
        .onAppear { focused = true }
    }
}

/// The page's section rule: a 1.5-pt ink line.
struct Rule: View {
    var body: some View {
        Rectangle().fill(Palette.ink).frame(height: 1.5).accessibilityHidden(true)
    }
}

/// The next check, in words (docs/design/README.md "Plant page").
enum NextCheck {
    /// "Check the soil today", "Next check Thursday".
    static func heading(_ s: Schedule, today: String) -> String {
        if s.nextCheckOn <= today { return String(localized: "Check the soil today") }
        return String(localized: "Next check \(Day.spoken(s.nextCheckOn, from: today))")
    }

    /// Why: a one-off date first, then the rhythm and the window.
    static func explanation(_ s: Schedule, today: String) -> String {
        var parts: [String] = []
        switch s.reason.reason {
        case .snoozed, .stillDamp, .notSure, .checkSooner, .checkRoots, .skipped:
            parts.append(ReasonText.text(s.reason.reason, today: today) + ".")
        default: break
        }
        let days = Int(s.rhythmDays.rounded())
        switch (s.confidence, s.reason.reason) {
        case (.pinned, _):
            parts.append(String(localized: "Every \(days) days, pinned."))
        case (.firstGuess, _):
            parts.append(String(localized: "About every \(days) days, a first guess from its kind."))
        case (_, .learned(_, let checks)) where checks == 0:
            parts.append(String(localized: "About every \(days) days, relearning after a change."))
        case (_, .learned(_, let checks)):
            parts.append(String(localized: "About every \(days) days, learned from \(Int(checks)) checks."))
        default:
            parts.append(String(localized: "About every \(days) days."))
        }
        if s.confidence != .pinned, s.windowFrom != s.windowTo {
            let from = s.windowFrom <= today ? String(localized: "today") : Day.spoken(s.windowFrom, from: today)
            parts.append(String(localized: "Next window: \(from) to \(Day.spoken(s.windowTo, from: today))."))
        }
        return parts.joined(separator: " ")
    }
}

/// "Toxic to cats and dogs", "Not known to be toxic to cats", or "Toxicity unknown".
struct ToxicityPill: View {
    let toxicity: [Toxicity]

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 6) {
            Image(systemName: "pawprint").accessibilityHidden(true)
            Text(ToxicityText.summary(toxicity)).fixedSize(horizontal: false, vertical: true)
        }
        .font(.footnote)
        .foregroundStyle(Palette.ink)
            .padding(.horizontal, 11)
            .padding(.vertical, 5)
            .overlay(RoundedRectangle(cornerRadius: Metrics.hairlineCorner).stroke(Palette.ink, lineWidth: 1))
    }
}

enum ToxicityText {
    static func who(_ animal: String, plural: Bool = true) -> String {
        switch animal {
        case "cat": plural ? "cats" : "Cats"
        case "dog": plural ? "dogs" : "Dogs"
        default: plural ? "people" : "People"
        }
    }

    /// One line, never implying safety from "unknown" (spec FR-028).
    static func summary(_ toxicity: [Toxicity]) -> String {
        let toxic = toxicity.filter { $0.status == "toxic" }.map { who($0.animal) }
        let safe = toxicity.filter { $0.status == "non_toxic" }.map { who($0.animal) }
        if !toxic.isEmpty { return "Toxic to " + ListFormatter.localizedString(byJoining: toxic) }
        if !safe.isEmpty { return "Not known to be toxic to " + ListFormatter.localizedString(byJoining: safe) }
        return "Toxicity unknown"
    }

    static func status(_ status: String) -> String {
        switch status {
        case "toxic": "Toxic"
        case "non_toxic": "Not known to be toxic"
        default: "Unknown"
        }
    }
}

enum ErrorText {
    static func message(_ error: UmbelKitError) -> String {
        switch error {
        case .library(.StorageFull): "Couldn't save: your iPhone's storage is full. Nothing changed."
        case .library(.Invalid(let field)) where field.hasPrefix("Plant.name"): "A name is 1 to 60 characters."
        case .library(.Invalid(let field)) where field.hasPrefix("Photo"): "That photo couldn't be read. Try another."
        default: "That didn't save. Nothing changed; try again."
        }
    }
}
