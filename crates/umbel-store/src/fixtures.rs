//! Test and development data (tasks T026): plants, plans and their history, written through
//! the library's schema. Compiled only with the `fixtures` feature; never in a release app.
//!
//! Due states come from watering events on the general entry (first check 3–5 days after a
//! watering, so a first guess of 4 days): watered 4 days ago is due today, 7 days ago is
//! earlier, 1 day ago is later.

use rusqlite::{Transaction, params};
use umbel_core::model::{CarePlan, EventKind, Mode, Payload, SettingKey, Soil, Task};
use umbel_core::{Hlc, Id, LocalDate};

use crate::error::{Error, Result};
use crate::library::{Library, Now};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixture {
    /// Two plants due, one earlier, one later.
    TodayMixed,
    /// One plant with watering, a root check and a feed all due today.
    CareDue,
    /// Twenty plants, five due.
    TwentyPlants,
    /// Two hundred plants with two years of history; one plant has 50 photos.
    TwoHundredPlants,
}

impl Fixture {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "today-mixed" => Some(Fixture::TodayMixed),
            "care-due" => Some(Fixture::CareDue),
            "twenty-plants" => Some(Fixture::TwentyPlants),
            "two-hundred-plants" => Some(Fixture::TwoHundredPlants),
            _ => None,
        }
    }
}

/// A small synthetic photo: a 16 × 16 leaf-green PNG. No camera, no metadata.
const SYNTHETIC_PHOTO: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x10, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x91, 0x68,
    0x36, 0x00, 0x00, 0x00, 0x16, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0xe8, 0xdf, 0x5a, 0x4c,
    0x12, 0x62, 0x18, 0xd5, 0x30, 0xaa, 0x61, 0xf8, 0x6a, 0x00, 0x00, 0x7e, 0x70, 0xb7, 0x10, 0x7d,
    0x88, 0x22, 0xba, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

const ROOMS: [&str; 8] = [
    "Kitchen",
    "Living room",
    "Bedroom",
    "Bathroom",
    "Hall",
    "Study",
    "Landing",
    "Spare room",
];
const NAMES: [&str; 10] = [
    "Fern",
    "Pothos",
    "Monstera",
    "Snake plant",
    "Peace lily",
    "ZZ",
    "Calathea",
    "Pilea",
    "Rubber plant",
    "Spider plant",
];

/// One plant to write: its name, room, and the days ago it was last watered.
struct Spec {
    name: String,
    room: usize,
    watered_days_ago: i64,
}

struct Writer<'a> {
    tx: &'a Transaction<'a>,
    me: Id,
    tz: String,
    hlc: Hlc,
    seq: u32,
}

