//! Check-in rules (research R4; spec FR-010 to FR-014): what a check-in records, and the
//! one-off date it sets until the next watering.

use crate::model::{CarePlan, EventKind, LibraryEntry, Payload, Soil, Symptom, Task};
use crate::reason::Reason;
use crate::time::LocalDate;

/// A check-in that doesn't fit its plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckInError {
    /// Only watering asks about the soil; other care is recorded with `done`.
    NotWatering,
    /// "Dry enough" always waters in the same step, and nothing else does (FR-011).
    WaterNowOnlyWhenDry,
}

/// The events a check-in writes, in order: the check, then the watering for "dry enough".
/// Both share one session id, so undo withdraws them together.
pub fn events(
    plan: &CarePlan,
    soil: Soil,
    symptoms: &[Symptom],
    water_now: bool,
) -> Result<Vec<(EventKind, Payload)>, CheckInError> {
    if plan.task != Task::Water {
        return Err(CheckInError::NotWatering);
    }
    if water_now != (soil == Soil::DryEnough) {
        return Err(CheckInError::WaterNowOnlyWhenDry);
    }
    let mut unique: Vec<Symptom> = Vec::new();
    for s in symptoms {
        if !unique.contains(s) {
            unique.push(*s);
        }
    }
    let mut out = vec![(
        EventKind::Check,
        Payload::Check {
            soil,
            symptoms: unique,
        },
    )];
    if water_now {
        out.push((EventKind::Done, Payload::Empty {}));
    }
    Ok(out)
}

/// The next check after a check-in on `on` that didn't water, given the date that was
/// `current` before it and how many "still damp" answers this cycle has had, this one
/// included. Within one check-in, the first that applies wins: a symptom, then "not sure",
/// then "still damp" (research R4).
pub fn after_check(
    on: LocalDate,
    soil: Soil,
    symptoms: &[Symptom],
    damp_in_cycle: u32,
    entry: &LibraryEntry,
    current: LocalDate,
) -> (LocalDate, Reason) {
    if let Some(&symptom) = symptoms.first() {
        // Sooner, never later; a check already due stays due, and an overdue one comes to
        // the day it was looked at. Never a watering.
        let next = current.min(on.plus_days(1)).max(on);
        let damp = soil == Soil::StillDamp;
        let reason = if damp && symptoms.contains(&Symptom::Droopy) {
            Reason::CheckRoots
        } else {
            Reason::CheckSooner {
                symptom,
                soil: Some(soil),
            }
        };
        return (next, reason);
    }
    match soil {
        Soil::NotSure => (on.plus_days(1), Reason::NotSure),
        Soil::StillDamp => {
            let days = if damp_in_cycle <= 1 {
                entry.recheck_min
            } else {
                entry.recheck_max
            };
            let next = on.plus_days(i64::from(days.max(1)));
            (next, Reason::StillDamp { next_on: next })
        }
        // "Dry enough" waters in the same step, so the watering sets the date and says why;
        // the caller keeps what it had.
        Soil::DryEnough => (
            current,
            Reason::CheckSoil {
                days_since_watering: 0,
            },
        ),
    }
}
