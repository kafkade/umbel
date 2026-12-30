//! Reminder days (tasks T075; spec FR-032, SC-005).

mod common;

use common::*;
use umbel_core::reminders::reminders;
use umbel_core::schedule::{effective, schedule};

/// Over a fortnight with two plants, a reminder comes on each day something is due, with
/// the number of plants, never more than one a day.
#[test]
fn reminders_fortnight() {
    let due = [
        (id(1), day("2027-01-03")),
        (id(2), day("2027-01-03")),
        (id(3), day("2027-01-20")),
    ];
    let days = reminders(&due, day("2027-01-01"), 14);
    assert_eq!(
        days.first().map(|d| (d.on, d.plants)),
        Some((day("2027-01-03"), 2))
    );
    assert_eq!(days.len(), 12, "the 3rd to the 14th");
    assert!(
        days.iter().all(|d| d.plants == 2),
        "the third plant is due after the fortnight"
    );
}

/// With the app never opened, a schedule's due day and every day after it are covered:
/// reminders keep coming on consecutive days with no new events.
#[test]
fn reminders_without_launch() {
    let mut log = Log::new();
    log.watered("2027-01-01");
    let s = schedule(
        &water("2027-01-01"),
        &effective(&log.events),
        &entry(),
        day("2027-01-01"),
    )
    .unwrap();
    let days = reminders(&[(id(1), s.next_check_on)], day("2027-01-01"), 10);
    let on: Vec<_> = days.iter().map(|d| d.on.to_string()).collect();
    assert_eq!(
        on,
        [
            "2027-01-05",
            "2027-01-06",
            "2027-01-07",
            "2027-01-08",
            "2027-01-09",
            "2027-01-10"
        ]
    );
}

#[test]
fn overdue_counts_each_day() {
    let days = reminders(&[(id(1), day("2026-12-25"))], day("2027-01-01"), 3);
    assert_eq!(days.len(), 3);
    assert!(days.iter().all(|d| d.plants == 1));
    // Two plans of one plant count once.
    let days = reminders(
        &[(id(1), day("2027-01-01")), (id(1), day("2027-01-01"))],
        day("2027-01-01"),
        1,
    );
    assert_eq!(days[0].plants, 1);
}

#[test]
fn beyond_seven_days() {
    let days = reminders(&[(id(1), day("2027-01-12"))], day("2027-01-01"), 28);
    assert_eq!(days.first().unwrap().on, day("2027-01-12"));
}

#[test]
fn horizon_28_days() {
    let days = reminders(&[(id(1), day("2027-01-01"))], day("2027-01-01"), 28);
    assert_eq!(days.len(), 28);
    assert_eq!(days.last().unwrap().on, day("2027-01-28"));
    assert!(reminders(&[(id(1), day("2027-01-29"))], day("2027-01-01"), 28).is_empty());
}