impl Writer<'_> {
    fn id(&mut self, at_ms: i64) -> Id {
        self.seq = self.seq.wrapping_add(1);
        let mut random = [0u8; 10];
        random[..4].copy_from_slice(&self.seq.to_be_bytes());
        if getrandom::fill(&mut random[4..]).is_err() {
            random[4] = 0x5a;
        }
        Id::new_v7(at_ms.max(0) as u64, random)
    }

    fn tick(&mut self, at_ms: i64) -> i64 {
        self.hlc = self.hlc.tick(at_ms.max(0) as u64);
        self.hlc.raw() as i64
    }

    fn at(&self, day: LocalDate, hour: u32) -> Result<i64> {
        day.utc_ms_at(hour, 0, &self.tz)
            .map_err(|_| Error::Invalid("Now.tz"))
    }

    fn place(&mut self, name: &str, sort: i64, at_ms: i64) -> Result<Id> {
        let id = self.id(at_ms);
        let hlc = self.tick(at_ms);
        self.tx.execute(
            "INSERT INTO place (id, name, kind, sort, created_by, hlc) VALUES (?1, ?2, 'room', ?3, ?4, ?5)",
            params![id.as_bytes(), name, sort, self.me.as_bytes(), hlc],
        )?;
        Ok(id)
    }

    fn plant(&mut self, name: &str, place: Id, started: LocalDate) -> Result<Id> {
        let at = self.at(started, 9)?;
        let id = self.id(at);
        let hlc = self.tick(at);
        self.tx.execute(
            "INSERT INTO plant (id, name, place_id, created_by, hlc) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                id.as_bytes(),
                name,
                place.as_bytes(),
                self.me.as_bytes(),
                hlc
            ],
        )?;
        for (task, mode, days, active) in CarePlan::defaults() {
            let plan = self.id(at);
            let hlc = self.tick(at);
            CarePlan::check_mode(mode, days)?;
            self.tx.execute(
                "INSERT INTO care_plan (id, plant_id, task, mode, pinned_days, seasonal, active,
                     started_on, created_by, hlc)
                 VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?7, ?8, ?9)",
                params![
                    plan.as_bytes(),
                    id.as_bytes(),
                    task.as_str(),
                    match mode {
                        Mode::Learned => "learned",
                        Mode::Pinned => "pinned",
                    },
                    days,
                    active,
                    started.to_string(),
                    self.me.as_bytes(),
                    hlc
                ],
            )?;
        }
        Ok(id)
    }

    fn event(
        &mut self,
        plant: Id,
        task: Option<Task>,
        kind: EventKind,
        at_ms: i64,
        session: Option<Id>,
        payload: &Payload,
    ) -> Result<()> {
        let id = self.id(at_ms);
        self.tx.execute(
            "INSERT INTO event (id, plant_id, task, kind, occurred_at, tz, person_id, session_id, payload)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                id.as_bytes(),
                plant.as_bytes(),
                task.map(Task::as_str),
                kind.as_str(),
                at_ms,
                self.tz,
                self.me.as_bytes(),
                session.map(|s| s.as_bytes().to_vec()),
                payload.to_json()
            ],
        )?;
        Ok(())
    }

    /// A "dry enough" check and the watering it led to, sharing a session (spec FR-011).
    fn watering(&mut self, plant: Id, day: LocalDate) -> Result<()> {
        let at = self.at(day, 8)?;
        let session = Some(self.id(at));
        let check = Payload::Check {
            soil: Soil::DryEnough,
            symptoms: vec![],
        };
        self.event(
            plant,
            Some(Task::Water),
            EventKind::Check,
            at,
            session,
            &check,
        )?;
        self.event(
            plant,
            Some(Task::Water),
            EventKind::Done,
            at + 1,
            session,
            &Payload::Empty {},
        )
    }

    fn still_damp(&mut self, plant: Id, day: LocalDate) -> Result<()> {
        let at = self.at(day, 8)?;
        let check = Payload::Check {
            soil: Soil::StillDamp,
            symptoms: vec![],
        };
        self.event(plant, Some(Task::Water), EventKind::Check, at, None, &check)
    }

    fn photo(&mut self, plant: Id, day: LocalDate, caption: Option<&str>) -> Result<()> {
        let at = self.at(day, 18)?;
        let id = self.id(at);
        let hlc = self.tick(at);
        self.tx.execute(
            "INSERT INTO photo (id, plant_id, taken_at, tz, image, thumb, width, height, caption, created_by, hlc)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5, 16, 16, ?6, ?7, ?8)",
            params![
                id.as_bytes(),
                plant.as_bytes(),
                at,
                self.tz,
                SYNTHETIC_PHOTO,
                caption,
                self.me.as_bytes(),
                hlc
            ],
        )?;
        Ok(())
    }
}

fn specs(fixture: Fixture) -> Vec<Spec> {
    let spec = |i: usize, room: usize, watered_days_ago: i64| Spec {
        name: format!(
            "{}{}",
            NAMES[i % NAMES.len()],
            if i >= NAMES.len() {
                format!(" {}", i / NAMES.len() + 1)
            } else {
                String::new()
            }
        ),
        room,
        watered_days_ago,
    };
    match fixture {
        Fixture::TodayMixed => vec![spec(0, 0, 4), spec(1, 1, 4), spec(2, 1, 7), spec(3, 2, 1)],
        Fixture::CareDue => vec![spec(2, 1, 4)],
        Fixture::TwentyPlants => (0..20)
            .map(|i| spec(i, i % 4, if i < 5 { 4 } else { 1 + (i as i64 % 2) }))
            .collect(),
        Fixture::TwoHundredPlants => (0..200)
            .map(|i| spec(i, i % ROOMS.len(), [1, 2, 4, 7][i % 4]))
            .collect(),
    }
}

