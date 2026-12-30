import CoreGraphics
import Foundation
import ImageIO
import Testing
import UniformTypeIdentifiers
@testable import UmbelKit

/// The stored photo keeps no metadata and stays small (tasks T033, spec FR-004).
struct PhotoTests {
    /// A 3,000 × 2,000 JPEG with a GPS position, a camera, a capture time and XMP.
    static func cameraPhoto() throws -> Data {
        let context = try #require(CGContext(data: nil, width: 3_000, height: 2_000, bitsPerComponent: 8,
                                             bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!,
                                             bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue))
        context.setFillColor(red: 0.56, green: 0.71, blue: 0.45, alpha: 1)
        context.fill(CGRect(x: 0, y: 0, width: 3_000, height: 2_000))
        let image = try #require(context.makeImage())
        let data = NSMutableData()
        let destination = try #require(CGImageDestinationCreateWithData(data, UTType.jpeg.identifier as CFString, 1, nil))
        let properties: [CFString: Any] = [
            kCGImagePropertyGPSDictionary: [kCGImagePropertyGPSLatitude: 51.5, kCGImagePropertyGPSLatitudeRef: "N",
                                            kCGImagePropertyGPSLongitude: 0.12, kCGImagePropertyGPSLongitudeRef: "W"],
            kCGImagePropertyExifDictionary: [kCGImagePropertyExifDateTimeOriginal: "2026:12:20 10:30:00",
                                             kCGImagePropertyExifOffsetTimeOriginal: "+00:00",
                                             kCGImagePropertyExifLensModel: "Test lens"],
            kCGImagePropertyTIFFDictionary: [kCGImagePropertyTIFFMake: "Test camera", kCGImagePropertyTIFFModel: "One"],
            kCGImagePropertyIPTCDictionary: [kCGImagePropertyIPTCByline: "Someone"],
        ]
        CGImageDestinationAddImage(destination, image, properties as CFDictionary)
        #expect(CGImageDestinationFinalize(destination))
        return data as Data
    }

    /// What the encoder itself writes about the pixels (size, tiling, orientation, colour):
    /// nothing about the photo, the camera or the person.
    static let structural: Set<String> = [
        "PixelXDimension", "PixelYDimension", "ColorSpace", "Orientation", "XResolution", "YResolution",
        "ResolutionUnit", "TileWidth", "TileLength",
    ]

    /// Metadata blocks holding anything beyond `structural`.
    static func metadataKeys(_ data: Data) throws -> [String] {
        let source = try #require(CGImageSourceCreateWithData(data as CFData, nil))
        let properties = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any] ?? [:]
        let blocks = [kCGImagePropertyGPSDictionary, kCGImagePropertyExifDictionary, kCGImagePropertyTIFFDictionary,
                      kCGImagePropertyIPTCDictionary, kCGImagePropertyMakerAppleDictionary]
        var found = blocks.filter { key in
            guard let block = properties[key] as? [CFString: Any] else { return false }
            // Image I/O always reports the encoder's own pixel description; anything else is metadata.
            return !Set(block.keys.map { $0 as String }).subtracting(structural).isEmpty
        }.map { $0 as String }
        if let xmp = CGImageSourceCopyMetadataAtIndex(source, 0, nil),
           let tags = CGImageMetadataCopyTags(xmp) as? [CGImageMetadataTag],
           tags.contains(where: { !structural.contains((CGImageMetadataTagCopyName($0) as String?) ?? "") }) {
            found.append("XMP")
        }
        return found
    }

    @Test func storedPhotosHaveNoMetadataAndAreSmall() throws {
        let original = try Self.cameraPhoto()
        #expect(try Self.metadataKeys(original).contains("{GPS}"), "the test photo does carry metadata")

        let processed = try PhotoImport.process(original, timeZone: TimeZone(identifier: "Europe/London")!)
        #expect(try Self.metadataKeys(processed.image) == [])
        #expect(try Self.metadataKeys(processed.thumb) == [])
        #expect(max(processed.width, processed.height) <= 2_048)
        #expect(processed.width == 2_048 && processed.height == 1_365)

        let thumb = try #require(CGImageSourceCreateWithData(processed.thumb as CFData, nil))
        let size = CGImageSourceCopyPropertiesAtIndex(thumb, 0, nil) as? [CFString: Any] ?? [:]
        let thumbLongSide = max(size[kCGImagePropertyPixelWidth] as? Int ?? 0, size[kCGImagePropertyPixelHeight] as? Int ?? 0)
        #expect(thumbLongSide == 256)

        // None of the original's identifying values survives, in any form.
        for value in ["51.5", "Test lens", "Test camera", "Someone", "2026:12:20"] {
            #expect(processed.image.range(of: Data(value.utf8)) == nil, "\(value)")
        }
        // The capture time is kept as the photo's date, nothing else.
        #expect(processed.takenAt == ISO8601DateFormatter().date(from: "2026-12-20T10:30:00Z"))
    }

    @Test func notAnImageIsRefused() {
        #expect(throws: UmbelKitError.library(.Invalid(field: "Photo.image"))) {
            try PhotoImport.process(Data("not an image".utf8))
        }
    }
}
