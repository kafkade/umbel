//! Care plans: pinning a schedule, recording a change, and the rhythm chart
//! (contracts/core-api.md "Schedule and history").

use rusqlite::params;
use umbel_core::Id;
use umbel_core::chart::{Chart, chart};
use umbel_core::model::{CarePlan, ChangeWhat, EventKind, Mode, Payload, Task};
use umbel_core::schedule::effective;

use crate::care_library::CareLibrary;
use crate::error::{Error, Result};
use crate::events::{NewEvent, Outcome, invalidate_plant};
use crate::library::{Library, Now};
use crate::plants::today;

impl Library {
    /// Pins a plan to every `days` days, or with `None` returns watering to learning
    /// (spec FR-018). Other care is always pinned, so it can't be unpinned.
    pub fn pin_schedule(&mut self, plan: Id, days: Option<u32>, now: &Now) -> Result<()> {
        let found = self.plan(plan)?;
        let mode = if days.is_some() {
            Mode::Pinned
        } else {
            Mode::Learned
        };
        if mode == Mode::Learned && found.task != Task::Water {
            return Err(Error::Invalid("CarePlan.mode"));
        }
        CarePlan::check_mode(mode, days)?;
        let hlc = self.tick(now).raw() as i64;
        self.write(|tx| {
            tx.execute(
                "UPDATE care_plan SET mode = ?2, pinned_days = ?3, hlc = ?4 WHERE id = ?1",
                params![
                    plan.as_bytes(),
                    match mode {
                        Mode::Learned => "learned",
                        Mode::Pinned => "pinned",
                    },
                    days,
                    hlc
                ],
            )?;
            invalidate_plant(tx, found.plant_id)
        })
    }

    /// Turns seasons on or off for every plan of a plant (FR-023): off means no seasonal
    /// change to its intervals and no feeding rest.
    pub fn set_seasonal(&mut self, plant: Id, on: bool, now: &Now) -> Result<()> {
        self.plant(plant)?;
        let hlc = self.tick(now).raw() as i64;
        self.write(|tx| {
            tx.execute(
                "UPDATE care_plan SET seasonal = ?2, hlc = ?3 WHERE plant_id = ?1",
                params![plant.as_bytes(), on, hlc],
            )?;
            invalidate_plant(tx, plant)
        })
    }

    /// Turns a kind of care on or off for a plant (feeding, and later turning and misting).
    /// Turning it on starts it afresh from today, in the same transaction; a plan made now
    /// copies the watering plan's seasons.
    pub fn set_task_active(&mut self, plant: Id, task: Task, on: bool, now: &Now) -> Result<()> {
        if task == Task::Water {
            return Err(Error::Invalid("CarePlan.task"));
        }
        let plans = self.plans(plant)?;
        let seasonal = plans
            .iter()
            .find(|p| p.task == Task::Water)
            .is_none_or(|p| p.seasonal);
        let existing = plans.iter().find(|p| p.task == task).map(|p| p.id);
        let day = today(now)?.to_string();
        let new_id = self.new_id(now)?;
        let me = self.me();
        let hlc = self.tick(now).raw() as i64;
        self.write(|tx| {
            match existing {
                Some(plan) if on => {
                    tx.execute(
                        "UPDATE care_plan SET active = 1, started_on = ?2, hlc = ?3 WHERE id = ?1",
                        params![plan.as_bytes(), day, hlc],
                    )?;
                }
                Some(plan) => {
                    tx.execute(
                        "UPDATE care_plan SET active = 0, hlc = ?2 WHERE id = ?1",
                        params![plan.as_bytes(), hlc],
                    )?;
                }
                None if on => {
                    tx.execute(
                        "INSERT INTO care_plan (id, plant_id, task, mode, pinned_days, seasonal, active,
                             started_on, created_by, hlc)
                         VALUES (?1, ?2, ?3, 'pinned', ?4, ?5, 1, ?6, ?7, ?8)",
                        params![
                            new_id.as_bytes(),
                            plant.as_bytes(),
                            task.as_str(),
                            CarePlan::default_days(task),
                            seasonal,
                            day,
                            me.as_bytes(),
                            hlc
                        ],
                    )?;
                }
                None => {}
            }
            invalidate_plant(tx, plant)
        })
    }

    /// Records that a plant was moved, repotted or got new light: umbel is less sure of
    /// its rhythm for a while and checks sooner (spec FR-019). The outcome is the watering
    /// plan's.
    pub fn record_change(
        &mut self,
        plant: Id,
        what: ChangeWhat,
        care: &CareLibrary,
        now: &Now,
    ) -> Result<Outcome> {
        let water = self
            .plans(plant)?
            .into_iter()
            .find(|p| p.task == Task::Water)
            .ok_or(Error::NotFound)?;
        self.act(water.id, care, now, |p| {
            vec![NewEvent {
                plant_id: p.plant_id,
                task: None,
                kind: EventKind::Change,
                session_id: None,
                supersedes_id: None,
                at: None,
                payload: Payload::Change {
                    what,
                    to_place_id: None,
                },
            }]
        })
    }

    /// The watering rhythm over the last `days` days.
    pub fn rhythm_chart(
        &mut self,
        plant: Id,
        days: u32,
        care: &CareLibrary,
        now: &Now,
    ) -> Result<Chart> {
        let plan = self
            .plans(plant)?
            .into_iter()
            .find(|p| p.task == Task::Water)
            .ok_or(Error::NotFound)?;
        let row = self.plant(plant)?;
        let entry = self.entry_for(&row, care)?;
        let events = self.events(plant)?;
        let hemisphere = self.hemisphere()?;
        Ok(chart(
            &plan,
            &effective(&events),
            &entry,
            today(now)?,
            days,
            hemisphere,
        ))
    }
}
