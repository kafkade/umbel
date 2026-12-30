//! The schedule engine (research R4): from a plan, its plant's events, the library entry and
//! today, the next check, its window, the rhythm, the confidence and the reason. Pure and
//! deterministic: the same history always gives the same schedule (spec FR-020).
//!
//! The first look, starting values, pins, one-off dates (snoozes, skips, check-ins), the
//! learning from each watering cycle, the change rule, and seasons.

use crate::checkin::after_check;
use crate::model::{
    CarePlan, Confidence, Event, EventKind, Hemisphere, LibraryEntry, Mode, Payload, Rest,
    Schedule, Soil, Task,
};
use crate::reason::{Explanation, Reason};
use crate::seasons::{factor, rest_ends, resting};
use crate::time::LocalDate;

/// Bumped whenever these rules change; cached schedules from an older version are recomputed.
pub const ALGORITHM: i64 = 5;

/// An event with its local day, as the engine reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Dated<'a> {
    pub event: &'a Event,
    pub on: LocalDate,
}

/// Drops withdrawn events and the withdrawals themselves, and dates the rest in their own
/// time zone (spec edge case "Time zones"). Events come in log order.
pub fn effective(events: &[Event]) -> Vec<Dated<'_>> {
    let withdrawn = withdrawn(events);
    events
        .iter()
        .filter(|e| e.kind != EventKind::Withdraw && !withdrawn.contains(&e.id))
        .filter_map(|e| {
            crate::time::LocalDate::at(e.occurred_at, &e.tz)
                .ok()
                .map(|on| Dated { event: e, on })
        })
        .collect()
}

/// The events withdrawn by a withdrawal that still stands. A withdrawal can itself be
/// withdrawn (undoing a correction or a removal), so a withdrawal stands unless a standing
/// withdrawal targets it; this doesn't depend on the order of events written in the same
/// moment.
pub fn withdrawn(events: &[Event]) -> std::collections::HashSet<crate::ids::Id> {
    use std::collections::{HashMap, HashSet};
    let mut by: HashMap<crate::ids::Id, Vec<crate::ids::Id>> = HashMap::new();
    let mut targets: HashMap<crate::ids::Id, crate::ids::Id> = HashMap::new();
    for e in events.iter().filter(|e| e.kind == EventKind::Withdraw) {
        if let Some(target) = e.supersedes_id {
            by.entry(target).or_default().push(e.id);
            targets.insert(e.id, target);
        }
    }
    fn stands(
        id: crate::ids::Id,
        by: &HashMap<crate::ids::Id, Vec<crate::ids::Id>>,
        memo: &mut HashMap<crate::ids::Id, bool>,
        depth: usize,
    ) -> bool {
        if let Some(known) = memo.get(&id) {
            return *known;
        }
        // Withdrawals only target earlier events, so chains end; the depth guards a damaged log.
        let alive = depth > 64
            || !by
                .get(&id)
                .is_some_and(|ws| ws.iter().any(|w| stands(*w, by, memo, depth + 1)));
        memo.insert(id, alive);
        alive
    }
    let mut memo = HashMap::new();
    let mut dead = HashSet::new();
    for (withdrawal, target) in &targets {
        if stands(*withdrawal, &by, &mut memo, 0) {
            dead.insert(*target);
        }
    }
    dead
}

/// Half up, at least one day.
pub fn whole_days(days: f64) -> i64 {
    (days + 0.5).floor().max(1.0) as i64
}

fn midpoint(min: u32, max: u32) -> f64 {
    (f64::from(min) + f64::from(max)) / 2.0
}

/// What replaying a learned plan's history gives (research R4, "Cycles", "Learning",
/// "Changes").
#[derive(Clone, Debug, PartialEq)]
struct Learning {
    /// The season-free rhythm in days.
    rhythm: f64,
    /// Observations since the start or the last change.
    observations: u32,
    /// A move, repot or new light has happened.
    changed: bool,
    /// New observations still needed before the learned rhythm is trusted again after a
    /// change; until then the lower of it and the starting value is used.
    cautious: u32,
    /// The day of a change since the last watering: the next check is no later than this
    /// plus the entry's `first_check_min` until the next watering.
    cap_from: Option<LocalDate>,
    last_watered: Option<LocalDate>,
    /// The hemisphere when seasons apply to this plan.
    season: Option<Hemisphere>,
}

