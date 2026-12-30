//! The surface UmbelKit sees (contracts/core-api.md). Generated into Swift by UniFFI.
//!
//! Every call catches a panic and reports it as `UmbelError::Internal`, so a bug in Rust
//! never takes the app down with it. Ids are lowercase hyphenated UUID strings and dates
//! `YYYY-MM-DD`.

mod actions;
mod error;
mod history;
mod library;
mod plans;
mod plants;
mod reminders;
mod today;

pub use error::UmbelError;
pub use library::{Hemisphere, Now, Opening, Settings, UmbelLibrary};
pub use plants::{
    CareValues, DrynessTarget, LibraryEntry, LibraryMatch, LightGroup, NewPhoto, Origin, PhotoRef,
    Place, PlantChanges, PlantSummary, Source, Toxicity,
};

pub use actions::{Feed, Outcome, Product, Strength};
pub use history::{LogEntry, LogStatus, LogWhat};
pub use plans::{ChangeKind, DryingChart, DryingCheck, DryingWindow, PlanInfo};
pub use reminders::{Reminder, ReminderRecord, ReminderRequest};
pub use today::{
    CareTask, Confidence, Explanation, Reason, RhythmMark, Schedule, Soil, Symptom, TodayList,
    TodayRow, TodaySection,
};

uniffi::setup_scaffolding!();

/// The version of umbel's Rust code, shown in the app's About details.
#[uniffi::export]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
