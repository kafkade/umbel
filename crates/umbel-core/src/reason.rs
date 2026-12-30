//! Why a date is what it is: a code and its numbers, worded by Swift so it can be translated
//! (contracts/core-api.md "Reason"). No reason ever tells the person to water without a
//! check (spec FR-006).

use serde::{Deserialize, Serialize};

use crate::model::{Soil, Symptom};
use crate::time::LocalDate;

/// A reason code and its numbers. Stored as JSON in `Schedule.reason`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Reason {
    /// "Check soil: watered 6 days ago"
    CheckSoil { days_since_watering: u32 },
    /// "Check soil: a first look at a new plant"
    NewPlant,
    /// "Check soil: first guess, watered 4 days ago"
    FirstGuess { days_since_watering: u32 },
    /// "Check sooner: droopy yesterday, soil was damp"
    CheckSooner {
        symptom: Symptom,
        soil: Option<Soil>,
    },
    /// "Check soil: due since Saturday"
    DueSince { date: LocalDate },
    /// "Still damp: next check Saturday"
    StillDamp { next_on: LocalDate },
    /// "Watered: next check about Monday"
    Watered { next_on: LocalDate },
    /// "About every 6 days, learned from 4 checks"
    Learned { rhythm_days: f64, checks: u32 },
    /// "Every 7 days, pinned"
    Pinned { days: u32 },
    /// "Damp and droopy: check drainage and the roots"
    CheckRoots,
    /// "Not sure: check again tomorrow"
    NotSure,
    /// "Snoozed until Thursday"
    Snoozed { until: LocalDate },
    /// "Skipped: next check about Monday"
    Skipped { next_on: LocalDate },
    /// "Feeding paused while it rests"
    Resting,
    /// "All done. Next check Friday"
    NextUp { date: LocalDate },
}

/// A reason with its modifiers, as the Today row and the plant page show it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Explanation {
    pub reason: Reason,
    /// "…later in winter": the season lengthened this date (research R4).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub seasonal: bool,
}

impl Explanation {
    pub fn new(reason: Reason) -> Self {
        Self {
            reason,
            seasonal: false,
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| r#"{"code":"new_plant"}"#.to_string())
    }

    pub fn from_json(text: &str) -> Option<Self> {
        serde_json::from_str(text).ok()
    }
}

/// What the ruler on a Today row draws (contracts/core-api.md "Today").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RhythmMark {
    /// Days since the last watering; `None` before the first.
    pub days_since_watering: Option<u32>,
    /// The window in which the soil is expected to be dry enough, in days since watering.
    pub window_from: u32,
    pub window_to: u32,
    /// The window is a first guess from the library, not learned yet.
    pub first_guess: bool,
    /// A symptom recorded in this cycle.
    pub symptom: Option<Symptom>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reasons_round_trip_as_tagged_json() {
        let reason = Explanation {
            reason: Reason::StillDamp {
                next_on: "2027-01-09".parse().unwrap(),
            },
            seasonal: true,
        };
        let json = reason.to_json();
        assert_eq!(
            json,
            r#"{"reason":{"code":"still_damp","next_on":"2027-01-09"},"seasonal":true}"#
        );
        assert_eq!(Explanation::from_json(&json), Some(reason));
        let plain = Explanation::new(Reason::CheckRoots);
        assert_eq!(plain.to_json(), r#"{"reason":{"code":"check_roots"}}"#);
        assert_eq!(Explanation::from_json(&plain.to_json()), Some(plain));
    }
}