impl Learning {
    fn start(entry: &LibraryEntry, season: Option<Hemisphere>) -> Self {
        Self {
            season,
            rhythm: midpoint(entry.first_check_min, entry.first_check_max),
            observations: 0,
            changed: false,
            cautious: 0,
            cap_from: None,
            last_watered: None,
        }
    }

    /// The rhythm the next check uses.
    fn used(&self, entry: &LibraryEntry) -> f64 {
        let start = midpoint(entry.first_check_min, entry.first_check_max);
        if self.cautious > 0 {
            self.rhythm.min(start)
        } else {
            self.rhythm
        }
    }

    /// The rhythm on `date`, with the season's lengthening.
    fn seasonal(&self, entry: &LibraryEntry, date: LocalDate) -> f64 {
        self.used(entry) * factor(date, self.season)
    }

    /// The next check from the last watering, before any one-off date.
    fn due(&self, entry: &LibraryEntry) -> Option<LocalDate> {
        let watered = self.last_watered?;
        let mut next = watered.plus_days(whole_days(self.seasonal(entry, watered)));
        if let Some(changed) = self.cap_from {
            next = next.min(changed.plus_days(i64::from(entry.first_check_min)));
        }
        Some(next)
    }

    fn confidence(&self) -> Confidence {
        match (self.observations, self.changed) {
            (0, false) => Confidence::FirstGuess,
            (n, _) if n >= 3 => Confidence::Learned,
            _ => Confidence::Learning,
        }
    }

    fn learn(&mut self, observed: f64, entry: &LibraryEntry, shorten_only: bool) {
        if shorten_only && observed >= self.rhythm {
            return;
        }
        let min = f64::from(entry.min_days.max(1));
        let max = f64::from(entry.max_days.max(entry.min_days.max(1)));
        self.rhythm = (self.rhythm + ALPHA * (observed - self.rhythm)).clamp(min, max);
        self.observations += 1;
        self.cautious = self.cautious.saturating_sub(1);
    }
}

/// How far each observation moves the rhythm (research R4, D2 = A).
pub const ALPHA: f64 = 0.5;

/// One watering cycle as the engine reads it.
#[derive(Default)]
struct Cycle {
    last_damp: Option<LocalDate>,
    first_dry: Option<LocalDate>,
    /// "Still damp" answers so far, for the recheck.
    damp: u32,
    /// The date due right now, one-off dates included, to tell a late check-in.
    due: Option<LocalDate>,
    /// A snooze or skip happened, or the dry check came late: the cycle can only shorten.
    tainted: bool,
}

