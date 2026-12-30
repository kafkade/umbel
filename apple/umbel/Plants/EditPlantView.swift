import SwiftUI
import UmbelKit

/// Editing a plant (as chosen in T028). Changing its room asks whether its light changed,
/// with Yes first: then it counts as moved and umbel checks it sooner (spec FR-002, FR-019).
struct EditPlantView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let plant: PlantSummary
    /// Called after archiving or deleting, so the plant's page can close too.
    var onRemoved: () -> Void = {}
    @State private var name = ""
    @State private var placeId: String?
    @State private var notes = ""
    @State private var places: [Place] = []
    @State private var askLight = false
    @State private var confirmDelete = false
    @State private var choosingKind = false
    @State private var kind: LibraryMatch??
    @State private var problem: String?

    var body: some View {
        Form {
            Section {
                TextField("Name", text: $name)
                RoomPicker(places: places, selection: $placeId)
                Button { choosingKind = true } label: {
                    LabeledContent("Kind") {
                        Text(kindName ?? "None").italic(kindName != nil)
                    }
                }
                .foregroundStyle(Palette.ink)
                TextField("Notes (optional)", text: $notes, axis: .vertical)
                    .accessibilityLabel("Notes")
            }
            .onPaper()
            if let problem { Text(problem) }
            Section {
                Button { archive() } label: {
                    Text(plant.archived ? "Restore" : "Archive").foregroundStyle(Palette.ink)
                }
                .buttonStyle(.plain)
                Button(role: .destructive) { confirmDelete = true } label: {
                    Text("Delete").foregroundStyle(Palette.destructive)
                }
                .buttonStyle(.plain)
                Text("Archiving keeps its history and takes it off Today. Deleting removes its plans, history and photos.")
                    .font(.footnote)
                    .foregroundStyle(Palette.inkSecondary)
            } header: {
                SectionHeading(title: "Archive or delete")
            }
            .onPaper()
        }
        .umbelList()
        .navigationTitle("Edit")
        .navigationBarTitleDisplayModeInline()
        .toolbar {
            ToolbarItem(placement: .confirmationAction) {
                Button("Save") { placeId != plant.placeId ? (askLight = true) : save(lightChanged: false) }
                    .disabled(name.trimmingCharacters(in: .whitespaces).isEmpty)
            }
        }
        .confirmationDialog(lightQuestion, isPresented: $askLight, titleVisibility: .visible) {
            Button("Yes, the light changed") { save(lightChanged: true) }
            Button("No, same light") { save(lightChanged: false) }
            Button("Cancel", role: .cancel) {}
        } message: {
            Text("If so, umbel checks it sooner until it learns the new rhythm.")
        }
        .confirmationDialog("Delete \(plant.name)?", isPresented: $confirmDelete, titleVisibility: .visible) {
            Button("Delete plant, history and photos", role: .destructive) { delete() }
            Button("Cancel", role: .cancel) {}
        } message: {
            Text("This can't be undone. Archive it instead to keep its history.")
        }
        .sheet(isPresented: $choosingKind) {
            NavigationStack {
                LibrarySearch { match in
                    kind = .some(match)
                    choosingKind = false
                }
                .navigationTitle("Kind")
                .navigationBarTitleDisplayModeInline()
            }
            .tint(Palette.leafStroke)
        }
        .task {
            name = plant.name
            placeId = plant.placeId
            notes = plant.notes ?? ""
            places = (try? await model.kit?.places()) ?? []
        }
    }

    private var kindName: String? {
        switch kind {
        case .some(let chosen): chosen?.acceptedName
        case .none: plant.acceptedName
        }
    }

    private var lightQuestion: String {
        let from = plant.place
        let to = places.first { $0.id == placeId }?.name ?? ""
        return "\(from) → \(to). Did its light change?"
    }

    private func save(lightChanged: Bool) {
        let trimmed = notes.trimmingCharacters(in: .whitespacesAndNewlines)
        let changes = PlantChanges(
            name: name, placeId: placeId,
            speciesId: kind.flatMap { $0?.speciesId }, clearSpecies: kind.map { $0 == nil } ?? false,
            notes: trimmed.isEmpty ? nil : trimmed, clearNotes: trimmed.isEmpty)
        let id = plant.id
        Task {
            switch await model.change({ kit throws(UmbelKitError) in
                try await kit.updatePlant(id, changes: changes, lightChanged: lightChanged)
            }) {
            case .success: dismiss()
            case .failure(let error): problem = ErrorText.message(error)
            }
        }
    }

    private func archive() {
        let id = plant.id, archived = plant.archived
        Task {
            await model.change { kit throws(UmbelKitError) in
                if archived { try await kit.restorePlant(id) } else { try await kit.archivePlant(id) }
            }
            dismiss()
            if !archived { onRemoved() }
        }
    }

    private func delete() {
        let id = plant.id
        Task {
            await model.change { kit throws(UmbelKitError) in try await kit.deletePlant(id) }
            dismiss()
            onRemoved()
        }
    }
}
