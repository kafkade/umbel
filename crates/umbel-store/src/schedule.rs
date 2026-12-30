//! The schedule cache and Today (tasks T048; data-model.md "schedule"). A cached row is
//! used while its `algorithm` matches; anything that changes a schedule clears it in the
//! same transaction, and the next read computes it again (research R9).

use rusqlite::{OptionalExtension, params};
use umbel_core::model::{CarePlan, Confidence, Event, LibraryEntry, Schedule, Soil, Symptom};
use umbel_core::reason::{Explanation, Reason, RhythmMark};
use umbel_core::schedule::{ALGORITHM, effective, schedule_in};
use umbel_core::today::{PlanState, Section, next_up, rows};
use umbel_core::{Id, LocalDate};

use crate::care_library::CareLibrary;
use crate::error::{Error, Result};
use crate::events::{PLAN_SELECT, day_text, plan_row};
use crate::library::{Library, Now};
use crate::plants::{PlantRow, today};

/// One row of Today, with the plant it belongs to.
#[derive(Clone, Debug, PartialEq)]
pub struct TodayRow {
    pub plant: PlantRow,
    pub plan_id: Id,
    pub task: umbel_core::model::Task,
    pub section: Section,
    pub reason: Reason,
    pub mark: RhythmMark,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TodayList {
    pub date: LocalDate,
    pub rows: Vec<TodayRow>,
    /// The next day with anything due, when nothing is due today.
    pub next_up: Option<LocalDate>,
}

impl Library {
    pub(crate) fn entry_for(&self, plant: &PlantRow, care: &CareLibrary) -> Result<LibraryEntry> {
        let entry = match plant.species_id.as_deref() {
            Some(species) => care.entry(species)?,
            None => None,
        };
        match entry {
            Some(details) => Ok(details.entry),
            None => Ok(care
                .entry(LibraryEntry::GENERAL)?
                .ok_or(Error::Internal("care library"))?
                .entry),
        }
    }