/// Replays a learned watering plan: each watering closes a cycle, whose last "still damp"
/// and first "dry enough" bound when the soil became dry enough (research R4).
fn replay(events: &[&Dated<'_>], entry: &LibraryEntry, season: Option<Hemisphere>) -> Learning {
    let mut state = Learning::start(entry, season);
    let mut cycle = Cycle::default();
    for d in events {
        match (&d.event.kind, &d.event.payload) {
            (EventKind::Done, _) => {
                if let Some(start) = state.last_watered {
                    // Observations go back to a season-free rhythm, so a winter cycle isn't
                    // counted twice (research R4, FR-022).
                    let f = factor(start, state.season);
                    let days = |day: LocalDate| start.days_until(day) as f64 / f;
                    match (cycle.last_damp, cycle.first_dry) {
                        (Some(damp), Some(dry)) if damp < dry => {
                            let observed = (days(damp) + days(dry)) / 2.0;
                            state.learn(observed, entry, cycle.tainted);
                        }
                        (_, Some(dry)) => state.learn(days(dry), entry, true),
                        _ => {}
                    }
                }
                state.last_watered = Some(d.on);
                state.cap_from = None;
                cycle = Cycle {
                    due: state.due(entry),
                    ..Cycle::default()
                };
            }
            (EventKind::Check, Payload::Check { soil, symptoms }) => {
                if *soil == Soil::DryEnough && cycle.first_dry.is_none() {
                    cycle.first_dry = Some(d.on);
                    if cycle.due.is_some_and(|due| d.on > due) {
                        cycle.tainted = true;
                    }
                }
                if *soil == Soil::StillDamp && cycle.first_dry.is_none() {
                    cycle.last_damp = Some(d.on);
                }
                if *soil == Soil::StillDamp {
                    cycle.damp += 1;
                }
                if *soil != Soil::DryEnough {
                    let current = cycle.due.unwrap_or(d.on);
                    cycle.due =
                        Some(after_check(d.on, *soil, symptoms, cycle.damp, entry, current).0);
                }
            }
            (EventKind::Snooze, Payload::Snooze { until }) => {
                cycle.tainted = true;
                cycle.due = Some(*until);
            }
            (EventKind::Skip, _) => {
                cycle.tainted = true;
                cycle.due = Some(d.on.plus_days(whole_days(state.seasonal(entry, d.on))));
            }
            (EventKind::Change, _) => {
                state.observations = 0;
                state.changed = true;
                state.cautious = 2;
                state.cap_from = Some(d.on);
                cycle.due = state.due(entry).or(cycle.due);
            }
            _ => {}
        }
    }
    state
}

/// The schedule for `plan` with no seasons, or `None` for a plan that isn't active.
pub fn schedule(
    plan: &CarePlan,
    events: &[Dated<'_>],
    entry: &LibraryEntry,
    today: LocalDate,
) -> Option<Schedule> {
    schedule_in(plan, events, entry, today, None)
}

/// The schedule for `plan` in the person's `hemisphere`; seasons apply only when one is
/// chosen and the plan's seasons are on (FR-021 to FR-023).
pub fn schedule_in(
    plan: &CarePlan,
    events: &[Dated<'_>],
    entry: &LibraryEntry,
    today: LocalDate,
    hemisphere: Option<Hemisphere>,
) -> Option<Schedule> {
    if !plan.active {
        return None;
    }
    let season = hemisphere.filter(|_| plan.seasonal);
    let learns = plan.mode == Mode::Learned && plan.task == Task::Water;
    // A plan's own events; a learned watering plan also hears about moves and repots.
    let mine: Vec<&Dated<'_>> = events
        .iter()
        .filter(|d| {
            d.event.task == Some(plan.task) || (learns && d.event.kind == EventKind::Change)
        })
        .collect();
    let last_done = mine
        .iter()
        .rev()
        .find(|d| d.event.kind == EventKind::Done)
        .map(|d| d.on);

    let mut lengthened = false;
    let (mut next, window, rhythm, confidence, mut reason) = match plan.mode {
        Mode::Pinned => {
            let days = plan.pinned_days.unwrap_or(CarePlan::ROOT_CHECK_DAYS);
            let anchor = last_done.map_or(plan.started_on, |d| d.max(plan.started_on));
            let next = anchor.plus_days(i64::from(days));
            (
                next,
                (next, next),
                f64::from(days),
                Confidence::Pinned,
                Reason::Pinned { days },
            )
        }
        Mode::Learned => {
            let learned = replay(&mine, entry, season);
            let confidence = learned.confidence();
            match (learned.last_watered, learned.due(entry)) {
                (Some(watered), Some(next)) => {
                    let rhythm = learned.seasonal(entry, watered);
                    let f = factor(watered, season);
                    let since = watered.days_until(today).max(0) as u32;
                    let window = if confidence == Confidence::FirstGuess {
                        (
                            watered.plus_days(whole_days(f64::from(entry.first_check_min) * f)),
                            watered.plus_days(whole_days(f64::from(entry.first_check_max) * f)),
                        )
                    } else {
                        (
                            next.plus_days(-1).max(watered.plus_days(1)),
                            next.plus_days(1),
                        )
                    };
                    let reason = if confidence == Confidence::FirstGuess {
                        Reason::FirstGuess {
                            days_since_watering: since,
                        }
                    } else {
                        Reason::Learned {
                            rhythm_days: rhythm,
                            checks: learned.observations,
                        }
                    };
                    lengthened = whole_days(rhythm) > whole_days(learned.used(entry));
                    (next, window, rhythm, confidence, reason)
                }
                // A new plant: a first look on the day it was added (research R4); after a
                // change with no watering yet, no later than the change's cap.
                _ => {
                    let rhythm = learned.used(entry);
                    let first = learned.cap_from.map_or(plan.started_on, |c| {
                        plan.started_on
                            .max(c)
                            .min(c.plus_days(i64::from(entry.first_check_min)))
                    });
                    (first, (first, first), rhythm, confidence, Reason::NewPlant)
                }
            }
        }
    };

    // Feeding pauses while a plant that rests is resting (FR-022).
    if plan.task == Task::Fertilise
        && entry.rest == Rest::Winter
        && let Some(h) = season
        && resting(next.max(today), h)
    {
        next = rest_ends(next.max(today), h);
        reason = Reason::Resting;
    }

    // One-off dates since the last care, in log order; each later one replaces the date
    // before it, and a symptom only brings it sooner (research R4, "One-off dates").
    // A symptom found with "dry enough" belongs to the check-in that watered: it still
    // brings the next check forward (FR-013).
    let since_care = match mine.iter().rposition(|d| d.event.kind == EventKind::Done) {
        Some(i) => {
            let done = mine[i].event;
            let start = mine[..i]
                .iter()
                .rposition(|d| {
                    d.event.kind == EventKind::Check
                        && done.session_id.is_some()
                        && d.event.session_id == done.session_id
                })
                .unwrap_or(i + 1);
            if start < i {
                // The check comes first, then everything after the watering.
                let mut v: Vec<&Dated<'_>> = vec![mine[start]];
                v.extend(mine[i + 1..].iter().copied());
                v
            } else {
                mine[i + 1..].to_vec()
            }
        }
        None => mine.clone(),
    };
    let mut damp_in_cycle = 0;
    for d in &since_care {
        match (&d.event.kind, &d.event.payload) {
            (EventKind::Snooze, Payload::Snooze { until }) => {
                next = *until;
                reason = Reason::Snoozed { until: *until };
            }
            (EventKind::Skip, _) => {
                next = d.on.plus_days(whole_days(rhythm));
                reason = Reason::Skipped { next_on: next };
            }
            // "Dry enough" comes with its watering, which sets the date.
            (EventKind::Check, Payload::Check { soil, symptoms })
                if *soil != Soil::DryEnough || !symptoms.is_empty() =>
            {
                if *soil == Soil::StillDamp {
                    damp_in_cycle += 1;
                }
                let (n, r) = after_check(d.on, *soil, symptoms, damp_in_cycle, entry, next);
                next = n;
                reason = r;
            }
            _ => {}
        }
    }

    Some(Schedule {
        plan_id: plan.id,
        next_check_on: next,
        window_from: window.0,
        window_to: window.1,
        rhythm_days: rhythm,
        confidence,
        reason: Explanation {
            reason,
            seasonal: lengthened,
        },
    })
}

/// The reason Today shows for a schedule on `today`: overdue ones say since when, calmly.
pub fn reason_on(schedule: &Schedule, last_watered: Option<LocalDate>, today: LocalDate) -> Reason {
    if schedule.next_check_on < today {
        return Reason::DueSince {
            date: schedule.next_check_on,
        };
    }
    match (&schedule.reason.reason, last_watered) {
        (Reason::Learned { .. }, Some(w)) => Reason::CheckSoil {
            days_since_watering: w.days_until(today).max(0) as u32,
        },
        (Reason::FirstGuess { .. }, Some(w)) => Reason::FirstGuess {
            days_since_watering: w.days_until(today).max(0) as u32,
        },
        // A one-off date that has arrived reads as an ordinary check.
        (
            Reason::Skipped { .. }
            | Reason::Snoozed { .. }
            | Reason::StillDamp { .. }
            | Reason::NotSure,
            None,
        ) if schedule.next_check_on == today => Reason::NewPlant,
        (
            Reason::Skipped { .. }
            | Reason::Snoozed { .. }
            | Reason::StillDamp { .. }
            | Reason::NotSure,
            Some(w),
        ) if schedule.next_check_on == today => match schedule.confidence {
            Confidence::FirstGuess => Reason::FirstGuess {
                days_since_watering: w.days_until(today).max(0) as u32,
            },
            _ => Reason::CheckSoil {
                days_since_watering: w.days_until(today).max(0) as u32,
            },
        },
        (other, _) => other.clone(),
    }
}

/// Whether `task` is watering, whose check-ins teach the rhythm.
pub fn is_water(task: Task) -> bool {
    task == Task::Water
}
