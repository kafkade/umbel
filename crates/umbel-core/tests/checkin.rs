//! Check-ins (tasks T054; spec FR-010 to FR-014).

mod common;

use common::*;
use umbel_core::checkin::{CheckInError, events};
use umbel_core::model::{EventKind, LibraryEntry, Payload, Schedule, Soil, Symptom, Task};
use umbel_core::reason::Reason;
use umbel_core::schedule::{effective, schedule};
use umbel_core::today::{PlanState, Section, rows};

fn at(log: &Log, today: &str) -> Schedule {
    at_with(log, today, &entry())
}

fn at_with(log: &Log, today: &str, entry: &LibraryEntry) -> Schedule {
    schedule(
        &water("2026-12-01"),
        &effective(&log.events),
        entry,
        day(today),
    )
    .unwrap()
}

#[test]
fn dry_enough_records_check_and_watering() {
    let plan = water("2026-12-01");
    let written = events(&plan, Soil::DryEnough, &[], true).unwrap();
    assert_eq!(written.len(), 2);
    assert_eq!(written[0].0, EventKind::Check);
    assert_eq!(written[1], (EventKind::Done, Payload::Empty {}));
    assert_eq!(
        events(&plan, Soil::DryEnough, &[], false),
        Err(CheckInError::WaterNowOnlyWhenDry)
    );
    assert_eq!(
        events(&plan, Soil::StillDamp, &[], true),
        Err(CheckInError::WaterNowOnlyWhenDry)
    );
    let mut feed = plan.clone();
    feed.task = Task::Fertilise;
    assert_eq!(
        events(&feed, Soil::NotSure, &[], false),
        Err(CheckInError::NotWatering)
    );

    let mut log = Log::new();
    log.watered("2027-01-06");
    log.checked("2027-01-10", Soil::DryEnough);
    log.watered("2027-01-10");
    let s = at(&log, "2027-01-10");
    assert_eq!(
        s.next_check_on,
        day("2027-01-14"),
        "the next check comes from the rhythm"
    );

    let events = effective(&log.events);
    let state = PlanState {
        plant_id: id(100),
        task: Task::Water,
        schedule: &s,
        events: &events,
    };
    let row = &rows(&[state], day("2027-01-10"))[0];
    assert_eq!(row.section, Section::DoneToday);
    assert_eq!(
        row.reason,
        Reason::Watered {
            next_on: day("2027-01-14")
        }
    );
}

#[test]
fn still_damp_recheck() {
    let mut log = Log::new();
    log.watered("2027-01-06");
    log.checked("2027-01-10", Soil::StillDamp);
    let s = at(&log, "2027-01-10");
    assert_eq!(
        s.next_check_on,
        day("2027-01-12"),
        "recheck_min for the general entry"
    );
    assert_eq!(
        s.reason.reason,
        Reason::StillDamp {
            next_on: day("2027-01-12")
        }
    );

    // By kind: a drought-tolerant entry waits longer.
    let mut dry = entry();
    dry.recheck_min = 4;
    dry.recheck_max = 7;
    assert_eq!(
        at_with(&log, "2027-01-10", &dry).next_check_on,
        day("2027-01-14")
    );
}

#[test]
fn second_still_damp_uses_recheck_max() {
    let mut log = Log::new();
    log.watered("2027-01-06");
    log.checked("2027-01-10", Soil::StillDamp);
    log.checked("2027-01-12", Soil::StillDamp);
    assert_eq!(at(&log, "2027-01-12").next_check_on, day("2027-01-15"));

    // A watering starts a new cycle, and the count with it.
    log.checked("2027-01-15", Soil::DryEnough);
    log.watered("2027-01-15");
    log.checked("2027-01-19", Soil::StillDamp);
    assert_eq!(at(&log, "2027-01-19").next_check_on, day("2027-01-21"));
}

#[test]
fn not_sure_tomorrow() {
    let mut log = Log::new();
    log.watered("2027-01-06");
    log.checked("2027-01-10", Soil::NotSure);
    let s = at(&log, "2027-01-10");
    assert_eq!(s.next_check_on, day("2027-01-11"));
    assert_eq!(s.reason.reason, Reason::NotSure);
}

#[test]
fn symptom_brings_forward_never_waters() {
    let mut log = Log::new();
    log.watered("2027-01-06");
    log.checked("2027-01-08", Soil::StillDamp);
    // Due on the 10th; droopy on the 8th, with damp soil: check drainage and roots tomorrow.
    log.checked_with("2027-01-08", Soil::StillDamp, &[Symptom::Droopy]);
    let s = at(&log, "2027-01-08");
    assert_eq!(s.next_check_on, day("2027-01-09"));
    assert_eq!(s.reason.reason, Reason::CheckRoots);
    let watered = log
        .events
        .iter()
        .filter(|e| e.kind == EventKind::Done)
        .count();
    assert_eq!(watered, 1, "a symptom never records a watering");

    let mut yellow = Log::new();
    yellow.watered("2027-01-06");
    yellow.checked_with("2027-01-07", Soil::NotSure, &[Symptom::YellowLeaves]);
    let s = at(&yellow, "2027-01-07");
    assert_eq!(s.next_check_on, day("2027-01-08"));
    assert_eq!(
        s.reason.reason,
        Reason::CheckSooner {
            symptom: Symptom::YellowLeaves,
            soil: Some(Soil::NotSure)
        }
    );
}