    fn cached(&self, plan: Id) -> Result<Option<Schedule>> {
        let row = self
            .conn()
            .query_row(
                "SELECT next_check_on, window_from, window_to, rhythm_days, confidence, reason, algorithm
                 FROM schedule WHERE plan_id = ?1",
                [plan.as_bytes()],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, f64>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, String>(5)?,
                        r.get::<_, i64>(6)?,
                    ))
                },
            )
            .optional()?;
        let Some((next, from, to, rhythm, confidence, reason, algorithm)) = row else {
            return Ok(None);
        };
        if algorithm != ALGORITHM {
            return Ok(None);
        }
        let parsed = (|| {
            Some(Schedule {
                plan_id: plan,
                next_check_on: next.parse().ok()?,
                window_from: from.parse().ok()?,
                window_to: to.parse().ok()?,
                rhythm_days: rhythm,
                confidence: Confidence::parse(&confidence)?,
                reason: Explanation::from_json(&reason)?,
            })
        })();
        Ok(parsed)
    }

    /// A plan's schedule, from the cache or computed (and cached); `None` when inactive.
    pub fn schedule_for(
        &mut self,
        plan: &CarePlan,
        care: &CareLibrary,
        now: &Now,
    ) -> Result<Option<Schedule>> {
        if !plan.active {
            return Ok(None);
        }
        if let Some(cached) = self.cached(plan.id)? {
            return Ok(Some(cached));
        }
        let plant = self.plant(plan.plant_id)?;
        let entry = self.entry_for(&plant, care)?;
        let events = self.events(plan.plant_id)?;
        let dated = effective(&events);
        let Some(computed) = schedule_in(plan, &dated, &entry, today(now)?, self.hemisphere()?)
        else {
            return Ok(None);
        };
        let s = computed.clone();
        self.write(|tx| {
            tx.execute(
                "INSERT OR REPLACE INTO schedule (plan_id, next_check_on, window_from, window_to,
                     rhythm_days, confidence, reason, algorithm, computed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    plan.id.as_bytes(),
                    day_text(s.next_check_on),
                    day_text(s.window_from),
                    day_text(s.window_to),
                    s.rhythm_days,
                    s.confidence.as_str(),
                    s.reason.to_json(),
                    ALGORITHM,
                    now.utc_ms
                ],
            )?;
            Ok(())
        })?;
        Ok(Some(computed))
    }

    /// The schedule a watering check-in would give, without recording it: the check-in sheet
    /// names the day ("Still damp → Check again Thursday").
    pub fn preview_check_in(
        &mut self,
        plan: Id,
        soil: Soil,
        symptoms: &[Symptom],
        care: &CareLibrary,
        now: &Now,
    ) -> Result<Schedule> {
        let plan = self.plan(plan)?;
        let written = umbel_core::checkin::events(&plan, soil, symptoms, soil == Soil::DryEnough)
            .map_err(|_| Error::Invalid("CarePlan.task"))?;
        let plant = self.plant(plan.plant_id)?;
        let entry = self.entry_for(&plant, care)?;
        let mut events = self.events(plan.plant_id)?;
        for (n, (kind, payload)) in written.into_iter().enumerate() {
            events.push(Event {
                id: {
                    let mut bytes = [0xff; 16];
                    bytes[15] = n as u8;
                    Id::from_bytes(bytes)
                },
                plant_id: plan.plant_id,
                task: Some(plan.task),
                kind,
                occurred_at: now.utc_ms + n as i64,
                tz: now.tz.clone(),
                person_id: self.me(),
                session_id: None,
                supersedes_id: None,
                payload,
            });
        }
        schedule_in(
            &plan,
            &effective(&events),
            &entry,
            today(now)?,
            self.hemisphere()?,
        )
        .ok_or(Error::Invalid("CarePlan.active"))
    }

    /// The days with anything due from `from` for `days` days, assuming nothing more is done
    /// (research R7).
    pub fn reminders(
        &mut self,
        from: LocalDate,
        days: u32,
        care: &CareLibrary,
        now: &Now,
    ) -> Result<Vec<umbel_core::reminders::ReminderDay>> {
        let plans: Vec<CarePlan> = {
            let mut statement = self.conn().prepare_cached(&format!(
                "{PLAN_SELECT} WHERE active = 1 AND plant_id IN (SELECT id FROM plant WHERE archived_at IS NULL)"
            ))?;
            statement
                .query_map([], plan_row)?
                .collect::<rusqlite::Result<_>>()?
        };
        let mut due = Vec::new();
        for plan in &plans {
            if let Some(s) = self.schedule_for(plan, care, now)? {
                due.push((plan.plant_id, s.next_check_on));
            }
        }
        Ok(umbel_core::reminders::reminders(&due, from, days))
    }

    /// Today for the person's local day: due, earlier and done today; archived plants and
    /// later checks stay off it (spec FR-005).
    pub fn today(&mut self, care: &CareLibrary, now: &Now) -> Result<TodayList> {
        let date = today(now)?;
        let plants = self.plants(false)?;
        let mut all_plans: Vec<CarePlan> = Vec::new();
        {
            let mut statement = self.conn().prepare_cached(&format!(
                "{PLAN_SELECT} WHERE active = 1 AND plant_id IN (SELECT id FROM plant WHERE archived_at IS NULL)"
            ))?;
            let found = statement.query_map([], plan_row)?;
            for plan in found {
                all_plans.push(plan?);
            }
        }
        let mut schedules = Vec::new();
        for plan in &all_plans {
            if let Some(s) = self.schedule_for(plan, care, now)? {
                schedules.push((plan.clone(), s));
            }
        }
        let mut out = Vec::new();
        for plant in &plants {
            let events = self.events(plant.id)?;
            let dated = effective(&events);
            let states: Vec<PlanState<'_>> = schedules
                .iter()
                .filter(|(p, _)| p.plant_id == plant.id)
                .map(|(p, s)| PlanState {
                    plant_id: plant.id,
                    task: p.task,
                    schedule: s,
                    events: &dated,
                })
                .collect();
            for row in rows(&states, date) {
                out.push(TodayRow {
                    plant: plant.clone(),
                    plan_id: row.plan_id,
                    task: row.task,
                    section: row.section,
                    reason: row.reason,
                    mark: row.mark,
                });
            }
        }
        let order = |s: Section| match s {
            Section::Due => 0,
            Section::Earlier => 1,
            Section::DoneToday => 2,
        };
        out.sort_by(|a, b| {
            order(a.section)
                .cmp(&order(b.section))
                .then(
                    a.plant
                        .name
                        .to_lowercase()
                        .cmp(&b.plant.name.to_lowercase()),
                )
                .then(a.plan_id.cmp(&b.plan_id))
        });
        let refs: Vec<&Schedule> = schedules.iter().map(|(_, s)| s).collect();
        Ok(TodayList {
            date,
            next_up: next_up(&refs, date),
            rows: out,
        })
    }
}
