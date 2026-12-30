import PhotosUI
import SwiftUI
import UmbelKit

/// Adding a plant (as chosen in T028): a search of the care library first, every matching
/// kind offered with its accepted name, and "Add without a kind" always there (spec FR-001,
/// FR-027). Then the name, a photo, the room and notes.
struct AddPlantFlow: View {
    @Environment(\.dismiss) private var dismiss
    @State private var kind: LibraryMatch?
    @State private var choosing = true

    var body: some View {
        NavigationStack {
            if choosing {
                LibrarySearch { match in
                    kind = match
                    choosing = false
                }
                .navigationTitle("New plant")
                .navigationBarTitleDisplayModeInline()
                .toolbar {
                    ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                }
            } else {
                PlantForm(kind: kind) { choosing = true }
            }
        }
        .tint(Palette.leafStroke)
    }
}

/// Searches the care library. Calls `choose` with a match, or with `nil` for no kind.
struct LibrarySearch: View {
    @Environment(AppModel.self) private var model
    @State private var text = ""
    @State private var matches: [LibraryMatch] = []
    let choose: (LibraryMatch?) -> Void

    var body: some View {
        List {
            Section {
                TextField("Search by name", text: $text, axis: .vertical)
                    .autocorrectionDisabled()
                    .accessibilityLabel("Search the care library")
                if !text.trimmingCharacters(in: .whitespaces).isEmpty {
                    Text(matches.isEmpty
                         ? "No kind matches \"\(text)\". You can add it without a kind."
                         : "\(matches.count) \(matches.count == 1 ? "kind matches" : "kinds match"). Choose one, or add without a kind.")
                        .font(.footnote)
                        .foregroundStyle(Palette.inkSecondary)
                }
                Text("Names from World Flora Online. Care values written by umbel from the sources shown on each plant.")
                    .font(.footnote)
                    .foregroundStyle(Palette.inkSecondary)
            }
            .onPaper()
            Section {
                ForEach(matches, id: \.speciesId) { match in
                    Button { choose(match) } label: { MatchRow(match: match) }
                }
                Button("Add without a kind") { choose(nil) }
                    .foregroundStyle(Palette.leafStroke)
            }
            .onPaper()
        }
        .umbelList()
        .task(id: text) {
            try? await Task.sleep(for: .milliseconds(150))
            matches = (try? await model.kit?.searchLibrary(text)) ?? []
        }
    }
}

private struct MatchRow: View {
    let match: LibraryMatch

    var body: some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(match.acceptedName).italic().foregroundStyle(Palette.ink)
            if !names.isEmpty {
                Text(names).font(.subheadline).foregroundStyle(Palette.inkSecondary)
            }
            HStack(alignment: .firstTextBaseline, spacing: 6) {
                Image(systemName: "pawprint").accessibilityHidden(true)
                Text(ToxicityText.summary(match.toxicity)).fixedSize(horizontal: false, vertical: true)
            }
            .font(.footnote)
            .foregroundStyle(Palette.inkSecondary)
        }
        .padding(.vertical, 2)
        .accessibilityElement(children: .combine)
    }

    private var names: String {
        var shown = match.commonNames
        if match.matchedKind != "common", match.matchedName != match.acceptedName {
            shown.insert(match.matchedName, at: 0)
        }
        return shown.joined(separator: " · ")
    }
}

