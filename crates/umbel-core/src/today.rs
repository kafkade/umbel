//! Today (spec FR-005): the plans due today, the ones overdue under Earlier, what was done
//! today; later checks stay off the list.

use crate::ids::Id;
use crate::model::{Confidence, EventKind, Schedule, Symptom, Task};
use crate::reason::{Reason, RhythmMark};
use crate::schedule::{Dated, reason_on};
use crate::time::LocalDate;

/// Where a plan sits on Today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Due,
    Earlier,
    DoneToday,
}

/// One row: a plan of a plant, its reason and its ruler.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub plan_id: Id,
    pub plant_id: Id,
    pub task: Task,
    pub section: Section,
    pub reason: Reason,
    pub mark: RhythmMark,
}

/// A plan as Today sees it: its schedule and its plant's events.
pub struct PlanState<'a> {
    pub plant_id: Id,
    pub task: Task,
    pub schedule: &'a Schedule,
    pub events: &'a [Dated<'a>],
}

fn mark(state: &PlanState<'_>, today: LocalDate) -> RhythmMark {
    let watered = last_watered(state.events);
    let since = watered.map(|w| w.days_until(today).max(0) as u32);
    let s = state.schedule;
    let relative = |d: LocalDate| watered.map_or(0, |w| w.days_until(d).max(0) as u32);
    let symptom = state
        .events
        .iter()
        .rev()
        .take_while(|d| !(d.event.kind == EventKind::Done && d.event.task == Some(Task::Water)))
        .find_map(|d| match &d.event.payload {
            crate::model::Payload::Check { symptoms, .. } => symptoms.first().copied(),
            _ => None,
        });
    RhythmMark {
        days_since_watering: since,
        window_from: relative(s.window_from),
        window_to: relative(s.window_to),
        first_guess: s.confidence == Confidence::FirstGuess,
        symptom: symptom.or(None::<Symptom>),
    }
}

/// The last watering in `events`.
pub fn last_watered(events: &[Dated<'_>]) -> Option<LocalDate> {
    events
        .iter()
        .rev()
        .find(|d| d.event.kind == EventKind::Done && d.event.task == Some(Task::Water))
        .map(|d| d.on)
}

/// Care done today for this plan (a watering, a feed, a check-in).
fn done_today(state: &PlanState<'_>, today: LocalDate) -> bool {
    state.events.iter().any(|d| {
        d.on == today
            && d.event.task == Some(state.task)
            && matches!(d.event.kind, EventKind::Done | EventKind::Check)
    })
}

/// The rows for `today`, in section order and then by plan id for a stable list.
pub fn rows(states: &[PlanState<'_>], today: LocalDate) -> Vec<Row> {
    let mut rows: Vec<Row> = states
        .iter()
        .filter_map(|state| {
            let next = state.schedule.next_check_on;
            let section = if done_today(state, today) && next > today {
                Section::DoneToday
            } else if next == today {
                Section::Due
            } else if next < today {
                Section::Earlier
            } else {
                return None;
            };
            let reason = match section {
                Section::DoneToday => match &state.schedule.reason.reason {
                    // Watered today: say when the next check is.
                    Reason::FirstGuess { .. }
                    | Reason::CheckSoil { .. }
                    | Reason::Learned { .. } => Reason::Watered { next_on: next },
                    other => other.clone(),
                },
                _ => reason_on(state.schedule, last_watered(state.events), today),
            };
            Some(Row {
                plan_id: state.schedule.plan_id,
                plant_id: state.plant_id,
                task: state.task,
                section,
                reason,
                mark: mark(state, today),
            })
        })
        .collect();
    let order = |s: Section| match s {
        Section::Due => 0,
        Section::Earlier => 1,
        Section::DoneToday => 2,
    };
    rows.sort_by(|a, b| {
        order(a.section)
            .cmp(&order(b.section))
            .then(a.plant_id.cmp(&b.plant_id))
            .then(a.plan_id.cmp(&b.plan_id))
    });
    rows
}

/// The next day after `today` with anything due, for the all-done state.
pub fn next_up(schedules: &[&Schedule], today: LocalDate) -> Option<LocalDate> {
    schedules
        .iter()
        .map(|s| s.next_check_on)
        .filter(|d| *d > today)
        .min()
}
