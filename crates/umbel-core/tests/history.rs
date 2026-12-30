//! The care log and corrections (tasks T071; spec FR-024, FR-025).

mod common;

use common::*;
use umbel_core::history::{Status, log};
use umbel_core::model::{EventKind, Soil};
use umbel_core::schedule::{effective, schedule};

/// Gives the last `n` events of the log one session: a correction's withdrawal and its
/// replacement.
fn same_session(log: &mut Log, n: usize, session: u64) {
    let len = log.events.len();
    for e in &mut log.events[len - n..] {
        e.session_id = Some(id(session));
    }
}

#[test]
fn correction_supersedes() {
    let plan = water("2027-01-01");
    let mut events = Log::new();
    events.watered("2027-01-01");
    let wrong = events.watered("2027-01-04");
    let before = schedule(
        &plan,
        &effective(&events.events),
        &entry(),
        day("2027-01-06"),
    )
    .unwrap();
    assert_eq!(before.next_check_on, day("2027-01-08"));

    // "It was the 5th": the original withdrawn, a replacement on the right day.
    events.withdraw(wrong, "2027-01-06");
    let right = events.watered("2027-01-05");
    same_session(&mut events, 2, 900);
    let after = schedule(
        &plan,
        &effective(&events.events),
        &entry(),
        day("2027-01-06"),
    )
    .unwrap();
    assert_eq!(
        after.next_check_on,
        day("2027-01-09"),
        "the schedule follows the correction"
    );

    let entries = log(&events.events, None, 50);
    assert!(entries.iter().all(|e| e.kind != EventKind::Withdraw));
    let original = entries.iter().find(|e| e.event_id == wrong).unwrap();
    assert_eq!(
        original.status,
        Status::Corrected {
            to: right,
            on: day("2027-01-05")
        }
    );
    assert_eq!(entries[0].event_id, right, "newest first");

    // Removing an entry with no replacement.
    let check = events.checked("2027-01-06", Soil::NotSure);
    events.withdraw(check, "2027-01-06");
    same_session(&mut events, 1, 901);
    let entries = log(&events.events, None, 50);
    assert_eq!(
        entries.iter().find(|e| e.event_id == check).unwrap().status,
        Status::Removed
    );

    // An undone action leaves the log.
    let skip = events.skipped("2027-01-06");
    events.withdraw(skip, "2027-01-06");
    assert!(
        log(&events.events, None, 50)
            .iter()
            .all(|e| e.event_id != skip)
    );

    // Undoing the correction brings the original back and drops the replacement.
    let correction: Vec<_> = events
        .events
        .iter()
        .filter(|e| e.session_id == Some(id(900)))
        .map(|e| e.id)
        .collect();
    for target in correction {
        events.withdraw(target, "2027-01-06");
    }
    let again = schedule(
        &plan,
        &effective(&events.events),
        &entry(),
        day("2027-01-06"),
    )
    .unwrap();
    assert_eq!(again.next_check_on, before.next_check_on);
    let entries = log(&events.events, None, 50);
    assert_eq!(
        entries.iter().find(|e| e.event_id == wrong).unwrap().status,
        Status::Current
    );
    assert!(entries.iter().all(|e| e.event_id != right));
}

#[test]
fn paged_newest_first() {
    let mut events = Log::new();
    for d in 1..=9 {
        events.watered(&format!("2027-01-0{d}"));
    }
    let first = log(&events.events, None, 4);
    assert_eq!(first.len(), 4);
    assert_eq!(first[0].on, day("2027-01-09"));
    let next = log(&events.events, Some(first[3].event_id), 4);
    assert_eq!(next[0].on, day("2027-01-05"));
}
