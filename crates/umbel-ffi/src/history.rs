//! The care log, notes and corrections (contracts/core-api.md "Schedule and history").

use umbel_core::Id;
use umbel_core::history::{LogEntry as CoreEntry, Status};
use umbel_core::model::{self, EventKind};

use crate::actions::{Outcome, Product, Strength};
use crate::error::{UmbelError, guard, invalid};
use crate::library::{Now, UmbelLibrary};
use crate::plans::ChangeKind;
use crate::today::{CareTask, Soil, Symptom, day};

/// What a log entry records.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum LogWhat {
    Checked {
        soil: Soil,
        symptoms: Vec<Symptom>,
    },
    /// Care done: watered, fed (with what), roots checked, turned, misted.
    Done {
        product: Option<Product>,
        strength: Option<Strength>,
    },
    Snoozed {
        until: String,
    },
    Skipped {
        reason: Option<String>,
    },
    Changed {
        what: ChangeKind,
    },
    Note {
        text: String,
        photo_id: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum LogStatus {
    Current,
    /// Corrected to another day (`YYYY-MM-DD`).
    Corrected {
        to: String,
    },
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct LogEntry {
    pub event_id: String,
    pub on: String,
    pub task: Option<CareTask>,
    pub what: LogWhat,
    pub status: LogStatus,
}

fn id(text: &str, field: &str) -> Result<Id, UmbelError> {
    text.parse().map_err(|_| invalid(field))
}

fn entry(e: CoreEntry) -> Option<LogEntry> {
    let what = match (e.kind, e.payload) {
        (EventKind::Check, model::Payload::Check { soil, symptoms }) => LogWhat::Checked {
            soil: soil.into(),
            symptoms: symptoms.into_iter().map(Into::into).collect(),
        },
        (EventKind::Done, model::Payload::Feed { product, strength }) => LogWhat::Done {
            product: Some(match product {
                model::Product::Liquid => Product::Liquid,
                model::Product::SlowRelease => Product::SlowRelease,
            }),
            strength: Some(match strength {
                model::Strength::Half => Strength::Half,
                model::Strength::Quarter => Strength::Quarter,
                model::Strength::Label => Strength::Label,
            }),
        },
        (EventKind::Done, _) => LogWhat::Done {
            product: None,
            strength: None,
        },
        (EventKind::Snooze, model::Payload::Snooze { until }) => LogWhat::Snoozed {
            until: until.to_string(),
        },
        (EventKind::Skip, model::Payload::Skip { reason }) => LogWhat::Skipped { reason },
        (EventKind::Change, model::Payload::Change { what, .. }) => LogWhat::Changed {
            what: match what {
                model::ChangeWhat::Moved => ChangeKind::Moved,
                model::ChangeWhat::Repotted => ChangeKind::Repotted,
                model::ChangeWhat::NewLight => ChangeKind::NewLight,
            },
        },
        (EventKind::Note, model::Payload::Note { text, photo_id }) => LogWhat::Note {
            text,
            photo_id: photo_id.map(|p| p.to_string()),
        },
        _ => return None,
    };
    Some(LogEntry {
        event_id: e.event_id.to_string(),
        on: e.on.to_string(),
        task: e.task.map(Into::into),
        what,
        status: match e.status {
            Status::Current => LogStatus::Current,
            Status::Corrected { on, .. } => LogStatus::Corrected { to: on.to_string() },
            Status::Removed => LogStatus::Removed,
        },
    })
}

#[uniffi::export]
impl UmbelLibrary {
    /// A plant's log, newest first: `limit` entries before `before`.
    pub fn log(
        &self,
        plant_id: String,
        before: Option<String>,
        limit: u32,
    ) -> Result<Vec<LogEntry>, UmbelError> {
        guard(|| {
            let plant = id(&plant_id, "Plant.id")?;
            let before = before.map(|b| id(&b, "Event.id")).transpose()?;
            Ok(self
                .lock()?
                .log(plant, before, limit as usize)?
                .into_iter()
                .filter_map(entry)
                .collect())
        })
    }

    /// A note on a plant, with an optional photo already added.
    pub fn add_note(
        &self,
        plant_id: String,
        text: String,
        photo_id: Option<String>,
        now: Now,
    ) -> Result<Outcome, UmbelError> {
        guard(|| {
            let plant = id(&plant_id, "Plant.id")?;
            let photo = photo_id.map(|p| id(&p, "Photo.id")).transpose()?;
            let now = now.store()?;
            self.with_care(|care| {
                Ok(self
                    .lock()?
                    .add_note(plant, &text, photo, care, &now)?
                    .into())
            })
        })
    }

    /// Corrects a log entry: moves it to the day it really happened, or removes it with
    /// `None`. The original stays in the log, marked.
    pub fn correct(
        &self,
        event_id: String,
        on: Option<String>,
        now: Now,
    ) -> Result<Outcome, UmbelError> {
        guard(|| {
            let event = id(&event_id, "Event.id")?;
            let replacement = on
                .map(|d| day(&d, "Event.occurred_at").map(|d| (d, None)))
                .transpose()?;
            let now = now.store()?;
            self.with_care(|care| Ok(self.lock()?.correct(event, replacement, care, &now)?.into()))
        })
    }
}
