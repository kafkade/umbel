//! Seasons (tasks T066; spec FR-021 to FR-023).

mod common;

use common::*;
use proptest::prelude::*;
use umbel_core::model::{Hemisphere, Mode, Rest, Soil, Task};
use umbel_core::reason::Reason;
use umbel_core::schedule::{effective, schedule, schedule_in};
use umbel_core::seasons::{factor, resting, winter};

/// The same day of the year is as wintry in one hemisphere as half a year later in the
/// other.
#[test]
fn hemispheres_mirror() {
    assert!((winter(day("2027-12-21"), Hemisphere::North) - 1.0).abs() < 1e-3);
    assert!(winter(day("2027-06-21"), Hemisphere::North) < 1e-3);
    assert!((winter(day("2027-06-21"), Hemisphere::South) - 1.0).abs() < 1e-3);
    assert!(winter(day("2027-12-21"), Hemisphere::South) < 1e-3);
    for (north, south) in [
        ("2027-01-15", "2027-07-16"),
        ("2027-03-01", "2027-08-30"),
        ("2027-10-10", "2027-04-10"),
    ] {
        let a = winter(day(north), Hemisphere::North);
        let b = winter(day(south), Hemisphere::South);
        assert!((a - b).abs() < 0.02, "{north} vs {south}: {a} {b}");
    }
    assert!(resting(day("2027-01-10"), Hemisphere::North));
    assert!(!resting(day("2027-01-10"), Hemisphere::South));
}

proptest! {
    /// Seasons lengthen moderately, never by more than a quarter.
    #[test]
    fn modest(days in 0i64..730) {
        let d = day("2027-01-01").plus_days(days);
        let f = factor(d, Some(Hemisphere::North));
        prop_assert!((1.0..=1.25 + 1e-9).contains(&f));
        prop_assert_eq!(factor(d, None), 1.0);
    }
}

/// A rhythm learned in winter is the same season-free rhythm as one learned in summer from
/// cycles that were longer only by the season: it isn't counted twice (FR-022).
#[test]
fn seasons_modest_no_double_count() {
    let plan = water("2026-01-01");
    let north = Some(Hemisphere::North);
    // Someone who checks on the day umbel asks; the soil is dry after 6 season-free days.
    let learn = |start: &str| {
        let mut log = Log::new();
        let mut watered = day(start);
        log.watered(start);
        let mut waterings = 0;
        while waterings < 5 {
            let s = schedule_in(&plan, &effective(&log.events), &entry(), watered, north).unwrap();
            let on = s.next_check_on;
            let free = watered.days_until(on) as f64 / factor(watered, north);
            if free >= 6.0 {
                log.checked(&on.to_string(), Soil::DryEnough);
                log.watered(&on.to_string());
                watered = on;
                waterings += 1;
            } else {
                log.checked(&on.to_string(), Soil::StillDamp);
            }
        }
        (log, watered)
    };
    let (winter_log, winter_last) = learn("2026-11-20");
    let (summer_log, summer_last) = learn("2026-05-20");
    let w = schedule_in(
        &plan,
        &effective(&winter_log.events),
        &entry(),
        winter_last,
        Some(Hemisphere::North),
    )
    .unwrap();
    let s = schedule_in(
        &plan,
        &effective(&summer_log.events),
        &entry(),
        summer_last,
        Some(Hemisphere::North),
    )
    .unwrap();
    let w_free = w.rhythm_days / factor(winter_last, Some(Hemisphere::North));
    let s_free = s.rhythm_days / factor(summer_last, Some(Hemisphere::North));
    assert!(
        (w_free - s_free).abs() < 0.6,
        "season-free {w_free} vs {s_free}"
    );
    assert!(w.rhythm_days > s.rhythm_days, "winter checks come later");
    assert!(w.reason.seasonal, "…later in winter");
    assert!(!s.reason.seasonal);
}

#[test]
fn seasonal_off() {
    let mut plan = water("2027-01-01");
    let mut log = Log::new();
    log.watered("2027-01-01");
    let on = schedule_in(
        &plan,
        &effective(&log.events),
        &entry(),
        day("2027-01-01"),
        Some(Hemisphere::North),
    )
    .unwrap();
    plan.seasonal = false;
    let off = schedule_in(
        &plan,
        &effective(&log.events),
        &entry(),
        day("2027-01-01"),
        Some(Hemisphere::North),
    )
    .unwrap();
    let none = schedule(&plan, &effective(&log.events), &entry(), day("2027-01-01")).unwrap();
    assert!(on.next_check_on > off.next_check_on);
    assert_eq!(off, none, "seasons off is no seasons at all");

    // And no feeding rest.
    let mut feed = fertilise("2026-12-01");
    feed.seasonal = false;
    let mut e = entry();
    e.rest = Rest::Winter;
    let s = schedule_in(&feed, &[], &e, day("2027-01-05"), Some(Hemisphere::North)).unwrap();
    assert_eq!(s.next_check_on, day("2026-12-22"));
}

fn fertilise(started: &str) -> umbel_core::model::CarePlan {
    let mut plan = water(started);
    plan.task = Task::Fertilise;
    plan.mode = Mode::Pinned;
    plan.pinned_days = Some(21);
    plan
}

#[test]
fn fertilise_paused_in_rest() {
    let mut e = entry();
    e.rest = Rest::Winter;
    let feed = fertilise("2026-12-01");
    let s = schedule_in(&feed, &[], &e, day("2027-01-05"), Some(Hemisphere::North)).unwrap();
    assert_eq!(s.reason.reason, Reason::Resting);
    assert!(!resting(s.next_check_on, Hemisphere::North));
    assert!(
        s.next_check_on > day("2027-03-15") && s.next_check_on < day("2027-03-31"),
        "{}",
        s.next_check_on
    );

    // In the south it's summer: no rest.
    let south = schedule_in(&feed, &[], &e, day("2027-01-05"), Some(Hemisphere::South)).unwrap();
    assert_eq!(south.next_check_on, day("2026-12-22"));

    // A plant that doesn't rest is fed through winter.
    let s = schedule_in(
        &feed,
        &[],
        &entry(),
        day("2027-01-05"),
        Some(Hemisphere::North),
    )
    .unwrap();
    assert_eq!(s.next_check_on, day("2026-12-22"));
}
