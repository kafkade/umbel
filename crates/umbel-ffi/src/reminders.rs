//! Reminders (contracts/core-api.md "Settings"; research R7).

use umbel_core::model;

use crate::error::{UmbelError, guard};
use crate::library::{Now, UmbelLibrary};
use crate::today::day;

/// A day with anything due, and how many plants.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Reminder {
    pub on: String,
    pub plants: u32,
}

/// One request the app made: its day, time and whether iOS accepted it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ReminderRequest {
    pub on: String,
    /// `HH:MM`.
    pub time: String,
    pub scheduled: bool,
}

/// The delivery record (research R7).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ReminderRecord {
    pub requests: Vec<ReminderRequest>,
    /// The latest day a reminder fired.
    pub reminded_on: Option<String>,
}

#[uniffi::export]
impl UmbelLibrary {
    /// Each day from `from` for `days` days with anything due, assuming nothing more is
    /// done, and how many plants.
    pub fn reminders(
        &self,
        from: String,
        days: u32,
        now: Now,
    ) -> Result<Vec<Reminder>, UmbelError> {
        guard(|| {
            let from = day(&from, "Reminders.from")?;
            let now = now.store()?;
            self.with_care(|care| {
                Ok(self
                    .lock()?
                    .reminders(from, days, care, &now)?
                    .into_iter()
                    .map(|d| Reminder {
                        on: d.on.to_string(),
                        plants: d.plants,
                    })
                    .collect())
            })
        })
    }

    pub fn reminder_record(&self) -> Result<ReminderRecord, UmbelError> {
        guard(|| {
            let (requests, reminded_on) = self.lock()?.reminder_record()?;
            Ok(ReminderRecord {
                requests: requests
                    .into_iter()
                    .map(|r| ReminderRequest {
                        on: r.on.to_string(),
                        time: r.time,
                        scheduled: r.scheduled,
                    })
                    .collect(),
                reminded_on: reminded_on.map(|d| d.to_string()),
            })
        })
    }

    pub fn set_reminder_record(&self, record: ReminderRecord, now: Now) -> Result<(), UmbelError> {
        guard(|| {
            let requests = record
                .requests
                .iter()
                .map(|r| {
                    Ok(model::ReminderRequest {
                        on: day(&r.on, "ReminderRequest.on")?,
                        time: r.time.clone(),
                        scheduled: r.scheduled,
                    })
                })
                .collect::<Result<Vec<_>, UmbelError>>()?;
            let reminded_on = record
                .reminded_on
                .map(|d| day(&d, "Setting.value"))
                .transpose()?;
            let now = now.store()?;
            Ok(self
                .lock()?
                .set_reminder_record(&requests, reminded_on, &now)?)
        })
    }
}
