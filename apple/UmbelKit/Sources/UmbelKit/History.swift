import Foundation

/// The care log, notes and corrections (contracts/core-api.md "Schedule and history").
extension UmbelKit {
    /// A plant's log, newest first.
    public func log(_ plantId: String, before: String? = nil, limit: UInt32 = 100) throws(UmbelKitError) -> [LogEntry] {
        try call { try $0.log(plantId: plantId, before: before, limit: limit) }
    }

    /// A note, with an optional photo that's processed and stored first.
    @discardableResult
    public func addNote(_ plantId: String, text: String, photo: Data? = nil) throws(UmbelKitError) -> Outcome {
        let photoId = try photo.map { data throws(UmbelKitError) in try addPhoto(plantId, imageData: data) }
        let now = clockNow()
        return try call { try $0.addNote(plantId: plantId, text: text, photoId: photoId, now: now) }
    }

    /// Moves a log entry to the day it really happened (`YYYY-MM-DD`), or removes it.
    @discardableResult
    public func correct(_ eventId: String, to day: String?) throws(UmbelKitError) -> Outcome {
        let now = clockNow()
        return try call { try $0.correct(eventId: eventId, on: day, now: now) }
    }
}
