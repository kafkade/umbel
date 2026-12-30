import SwiftUI
import UmbelKit

/// The Plants tab (as chosen in T028): a catalogue of photos, two to a row and one at
/// accessibility sizes, with room chips (spec US1).
struct PlantListView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dynamicTypeSize) private var dynamicTypeSize
    @State private var plants: [PlantSummary] = []
    @State private var places: [Place] = []
    @State private var room: String?
    @State private var showArchived = false
    @State private var adding = false
    @State private var route: Route?

    enum Route: Hashable { case rooms, settings }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Metrics.md) {
                Text(summary)
                    .font(.subheadline)
                    .foregroundStyle(Palette.inkSecondary)
                if places.count > 1 { chips }
                if plants.isEmpty {
                    empty
                } else {
                    LazyVGrid(columns: columns, alignment: .leading, spacing: 22) {
                        ForEach(shown, id: \.id) { plant in
                            NavigationLink(value: plant.id) { PlantCard(plant: plant) }
                                .buttonStyle(.plain)
                        }
                    }
                }
            }
            .padding(.horizontal, Metrics.md)
        }
        .background(Palette.ground)
        .navigationTitle("Plants")
        .navigationDestination(for: String.self) { id in PlantPageView(plantId: id) }
        .navigationDestination(item: $route) { route in
            switch route {
            case .rooms: PlacesView()
            case .settings: SettingsView()
            }
        }
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button { adding = true } label: { Label("Add a plant", systemImage: "plus") }
            }
            ToolbarItem(placement: .secondaryAction) {
                Button { route = .rooms } label: { Label("Rooms", systemImage: "square.split.2x2") }
            }
            ToolbarItem(placement: .secondaryAction) {
                Button { showArchived.toggle() } label: {
                    Label(showArchived ? "Hide archived" : "Show archived", systemImage: "archivebox")
                }
            }
            ToolbarItem(placement: .secondaryAction) {
                Button { route = .settings } label: { Label("Settings", systemImage: "gearshape") }
            }
        }
        .sheet(isPresented: $adding) { AddPlantFlow() }
        .task(id: "\(model.revision)-\(showArchived)") { await load() }
    }

    private var columns: [GridItem] {
        let count = dynamicTypeSize.isAccessibilitySize ? 1 : 2
        return Array(repeating: GridItem(.flexible(), spacing: 14, alignment: .top), count: count)
    }

    private var shown: [PlantSummary] {
        guard let room else { return plants }
        return plants.filter { $0.placeId == room }
    }

    private var summary: String {
        let active = plants.filter { !$0.archived }
        let p = active.count, r = Set(active.map(\.placeId)).count
        return "\(p) \(p == 1 ? "plant" : "plants") in \(r) \(r == 1 ? "room" : "rooms")"
    }

    private var chips: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: Metrics.sm) {
                chip("All", selected: room == nil) { room = nil }
                ForEach(places, id: \.id) { place in
                    chip(place.name, selected: room == place.id) { room = place.id }
                }
            }
        }
    }

    private func chip(_ title: String, selected: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Text(title)
                .font(.subheadline)
                .foregroundStyle(selected ? Palette.ink : Palette.inkSecondary)
                .padding(.horizontal, 12)
                .padding(.vertical, 6)
                .overlay(Capsule().stroke(selected ? Palette.ink : Palette.rule, lineWidth: 1))
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(selected ? .isSelected : [])
    }

    private var empty: some View {
        VStack(spacing: Metrics.md) {
            Text("No plants yet")
                .displayFont(.spec)
                .foregroundStyle(Palette.ink)
            Text("Add a plant by searching the library, or with just a name.")
                .multilineTextAlignment(.center)
                .foregroundStyle(Palette.inkSecondary)
            Button("Add a plant") { adding = true }
                .buttonStyle(PrimaryButtonStyle())
        }
        .frame(maxWidth: .infinity)
        .padding(.top, 60)
    }

    private func load() async {
        guard let kit = model.kit else { return }
        let plants = (try? await kit.plants(includeArchived: showArchived)) ?? []
        let places = (try? await kit.places()) ?? []
        guard !Task.isCancelled else { return }
        self.plants = plants
        self.places = places
        if let room, !places.contains(where: { $0.id == room }) { self.room = nil }
    }
}

/// One plant in the catalogue: its photo, name, room and kind.
struct PlantCard: View {
    let plant: PlantSummary

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Color.clear
                .aspectRatio(1, contentMode: .fit)
                .overlay { PlantPhoto(photoId: plant.coverPhotoId) }
                .clipped()
            Text(plant.name)
                .displayFont(.cardName)
                .foregroundStyle(Palette.ink)
                .padding(.top, 6)
            Text(plant.place)
                .font(.subheadline)
                .foregroundStyle(Palette.inkSecondary)
            if let kind = plant.acceptedName {
                Text(kind).font(.footnote).italic().foregroundStyle(Palette.inkSecondary)
            }
            if plant.archived {
                Label("Archived", systemImage: "archivebox")
                    .font(.footnote)
                    .foregroundStyle(Palette.inkSecondary)
            }
        }
        .accessibilityElement(children: .combine)
        .accessibilityHint("Opens the plant")
    }
}