#[test]
fn symptom_keeps_due_today() {
    let mut log = Log::new();
    log.watered("2027-01-06");
    log.checked_with("2027-01-10", Soil::StillDamp, &[Symptom::BrownTips]);
    let s = at(&log, "2027-01-10");
    assert_eq!(
        s.next_check_on,
        day("2027-01-10"),
        "a check already due stays due"
    );
    let events = effective(&log.events);
    let state = PlanState {
        plant_id: id(100),
        task: Task::Water,
        schedule: &s,
        events: &events,
    };
    let row = &rows(&[state], day("2027-01-10"))[0];
    assert_eq!(row.section, Section::Due);
    assert_eq!(row.mark.symptom, Some(Symptom::BrownTips));
}

#[test]
fn a_symptom_on_an_overdue_check_brings_it_to_today() {
    let mut log = Log::new();
    log.watered("2027-01-01");
    log.checked_with("2027-01-10", Soil::StillDamp, &[Symptom::Droopy]);
    let s = at(&log, "2027-01-10");
    assert_eq!(s.next_check_on, day("2027-01-10"));
    let events = effective(&log.events);
    let state = PlanState {
        plant_id: id(100),
        task: Task::Water,
        schedule: &s,
        events: &events,
    };
    assert_eq!(
        rows(&[state], day("2027-01-10"))[0].reason,
        Reason::CheckRoots
    );
}

/// Every check-in that changes the date says why.
#[test]
fn every_change_has_reason() {
    for (soil, symptoms) in [
        (Soil::StillDamp, vec![]),
        (Soil::NotSure, vec![]),
        (Soil::StillDamp, vec![Symptom::Droopy]),
        (Soil::NotSure, vec![Symptom::Pests]),
    ] {
        let mut log = Log::new();
        log.watered("2027-01-06");
        let before = at(&log, "2027-01-07");
        log.checked_with("2027-01-07", soil, &symptoms);
        let after = at(&log, "2027-01-07");
        assert_ne!(
            after.next_check_on, before.next_check_on,
            "{soil:?} {symptoms:?}"
        );
        assert!(
            matches!(
                after.reason.reason,
                Reason::StillDamp { .. }
                    | Reason::NotSure
                    | Reason::CheckRoots
                    | Reason::CheckSooner { .. }
            ),
            "{soil:?} {symptoms:?}: {:?}",
            after.reason.reason
        );
    }
}

/// A one-off date that has arrived reads as a check, not "still damp: next check today".
#[test]
fn an_arrived_recheck_reads_as_a_check() {
    let mut log = Log::new();
    log.watered("2027-01-06");
    log.checked("2027-01-10", Soil::StillDamp);
    let s = at(&log, "2027-01-12");
    let events = effective(&log.events);
    let state = PlanState {
        plant_id: id(100),
        task: Task::Water,
        schedule: &s,
        events: &events,
    };
    let row = &rows(&[state], day("2027-01-12"))[0];
    assert_eq!(row.section, Section::Due);
    assert_eq!(
        row.reason,
        Reason::FirstGuess {
            days_since_watering: 6
        }
    );
}

/// "Dry enough" with a symptom waters and still brings the next check to tomorrow; the
/// check's place against its watering in the log doesn't change the date.
#[test]
fn a_symptom_with_a_watering_checks_tomorrow() {
    let mut log = Log::new();
    log.watered("2027-01-06");
    log.checked_with("2027-01-10", Soil::DryEnough, &[Symptom::YellowLeaves]);
    log.watered("2027-01-10");
    let n = log.events.len();
    for e in &mut log.events[n - 2..] {
        e.session_id = Some(id(500));
    }
    let s = at(&log, "2027-01-10");
    assert_eq!(s.next_check_on, day("2027-01-11"));
    assert!(matches!(
        s.reason.reason,
        Reason::CheckSooner {
            symptom: Symptom::YellowLeaves,
            ..
        }
    ));

    // Written the other way round, a plain "dry enough" still leaves the watering's date.
    let mut log = Log::new();
    log.watered("2027-01-06");
    log.watered("2027-01-10");
    log.checked("2027-01-10", Soil::DryEnough);
    let s = at(&log, "2027-01-10");
    assert_eq!(s.next_check_on, day("2027-01-14"));
    assert!(matches!(s.reason.reason, Reason::FirstGuess { .. }));
}
