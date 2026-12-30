//! The rhythm's rules as properties (tasks T061; spec FR-015 to FR-020, SC-003, SC-004).

mod common;

use common::*;
use proptest::prelude::*;
use umbel_core::LocalDate;
use umbel_core::model::{
    CarePlan, ChangeWhat, Confidence, EventKind, Mode, Payload, Schedule, Soil, Symptom, Task,
};
use umbel_core::reason::Reason;
use umbel_core::schedule::{effective, schedule, whole_days};

/// One watering cycle: days to an optional "still damp", days to "dry enough" after it,
/// and whether a snooze came first.
#[derive(Clone, Debug)]
struct Cycle {
    damp: Option<i64>,
    dry_after: i64,
    snoozed: bool,
}

fn cycles(max: usize) -> impl Strategy<Value = Vec<Cycle>> {
    prop::collection::vec(
        (
            prop::option::of(1i64..9),
            1i64..6,
            prop::bool::weighted(0.2),
        )
            .prop_map(|(damp, dry_after, snoozed)| Cycle {
                damp,
                dry_after,
                snoozed,
            }),
        0..max,
    )
}

const START: &str = "2027-01-01";

/// Writes the cycles from a first watering on START; returns the day of the last watering.
fn live(log: &mut Log, cycles: &[Cycle]) -> LocalDate {
    let mut watered = day(START);
    log.watered(START);
    for c in cycles {
        let mut on = watered;
        if c.snoozed {
            on = on.plus_days(1);
            log.snoozed(&on.to_string(), &on.plus_days(1).to_string());
        }
        if let Some(d) = c.damp {
            on = watered.plus_days(d).max(on.plus_days(1));
            log.checked(&on.to_string(), Soil::StillDamp);
        }
        on = on.plus_days(c.dry_after);
        log.checked(&on.to_string(), Soil::DryEnough);
        log.watered(&on.to_string());
        watered = on;
    }
    watered
}

fn now(log: &Log, plan: &CarePlan, today: LocalDate) -> Schedule {
    schedule(plan, &effective(&log.events), &entry(), today).unwrap()
}

fn moved(log: &mut Log, on: LocalDate) {
    log.push(
        EventKind::Change,
        None,
        &on.to_string(),
        Payload::Change {
            what: ChangeWhat::Moved,
            to_place_id: None,
        },
    );
}

