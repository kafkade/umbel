import PhotosUI
import SwiftUI
import UmbelKit

/// A plant's photos by month (spec FR-026; mockup "Photos"), with lazy thumbnails. Tap a
/// photo to see it, caption it or delete it.
struct PhotoTimelineView: View {
    @Environment(AppModel.self) private var model
    let plantId: String
    @State private var photos: [PhotoRef] = []
    @State private var item: PhotosPickerItem?
    @State private var shown: PhotoRef?
    @State private var problem: String?

    private let columns = Array(repeating: GridItem(.flexible(), spacing: 6), count: 3)

    var body: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: Metrics.lg) {
                if photos.isEmpty {
                    Text("No photos yet. Add one to see how it grows.")
                        .foregroundStyle(Palette.inkSecondary)
                }
                ForEach(months, id: \.title) { month in
                    VStack(alignment: .leading, spacing: Metrics.sm) {
                        HStack(alignment: .firstTextBaseline) {
                            Text(month.title).displayFont(.heading).foregroundStyle(Palette.ink)
                                .accessibilityAddTraits(.isHeader)
                            Spacer()
                            Text(month.photos.count == 1 ? "1 photo" : "\(month.photos.count) photos")
                                .font(.subheadline).foregroundStyle(Palette.inkSecondary)
                        }
                        LazyVGrid(columns: columns, spacing: 6) {
                            ForEach(month.photos, id: \.id) { photo in
                                Button { shown = photo } label: { Thumb(photo: photo) }
                                    .buttonStyle(.plain)
                            }
                        }
                    }
                }
                Text("Photos stay in umbel's encrypted library. Their location and camera details are removed when you add them.")
                    .font(.footnote)
                    .foregroundStyle(Palette.inkSecondary)
                    .fixedSize(horizontal: false, vertical: true)
                if let problem { Text(problem).font(.footnote).foregroundStyle(Palette.ink) }
            }
            .padding(Metrics.md)
        }
        .background(Palette.ground)
        .navigationTitle("Photos")
        .navigationBarTitleDisplayModeInline()
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                PhotosPicker(selection: $item, matching: .images) { Label("Add a photo", systemImage: "plus") }
            }
        }
        .sheet(item: $shown) { photo in PhotoSheet(photo: photo) }
        .task(id: model.revision) { await load() }
        .task(id: item) { await add() }
    }

    private struct Month { let title: String; let photos: [PhotoRef] }

    private var months: [Month] {
        let sorted = photos.sorted { $0.takenAtMs > $1.takenAtMs }
        var out: [Month] = []
        for photo in sorted {
            let title = Date(timeIntervalSince1970: Double(photo.takenAtMs) / 1000)
                .formatted(.dateTime.month(.wide).year())
            if out.last?.title == title {
                out[out.count - 1] = Month(title: title, photos: out[out.count - 1].photos + [photo])
            } else {
                out.append(Month(title: title, photos: [photo]))
            }
        }
        return out
    }

    private func load() async {
        guard let kit = model.kit else { return }
        let photos = (try? await kit.photos(plantId)) ?? []
        guard !Task.isCancelled else { return }
        self.photos = photos
    }

    private func add() async {
        guard let item, let data = try? await item.loadTransferable(type: Data.self) else { return }
        let id = plantId
        if case .failure(let error) = await model.change({ kit throws(UmbelKitError) in
            try await kit.addPhoto(id, imageData: data)
        }) {
            problem = ErrorText.message(error)
        }
        self.item = nil
    }
}

extension PhotoRef: @retroactive Identifiable {}

/// A square thumbnail with its caption, if any.
private struct Thumb: View {
    let photo: PhotoRef

    var body: some View {
        Color.clear
            .aspectRatio(1, contentMode: .fit)
            .overlay { PlantPhoto(photoId: photo.id) }
            .clipped()
            .overlay(alignment: .bottomLeading) {
                if let caption = photo.caption {
                    Text(caption)
                        .font(.caption)
                        .foregroundStyle(.white)
                        .lineLimit(2)
                        .padding(6)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        // A solid band, so the caption reads on any photo.
                        .background(Color.black.opacity(0.6))
                }
            }
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(label)
            .accessibilityAddTraits(.isButton)
    }

    private var label: String {
        let day = Date(timeIntervalSince1970: Double(photo.takenAtMs) / 1000).formatted(.dateTime.day().month(.wide))
        return [String(localized: "Photo, \(day)"), photo.caption].compactMap { $0 }.joined(separator: ". ")
    }
}

/// One photo, with its caption to edit and a way to delete it.
private struct PhotoSheet: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let photo: PhotoRef
    @State private var caption = ""
    @State private var confirmDelete = false

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: Metrics.md) {
                    PlantPhoto(photoId: photo.id, thumbnail: false)
                        .aspectRatio(CGFloat(max(photo.width, 1)) / CGFloat(max(photo.height, 1)), contentMode: .fit)
                    TextField("Caption", text: $caption, axis: .vertical)
                        .textFieldStyle(.roundedBorder)
                        .accessibilityLabel("Caption")
                    Button("Delete photo", role: .destructive) { confirmDelete = true }
                        .foregroundStyle(Palette.destructive)
                        .tappable()
                }
                .padding(Metrics.md)
            }
            .background(Palette.ground)
            .navigationTitle("Photo")
            .navigationBarTitleDisplayModeInline()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) { Button("Save") { Task { await save() } } }
            }
            .confirmationDialog("Delete this photo?", isPresented: $confirmDelete, titleVisibility: .visible) {
                Button("Delete photo", role: .destructive) { Task { await delete() } }
            } message: {
                Text("This can't be undone.")
            }
        }
        .presentationBackground(Palette.ground)
        .onAppear { caption = photo.caption ?? "" }
    }

    private func save() async {
        let id = photo.id
        let text = caption.trimmingCharacters(in: .whitespacesAndNewlines)
        await model.change { kit throws(UmbelKitError) in try await kit.captionPhoto(id, text.isEmpty ? nil : text) }
        dismiss()
    }

    private func delete() async {
        let id = photo.id
        await model.change { kit throws(UmbelKitError) in try await kit.deletePhoto(id) }
        dismiss()
    }
}
