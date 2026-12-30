//! Today and schedules (contracts/core-api.md "Today", "Reason").

use umbel_core::LocalDate;
use umbel_core::model;
use umbel_core::reason::{self, Explanation as CoreExplanation, RhythmMark as CoreMark};
use umbel_core::today::Section as CoreSection;
use umbel_store::schedule::TodayRow as StoreRow;

use crate::error::{UmbelError, guard, invalid};
use crate::library::{Now, UmbelLibrary};
use crate::plants::PlantSummary;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum CareTask {
    Water,
    Fertilise,
    RootCheck,
    Rotate,
    Mist,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Soil {
    DryEnough,
    StillDamp,
    NotSure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Symptom {
    Droopy,
    YellowLeaves,
    BrownTips,
    Pests,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Confidence {
    FirstGuess,
    Learning,
    Learned,
    Pinned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum TodaySection {
    Due,
    /// Overdue; never shown in red.
    Earlier,
    DoneToday,
}

/// A code and its numbers; Swift words it. Dates are `YYYY-MM-DD`.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum Reason {
    CheckSoil {
        days_since_watering: u32,
    },
    NewPlant,
    FirstGuess {
        days_since_watering: u32,
    },
    CheckSooner {
        symptom: Symptom,
        soil: Option<Soil>,
    },
    DueSince {
        date: String,
    },
    StillDamp {
        next_on: String,
    },
    Watered {
        next_on: String,
    },
    Learned {
        rhythm_days: f64,
        checks: u32,
    },
    Pinned {
        days: u32,
    },
    CheckRoots,
    NotSure,
    Snoozed {
        until: String,
    },
    Skipped {
        next_on: String,
    },
    Resting,
    NextUp {
        date: String,
    },
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Explanation {
    pub reason: Reason,
    /// "…later in winter".
    pub seasonal: bool,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Schedule {
    pub plan_id: String,
    pub next_check_on: String,
    pub window_from: String,
    pub window_to: String,
    pub rhythm_days: f64,
    pub confidence: Confidence,
    pub reason: Explanation,
}

/// The small rhythm mark on a row: where today sits against the expected window.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RhythmMark {
    pub days_since_watering: Option<u32>,
    pub window_from: u32,
    pub window_to: u32,
    pub first_guess: bool,
    pub symptom: Option<Symptom>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TodayRow {
    pub plant: PlantSummary,
    pub plan_id: String,
    pub task: CareTask,
    pub section: TodaySection,
    pub reason: Reason,
    pub mark: RhythmMark,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TodayList {
    pub date: String,
    pub rows: Vec<TodayRow>,
    /// The next day with anything due, when nothing more is due today.
    pub next_up: Option<String>,
}

pub(crate) fn day(text: &str, field: &str) -> Result<LocalDate, UmbelError> {
    text.parse().map_err(|_| invalid(field))
}

macro_rules! mirror {
    ($ours:ident, $theirs:path, [$($v:ident),*]) => {
        impl From<$theirs> for $ours {
            fn from(value: $theirs) -> Self {
                match value { $(<$theirs>::$v => $ours::$v),* }
            }
        }
        impl From<$ours> for $theirs {
            fn from(value: $ours) -> Self {
                match value { $($ours::$v => <$theirs>::$v),* }
            }
        }
    };
}

mirror!(
    CareTask,
    model::Task,
    [Water, Fertilise, RootCheck, Rotate, Mist]
);
mirror!(Soil, model::Soil, [DryEnough, StillDamp, NotSure]);
mirror!(
    Symptom,
    model::Symptom,
    [Droopy, YellowLeaves, BrownTips, Pests]
);
mirror!(
    Confidence,
    model::Confidence,
    [FirstGuess, Learning, Learned, Pinned]
);
mirror!(TodaySection, CoreSection, [Due, Earlier, DoneToday]);

impl From<reason::Reason> for Reason {
    fn from(value: reason::Reason) -> Self {
        use reason::Reason as R;
        match value {
            R::CheckSoil {
                days_since_watering,
            } => Reason::CheckSoil {
                days_since_watering,
            },
            R::NewPlant => Reason::NewPlant,
            R::FirstGuess {
                days_since_watering,
            } => Reason::FirstGuess {
                days_since_watering,
            },
            R::CheckSooner { symptom, soil } => Reason::CheckSooner {
                symptom: symptom.into(),
                soil: soil.map(Into::into),
            },
            R::DueSince { date } => Reason::DueSince {
                date: date.to_string(),
            },
            R::StillDamp { next_on } => Reason::StillDamp {
                next_on: next_on.to_string(),
            },
            R::Watered { next_on } => Reason::Watered {
                next_on: next_on.to_string(),
            },
            R::Learned {
                rhythm_days,
                checks,
            } => Reason::Learned {
                rhythm_days,
                checks,
            },
            R::Pinned { days } => Reason::Pinned { days },
            R::CheckRoots => Reason::CheckRoots,
            R::NotSure => Reason::NotSure,
            R::Snoozed { until } => Reason::Snoozed {
                until: until.to_string(),
            },
            R::Skipped { next_on } => Reason::Skipped {
                next_on: next_on.to_string(),
            },
            R::Resting => Reason::Resting,
            R::NextUp { date } => Reason::NextUp {
                date: date.to_string(),
            },
        }
    }
}

impl From<CoreExplanation> for Explanation {
    fn from(value: CoreExplanation) -> Self {
        Explanation {
            reason: value.reason.into(),
            seasonal: value.seasonal,
        }
    }
}

impl From<model::Schedule> for Schedule {
    fn from(s: model::Schedule) -> Self {
        Schedule {
            plan_id: s.plan_id.to_string(),
            next_check_on: s.next_check_on.to_string(),
            window_from: s.window_from.to_string(),
            window_to: s.window_to.to_string(),
            rhythm_days: s.rhythm_days,
            confidence: s.confidence.into(),
            reason: s.reason.into(),
        }
    }
}

impl From<CoreMark> for RhythmMark {
    fn from(m: CoreMark) -> Self {
        RhythmMark {
            days_since_watering: m.days_since_watering,
            window_from: m.window_from,
            window_to: m.window_to,
            first_guess: m.first_guess,
            symptom: m.symptom.map(Into::into),
        }
    }
}

impl UmbelLibrary {
    fn row(&self, row: StoreRow) -> TodayRow {
        TodayRow {
            plant: self.summary(row.plant),
            plan_id: row.plan_id.to_string(),
            task: row.task.into(),
            section: row.section.into(),
            reason: row.reason.into(),
            mark: row.mark.into(),
        }
    }
}

#[uniffi::export]
impl UmbelLibrary {
    /// Today for the local day of `now`: due, earlier and done today (spec FR-005).
    pub fn today(&self, now: Now) -> Result<TodayList, UmbelError> {
        guard(|| {
            let now = now.store()?;
            let list = self.with_care(|care| Ok(self.lock()?.today(care, &now)?))?;
            Ok(TodayList {
                date: list.date.to_string(),
                next_up: list.next_up.map(|d| d.to_string()),
                rows: list.rows.into_iter().map(|r| self.row(r)).collect(),
            })
        })
    }
}
