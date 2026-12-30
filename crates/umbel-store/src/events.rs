//! The append-only event log (data-model.md "event"): every action's events in one
//! transaction; corrections and undo by `withdraw`, never by changing an event.

use rusqlite::{Transaction, params};
use umbel_core::actions::{SnoozeChoice, skip_payload, snooze_until, undo_targets};
use umbel_core::checkin;
use umbel_core::model::{CarePlan, Event, EventKind, Mode, Payload, Schedule, Soil, Symptom, Task};
use umbel_core::reason::Reason;
use umbel_core::{Id, LocalDate};

use crate::care_library::CareLibrary;
use crate::error::{Error, Result};
use crate::library::{Library, Now};
use crate::plants::today;

/// What an action did: its events, the plan's schedule before and after, and what to say.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub event_ids: Vec<Id>,
    pub before: Schedule,
    pub after: Schedule,
    pub message: Reason,
}

/// An event to append; the library fills in its id, person and time.
pub(crate) struct NewEvent {
    pub plant_id: Id,
    pub task: Option<Task>,
    pub kind: EventKind,
    pub session_id: Option<Id>,
    pub supersedes_id: Option<Id>,
    /// When it happened, if not now: a correction's replacement on another day.
    pub at: Option<(i64, String)>,
    pub payload: Payload,
}

fn id_of(bytes: Vec<u8>) -> rusqlite::Result<Id> {
    Id::from_slice(&bytes).ok_or(rusqlite::Error::InvalidColumnType(
        0,
        "id".into(),
        rusqlite::types::Type::Blob,
    ))
}

pub(crate) fn plan_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CarePlan> {
    let text = |i: usize| row.get::<_, String>(i);
    let bad = |i: usize| {
        rusqlite::Error::InvalidColumnType(i, "plan".into(), rusqlite::types::Type::Text)
    };
    Ok(CarePlan {
        id: id_of(row.get(0)?)?,
        plant_id: id_of(row.get(1)?)?,
        task: Task::parse(&text(2)?).ok_or_else(|| bad(2))?,
        mode: Mode::parse(&text(3)?).ok_or_else(|| bad(3))?,
        pinned_days: row.get(4)?,
        dryness_target: row
            .get::<_, Option<String>>(5)?
            .and_then(|t| umbel_core::model::DrynessTarget::parse(&t)),
        seasonal: row.get(6)?,
        active: row.get(7)?,
        started_on: text(8)?.parse().map_err(|_| bad(8))?,
    })
}

pub(crate) const PLAN_SELECT: &str = "SELECT id, plant_id, task, mode, pinned_days, dryness_target,
    seasonal, active, started_on FROM care_plan";

impl Library {
    pub fn plan(&self, id: Id) -> Result<CarePlan> {
        self.conn()
            .query_row(
                &format!("{PLAN_SELECT} WHERE id = ?1"),
                [id.as_bytes()],
                plan_row,
            )
            .map_err(Error::from)
    }

