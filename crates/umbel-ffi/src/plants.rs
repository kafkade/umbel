//! Plants, rooms, photos, the care library and the person's own values
//! (contracts/core-api.md "Plants and places").

use std::path::Path;

use umbel_core::Id;
use umbel_core::lookup::{Origin as CoreOrigin, rank};
use umbel_core::model;
use umbel_store::care_library::{CareLibrary, EntryDetails};
use umbel_store::photos::NewPhoto as StoreNewPhoto;
use umbel_store::plants::{NewPlant, PlantChanges as StoreChanges, PlantRow};

use crate::error::{UmbelError, guard, invalid};
use crate::library::{Now, UmbelLibrary};

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Place {
    pub id: String,
    pub name: String,
    /// Plants in the room, archived ones included.
    pub plants: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PlantSummary {
    pub id: String,
    pub name: String,
    pub place_id: String,
    pub place: String,
    pub species_id: Option<String>,
    /// The kind's accepted name from the care library, when it has one.
    pub accepted_name: Option<String>,
    pub cover_photo_id: Option<String>,
    pub notes: Option<String>,
    pub archived: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum LightGroup {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum DrynessTarget {
    Top,
    Half,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Origin {
    Yours,
    Library,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Toxicity {
    /// `cat`, `dog` or `human`.
    pub animal: String,
    /// `toxic`, `non_toxic` or `unknown`; unknown is never shown as safe.
    pub status: String,
    pub part: Option<String>,
    pub effects: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Source {
    pub field: String,
    pub citation: String,
    pub url: Option<String>,
    pub evidence: Option<String>,
    pub reviewed_on: Option<String>,
}

/// A kind of plant offered for a search: its accepted name and the name that matched.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct LibraryMatch {
    pub species_id: String,
    pub accepted_name: String,
    pub matched_name: String,
    /// `accepted`, `synonym`, `common` or `trade`.
    pub matched_kind: String,
    pub common_names: Vec<String>,
    pub toxicity: Vec<Toxicity>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct LibraryEntry {
    pub species_id: String,
    pub accepted_name: String,
    pub common_names: Vec<String>,
    pub humidity_note: Option<String>,
    pub toxicity: Vec<Toxicity>,
    pub sources: Vec<Source>,
}

/// The care values in use for a plant, each marked yours or the library's (spec FR-029).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CareValues {
    /// The entry they come from: the plant's kind, or `general`.
    pub species_id: String,
    pub light_group: LightGroup,
    pub light_origin: Origin,
    pub dryness_target: DrynessTarget,
    pub dryness_origin: Origin,
    pub first_check_min: u32,
    pub first_check_max: u32,
    pub recheck_min: u32,
    pub recheck_max: u32,
    pub min_days: u32,
    pub max_days: u32,
    pub pinned_days: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, uniffi::Record)]
pub struct PlantChanges {
    pub name: Option<String>,
    pub place_id: Option<String>,
    pub species_id: Option<String>,
    pub clear_species: bool,
    pub notes: Option<String>,
    pub clear_notes: bool,
}

/// A photo the app has processed: re-encoded, no metadata (spec FR-004).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct NewPhoto {
    pub image: Vec<u8>,
    pub thumb: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub taken_at_ms: i64,
    pub tz: String,
    pub caption: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PhotoRef {
    pub id: String,
    pub taken_at_ms: i64,
    pub tz: String,
    pub width: u32,
    pub height: u32,
    pub caption: Option<String>,
}

fn id(text: &str, field: &str) -> Result<Id, UmbelError> {
    text.parse().map_err(|_| invalid(field))
}

impl From<model::LightGroup> for LightGroup {
    fn from(value: model::LightGroup) -> Self {
        match value {
            model::LightGroup::Low => LightGroup::Low,
            model::LightGroup::Medium => LightGroup::Medium,
            model::LightGroup::High => LightGroup::High,
        }
    }
}

impl From<LightGroup> for model::LightGroup {
    fn from(value: LightGroup) -> Self {
        match value {
            LightGroup::Low => model::LightGroup::Low,
            LightGroup::Medium => model::LightGroup::Medium,
            LightGroup::High => model::LightGroup::High,
        }
    }
}

impl From<model::DrynessTarget> for DrynessTarget {
    fn from(value: model::DrynessTarget) -> Self {
        match value {
            model::DrynessTarget::Top => DrynessTarget::Top,
            model::DrynessTarget::Half => DrynessTarget::Half,
            model::DrynessTarget::Full => DrynessTarget::Full,
        }
    }
}

impl From<DrynessTarget> for model::DrynessTarget {
    fn from(value: DrynessTarget) -> Self {
        match value {
            DrynessTarget::Top => model::DrynessTarget::Top,
            DrynessTarget::Half => model::DrynessTarget::Half,
            DrynessTarget::Full => model::DrynessTarget::Full,
        }
    }
}

impl From<CoreOrigin> for Origin {
    fn from(value: CoreOrigin) -> Self {
        match value {
            CoreOrigin::Yours => Origin::Yours,
            CoreOrigin::Library => Origin::Library,
        }
    }
}

fn toxicity(details: &EntryDetails) -> Vec<Toxicity> {
    details
        .toxicity
        .iter()
        .map(|t| Toxicity {
            animal: t.animal.clone(),
            status: t.status.clone(),
            part: t.part.clone(),
            effects: t.effects.clone(),
        })
        .collect()
}

impl UmbelLibrary {
    pub(crate) fn summary(&self, row: PlantRow) -> PlantSummary {
        let accepted_name = row.species_id.as_deref().and_then(|species| {
            let care = self.care.lock().ok()?;
            care.as_ref()?
                .entry(species)
                .ok()?
                .map(|d| d.entry.accepted_name)
        });
        PlantSummary {
            id: row.id.to_string(),
            name: row.name,
            place_id: row.place_id.to_string(),
            place: row.place_name,
            species_id: row.species_id,
            accepted_name,
            cover_photo_id: row.cover_photo_id.map(|i| i.to_string()),
            notes: row.notes,
            archived: row.archived,
        }
    }

    pub(crate) fn with_care<T>(
        &self,
        body: impl FnOnce(&CareLibrary) -> Result<T, UmbelError>,
    ) -> Result<T, UmbelError> {
        let care = self.care.lock().map_err(|_| UmbelError::Internal {
            what: "care library lock".into(),
        })?;
        let care = care.as_ref().ok_or(UmbelError::Internal {
            what: "care library not attached".into(),
        })?;
        body(care)
    }
}

#[uniffi::export]
impl UmbelLibrary {
    /// Opens the bundled, read-only care library at `path`.
    pub fn attach_care_library(&self, path: String) -> Result<(), UmbelError> {
        guard(|| {
            let care = CareLibrary::open(Path::new(&path))?;
            *self.care.lock().map_err(|_| UmbelError::Internal {
                what: "care library lock".into(),
            })? = Some(care);
            Ok(())
        })
    }

    // MARK: rooms

    pub fn places(&self) -> Result<Vec<Place>, UmbelError> {
        guard(|| {
            Ok(self
                .lock()?
                .places()?
                .into_iter()
                .map(|p| Place {
                    id: p.id.to_string(),
                    name: p.name,
                    plants: p.plants,
                })
                .collect())
        })
    }

    pub fn add_place(&self, name: String, now: Now) -> Result<String, UmbelError> {
        guard(|| Ok(self.lock()?.add_place(&name, &now.store()?)?.to_string()))
    }

    pub fn rename_place(&self, id_: String, name: String, now: Now) -> Result<(), UmbelError> {
        guard(|| {
            Ok(self
                .lock()?
                .rename_place(id(&id_, "Place.id")?, &name, &now.store()?)?)
        })
    }

    pub fn reorder_places(&self, ids: Vec<String>, now: Now) -> Result<(), UmbelError> {
        guard(|| {
            let ids = ids
                .iter()
                .map(|i| id(i, "Place.id"))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(self.lock()?.reorder_places(&ids, &now.store()?)?)
        })
    }

    pub fn remove_place(&self, id_: String) -> Result<(), UmbelError> {
        guard(|| Ok(self.lock()?.remove_place(id(&id_, "Place.id")?)?))
    }

    // MARK: plants

    pub fn plants(&self, include_archived: bool) -> Result<Vec<PlantSummary>, UmbelError> {
        guard(|| {
            let rows = self.lock()?.plants(include_archived)?;
            Ok(rows.into_iter().map(|r| self.summary(r)).collect())
        })
    }

    pub fn plant(&self, id_: String) -> Result<PlantSummary, UmbelError> {
        guard(|| {
            let row = self.lock()?.plant(id(&id_, "Plant.id")?)?;
            Ok(self.summary(row))
        })
    }

    /// Adds a plant; only the name is required. Without a room it goes to the first room,
    /// or to a new "Home" when there are none.
    pub fn add_plant(
        &self,
        name: String,
        place_id: Option<String>,
        species_id: Option<String>,
        notes: Option<String>,
        now: Now,
    ) -> Result<String, UmbelError> {
        guard(|| {
            let place_id = place_id
                .as_deref()
                .map(|p| id(p, "Plant.place_id"))
                .transpose()?;
            if let Some(species) = species_id.as_deref() {
                let known = self.with_care(|care| Ok(care.entry(species)?.is_some()))?;
                if !known {
                    return Err(invalid("Plant.species_id"));
                }
            }
            let new = NewPlant {
                name,
                place_id,
                species_id,
                notes,
            };
            Ok(self.lock()?.add_plant(new, &now.store()?)?.to_string())
        })
    }

    /// Changes a plant; moving it with `light_changed` records a `moved` change.
    pub fn update_plant(
        &self,
        id_: String,
        changes: PlantChanges,
        light_changed: bool,
        now: Now,
    ) -> Result<(), UmbelError> {
        guard(|| {
            let species_id = if changes.clear_species {
                Some(None)
            } else {
                changes.species_id.map(Some)
            };
            if let Some(Some(species)) = species_id.as_ref() {
                let known = self.with_care(|care| Ok(care.entry(species)?.is_some()))?;
                if !known {
                    return Err(invalid("Plant.species_id"));
                }
            }
            let store = StoreChanges {
                name: changes.name,
                place_id: changes
                    .place_id
                    .as_deref()
                    .map(|p| id(p, "Plant.place_id"))
                    .transpose()?,
                species_id,
                notes: if changes.clear_notes {
                    Some(None)
                } else {
                    changes.notes.map(Some)
                },
            };
            Ok(self.lock()?.update_plant(
                id(&id_, "Plant.id")?,
                store,
                light_changed,
                &now.store()?,
            )?)
        })
    }

    pub fn archive_plant(&self, id_: String, now: Now) -> Result<(), UmbelError> {
        guard(|| {
            Ok(self
                .lock()?
                .archive_plant(id(&id_, "Plant.id")?, &now.store()?)?)
        })
    }

    pub fn restore_plant(&self, id_: String, now: Now) -> Result<(), UmbelError> {
        guard(|| {
            Ok(self
                .lock()?
                .restore_plant(id(&id_, "Plant.id")?, &now.store()?)?)
        })
    }

    pub fn delete_plant(&self, id_: String) -> Result<(), UmbelError> {
        guard(|| Ok(self.lock()?.delete_plant(id(&id_, "Plant.id")?)?))
    }

    // MARK: the care library

    /// Every kind matching `text`, closest first; the person chooses (spec FR-027).
    pub fn search_library(
        &self,
        text: String,
        limit: u32,
    ) -> Result<Vec<LibraryMatch>, UmbelError> {
        guard(|| {
            self.with_care(|care| {
                let candidates = care.candidates(&text)?;
                rank(&text, &candidates, limit as usize)
                    .into_iter()
                    .map(|m| {
                        let details = care.entry(&m.species_id)?.ok_or(UmbelError::NotFound)?;
                        Ok(LibraryMatch {
                            species_id: m.species_id,
                            accepted_name: m.accepted_name,
                            matched_name: m.matched_name,
                            matched_kind: m.matched_kind,
                            common_names: details.common_names.clone(),
                            toxicity: toxicity(&details),
                        })
                    })
                    .collect()
            })
        })
    }

    pub fn library_entry(&self, species_id: String) -> Result<LibraryEntry, UmbelError> {
        guard(|| {
            self.with_care(|care| {
                let details = care.entry(&species_id)?.ok_or(UmbelError::NotFound)?;
                Ok(LibraryEntry {
                    species_id: details.entry.species_id.clone(),
                    accepted_name: details.entry.accepted_name.clone(),
                    common_names: details.common_names.clone(),
                    humidity_note: details.humidity_note.clone(),
                    toxicity: toxicity(&details),
                    sources: details
                        .sources
                        .iter()
                        .map(|s| Source {
                            field: s.field.clone(),
                            citation: s.citation.clone(),
                            url: s.url.clone(),
                            evidence: s.evidence.clone(),
                            reviewed_on: s.reviewed_on.clone(),
                        })
                        .collect(),
                })
            })
        })
    }

    // MARK: your values

    pub fn care_values(&self, plant_id: String) -> Result<CareValues, UmbelError> {
        guard(|| {
            let plant = id(&plant_id, "Plant.id")?;
            let library = self.lock()?;
            self.with_care(|care| {
                let (entry, values) = library.care_values(plant, care)?;
                Ok(CareValues {
                    species_id: entry.species_id,
                    light_group: values.light_group.value.into(),
                    light_origin: values.light_group.origin.into(),
                    dryness_target: values.dryness_target.value.into(),
                    dryness_origin: values.dryness_target.origin.into(),
                    first_check_min: entry.first_check_min,
                    first_check_max: entry.first_check_max,
                    recheck_min: entry.recheck_min,
                    recheck_max: entry.recheck_max,
                    min_days: entry.min_days,
                    max_days: entry.max_days,
                    pinned_days: values.pinned_days.map(|v| v.value),
                })
            })
        })
    }

    /// Sets your light group for a plant; `None` returns to the library's.
    pub fn set_light_group(
        &self,
        plant_id: String,
        group: Option<LightGroup>,
        now: Now,
    ) -> Result<(), UmbelError> {
        guard(|| {
            Ok(self.lock()?.set_light_group(
                id(&plant_id, "Plant.id")?,
                group.map(Into::into),
                &now.store()?,
            )?)
        })
    }

    /// Sets how far the soil dries before watering; `None` returns to the library's.
    pub fn set_dryness_target(
        &self,
        plant_id: String,
        target: Option<DrynessTarget>,
        now: Now,
    ) -> Result<(), UmbelError> {
        guard(|| {
            Ok(self.lock()?.set_dryness_target(
                id(&plant_id, "Plant.id")?,
                target.map(Into::into),
                &now.store()?,
            )?)
        })
    }

    // MARK: photos

    pub fn add_photo(
        &self,
        plant_id: String,
        photo: NewPhoto,
        now: Now,
    ) -> Result<String, UmbelError> {
        guard(|| {
            let new = StoreNewPhoto {
                image: photo.image,
                thumb: photo.thumb,
                width: photo.width,
                height: photo.height,
                taken_at: photo.taken_at_ms,
                tz: photo.tz,
                caption: photo.caption,
            };
            Ok(self
                .lock()?
                .add_photo(id(&plant_id, "Plant.id")?, new, &now.store()?)?
                .to_string())
        })
    }

    pub fn photos(&self, plant_id: String) -> Result<Vec<PhotoRef>, UmbelError> {
        guard(|| {
            Ok(self
                .lock()?
                .photos(id(&plant_id, "Plant.id")?)?
                .into_iter()
                .map(|p| PhotoRef {
                    id: p.id.to_string(),
                    taken_at_ms: p.taken_at,
                    tz: p.tz,
                    width: p.width,
                    height: p.height,
                    caption: p.caption,
                })
                .collect())
        })
    }

    /// A photo's bytes: its thumbnail, or the full image.
    pub fn photo(&self, id_: String, thumbnail: bool) -> Result<Vec<u8>, UmbelError> {
        guard(|| Ok(self.lock()?.photo_bytes(id(&id_, "Photo.id")?, thumbnail)?))
    }

    pub fn caption_photo(
        &self,
        id_: String,
        text: Option<String>,
        now: Now,
    ) -> Result<(), UmbelError> {
        guard(|| {
            Ok(self
                .lock()?
                .caption_photo(id(&id_, "Photo.id")?, text.as_deref(), &now.store()?)?)
        })
    }

    pub fn delete_photo(&self, id_: String) -> Result<(), UmbelError> {
        guard(|| Ok(self.lock()?.delete_photo(id(&id_, "Photo.id")?)?))
    }
}