proptest! {
    #[test]
    fn first_guess_from_entry(min in 1u32..8, spread in 0u32..4, after in 0i64..3) {
        let mut e = entry();
        e.first_check_min = min;
        e.first_check_max = min + spread;
        e.max_days = 30;
        let mut log = Log::new();
        log.watered(START);
        let today = day(START).plus_days(after);
        let s = schedule(&water(START), &effective(&log.events), &e, today).unwrap();
        let middle = f64::from(2 * min + spread) / 2.0;
        prop_assert_eq!(s.confidence, Confidence::FirstGuess);
        prop_assert_eq!(s.next_check_on, day(START).plus_days(whole_days(middle)));
        prop_assert_eq!(s.window_from, day(START).plus_days(i64::from(min)));
        prop_assert_eq!(s.window_to, day(START).plus_days(i64::from(min + spread)));
    }

    #[test]
    fn anchors_and_rounding(tenths in 0u32..200, done_offset in -5i64..5) {
        let days = f64::from(tenths) / 10.0;
        let rounded = whole_days(days);
        prop_assert!(rounded >= 1);
        prop_assert!((rounded as f64 - days).abs() <= 0.5 || days < 0.5);
        // A pinned plan counts from the later of its last done and its start.
        let mut plan = water("2027-01-10");
        plan.mode = Mode::Pinned;
        plan.pinned_days = Some(7);
        let mut log = Log::new();
        let done = day("2027-01-10").plus_days(done_offset);
        log.watered(&done.to_string());
        let s = now(&log, &plan, day("2027-01-10"));
        prop_assert_eq!(s.next_check_on, done.max(day("2027-01-10")).plus_days(7));
    }

    #[test]
    fn rhythm_within_limits_and_gradual(history in cycles(12)) {
        let plan = water(START);
        let e = entry();
        let mut previous = 4.0f64;
        for n in 0..=history.len() {
            let mut log = Log::new();
            let last = live(&mut log, &history[..n]);
            let s = now(&log, &plan, last);
            prop_assert!(s.rhythm_days >= f64::from(e.min_days) && s.rhythm_days <= f64::from(e.max_days));
            if n > 0 {
                let c = &history[n - 1];
                // At most halfway towards what the longest reading of the cycle could say.
                let longest = (c.damp.unwrap_or(0) + c.dry_after + 2) as f64;
                prop_assert!(s.rhythm_days - previous <= (longest - previous).max(0.0) / 2.0 + 1e-9);
            }
            previous = s.rhythm_days;
        }
    }

    #[test]
    fn snoozes_skips_late_never_lengthen(history in cycles(8), dry_after in 1i64..12) {
        let plan = water(START);
        let mut log = Log::new();
        let last = live(&mut log, &history);
        let before = now(&log, &plan, last).rhythm_days;
        // A cycle with a snooze, ending in a late "dry enough", can only shorten.
        let snooze_on = last.plus_days(1);
        log.snoozed(&snooze_on.to_string(), &snooze_on.plus_days(1).to_string());
        let dry = snooze_on.plus_days(dry_after);
        log.checked(&dry.to_string(), Soil::DryEnough);
        log.watered(&dry.to_string());
        prop_assert!(now(&log, &plan, dry).rhythm_days <= before + 1e-9);

        // So can a skip.
        let mut log = Log::new();
        let last = live(&mut log, &history);
        log.skipped(&last.plus_days(1).to_string());
        log.checked(&last.plus_days(1 + dry_after).to_string(), Soil::DryEnough);
        log.watered(&last.plus_days(1 + dry_after).to_string());
        prop_assert!(now(&log, &plan, last.plus_days(1 + dry_after)).rhythm_days <= before + 1e-9);
    }

    #[test]
    fn confidence_transitions(observations in 0usize..6) {
        let plan = water(START);
        let full = vec![Cycle { damp: Some(3), dry_after: 2, snoozed: false }; observations];
        let mut log = Log::new();
        let last = live(&mut log, &full);
        let expected = match observations {
            0 => Confidence::FirstGuess,
            1 | 2 => Confidence::Learning,
            _ => Confidence::Learned,
        };
        prop_assert_eq!(now(&log, &plan, last).confidence, expected);
    }

    #[test]
    fn change_resets_confidence(history in cycles(8), after in 0i64..4) {
        let plan = water(START);
        let mut log = Log::new();
        let last = live(&mut log, &history);
        moved(&mut log, last.plus_days(after));
        let s = now(&log, &plan, last.plus_days(after));
        prop_assert_eq!(s.confidence, Confidence::Learning);
        if let Reason::Learned { checks, .. } = s.reason.reason {
            prop_assert_eq!(checks, 0);
        }
    }

    #[test]
    fn change_caps_next_check(history in cycles(8), after in 0i64..8) {
        let plan = water(START);
        let e = entry();
        let mut log = Log::new();
        let last = live(&mut log, &history);
        let before = now(&log, &plan, last).next_check_on;
        let change = last.plus_days(after);
        moved(&mut log, change);
        let capped = now(&log, &plan, change).next_check_on;
        prop_assert!(capped <= change.plus_days(i64::from(e.first_check_min)));
        prop_assert!(capped <= before, "a check already sooner stays");

        // The next watering ends the cap.
        let watered = change.plus_days(1);
        log.checked(&watered.to_string(), Soil::DryEnough);
        log.watered(&watered.to_string());
        let s = now(&log, &plan, watered);
        prop_assert_eq!(s.next_check_on, watered.plus_days(whole_days(s.rhythm_days)));
    }

    #[test]
    fn one_off_dates_end_at_next_checkin(history in cycles(6), snooze in 2i64..6) {
        let plan = water(START);
        let mut log = Log::new();
        let last = live(&mut log, &history);
        let on = last.plus_days(1);
        log.snoozed(&on.to_string(), &on.plus_days(snooze).to_string());
        prop_assert_eq!(now(&log, &plan, on).next_check_on, on.plus_days(snooze));
        log.checked(&on.to_string(), Soil::NotSure);
        prop_assert_eq!(now(&log, &plan, on).next_check_on, on.plus_days(1), "the check-in replaces the snooze");
        log.checked(&on.plus_days(1).to_string(), Soil::DryEnough);
        log.watered(&on.plus_days(1).to_string());
        let s = now(&log, &plan, on.plus_days(1));
        prop_assert_eq!(s.next_check_on, on.plus_days(1).plus_days(whole_days(s.rhythm_days)), "a watering ends it");
    }

    #[test]
    fn precedence(history in cycles(6), snooze in 1i64..6) {
        let plan = water(START);
        let mut log = Log::new();
        let last = live(&mut log, &history);
        let on = last.plus_days(1);
        // Within one check-in a symptom wins over "still damp".
        log.checked_with(&on.to_string(), Soil::StillDamp, &[Symptom::Droopy]);
        let s = now(&log, &plan, on);
        prop_assert_eq!(s.reason.reason, Reason::CheckRoots);
        prop_assert!(s.next_check_on <= on.plus_days(1));
        // A snooze after a move holds over the change's cap.
        moved(&mut log, on);
        log.snoozed(&on.to_string(), &on.plus_days(snooze + 3).to_string());
        prop_assert_eq!(now(&log, &plan, on).next_check_on, on.plus_days(snooze + 3));
    }

    #[test]
    fn pinned_never_changes(history in cycles(8), days in 1u32..30) {
        let mut plan = water(START);
        plan.mode = Mode::Pinned;
        plan.pinned_days = Some(days);
        let mut log = Log::new();
        let last = live(&mut log, &history);
        moved(&mut log, last);
        let s = now(&log, &plan, last);
        prop_assert_eq!(s.rhythm_days, f64::from(days));
        prop_assert_eq!(s.confidence, Confidence::Pinned);
        prop_assert_eq!(s.next_check_on, last.plus_days(i64::from(days)));
    }

    #[test]
    fn pinned_one_off_dates(days in 3u32..30, snooze in 1i64..10) {
        let mut plan = water(START);
        plan.mode = Mode::Pinned;
        plan.pinned_days = Some(days);
        let mut log = Log::new();
        log.watered(START);
        let on = day(START).plus_days(1);
        log.snoozed(&on.to_string(), &on.plus_days(snooze).to_string());
        let s = now(&log, &plan, on);
        prop_assert_eq!(s.next_check_on, on.plus_days(snooze));
        prop_assert_eq!(s.rhythm_days, f64::from(days));
    }

    #[test]
    fn deterministic_recompute(history in cycles(10)) {
        let plan = water(START);
        let mut log = Log::new();
        let last = live(&mut log, &history);
        prop_assert_eq!(now(&log, &plan, last), now(&log, &plan, last));
    }
}

/// Turning a pinned plan back on starts afresh from the day it was turned on.
#[test]
fn reactivated_pinned_starts_afresh() {
    let mut feed = water("2027-03-01");
    feed.task = Task::Fertilise;
    feed.mode = Mode::Pinned;
    feed.pinned_days = Some(21);
    let mut log = Log::new();
    log.push(
        EventKind::Done,
        Some(Task::Fertilise),
        "2027-01-01",
        Payload::Empty {},
    );
    let s = now(&log, &feed, day("2027-03-01"));
    assert_eq!(s.next_check_on, day("2027-03-22"));
}
