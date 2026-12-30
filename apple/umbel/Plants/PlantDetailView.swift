import PhotosUI
import SwiftUI
import UmbelKit

/// A plant's page, for now: its photo, name, room, kind and toxicity, with Edit, Photo and
/// Care details. US4 grows it into the full page (tasks T065).
struct PlantDetailView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let plantId: String
    @State private var plant: PlantSummary?
    @State private var entry: LibraryEntry?
    @State private var editing = false
    @State private var photoItem: PhotosPickerItem?
    @State private var problem: String?

    var body: some View {
        ScrollView {
            if let plant {
                VStack(alignment: .leading, spacing: Metrics.md) {
                    PlantPhoto(photoId: plant.coverPhotoId, thumbnail: false)
                        .frame(height: 280)
                        .frame(maxWidth: .infinity)
                        .clipped()
                    VStack(alignment: .leading, spacing: Metrics.sm) {
                        Text(plant.name)
                            .displayFont(.plantName)
                            .foregroundStyle(Palette.ink)
                            .accessibilityAddTraits(.isHeader)
                        HStack(spacing: 4) {
                            Text(plant.place)
                            if let kind = plant.acceptedName { Text("·"); Text(kind).italic() }
                        }
                        .foregroundStyle(Palette.inkSecondary)
                        if plant.archived {
                            Text("Archived: not on Today").font(.subheadline).foregroundStyle(Palette.inkSecondary)
                        }
                        if let entry { ToxicityPill(toxicity: entry.toxicity) }
                        HStack(spacing: Metrics.sm) {
                            PhotosPicker(selection: $photoItem, matching: .images) {
                                Label("Photo", systemImage: "camera")
                            }
                            .buttonStyle(SecondaryButtonStyle())
                            NavigationLink {
                                CareDetailsView(plantId: plantId)
                            } label: {
                                Label("Care details", systemImage: "leaf")
                            }
                            .buttonStyle(SecondaryButtonStyle())
                        }
                        .padding(.top, Metrics.sm)
                        if let problem { Text(problem).font(.footnote) }
                    }
                    .padding(.horizontal, Metrics.md)
                }
            }
        }
        .background(Palette.ground)
        .navigationBarTitleDisplayModeInline()
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button("Edit") { editing = true }.disabled(plant == nil)
            }
        }
        .sheet(isPresented: $editing) {
            if let plant {
                NavigationStack { EditPlantView(plant: plant) { dismiss() } }
                    .tint(Palette.leafStroke)
            }
        }
        .task(id: model.revision) { await load() }
        .task(id: photoItem) { await addPhoto() }
    }

    private func load() async {
        guard let kit = model.kit else { return }
        do {
            let plant = try await kit.plant(plantId)
            self.plant = plant
            entry = try? await kit.libraryEntry(plant.speciesId ?? "general")
        } catch {
            if error == .library(.NotFound) { dismiss() }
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