/// The new plant's details, after the kind is chosen.
private struct PlantForm: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let kind: LibraryMatch?
    let changeKind: () -> Void
    @State private var name = ""
    @State private var placeId: String?
    @State private var places: [Place] = []
    @State private var notes = ""
    @State private var photo: Data?
    @State private var problem: String?

    var body: some View {
        Form {
            Section {
                PhotoField(photo: $photo)
                TextField("Name", text: $name)
                RoomPicker(places: places, selection: $placeId)
                Button(action: changeKind) {
                    LabeledContent("Kind") {
                        Text(kind?.acceptedName ?? "None").italic(kind != nil)
                    }
                }
                .foregroundStyle(Palette.ink)
                TextField("Notes (optional)", text: $notes, axis: .vertical)
                    .accessibilityLabel("Notes")
            }
            .onPaper()
            Section {
                LabeledContent("First check", value: "Today, a first look")
                Text("umbel starts from the care library's values, labelled a first guess, and learns this plant's rhythm from your checks.")
                    .font(.footnote)
                    .foregroundStyle(Palette.inkSecondary)
            } header: {
                SectionHeading(title: "Starting care")
            }
            .onPaper()
            if let problem {
                Text(problem).foregroundStyle(Palette.ink)
            }
        }
        .umbelList()
        .navigationTitle("New plant")
        .navigationBarTitleDisplayModeInline()
        .toolbar {
            ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
            ToolbarItem(placement: .confirmationAction) {
                Button("Add") { add() }
                    .disabled(name.trimmingCharacters(in: .whitespaces).isEmpty)
            }
        }
        .task {
            places = (try? await model.kit?.places()) ?? []
            if placeId == nil { placeId = places.first?.id }
            if name.isEmpty, let kind {
                // The common name the person searched for, else the first one, else the accepted name.
                name = kind.matchedKind == "common" ? kind.matchedName : (kind.commonNames.first ?? kind.acceptedName)
            }
        }
    }

    private func add() {
        let name = name, placeId = placeId, species = kind?.speciesId, photo = photo
        let notes = notes.trimmingCharacters(in: .whitespacesAndNewlines)
        Task {
            let result = await model.change { kit throws(UmbelKitError) in
                try await kit.addPlant(name: name, placeId: placeId, speciesId: species,
                                       notes: notes.isEmpty ? nil : notes, photo: photo)
            }
            switch result {
            case .success: dismiss()
            case .failure(let error): problem = ErrorText.message(error)
            }
        }
    }
}

/// A room menu; "Home" is made for you when there are no rooms yet.
struct RoomPicker: View {
    let places: [Place]
    @Binding var selection: String?

    var body: some View {
        if places.isEmpty {
            LabeledContent("Room", value: "Home (new)")
        } else {
            Picker("Room", selection: $selection) {
                ForEach(places, id: \.id) { Text($0.name).tag(Optional($0.id)) }
            }
        }
    }
}

/// A photo from Photos, or the camera where there is one.
struct PhotoField: View {
    @Binding var photo: Data?
    @State private var item: PhotosPickerItem?
    @State private var camera = false

    var body: some View {
        HStack(spacing: 14) {
            Group {
                if let photo, let image = PlatformImage(data: photo) {
                    Image(platformImage: image).resizable().scaledToFill()
                } else {
                    Image(systemName: "camera").foregroundStyle(Palette.inkSecondary)
                }
            }
            .frame(width: 72, height: 72)
            .clipShape(RoundedRectangle(cornerRadius: Metrics.hairlineCorner))
            .overlay(RoundedRectangle(cornerRadius: Metrics.hairlineCorner)
                .strokeBorder(Palette.inkSecondary, style: StrokeStyle(lineWidth: 1, dash: photo == nil ? [3, 3] : [])))
            .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 8) {
                #if os(iOS)
                if CameraPicker.isAvailable {
                    Button("Take a photo") { camera = true }
                }
                #endif
                PhotosPicker(photo == nil ? "Choose from your library" : "Choose another", selection: $item, matching: .images)
            }
            .foregroundStyle(Palette.leafStroke)
        }
        .padding(.vertical, 4)
        .task(id: item) {
            if let item, let data = try? await item.loadTransferable(type: Data.self) { photo = data }
        }
        #if os(iOS)
        .fullScreenCover(isPresented: $camera) { CameraPicker(photo: $photo).ignoresSafeArea() }
        #endif
    }
}
