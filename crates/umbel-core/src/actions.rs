//! Snooze, skip and undo (spec FR-008, FR-009; contracts/core-api.md "Actions"). These shape
//! the events; the store appends them in one transaction and recomputes.

use crate::ids::Id;
use crate::model::{Invalid, Payload};
use crate::time::LocalDate;

/// Snooze choices (spec D4): tomorrow, in 2 days, or a chosen day after today.
pub fn snooze_until(choice: SnoozeChoice, today: LocalDate) -> Result<LocalDate, Invalid> {
    let until = match choice {
        SnoozeChoice::Tomorrow => today.plus_days(1),
        SnoozeChoice::TwoDays => today.plus_days(2),
        SnoozeChoice::Day(day) => day,
    };
    if until <= today {
        return Err(Invalid {
            field: "Event.payload",
        });
    }
    Ok(until)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnoozeChoice {
    Tomorrow,
    TwoDays,
    Day(LocalDate),
}

/// The payload for a skip, with its optional reason trimmed.
pub fn skip_payload(reason: Option<&str>) -> Payload {
    Payload::Skip {
        reason: reason
            .map(str::trim)
            .filter(|r| !r.is_empty())
            .map(|r| r.chars().take(200).collect()),
    }
}

/// Undo withdraws every event of the action (data-model.md "State and transitions").
pub fn undo_targets(event_ids: &[Id]) -> Result<Vec<Id>, Invalid> {
    if event_ids.is_empty() {
        return Err(Invalid {
            field: "Event.supersedes_id",
        });
    }
    let mut ids = event_ids.to_vec();
    ids.dedup();
    Ok(ids)
}
