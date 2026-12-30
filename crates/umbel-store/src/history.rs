//! The care log, notes and corrections (spec FR-024 to FR-026; data-model.md "event").

use umbel_core::Id;
use umbel_core::LocalDate;
use umbel_core::history::{LogEntry, log};
use umbel_core::model::{EventKind, Payload, Task};

use crate::care_library::CareLibrary;
use crate::error::{Error, Result};
use crate::events::{NewEvent, Outcome};
use crate::library::{Library, Now};
use crate::plants::today;

impl Library {
    /// A plant's log, newest first, `limit` entries before `before`.
    pub fn log(&self, plant: Id, before: Option<Id>, limit: usize) -> Result<Vec<LogEntry>> {
        self.plant(plant)?;
        Ok(log(&self.events(plant)?, before, limit))
    }

    fn water_plan(&self, plant: Id) -> Result<Id> {
        self.plans(plant)?
            .into_iter()
            .find(|p| p.task == Task::Water)
            .map(|p| p.id)
            .ok_or(Error::NotFound)
    }

    /// A note on a plant, with an optional photo already added.
    pub fn add_note(
        &mut self,
        plant: Id,
        text: &str,
        photo: Option<Id>,
        care: &CareLibrary,
        now: &Now,
    ) -> Result<Outcome> {
        let text = text.trim().to_string();
        let water = self.water_plan(plant)?;
        self.act(water, care, now, |p| {
            vec![NewEvent {
                plant_id: p.plant_id,
                task: None,
                kind: EventKind::Note,
                session_id: None,
                supersedes_id: None,
                at: None,
                payload: Payload::Note {
                    text,
                    photo_id: photo,
                },
            }]
        })
    }

    /// Corrects a log entry (FR-025): withdraws it and, with `replacement`, records it again
    /// on the day it really happened (with new details, or the same), in one transaction and
    /// one session so the log shows the original as corrected. `None` removes it. The
    /// schedule follows.
    pub fn correct(
        &mut self,
        event: Id,
        replacement: Option<(LocalDate, Option<Payload>)>,
        care: &CareLibrary,
        now: &Now,
    ) -> Result<Outcome> {
        let plant = self.event_plant(event)?;
        let original = self
            .events(plant)?
            .into_iter()
            .find(|e| e.id == event)
            .ok_or(Error::NotFound)?;
        if original.kind == EventKind::Withdraw {
            return Err(Error::Invalid("Event.kind"));
        }
        let at = match &replacement {
            Some((day, _)) => {
                if *day > today(now)? {
                    return Err(Error::Invalid("Event.occurred_at"));
                }
                // The same time of day on the corrected day, in the original's time zone.
                let original_day = LocalDate::at(original.occurred_at, &original.tz)
                    .map_err(|_| Error::Damaged)?;
                let offset = original.occurred_at
                    - original_day
                        .utc_ms_at(0, 0, &original.tz)
                        .map_err(|_| Error::Damaged)?;
                let start = day
                    .utc_ms_at(0, 0, &original.tz)
                    .map_err(|_| Error::Invalid("Event.tz"))?;
                Some((start + offset, original.tz.clone()))
            }
            None => None,
        };
        let plan = match original.task {
            Some(task) => self
                .plans(plant)?
                .into_iter()
                .find(|p| p.task == task)
                .map(|p| p.id)
                .ok_or(Error::NotFound)?,
            None => self.water_plan(plant)?,
        };
        let session = self.new_id(now)?;
        self.act(plan, care, now, |p| {
            let mut events = vec![NewEvent {
                plant_id: p.plant_id,
                task: None,
                kind: EventKind::Withdraw,
                session_id: Some(session),
                supersedes_id: Some(event),
                at: None,
                payload: Payload::Empty {},
            }];
            if let Some((_, payload)) = replacement {
                let payload = payload.unwrap_or(original.payload.clone());
                events.push(NewEvent {
                    plant_id: p.plant_id,
                    task: original.task,
                    kind: original.kind,
                    session_id: Some(session),
                    supersedes_id: None,
                    at,
                    payload,
                });
            }
            events
        })
    }

    fn event_plant(&self, event: Id) -> Result<Id> {
        let bytes: Vec<u8> = self
            .conn()
            .query_row(
                "SELECT plant_id FROM event WHERE id = ?1",
                [event.as_bytes()],
                |r| r.get(0),
            )
            .map_err(Error::from)?;
        Id::from_slice(&bytes).ok_or(Error::Damaged)
    }
}
