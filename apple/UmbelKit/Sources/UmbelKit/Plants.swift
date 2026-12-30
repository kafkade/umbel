import Foundation

/// Plants, rooms, photos, the care library and your own values (contracts/core-api.md
/// "Plants and places").
extension UmbelKit {
    // MARK: Rooms

    public func places() throws(UmbelKitError) -> [Place] {
        try call { try $0.places() }
    }

    @discardableResult
    public func addPlace(_ name: String) throws(UmbelKitError) -> String {
        let now = clockNow()
        return try call { try $0.addPlace(name: name, now: now) }
    }

    public func renamePlace(_ id: String, to name: String) throws(UmbelKitError) {
        let now = clockNow()
        try call { try $0.renamePlace(id: id, name: name, now: now) }
    }

    public func reorderPlaces(_ ids: [String]) throws(UmbelKitError) {
        let now = clockNow()
        try call { try $0.reorderPlaces(ids: ids, now: now) }
    }

    public func removePlace(_ id: String) throws(UmbelKitError) {
        try call { try $0.removePlace(id: id) }
    }

    // MARK: Plants

    public func plants(includeArchived: Bool = false) throws(UmbelKitError) -> [PlantSummary] {
        try call { try $0.plants(includeArchived: includeArchived) }
    }

    public func plant(_ id: String) throws(UmbelKitError) -> PlantSummary {
        try call { try $0.plant(id: id) }
    }

    /// Adds a plant; only the name is required. A photo, if given, is processed first, so
    /// nothing but the cleaned image reaches the library (spec FR-004).
    @discardableResult
    public func addPlant(name: String, placeId: String? = nil, speciesId: String? = nil,
                         notes: String? = nil, photo: Data? = nil) throws(UmbelKitError) -> String {
        let processed = try photo.map { data throws(UmbelKitError) in try PhotoImport.process(data) }
        let now = clockNow()
        let id = try call {
            try $0.addPlant(name: name, placeId: placeId, speciesId: speciesId, notes: notes, now: now)
        }
        if let processed {
            _ = try call { try $0.addPhoto(plantId: id, photo: processed.record(caption: nil), now: now) }
        }
        return id
    }

    public func updatePlant(_ id: String, changes: PlantChanges, lightChanged: Bool) throws(UmbelKitError) {
        let now = clockNow()
        try call { try $0.updatePlant(id: id, changes: changes, lightChanged: lightChanged, now: now) }
    }

    public func archivePlant(_ id: String) throws(UmbelKitError) {
        let now = clockNow()
        try call { try $0.archivePlant(id: id, now: now) }
    }

    public func restorePlant(_ id: String) throws(UmbelKitError) {
        let now = clockNow()
        try call { try $0.restorePlant(id: id, now: now) }
    }

    public func deletePlant(_ id: String) throws(UmbelKitError) {
        try call { try $0.deletePlant(id: id) }
    }

    // MARK: The care library

    public func searchLibrary(_ text: String, limit: UInt32 = 20) throws(UmbelKitError) -> [LibraryMatch] {
        try call { try $0.searchLibrary(text: text, limit: limit) }
    }

    public func libraryEntry(_ speciesId: String) throws(UmbelKitError) -> LibraryEntry {
        try call { try $0.libraryEntry(speciesId: speciesId) }
    }

    // MARK: Your values

    public func careValues(_ plantId: String) throws(UmbelKitError) -> CareValues {
        try call { try $0.careValues(plantId: plantId) }
    }

    public func setLightGroup(_ plantId: String, _ group: LightGroup?) throws(UmbelKitError) {
        let now = clockNow()
        try call { try $0.setLightGroup(plantId: plantId, group: group, now: now) }
    }

    public func setDrynessTarget(_ plantId: String, _ target: DrynessTarget?) throws(UmbelKitError) {
        let now = clockNow()
        try call { try $0.setDrynessTarget(plantId: plantId, target: target, now: now) }
    }

    // MARK: Photos

    /// Adds a photo: processed here (resized, re-encoded, every metadata block removed)
    /// before it reaches the library.
    @discardableResult
    public func addPhoto(_ plantId: String, imageData: Data, caption: String? = nil) throws(UmbelKitError) -> String {
        let processed = try PhotoImport.process(imageData)
        let now = clockNow()
        return try call { try $0.addPhoto(plantId: plantId, photo: processed.record(caption: caption), now: now) }
    }

    public func photos(_ plantId: String) throws(UmbelKitError) -> [PhotoRef] {
        try call { try $0.photos(plantId: plantId) }
    }

    public func photo(_ id: String, thumbnail: Bool) throws(UmbelKitError) -> Data {
        try call { try $0.photo(id: id, thumbnail: thumbnail) }
    }

    public func captionPhoto(_ id: String, _ text: String?) throws(UmbelKitError) {
        let now = clockNow()
        try call { try $0.captionPhoto(id: id, text: text, now: now) }
    }

    public func deletePhoto(_ id: String) throws(UmbelKitError) {
        try call { try $0.deletePhoto(id: id) }
    }
}
