//! Today's sections and reasons (tasks T043; spec FR-005, FR-006).

mod common;

use common::*;
use umbel_core::model::{CarePlan, Mode, Task};
use umbel_core::reason::Reason;
use umbel_core::schedule::{effective, schedule};
use umbel_core::today::{PlanState, Section, next_up, rows};

fn section_of(log: &Log, plan: &CarePlan, today: &str) -> Option<(Section, Reason)> {
    let events = effective(&log.events);
    let s = schedule(plan, &events, &entry(), day(today))?;
    let state = PlanState {
        plant_id: plan.plant_id,
        task: plan.task,
        schedule: &s,
        events: &events,
    };
    rows(&[state], day(today))
        .into_iter()
        .next()
        .map(|r| (r.section, r.reason))
}

#[test]
fn a_new_plant_is_due_on_its_first_day() {
    let log = Log::new();
    let plan = water("2027-01-10");
    assert_eq!(
        section_of(&log, &plan, "2027-01-10"),
        Some((Section::Due, Reason::NewPlant))
    );
}

#[test]
fn due_earlier_and_later() {
    let plan = water("2026-12-01");
    let mut due = Log::new();
    due.watered("2027-01-06");
    assert_eq!(
        section_of(&due, &plan, "2027-01-10"),
        Some((
            Section::Due,
            Reason::FirstGuess {
                days_since_watering: 4
            }
        ))
    );

    let mut overdue = Log::new();
    overdue.watered("2027-01-03");
    assert_eq!(
        section_of(&overdue, &plan, "2027-01-10"),
        Some((
            Section::Earlier,
            Reason::DueSince {
                date: day("2027-01-07")
            }
        ))
    );

    let mut later = Log::new();
    later.watered("2027-01-09");
    assert_eq!(
        section_of(&later, &plan, "2027-01-10"),
        None,
        "later plants stay off Today"
    );
}

#[test]
fn snooze_until_its_day() {
    let plan = water("2026-12-01");
    let mut log = Log::new();
    log.watered("2027-01-06");
    log.snoozed("2027-01-10", "2027-01-12");
    assert_eq!(section_of(&log, &plan, "2027-01-10"), None);
    assert_eq!(section_of(&log, &plan, "2027-01-11"), None);
    assert!(matches!(
        section_of(&log, &plan, "2027-01-12"),
        Some((Section::Due, _))
    ));
}

#[test]
fn skip_sets_the_next_check_from_the_rhythm() {
    let plan = water("2026-12-01");
    let mut log = Log::new();
    log.watered("2027-01-06");
    log.skipped("2027-01-10");
    let events = effective(&log.events);
    let s = schedule(&plan, &events, &entry(), day("2027-01-10")).unwrap();
    assert_eq!(s.next_check_on, day("2027-01-14"));
    assert_eq!(
        s.reason.reason,
        Reason::Skipped {
            next_on: day("2027-01-14")
        }
    );
}

#[test]
fn done_today_shows_under_done_today() {
    let plan = water("2026-12-01");
    let mut log = Log::new();
    log.watered("2027-01-10");
    assert!(matches!(
        section_of(&log, &plan, "2027-01-10"),
        Some((Section::DoneToday, _))
    ));
}

#[test]
fn pinned_plans_count_from_their_start_or_last_done() {
    let mut plan = water("2027-01-01");
    plan.task = Task::RootCheck;
    plan.mode = Mode::Pinned;
    plan.pinned_days = Some(180);
    let log = Log::new();
    let s = schedule(&plan, &effective(&log.events), &entry(), day("2027-01-01")).unwrap();
    assert_eq!(s.next_check_on, day("2027-06-30"));
    assert_eq!(s.reason.reason, Reason::Pinned { days: 180 });

    plan.active = false;
    assert_eq!(
        schedule(&plan, &[], &entry(), day("2027-01-01")),
        None,
        "inactive plans have none"
    );
}

#[test]
fn next_up_is_the_next_day_with_anything_due() {
    let plan = water("2026-12-01");
    let mut log = Log::new();
    log.watered("2027-01-09");
    let s = schedule(&plan, &effective(&log.events), &entry(), day("2027-01-10")).unwrap();
    assert_eq!(next_up(&[&s], day("2027-01-10")), Some(day("2027-01-13")));
}

/// No reason ever tells the person to water without a check (spec FR-006): every code is a
/// check, a date, or the roots advice.
#[test]
fn reasons_never_water_without_check() {
    let plan = water("2026-12-01");
    let mut log = Log::new();
    log.watered("2027-01-03");
    for today in ["2027-01-05", "2027-01-07", "2027-01-10"] {
        if let Some((_, reason)) = section_of(&log, &plan, today) {
            assert!(
                !matches!(reason, Reason::Watered { .. }),
                "{today}: {reason:?} would tell to water"
            );
        }
    }
}
