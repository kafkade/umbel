//! Actions on a plan, each with its Outcome so Swift can undo it
//! (contracts/core-api.md "Actions").

use umbel_core::Id;
use umbel_core::actions::SnoozeChoice;

use crate::error::{UmbelError, guard, invalid};
use crate::library::{Now, UmbelLibrary};
use umbel_core::model;

use crate::today::{Reason, Schedule, Soil, Symptom, day};

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Product {
    Liquid,
    SlowRelease,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Strength {
    Half,
    Quarter,
    Label,
}

/// What a feed used (data-model.md Event.payload for a `fertilise` done).
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct Feed {
    pub product: Product,
    pub strength: Strength,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Outcome {
    pub event_ids: Vec<String>,
    pub before: Schedule,
    pub after: Schedule,
    pub message: Reason,
}

impl From<umbel_store::events::Outcome> for Outcome {
    fn from(o: umbel_store::events::Outcome) -> Self {
        Outcome {
            event_ids: o.event_ids.iter().map(Id::to_string).collect(),
            before: o.before.into(),
            after: o.after.into(),
            message: o.message.into(),
        }
    }
}

fn id(text: &str, field: &str) -> Result<Id, UmbelError> {
    text.parse().map_err(|_| invalid(field))
}

#[uniffi::export]
impl UmbelLibrary {
    /// Snoozes a plan until `until` (`YYYY-MM-DD`, after today); its rhythm doesn't change.
    pub fn snooze(&self, plan_id: String, until: String, now: Now) -> Result<Outcome, UmbelError> {
        guard(|| {
            let plan = id(&plan_id, "CarePlan.id")?;
            let until = day(&until, "Snooze.until")?;
            let now = now.store()?;
            self.with_care(|care| {
                Ok(self
                    .lock()?
                    .snooze(plan, SnoozeChoice::Day(until), care, &now)?
                    .into())
            })
        })
    }

    /// Skips this check; the next comes from the rhythm.
    pub fn skip(
        &self,
        plan_id: String,
        reason: Option<String>,
        now: Now,
    ) -> Result<Outcome, UmbelError> {
        guard(|| {
            let plan = id(&plan_id, "CarePlan.id")?;
            let now = now.store()?;
            self.with_care(|care| {
                Ok(self
                    .lock()?
                    .skip(plan, reason.as_deref(), care, &now)?
                    .into())
            })
        })
    }

    /// A watering check-in; `water_now` goes with `DryEnough` only (spec FR-010 to FR-013).
    pub fn check_in(
        &self,
        plan_id: String,
        soil: Soil,
        symptoms: Vec<Symptom>,
        water_now: bool,
        now: Now,
    ) -> Result<Outcome, UmbelError> {
        guard(|| {
            let plan = id(&plan_id, "CarePlan.id")?;
            let symptoms: Vec<model::Symptom> = symptoms.into_iter().map(Into::into).collect();
            let now = now.store()?;
            self.with_care(|care| {
                Ok(self
                    .lock()?
                    .check_in(plan, soil.into(), &symptoms, water_now, care, &now)?
                    .into())
            })
        })
    }

    /// The next check a watering check-in would give, recording nothing.
    pub fn preview_check_in(
        &self,
        plan_id: String,
        soil: Soil,
        symptoms: Vec<Symptom>,
        now: Now,
    ) -> Result<Schedule, UmbelError> {
        guard(|| {
            let plan = id(&plan_id, "CarePlan.id")?;
            let symptoms: Vec<model::Symptom> = symptoms.into_iter().map(Into::into).collect();
            let now = now.store()?;
            self.with_care(|care| {
                Ok(self
                    .lock()?
                    .preview_check_in(plan, soil.into(), &symptoms, care, &now)?
                    .into())
            })
        })
    }

    /// Care other than watering, done; a feed may say what was used.
    pub fn done(
        &self,
        plan_id: String,
        feed: Option<Feed>,
        now: Now,
    ) -> Result<Outcome, UmbelError> {
        guard(|| {
            let plan = id(&plan_id, "CarePlan.id")?;
            let payload = match feed {
                Some(f) => model::Payload::Feed {
                    product: match f.product {
                        Product::Liquid => model::Product::Liquid,
                        Product::SlowRelease => model::Product::SlowRelease,
                    },
                    strength: match f.strength {
                        Strength::Half => model::Strength::Half,
                        Strength::Quarter => model::Strength::Quarter,
                        Strength::Label => model::Strength::Label,
                    },
                },
                None => model::Payload::Empty {},
            };
            let now = now.store()?;
            self.with_care(|care| Ok(self.lock()?.done(plan, payload, care, &now)?.into()))
        })
    }

    /// Withdraws every event of an outcome in one transaction.
    pub fn undo(&self, event_ids: Vec<String>, now: Now) -> Result<(), UmbelError> {
        guard(|| {
            let ids = event_ids
                .iter()
                .map(|e| id(e, "Event.id"))
                .collect::<Result<Vec<_>, _>>()?;
            let now = now.store()?;
            Ok(self.lock()?.undo(&ids, &now)?)
        })
    }
}
