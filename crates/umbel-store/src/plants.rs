//! Places and plants (spec FR-001 to FR-003; data-model.md "place", "plant").

use rusqlite::{OptionalExtension, Transaction, params};
use umbel_core::model::{CarePlan, ChangeWhat, EventKind, LightGroup, Mode, Payload, Place, Plant};
use umbel_core::{Id, LocalDate};

use crate::error::{Error, Result};
use crate::library::{Library, Now};

/// A room with its number of plants, archived ones included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaceRow {
    pub id: Id,
    pub name: String,
    pub sort: i64,
    pub plants: i64,
}

/// A plant as lists and its page show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlantRow {
    pub id: Id,
    pub name: String,
    pub place_id: Id,
    pub place_name: String,
    pub species_id: Option<String>,
    pub cover_photo_id: Option<Id>,
    pub light_group: Option<LightGroup>,
    pub notes: Option<String>,
    pub archived: bool,
}

/// A new plant: only the name is required (spec FR-001).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewPlant {
    pub name: String,
    pub place_id: Option<Id>,
    pub species_id: Option<String>,
    pub notes: Option<String>,
}

/// Changes to a plant; `None` leaves a field as it is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlantChanges {
    pub name: Option<String>,
    pub place_id: Option<Id>,
    /// `Some(None)` clears the kind.
    pub species_id: Option<Option<String>>,
    /// `Some(None)` clears the notes.
    pub notes: Option<Option<String>>,
}

fn id_of(bytes: Vec<u8>) -> rusqlite::Result<Id> {
    Id::from_slice(&bytes).ok_or(rusqlite::Error::InvalidColumnType(
        0,
        "id".into(),
        rusqlite::types::Type::Blob,
    ))
}

pub(crate) fn today(now: &Now) -> Result<LocalDate> {
    LocalDate::at(now.utc_ms, &now.tz).map_err(|_| Error::Invalid("Now.tz"))
}

const PLANT_SELECT: &str =
    "SELECT p.id, p.name, p.place_id, pl.name, p.species_id, p.cover_photo_id,
            p.light_group, p.notes, p.archived_at IS NOT NULL
     FROM plant p JOIN place pl ON pl.id = p.place_id";

fn plant_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PlantRow> {
    Ok(PlantRow {
        id: id_of(row.get(0)?)?,
        name: row.get(1)?,
        place_id: id_of(row.get(2)?)?,
        place_name: row.get(3)?,
        species_id: row.get(4)?,
        cover_photo_id: row.get::<_, Option<Vec<u8>>>(5)?.map(id_of).transpose()?,
        light_group: row
            .get::<_, Option<String>>(6)?
            .and_then(|t| LightGroup::parse(&t)),
        notes: row.get(7)?,
        archived: row.get(8)?,
    })
}

