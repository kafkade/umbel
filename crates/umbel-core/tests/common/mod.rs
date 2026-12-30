//! Builders for the engine's tests.
#![allow(dead_code)]

use umbel_core::model::{
    CarePlan, DrynessTarget, Event, EventKind, LibraryEntry, LightGroup, Mode, Payload, Rest, Soil,
    Symptom, Task,
};
use umbel_core::{Id, LocalDate};

pub const TZ: &str = "Europe/London";

pub fn day(text: &str) -> LocalDate {
    text.parse().unwrap()
}

pub fn id(n: u64) -> Id {
    let mut bytes = [0u8; 16];
    bytes[8..].copy_from_slice(&n.to_be_bytes());
    Id::from_bytes(bytes)
}

pub fn entry() -> LibraryEntry {
    LibraryEntry {
        species_id: "general".into(),
        accepted_name: "Any house plant".into(),
        light_group: LightGroup::Medium,
        dryness_target: DrynessTarget::Top,
        first_check_min: 3,
        first_check_max: 5,
        recheck_min: 2,
        recheck_max: 3,
        min_days: 2,
        max_days: 14,
        rest: Rest::None,
    }
}

pub fn water(started: &str) -> CarePlan {
    CarePlan {
        id: id(1),
        plant_id: id(100),
        task: Task::Water,
        mode: Mode::Learned,
        pinned_days: None,
        dryness_target: None,
        seasonal: true,
        active: true,
        started_on: day(started),
    }
}

/// Builds a plant's log, one event per call, ids in order.
pub struct Log {
    pub events: Vec<Event>,
    next: u64,
}

impl Log {
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
            next: 1_000,
        }
    }

    pub fn push(&mut self, kind: EventKind, task: Option<Task>, on: &str, payload: Payload) -> Id {
        self.next += 1;
        let ms = day(on).utc_ms_at(9, 0, TZ).unwrap() + self.next as i64;
        let event_id = id(self.next);
        self.events.push(Event {
            id: event_id,
            plant_id: id(100),
            task,
            kind,
            occurred_at: ms,
            tz: TZ.into(),
            person_id: id(7),
            session_id: None,
            supersedes_id: None,
            payload,
        });
        event_id
    }

    pub fn watered(&mut self, on: &str) -> Id {
        self.push(EventKind::Done, Some(Task::Water), on, Payload::Empty {})
    }

    pub fn checked(&mut self, on: &str, soil: Soil) -> Id {
        self.push(
            EventKind::Check,
            Some(Task::Water),
            on,
            Payload::Check {
                soil,
                symptoms: vec![],
            },
        )
    }

    pub fn checked_with(&mut self, on: &str, soil: Soil, symptoms: &[Symptom]) -> Id {
        self.push(
            EventKind::Check,
            Some(Task::Water),
            on,
            Payload::Check {
                soil,
                symptoms: symptoms.to_vec(),
            },
        )
    }

    pub fn snoozed(&mut self, on: &str, until: &str) -> Id {
        self.push(
            EventKind::Snooze,
            Some(Task::Water),
            on,
            Payload::Snooze { until: day(until) },
        )
    }

    pub fn skipped(&mut self, on: &str) -> Id {
        self.push(
            EventKind::Skip,
            Some(Task::Water),
            on,
            Payload::Skip { reason: None },
        )
    }

    pub fn withdraw(&mut self, target: Id, on: &str) -> Id {
        self.next += 1;
        let ms = day(on).utc_ms_at(9, 0, TZ).unwrap() + self.next as i64;
        let event_id = id(self.next);
        self.events.push(Event {
            id: event_id,
            plant_id: id(100),
            task: None,
            kind: EventKind::Withdraw,
            occurred_at: ms,
            tz: TZ.into(),
            person_id: id(7),
            session_id: None,
            supersedes_id: Some(target),
            payload: Payload::Empty {},
        });
        event_id
    }
}
