import Foundation
import ImageIO
import UniformTypeIdentifiers

/// The photo pipeline (research R6, spec FR-004): decode, turn upright, downscale to at most
/// 2,048 px, re-encode as HEIC at quality 0.7 from the pixels alone, and make a 256-px
/// thumbnail. Only the pixels are written, so no metadata block (EXIF, GPS, TIFF, IPTC, XMP,
/// maker notes) can come along. The capture time is read first, then discarded.
enum PhotoImport {
    static let imageMaxPixels = 2_048
    static let thumbMaxPixels = 256
    static let quality = 0.7

    struct Processed: Sendable {
        let image: Data
        let thumb: Data
        let width: UInt32
        let height: UInt32
        let takenAt: Date
        let timeZone: String

        func record(caption: String?) -> NewPhoto {
            NewPhoto(image: image, thumb: thumb, width: width, height: height,
                     takenAtMs: Int64((takenAt.timeIntervalSince1970 * 1000).rounded()),
                     tz: timeZone, caption: caption)
        }
    }

    static func process(_ data: Data, now: Date = Date(), timeZone: TimeZone = .current) throws(UmbelKitError) -> Processed {
        guard let source = CGImageSourceCreateWithData(data as CFData, [kCGImageSourceShouldCache: false] as CFDictionary),
              CGImageSourceGetCount(source) > 0
        else { throw .library(.Invalid(field: "Photo.image")) }

        let properties = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any] ?? [:]
        let takenAt = captureDate(properties, timeZone: timeZone) ?? now

        guard let image = upright(source, maxPixels: imageMaxPixels),
              let thumb = upright(source, maxPixels: thumbMaxPixels),
              let imageData = encode(image), let thumbData = encode(thumb)
        else { throw .library(.Invalid(field: "Photo.image")) }

        return Processed(image: imageData, thumb: thumbData,
                         width: UInt32(image.width), height: UInt32(image.height),
                         takenAt: takenAt, timeZone: timeZone.identifier)
    }

    /// The image turned upright and no larger than `maxPixels` on its long side.
    private static func upright(_ source: CGImageSource, maxPixels: Int) -> CGImage? {
        let options: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceThumbnailMaxPixelSize: maxPixels,
            kCGImageSourceShouldCacheImmediately: true,
        ]
        return CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary)
    }

    /// Pixels only: HEIC where the system can write it, JPEG otherwise; no properties but
    /// the compression quality.
    private static func encode(_ image: CGImage) -> Data? {
        for type in [UTType.heic, UTType.jpeg] {
            let data = NSMutableData()
            guard let destination = CGImageDestinationCreateWithData(data, type.identifier as CFString, 1, nil) else {
                continue
            }
            let options: [CFString: Any] = [kCGImageDestinationLossyCompressionQuality: quality]
            CGImageDestinationAddImage(destination, image, options as CFDictionary)
            if CGImageDestinationFinalize(destination) { return data as Data }
        }
        return nil
    }

    /// The camera's capture time, in its recorded offset when there is one.
    private static func captureDate(_ properties: [CFString: Any], timeZone: TimeZone) -> Date? {
        guard let exif = properties[kCGImagePropertyExifDictionary] as? [CFString: Any],
              let text = exif[kCGImagePropertyExifDateTimeOriginal] as? String
        else { return nil }
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.calendar = Calendar(identifier: .gregorian)
        if let offset = exif[kCGImagePropertyExifOffsetTimeOriginal] as? String {
            formatter.dateFormat = "yyyy:MM:dd HH:mm:ssxxx"
            if let date = formatter.date(from: text + offset) { return date }
        }
        formatter.dateFormat = "yyyy:MM:dd HH:mm:ss"
        formatter.timeZone = timeZone
        return formatter.date(from: text)
    }
}