impl Library {
    /// Rooms in the person's order.
    pub fn places(&self) -> Result<Vec<PlaceRow>> {
        let mut statement = self.conn().prepare_cached(
            "SELECT pl.id, pl.name, pl.sort, (SELECT count(*) FROM plant p WHERE p.place_id = pl.id)
             FROM place pl WHERE pl.archived_at IS NULL ORDER BY pl.sort, pl.name",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(PlaceRow {
                id: id_of(row.get(0)?)?,
                name: row.get(1)?,
                sort: row.get(2)?,
                plants: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn add_place(&mut self, name: &str, now: &Now) -> Result<Id> {
        let name = Place::name(name)?;
        let id = self.new_id(now)?;
        let hlc = self.tick(now);
        let me = self.me();
        self.write(|tx| {
            insert_place(tx, id, &name, me, hlc.raw() as i64)?;
            Ok(id)
        })
    }

    pub fn rename_place(&mut self, id: Id, name: &str, now: &Now) -> Result<()> {
        let name = Place::name(name)?;
        let hlc = self.tick(now);
        self.write(|tx| {
            let changed = tx
                .execute(
                    "UPDATE place SET name = ?2, hlc = ?3 WHERE id = ?1",
                    params![id.as_bytes(), name, hlc.raw() as i64],
                )
                .map_err(name_taken)?;
            if changed == 0 {
                return Err(Error::NotFound);
            }
            Ok(())
        })
    }

    /// Puts the rooms in the order of `ids`, which must name every room once.
    pub fn reorder_places(&mut self, ids: &[Id], now: &Now) -> Result<()> {
        let current: Vec<Id> = self.places()?.into_iter().map(|p| p.id).collect();
        let mut wanted = ids.to_vec();
        wanted.sort();
        let mut known = current.clone();
        known.sort();
        if wanted != known {
            return Err(Error::Invalid("Place.sort"));
        }
        let hlc = self.tick(now);
        self.write(|tx| {
            for (sort, id) in ids.iter().enumerate() {
                tx.execute(
                    "UPDATE place SET sort = ?2, hlc = ?3 WHERE id = ?1",
                    params![id.as_bytes(), sort as i64, hlc.raw() as i64],
                )?;
            }
            Ok(())
        })
    }

    /// Removes a room. Refused while any plant, archived or not, is in it (FR-003).
    pub fn remove_place(&mut self, id: Id) -> Result<()> {
        self.write(|tx| {
            let plants: i64 = tx.query_row(
                "SELECT count(*) FROM plant WHERE place_id = ?1",
                [id.as_bytes()],
                |row| row.get(0),
            )?;
            if plants > 0 {
                return Err(Error::PlaceNotEmpty);
            }
            if tx.execute("DELETE FROM place WHERE id = ?1", [id.as_bytes()])? == 0 {
                return Err(Error::NotFound);
            }
            Ok(())
        })
    }

    /// Plants by name; archived ones only when asked.
    pub fn plants(&self, include_archived: bool) -> Result<Vec<PlantRow>> {
        let sql = format!(
            "{PLANT_SELECT} WHERE ?1 OR p.archived_at IS NULL ORDER BY p.name COLLATE NOCASE, p.id"
        );
        let mut statement = self.conn().prepare_cached(&sql)?;
        let rows = statement.query_map([include_archived], plant_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn plant(&self, id: Id) -> Result<PlantRow> {
        let sql = format!("{PLANT_SELECT} WHERE p.id = ?1");
        self.conn()
            .query_row(&sql, [id.as_bytes()], plant_row)
            .optional()?
            .ok_or(Error::NotFound)
    }

    /// Adds a plant with its default plans. Without a room it goes to the first room, or to
    /// a new room "Home" when there are none, in the same transaction (spec US1.1).
    pub fn add_plant(&mut self, new: NewPlant, now: &Now) -> Result<Id> {
        let name = Plant::name(&new.name)?;
        let notes = Plant::notes(new.notes.as_deref());
        let species = new.species_id.filter(|s| !s.trim().is_empty());
        let today = today(now)?;
        let id = self.new_id(now)?;
        let home = self.new_id(now)?;
        let plans = [self.new_id(now)?, self.new_id(now)?, self.new_id(now)?];
        let hlc = self.tick(now).raw() as i64;
        let me = self.me();
        self.write(|tx| {
            let place = match new.place_id {
                Some(place) => {
                    let found: Option<i64> = tx
                        .query_row(
                            "SELECT 1 FROM place WHERE id = ?1 AND archived_at IS NULL",
                            [place.as_bytes()],
                            |row| row.get(0),
                        )
                        .optional()?;
                    found.ok_or(Error::Invalid("Plant.place_id"))?;
                    place
                }
                None => first_place(tx)?.map_or_else(
                    || {
                        insert_place(tx, home, Place::DEFAULT_NAME, me, hlc)?;
                        Ok::<_, Error>(home)
                    },
                    Ok,
                )?,
            };
            tx.execute(
                "INSERT INTO plant (id, name, place_id, species_id, notes, created_by, hlc)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    id.as_bytes(),
                    name,
                    place.as_bytes(),
                    species,
                    notes,
                    me.as_bytes(),
                    hlc
                ],
            )?;
            for (plan, (task, mode, days, active)) in plans.iter().zip(CarePlan::defaults()) {
                tx.execute(
                    "INSERT INTO care_plan (id, plant_id, task, mode, pinned_days, seasonal, active,
                         started_on, created_by, hlc)
                     VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?7, ?8, ?9)",
                    params![
                        plan.as_bytes(),
                        id.as_bytes(),
                        task.as_str(),
                        mode_text(mode),
                        days,
                        active,
                        today.to_string(),
                        me.as_bytes(),
                        hlc
                    ],
                )?;
            }
            Ok(id)
        })
    }

    /// Changes a plant. Moving it to another room with `light_changed` also records a
    /// `moved` change, which brings its checks sooner (spec FR-002, FR-019).
    pub fn update_plant(
        &mut self,
        id: Id,
        changes: PlantChanges,
        light_changed: bool,
        now: &Now,
    ) -> Result<()> {
        let current = self.plant(id)?;
        let name = changes.name.as_deref().map(Plant::name).transpose()?;
        let notes = changes.notes.map(|n| Plant::notes(n.as_deref()));
        let species = changes
            .species_id
            .map(|s| s.filter(|s| !s.trim().is_empty()));
        let moved_to = changes.place_id.filter(|p| *p != current.place_id);
        let event_id = self.new_id(now)?;
        let hlc = self.tick(now).raw() as i64;
        let me = self.me();
        let tz = now.tz.clone();
        self.write(|tx| {
            if let Some(name) = name {
                tx.execute(
                    "UPDATE plant SET name = ?2, hlc = ?3 WHERE id = ?1",
                    params![id.as_bytes(), name, hlc],
                )?;
            }
            if let Some(species) = species {
                tx.execute(
                    "UPDATE plant SET species_id = ?2, hlc = ?3 WHERE id = ?1",
                    params![id.as_bytes(), species, hlc],
                )?;
                crate::events::invalidate_plant(tx, id)?;
            }
            if let Some(notes) = notes {
                tx.execute(
                    "UPDATE plant SET notes = ?2, hlc = ?3 WHERE id = ?1",
                    params![id.as_bytes(), notes, hlc],
                )?;
            }
            if let Some(place) = moved_to {
                let found: Option<i64> = tx
                    .query_row(
                        "SELECT 1 FROM place WHERE id = ?1 AND archived_at IS NULL",
                        [place.as_bytes()],
                        |row| row.get(0),
                    )
                    .optional()?;
                found.ok_or(Error::Invalid("Plant.place_id"))?;
                tx.execute(
                    "UPDATE plant SET place_id = ?2, hlc = ?3 WHERE id = ?1",
                    params![id.as_bytes(), place.as_bytes(), hlc],
                )?;
                crate::events::invalidate_plant(tx, id)?;
                if light_changed {
                    let payload = Payload::Change {
                        what: ChangeWhat::Moved,
                        to_place_id: Some(place),
                    };
                    tx.execute(
                        "INSERT INTO event (id, plant_id, task, kind, occurred_at, tz, person_id, payload)
                         VALUES (?1, ?2, NULL, ?3, ?4, ?5, ?6, ?7)",
                        params![
                            event_id.as_bytes(),
                            id.as_bytes(),
                            EventKind::Change.as_str(),
                            now.utc_ms,
                            tz,
                            me.as_bytes(),
                            payload.to_json()
                        ],
                    )?;
                }
            }
            Ok(())
        })
    }

    /// Archives a plant: it leaves Today and the lists, keeping its history (FR-002).
    pub fn archive_plant(&mut self, id: Id, now: &Now) -> Result<()> {
        let hlc = self.tick(now).raw() as i64;
        self.write(|tx| {
            let changed = tx.execute(
                "UPDATE plant SET archived_at = ?2, hlc = ?3 WHERE id = ?1 AND archived_at IS NULL",
                params![id.as_bytes(), now.utc_ms, hlc],
            )?;
            if changed == 0 {
                return Err(Error::NotFound);
            }
            Ok(())
        })
    }

    pub fn restore_plant(&mut self, id: Id, now: &Now) -> Result<()> {
        let hlc = self.tick(now).raw() as i64;
        self.write(|tx| {
            let changed = tx.execute(
                "UPDATE plant SET archived_at = NULL, hlc = ?2 WHERE id = ?1 AND archived_at IS NOT NULL",
                params![id.as_bytes(), hlc],
            )?;
            if changed == 0 {
                return Err(Error::NotFound);
            }
            Ok(())
        })
    }

    /// Deletes a plant with its plans, history and photos (FR-002). The app asks first.
    pub fn delete_plant(&mut self, id: Id) -> Result<()> {
        self.write(|tx| {
            if tx.execute("DELETE FROM plant WHERE id = ?1", [id.as_bytes()])? == 0 {
                return Err(Error::NotFound);
            }
            Ok(())
        })
    }
}

fn mode_text(mode: Mode) -> &'static str {
    match mode {
        Mode::Learned => "learned",
        Mode::Pinned => "pinned",
    }
}

fn first_place(tx: &Transaction<'_>) -> Result<Option<Id>> {
    let bytes: Option<Vec<u8>> = tx
        .query_row(
            "SELECT id FROM place WHERE archived_at IS NULL ORDER BY sort, name LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    bytes
        .map(|b| Id::from_slice(&b).ok_or(Error::Damaged))
        .transpose()
}

fn insert_place(tx: &Transaction<'_>, id: Id, name: &str, me: Id, hlc: i64) -> Result<()> {
    let sort: i64 = tx.query_row("SELECT coalesce(max(sort) + 1, 0) FROM place", [], |row| {
        row.get(0)
    })?;
    tx.execute(
        "INSERT INTO place (id, name, kind, sort, created_by, hlc) VALUES (?1, ?2, 'room', ?3, ?4, ?5)",
        params![id.as_bytes(), name, sort, me.as_bytes(), hlc],
    )
    .map_err(name_taken)?;
    Ok(())
}

/// A second room with the same name (ignoring case) is refused as an invalid name.
fn name_taken(error: rusqlite::Error) -> Error {
    match error.sqlite_error_code() {
        Some(rusqlite::ErrorCode::ConstraintViolation) => Error::Invalid("Place.name"),
        _ => error.into(),
    }
}
