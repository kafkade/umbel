//! The person's own values for a plant, which win over the care library and survive its
//! updates (spec FR-029; data-model.md Plant.light_group, CarePlan.dryness_target).

use rusqlite::{OptionalExtension, params};
use umbel_core::Id;
use umbel_core::lookup::{CareValues, care_values};
use umbel_core::model::{DrynessTarget, LibraryEntry, LightGroup, Mode, Task};

use crate::care_library::CareLibrary;
use crate::error::{Error, Result};
use crate::library::{Library, Now};

impl Library {
    /// Sets or clears (`None`) the plant's own light group.
    pub fn set_light_group(
        &mut self,
        plant: Id,
        group: Option<LightGroup>,
        now: &Now,
    ) -> Result<()> {
        let hlc = self.tick(now).raw() as i64;
        self.write(|tx| {
            let changed = tx.execute(
                "UPDATE plant SET light_group = ?2, hlc = ?3 WHERE id = ?1",
                params![plant.as_bytes(), group.map(LightGroup::as_str), hlc],
            )?;
            if changed == 0 {
                return Err(Error::NotFound);
            }
            crate::events::invalidate_plant(tx, plant)?;
            Ok(())
        })
    }

    /// Sets or clears (`None`) how far the soil should dry before watering, on the plant's
    /// watering plan.
    pub fn set_dryness_target(
        &mut self,
        plant: Id,
        target: Option<DrynessTarget>,
        now: &Now,
    ) -> Result<()> {
        let hlc = self.tick(now).raw() as i64;
        self.write(|tx| {
            let changed = tx.execute(
                "UPDATE care_plan SET dryness_target = ?2, hlc = ?3 WHERE plant_id = ?1 AND task = 'water'",
                params![plant.as_bytes(), target.map(DrynessTarget::as_str), hlc],
            )?;
            if changed == 0 {
                return Err(Error::NotFound);
            }
            crate::events::invalidate_plant(tx, plant)?;
            Ok(())
        })
    }

    /// The values in use for a plant: its own, else its kind's from `library`, else the
    /// general entry's.
    pub fn care_values(
        &self,
        plant: Id,
        library: &CareLibrary,
    ) -> Result<(LibraryEntry, CareValues)> {
        let row = self.plant(plant)?;
        let water: Option<(Option<String>, String, Option<u32>)> = self
            .conn()
            .query_row(
                "SELECT dryness_target, mode, pinned_days FROM care_plan WHERE plant_id = ?1 AND task = ?2",
                params![plant.as_bytes(), Task::Water.as_str()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let (dryness, mode, days) = water.ok_or(Error::Damaged)?;
        let entry = match row.species_id.as_deref() {
            Some(species) => library.entry(species)?,
            None => None,
        };
        let entry = match entry {
            Some(details) => details.entry,
            None => {
                library
                    .entry(LibraryEntry::GENERAL)?
                    .ok_or(Error::Internal("care library"))?
                    .entry
            }
        };
        let pinned = (Mode::parse(&mode) == Some(Mode::Pinned))
            .then_some(days)
            .flatten();
        let values = care_values(
            &entry,
            row.light_group,
            dryness.as_deref().and_then(DrynessTarget::parse),
            pinned,
        );
        Ok((entry, values))
    }
}
