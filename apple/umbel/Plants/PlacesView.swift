import SwiftUI
import UmbelKit

/// Rooms (as chosen in T028): reorder, rename, add, and remove when empty (spec FR-003).
struct PlacesView: View {
    @Environment(AppModel.self) private var model
    @State private var places: [Place] = []
    @State private var naming: Naming?
    @State private var problem: String?

    struct Naming: Identifiable {
        let id = UUID()
        var place: Place?
        var text: String
    }

    var body: some View {
        List {
            Section {
                ForEach(places, id: \.id) { place in
                    Button {
                        naming = Naming(place: place, text: place.name)
                    } label: {
                        LabeledContent(place.name, value: "\(place.plants) \(place.plants == 1 ? "plant" : "plants")")
                            .foregroundStyle(Palette.ink)
                    }
                    .accessibilityHint("Renames the room")
                }
                .onMove { from, to in
                    var ids = places.map(\.id)
                    ids.move(fromOffsets: from, toOffset: to)
                    places.move(fromOffsets: from, toOffset: to)
                    let order = ids
                    Task { await model.change { kit throws(UmbelKitError) in try await kit.reorderPlaces(order) } }
                }
                .onDelete { offsets in
                    for place in offsets.map({ places[$0] }) {
                        Task {
                            if case .failure(.library(.PlaceNotEmpty)) = await model.change({ kit throws(UmbelKitError) in
                                try await kit.removePlace(place.id)
                            }) {
                                problem = "Move the plants out of \(place.name) first, archived ones included."
                            }
                        }
                    }
                }
                Button {
                    naming = Naming(place: nil, text: "")
                } label: {
                    HStack(spacing: 8) {
                        Image(systemName: "plus").accessibilityHidden(true)
                        Text("Add a room").fixedSize(horizontal: false, vertical: true)
                    }
                }
                Text("Drag to reorder. A room with plants can't be removed until they're moved, archived plants included.")
                    .font(.footnote)
                    .foregroundStyle(Palette.inkSecondary)
            } header: {
                SectionHeading(title: "Your rooms")
            }
            .onPaper()
        }
        .umbelList()
        .navigationTitle("Rooms")
        .navigationBarTitleDisplayModeInline()
        #if os(iOS)
        .toolbar { EditButton() }
        #endif
        .alert(naming?.place == nil ? "New room" : "Rename room", isPresented: $naming.isPresent()) {
            TextField("Name", text: Binding(get: { naming?.text ?? "" }, set: { naming?.text = $0 }))
            Button("Save") { save() }
            Button("Cancel", role: .cancel) {}
        }
        .alert("Can't remove this room", isPresented: $problem.isPresent()) {
            Button("OK", role: .cancel) {}
        } message: {
            Text(problem ?? "")
        }
        .task(id: model.revision) { places = (try? await model.kit?.places()) ?? [] }
    }

    private func save() {
        guard let naming else { return }
        let text = naming.text
        Task {
            let result = await model.change { kit throws(UmbelKitError) in
                if let place = naming.place {
                    try await kit.renamePlace(place.id, to: text)
                } else {
                    try await kit.addPlace(text)
                }
            }
            if case .failure = result { problem = "Room names are 1 to 40 characters and can't repeat." }
        }
    }
}

extension Binding {
    /// True while a value is present; setting it to false clears the value.
    func isPresent<Wrapped>() -> Binding<Bool> where Value == Wrapped? {
        Binding<Bool>(get: { wrappedValue != nil }, set: { if !$0 { wrappedValue = nil } })
    }
}
