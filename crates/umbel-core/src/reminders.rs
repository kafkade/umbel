//! Reminder days (research R7; spec FR-031, FR-032): each day with anything due over the
//! coming days and how many plants, assuming nothing more is done. A plant overdue stays
//! due each day until it's looked after, so a reminder still comes if the app isn't opened.

use std::collections::{BTreeMap, BTreeSet};

use crate::ids::Id;
use crate::time::LocalDate;

/// One day's reminder: the day and how many plants have something due.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReminderDay {
    pub on: LocalDate,
    pub plants: u32,
}

/// The days from `from` for `days` days with anything due. `due` is each active plan's
/// plant and next check.
pub fn reminders(due: &[(Id, LocalDate)], from: LocalDate, days: u32) -> Vec<ReminderDay> {
    let mut by_day: BTreeMap<LocalDate, BTreeSet<Id>> = BTreeMap::new();
    for n in 0..i64::from(days) {
        let day = from.plus_days(n);
        for (plant, next) in due {
            if *next <= day {
                by_day.entry(day).or_default().insert(*plant);
            }
        }
    }
    by_day
        .into_iter()
        .map(|(on, plants)| ReminderDay {
            on,
            plants: plants.len() as u32,
        })
        .collect()
}
