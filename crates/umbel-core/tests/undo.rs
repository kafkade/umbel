//! Undo returns the exact earlier schedule (tasks T044; spec FR-009, SC-003).

mod common;

use common::*;
use proptest::prelude::*;
use umbel_core::model::Soil;
use umbel_core::schedule::{effective, schedule};

#[derive(Clone, Debug)]
enum Step {
    Water,
    Snooze(i64),
    Skip,
    Check,
}

fn steps() -> impl Strategy<Value = Vec<(i64, Step)>> {
    prop::collection::vec(
        (
            1i64..6,
            prop_oneof![
                Just(Step::Water),
                (1i64..4).prop_map(Step::Snooze),
                Just(Step::Skip),
                Just(Step::Check)
            ],
        ),
        0..12,
    )
}

fn apply(log: &mut Log, steps: &[(i64, Step)]) -> String {
    let mut today = day("2027-01-01");
    for (gap, step) in steps {
        today = today.plus_days(*gap);
        let on = today.to_string();
        match step {
            Step::Water => {
                log.watered(&on);
            }
            Step::Snooze(n) => {
                log.snoozed(&on, &today.plus_days(*n).to_string());
            }
            Step::Skip => {
                log.skipped(&on);
            }
            Step::Check => {
                log.checked(&on, Soil::StillDamp);
            }
        }
    }
    today.to_string()
}

proptest! {
    /// Any action, undone by withdrawing its events, leaves the schedule exactly as it was,
    /// including an action that wrote two events (a check and its watering).
    #[test]
    fn undo_restores_exactly(history in steps(), action in 0usize..4) {
        let plan = water("2027-01-01");
        let mut log = Log::new();
        let last = apply(&mut log, &history);
        let today = day(&last).plus_days(1);
        let before = schedule(&plan, &effective(&log.events), &entry(), today).unwrap();

        let on = today.to_string();
        let added = match action {
            0 => vec![log.watered(&on)],
            1 => vec![log.snoozed(&on, &today.plus_days(2).to_string())],
            2 => vec![log.skipped(&on)],
            _ => vec![log.checked(&on, Soil::DryEnough), log.watered(&on)],
        };
        for id in added {
            log.withdraw(id, &on);
        }
        let after = schedule(&plan, &effective(&log.events), &entry(), today).unwrap();
        prop_assert_eq!(after, before);
    }

    /// The same history always gives the same schedule (spec FR-020).
    #[test]
    fn deterministic(history in steps()) {
        let plan = water("2027-01-01");
        let mut log = Log::new();
        let last = apply(&mut log, &history);
        let today = day(&last);
        let a = schedule(&plan, &effective(&log.events), &entry(), today);
        let b = schedule(&plan, &effective(&log.events), &entry(), today);
        prop_assert_eq!(a, b);
    }
}
