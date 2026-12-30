import SwiftUI
import UmbelKit

#if os(iOS)
import UIKit
typealias PlatformImage = UIImage
#else
import AppKit
typealias PlatformImage = NSImage
#endif

extension Image {
    init(platformImage: PlatformImage) {
        #if os(iOS)
        self.init(uiImage: platformImage)
        #else
        self.init(nsImage: platformImage)
        #endif
    }
}

/// Decoded photos by id and size, kept while the app runs (thumbnails load lazily).
@MainActor
final class PhotoCache {
    static let shared = PhotoCache()
    private var images: [String: PlatformImage] = [:]

    func image(_ id: String, thumbnail: Bool, kit: UmbelKit) async -> PlatformImage? {
        let key = "\(id)-\(thumbnail)"
        if let cached = images[key] { return cached }
        guard let data = try? await kit.photo(id, thumbnail: thumbnail), let image = PlatformImage(data: data) else {
            return nil
        }
        images[key] = image
        return image
    }
}

/// A plant's photo, or the leaf lobe on a tint when it has none. Decorative to VoiceOver:
/// the plant's name says what it is.
struct PlantPhoto: View {
    @Environment(AppModel.self) private var model
    let photoId: String?
    var thumbnail = true
    @State private var image: PlatformImage?

    var body: some View {
        Rectangle()
            .fill(Palette.leafTint)
            .overlay {
                if let image {
                    Image(platformImage: image).resizable().scaledToFill()
                } else {
                    LeafLobe().fill(Palette.leafFill).frame(width: 44, height: 26)
                }
            }
            .clipShape(RoundedRectangle(cornerRadius: Metrics.hairlineCorner))
            .accessibilityHidden(true)
            .task(id: photoId) {
                guard let photoId, let kit = model.kit else { image = nil; return }
                image = await PhotoCache.shared.image(photoId, thumbnail: thumbnail, kit: kit)
            }
    }
}
