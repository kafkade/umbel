//! The drying-rhythm chart's data (contracts/core-api.md "rhythmChart"): waterings, checks
//! and the windows umbel expected, over the last days. A sketch of the person's own
//! checks, not a measurement (docs/design/README.md "The drying rhythm").

use crate::model::{CarePlan, Confidence, EventKind, Hemisphere, LibraryEntry, Payload, Soil};
use crate::schedule::{Dated, schedule_in};
use crate::time::LocalDate;

#[derive(Clone, Debug, PartialEq)]
pub struct ChartCheck {
    pub on: LocalDate,
    pub soil: Soil,
    pub symptom: bool,
}

/// The window expected after one watering.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartWindow {
    pub from: LocalDate,
    pub to: LocalDate,
    pub first_guess: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chart {
    pub from: LocalDate,
    pub today: LocalDate,
    pub waterings: Vec<LocalDate>,
    pub checks: Vec<ChartCheck>,
    pub windows: Vec<ChartWindow>,
}

/// The chart for a watering plan over the `days` before `today`. Each window is the one the
/// schedule gave right after that watering, so it shows what umbel expected then.
pub fn chart(
    plan: &CarePlan,
    events: &[Dated<'_>],
    entry: &LibraryEntry,
    today: LocalDate,
    days: u32,
    hemisphere: Option<Hemisphere>,
) -> Chart {
    let from = today.plus_days(-i64::from(days.max(1)));
    let mut chart = Chart {
        from,
        today,
        waterings: Vec::new(),
        checks: Vec::new(),
        windows: Vec::new(),
    };
    for (i, d) in events.iter().enumerate() {
        if d.event.task != Some(plan.task) {
            continue;
        }
        match (&d.event.kind, &d.event.payload) {
            (EventKind::Done, _) => {
                if let Some(s) = schedule_in(plan, &events[..=i], entry, d.on, hemisphere)
                    && s.window_to >= from
                {
                    chart.windows.push(ChartWindow {
                        from: s.window_from,
                        to: s.window_to,
                        first_guess: s.confidence == Confidence::FirstGuess,
                    });
                }
                if d.on >= from {
                    chart.waterings.push(d.on);
                }
            }
            (EventKind::Check, Payload::Check { soil, symptoms }) if d.on >= from => {
                chart.checks.push(ChartCheck {
                    on: d.on,
                    soil: *soil,
                    symptom: !symptoms.is_empty(),
                });
            }
            _ => {}
        }
    }
    chart
}
