//! Plans, pins, changes and the rhythm chart (contracts/core-api.md "Schedule and history").

use umbel_core::Id;
use umbel_core::model;

use crate::actions::Outcome;
use crate::error::{UmbelError, guard, invalid};
use crate::library::{Now, UmbelLibrary};
use crate::today::{CareTask, Schedule, Soil};

/// One of a plant's care plans.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PlanInfo {
    pub id: String,
    pub task: CareTask,
    /// Every `pinned_days` days; `None` when learned.
    pub pinned_days: Option<u32>,
    pub active: bool,
    pub seasonal: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ChangeKind {
    Moved,
    Repotted,
    NewLight,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DryingCheck {
    pub on: String,
    pub soil: Soil,
    pub symptom: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DryingWindow {
    pub from: String,
    pub to: String,
    pub first_guess: bool,
}

/// The drying rhythm: a sketch of your checks, not a measurement.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DryingChart {
    pub from: String,
    pub today: String,
    pub waterings: Vec<String>,
    pub checks: Vec<DryingCheck>,
    pub windows: Vec<DryingWindow>,
}

fn id(text: &str, field: &str) -> Result<Id, UmbelError> {
    text.parse().map_err(|_| invalid(field))
}

#[uniffi::export]
impl UmbelLibrary {
    pub fn plans(&self, plant_id: String) -> Result<Vec<PlanInfo>, UmbelError> {
        guard(|| {
            let plant = id(&plant_id, "Plant.id")?;
            Ok(self
                .lock()?
                .plans(plant)?
                .into_iter()
                .map(|p| PlanInfo {
                    id: p.id.to_string(),
                    task: p.task.into(),
                    pinned_days: p.pinned_days,
                    active: p.active,
                    seasonal: p.seasonal,
                })
                .collect())
        })
    }

    /// A plan's schedule; `None` while it's off.
    pub fn schedule(&self, plan_id: String, now: Now) -> Result<Option<Schedule>, UmbelError> {
        guard(|| {
            let plan = id(&plan_id, "CarePlan.id")?;
            let now = now.store()?;
            self.with_care(|care| {
                let mut library = self.lock()?;
                let found = library.plan(plan)?;
                Ok(library.schedule_for(&found, care, &now)?.map(Into::into))
            })
        })
    }

    /// Pins a plan to every `days` days; `None` returns watering to learning.
    pub fn pin_schedule(
        &self,
        plan_id: String,
        days: Option<u32>,
        now: Now,
    ) -> Result<(), UmbelError> {
        guard(|| {
            let plan = id(&plan_id, "CarePlan.id")?;
            let now = now.store()?;
            Ok(self.lock()?.pin_schedule(plan, days, &now)?)
        })
    }

    /// Turns seasons on or off for every plan of a plant (FR-023).
    pub fn set_seasonal(&self, plant_id: String, on: bool, now: Now) -> Result<(), UmbelError> {
        guard(|| {
            let plant = id(&plant_id, "Plant.id")?;
            let now = now.store()?;
            Ok(self.lock()?.set_seasonal(plant, on, &now)?)
        })
    }

    /// Turns feeding (and later turning, misting) on or off for a plant.
    pub fn set_task_active(
        &self,
        plant_id: String,
        task: CareTask,
        on: bool,
        now: Now,
    ) -> Result<(), UmbelError> {
        guard(|| {
            let plant = id(&plant_id, "Plant.id")?;
            let now = now.store()?;
            Ok(self.lock()?.set_task_active(plant, task.into(), on, &now)?)
        })
    }

    /// Records a move, a repot or new light (spec FR-019).
    pub fn record_change(
        &self,
        plant_id: String,
        what: ChangeKind,
        now: Now,
    ) -> Result<Outcome, UmbelError> {
        guard(|| {
            let plant = id(&plant_id, "Plant.id")?;
            let what = match what {
                ChangeKind::Moved => model::ChangeWhat::Moved,
                ChangeKind::Repotted => model::ChangeWhat::Repotted,
                ChangeKind::NewLight => model::ChangeWhat::NewLight,
            };
            let now = now.store()?;
            self.with_care(|care| Ok(self.lock()?.record_change(plant, what, care, &now)?.into()))
        })
    }

    /// The watering rhythm over the last `days` days.
    pub fn rhythm_chart(
        &self,
        plant_id: String,
        days: u32,
        now: Now,
    ) -> Result<DryingChart, UmbelError> {
        guard(|| {
            let plant = id(&plant_id, "Plant.id")?;
            let now = now.store()?;
            self.with_care(|care| {
                let c = self.lock()?.rhythm_chart(plant, days, care, &now)?;
                Ok(DryingChart {
                    from: c.from.to_string(),
                    today: c.today.to_string(),
                    waterings: c.waterings.iter().map(ToString::to_string).collect(),
                    checks: c
                        .checks
                        .into_iter()
                        .map(|k| DryingCheck {
                            on: k.on.to_string(),
                            soil: k.soil.into(),
                            symptom: k.symptom,
                        })
                        .collect(),
                    windows: c
                        .windows
                        .into_iter()
                        .map(|w| DryingWindow {
                            from: w.from.to_string(),
                            to: w.to.to_string(),
                            first_guess: w.first_guess,
                        })
                        .collect(),
                })
            })
        })
    }
}