    pub fn plans(&self, plant: Id) -> Result<Vec<CarePlan>> {
        let mut statement = self
            .conn()
            .prepare_cached(&format!("{PLAN_SELECT} WHERE plant_id = ?1 ORDER BY task"))?;
        let rows = statement.query_map([plant.as_bytes()], plan_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// A plant's events in log order, withdrawn ones and withdrawals included.
    pub fn events(&self, plant: Id) -> Result<Vec<Event>> {
        let mut statement = self.conn().prepare_cached(
            "SELECT id, plant_id, task, kind, occurred_at, tz, person_id, session_id, supersedes_id, payload
             FROM event WHERE plant_id = ?1 ORDER BY id",
        )?;
        let rows = statement.query_map([plant.as_bytes()], |row| {
            Ok((
                row.get::<_, Vec<u8>>(0)?,
                row.get::<_, Vec<u8>>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, Vec<u8>>(6)?,
                row.get::<_, Option<Vec<u8>>>(7)?,
                row.get::<_, Option<Vec<u8>>>(8)?,
                row.get::<_, String>(9)?,
            ))
        })?;
        rows.map(|r| {
            let (id, plant, task, kind, at, tz, person, session, supersedes, payload) = r?;
            let kind = EventKind::parse(&kind).ok_or(Error::Damaged)?;
            Ok(Event {
                id: Id::from_slice(&id).ok_or(Error::Damaged)?,
                plant_id: Id::from_slice(&plant).ok_or(Error::Damaged)?,
                task: task
                    .as_deref()
                    .map(|t| Task::parse(t).ok_or(Error::Damaged))
                    .transpose()?,
                kind,
                occurred_at: at,
                tz,
                person_id: Id::from_slice(&person).ok_or(Error::Damaged)?,
                session_id: session.and_then(|s| Id::from_slice(&s)),
                supersedes_id: supersedes.and_then(|s| Id::from_slice(&s)),
                payload: Payload::from_json(kind, &payload).map_err(|_| Error::Damaged)?,
            })
        })
        .collect()
    }

    /// Appends `events` in one transaction, after checking each, and clears the cached
    /// schedules of their plants so they're computed again.
    pub(crate) fn append(&mut self, events: Vec<NewEvent>, now: &Now) -> Result<Vec<Id>> {
        let me = self.me();
        let mut rows = Vec::new();
        for new in events {
            let (occurred_at, tz) = new.at.unwrap_or_else(|| (now.utc_ms, now.tz.clone()));
            let event = Event {
                id: self.new_id(now)?,
                plant_id: new.plant_id,
                task: new.task,
                kind: new.kind,
                occurred_at,
                tz,
                person_id: me,
                session_id: new.session_id,
                supersedes_id: new.supersedes_id,
                payload: new.payload,
            };
            event.check()?;
            rows.push(event);
        }
        self.write(|tx| {
            for e in &rows {
                insert_event(tx, e)?;
                invalidate_plant(tx, e.plant_id)?;
            }
            Ok(rows.iter().map(|e| e.id).collect())
        })
    }

    /// Snoozes a plan until a chosen day (spec D4); its rhythm doesn't change.
    pub fn snooze(
        &mut self,
        plan: Id,
        choice: SnoozeChoice,
        care: &CareLibrary,
        now: &Now,
    ) -> Result<Outcome> {
        let until = snooze_until(choice, today(now)?)?;
        self.act(plan, care, now, |p| {
            vec![NewEvent {
                plant_id: p.plant_id,
                task: Some(p.task),
                kind: EventKind::Snooze,
                session_id: None,
                supersedes_id: None,
                at: None,
                payload: Payload::Snooze { until },
            }]
        })
    }

    /// Skips this check, with an optional reason; the next comes from the rhythm.
    pub fn skip(
        &mut self,
        plan: Id,
        reason: Option<&str>,
        care: &CareLibrary,
        now: &Now,
    ) -> Result<Outcome> {
        let payload = skip_payload(reason);
        self.act(plan, care, now, move |p| {
            vec![NewEvent {
                plant_id: p.plant_id,
                task: Some(p.task),
                kind: EventKind::Skip,
                session_id: None,
                supersedes_id: None,
                at: None,
                payload,
            }]
        })
    }

    /// A watering check-in (spec FR-010 to FR-013): the check, and for "dry enough" the
    /// watering, sharing one session so undo withdraws both.
    pub fn check_in(
        &mut self,
        plan: Id,
        soil: Soil,
        symptoms: &[Symptom],
        water_now: bool,
        care: &CareLibrary,
        now: &Now,
    ) -> Result<Outcome> {
        let found = self.plan(plan)?;
        let written = checkin::events(&found, soil, symptoms, water_now).map_err(|e| match e {
            checkin::CheckInError::NotWatering => Error::Invalid("CarePlan.task"),
            checkin::CheckInError::WaterNowOnlyWhenDry => Error::Invalid("CheckIn.water_now"),
        })?;
        let session = self.new_id(now)?;
        let mut outcome = self.act(plan, care, now, |p| {
            written
                .into_iter()
                .map(|(kind, payload)| NewEvent {
                    plant_id: p.plant_id,
                    task: Some(p.task),
                    kind,
                    session_id: Some(session),
                    supersedes_id: None,
                    at: None,
                    payload,
                })
                .collect()
        })?;
        if water_now {
            outcome.message = Reason::Watered {
                next_on: outcome.after.next_check_on,
            };
        }
        Ok(outcome)
    }

    /// Care other than watering, done (spec US3.6): no soil question; a feed may say what
    /// was used.
    pub fn done(
        &mut self,
        plan: Id,
        payload: Payload,
        care: &CareLibrary,
        now: &Now,
    ) -> Result<Outcome> {
        let found = self.plan(plan)?;
        if found.task == Task::Water {
            return Err(Error::Invalid("CarePlan.task"));
        }
        self.act(plan, care, now, |p| {
            vec![NewEvent {
                plant_id: p.plant_id,
                task: Some(p.task),
                kind: EventKind::Done,
                session_id: None,
                supersedes_id: None,
                at: None,
                payload,
            }]
        })
    }

    /// Appends an action's events and reports the schedule before and after.
    pub(crate) fn act(
        &mut self,
        plan: Id,
        care: &CareLibrary,
        now: &Now,
        events: impl FnOnce(&CarePlan) -> Vec<NewEvent>,
    ) -> Result<Outcome> {
        let plan = self.plan(plan)?;
        let before = self
            .schedule_for(&plan, care, now)?
            .ok_or(Error::Invalid("CarePlan.active"))?;
        let event_ids = self.append(events(&plan), now)?;
        let after = self
            .schedule_for(&plan, care, now)?
            .ok_or(Error::Invalid("CarePlan.active"))?;
        let message = after.reason.reason.clone();
        Ok(Outcome {
            event_ids,
            before,
            after,
            message,
        })
    }

    /// Undoes an action: withdraws every one of its events in one transaction
    /// (data-model.md "State and transitions").
    pub fn undo(&mut self, event_ids: &[Id], now: &Now) -> Result<()> {
        let targets = undo_targets(event_ids)?;
        let mut withdrawals = Vec::new();
        for target in targets {
            let plant: Vec<u8> = self
                .conn()
                .query_row(
                    "SELECT plant_id FROM event WHERE id = ?1",
                    [target.as_bytes()],
                    |r| r.get(0),
                )
                .map_err(Error::from)?;
            withdrawals.push(NewEvent {
                plant_id: Id::from_slice(&plant).ok_or(Error::Damaged)?,
                task: None,
                kind: EventKind::Withdraw,
                session_id: None,
                supersedes_id: Some(target),
                at: None,
                payload: Payload::Empty {},
            });
        }
        self.append(withdrawals, now)?;
        Ok(())
    }
}

fn insert_event(tx: &Transaction<'_>, e: &Event) -> Result<()> {
    tx.execute(
        "INSERT INTO event (id, plant_id, task, kind, occurred_at, tz, person_id, session_id, supersedes_id, payload)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            e.id.as_bytes(),
            e.plant_id.as_bytes(),
            e.task.map(Task::as_str),
            e.kind.as_str(),
            e.occurred_at,
            e.tz,
            e.person_id.as_bytes(),
            e.session_id.map(|s| s.as_bytes().to_vec()),
            e.supersedes_id.map(|s| s.as_bytes().to_vec()),
            e.payload.to_json()
        ],
    )?;
    Ok(())
}

/// Clears a plant's cached schedules; the next read computes them again.
pub(crate) fn invalidate_plant(tx: &Transaction<'_>, plant: Id) -> Result<()> {
    tx.execute(
        "DELETE FROM schedule WHERE plan_id IN (SELECT id FROM care_plan WHERE plant_id = ?1)",
        [plant.as_bytes()],
    )?;
    Ok(())
}

/// A day as text, for the cache.
pub(crate) fn day_text(day: LocalDate) -> String {
    day.to_string()
}