impl Library {
    /// Writes `fixture` into an empty library, as of `today`, in one transaction.
    pub fn load_fixture(&mut self, fixture: Fixture, today: LocalDate, now: &Now) -> Result<()> {
        let plants: i64 = self
            .conn()
            .query_row("SELECT count(*) FROM plant", [], |row| row.get(0))?;
        if plants > 0 {
            return Err(Error::Invalid("fixture"));
        }
        let me = self.me();
        let hlc = self.tick(now);
        let tz = now.tz.clone();
        self.write(|tx| {
            let mut w = Writer {
                tx,
                me,
                tz,
                hlc,
                seq: 0,
            };
            let history_days: i64 = match fixture {
                Fixture::TwoHundredPlants => 730,
                _ => 30,
            };
            let started = today.plus_days(-history_days);
            let start_ms = w.at(started, 9)?;
            let specs = specs(fixture);
            let rooms = specs.iter().map(|s| s.room).max().unwrap_or(0) + 1;
            let mut places = Vec::new();
            for (sort, name) in ROOMS.iter().take(rooms).enumerate() {
                places.push(w.place(name, sort as i64, start_ms)?);
            }
            for (index, spec) in specs.iter().enumerate() {
                let plant = w.plant(&spec.name, places[spec.room], started)?;
                // Earlier cycles: a watering every 5 days back from the last, with a
                // "still damp" check two days after each, then the last watering.
                let last = today.plus_days(-spec.watered_days_ago);
                let mut day = last.plus_days(-5);
                let mut earlier = Vec::new();
                while day >= started {
                    earlier.push(day);
                    day = day.plus_days(-5);
                }
                for &watered in earlier.iter().rev() {
                    w.watering(plant, watered)?;
                    let damp = watered.plus_days(2);
                    if fixture == Fixture::TwoHundredPlants && damp < last {
                        w.still_damp(plant, damp)?;
                    }
                }
                w.watering(plant, last)?;
                if matches!(
                    fixture,
                    Fixture::TodayMixed | Fixture::CareDue | Fixture::TwentyPlants
                ) {
                    // These fix what's due today whatever the month, so their seasons are off.
                    w.tx.execute(
                        "UPDATE care_plan SET seasonal = 0 WHERE plant_id = ?1",
                        params![plant.as_bytes()],
                    )?;
                }
                if fixture == Fixture::CareDue {
                    // The root check and the feed come round today.
                    w.tx.execute(
                        "UPDATE care_plan SET started_on = ?2 WHERE plant_id = ?1 AND task = 'root_check'",
                        params![plant.as_bytes(), today.plus_days(-i64::from(CarePlan::ROOT_CHECK_DAYS)).to_string()],
                    )?;
                    w.tx.execute(
                        "UPDATE care_plan SET active = 1, started_on = ?2 WHERE plant_id = ?1 AND task = 'fertilise'",
                        params![plant.as_bytes(), today.plus_days(-21).to_string()],
                    )?;
                }
                if fixture == Fixture::TwoHundredPlants && index == 0 {
                    for n in 0..50 {
                        let day = started.plus_days(n * 14);
                        let caption = (n % 5 == 0).then_some("New leaf");
                        w.photo(plant, day, caption)?;
                    }
                }
            }
            // A fixture library opens on Today: the hemisphere chosen and the first run done
            // (spec 002 data-model.md "Fixtures").
            let hlc = w.tick(start_ms);
            for (key, value) in [(SettingKey::Hemisphere, "north"), (SettingKey::FirstRun, "done")] {
                w.tx.execute(
                    "INSERT INTO setting (key, value, hlc) VALUES (?1, ?2, ?3)
                     ON CONFLICT (key) DO UPDATE SET value = excluded.value, hlc = excluded.hlc",
                    params![key.as_str(), value, hlc],
                )?;
            }
            w.tx.execute("DELETE FROM schedule", [])?;
            Ok(())
        })
    }
}
