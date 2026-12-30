//! Events, undo and the schedule cache (tasks T045; spec FR-009, research R9).

use rusqlite::Connection;
use umbel_core::actions::SnoozeChoice;
use umbel_core::model::{
    ChangeWhat, DrynessTarget, Payload, Product, SettingKey, Soil, Strength, Symptom, Task,
};
use umbel_core::reason::Reason;
use umbel_core::today::Section;
use umbel_store::care_library::{CareLibrary, SCHEMA};
use umbel_store::plants::{NewPlant, PlantChanges};
use umbel_store::{Library, Now};

const KEY: [u8; 32] = [4; 32];

/// 2027-01-10 12:00 in London.
fn at(day: i64) -> Now {
    Now {
        utc_ms: 1_799_582_400_000 + day * 86_400_000,
        tz: "Europe/London".into(),
    }
}

fn care(dir: &tempfile::TempDir) -> CareLibrary {
    let path = dir.path().join("care-library.db");
    let db = Connection::open(&path).unwrap();
    db.execute_batch(SCHEMA).unwrap();
    db.execute_batch(
        "INSERT INTO meta VALUES (1, '2027-01-01', 'CC0-1.0', NULL);
         INSERT INTO entry VALUES ('general', 'Any house plant', 'general', 'medium',
             'top', 3, 5, 2, 3, 2, 14, 'none', NULL, NULL);
         INSERT INTO entry VALUES ('wfo-1', 'Calathea', 'species', 'low',
             'top', 6, 8, 2, 3, 2, 14, 'none', NULL, NULL);",
    )
    .unwrap();
    drop(db);
    CareLibrary::open(&path).unwrap()
}

fn open(dir: &tempfile::TempDir, now: &Now) -> Library {
    Library::open(&dir.path().join("library.db"), &KEY, now)
        .unwrap()
        .0
}

fn water_plan(library: &Library, plant: umbel_core::Id) -> umbel_core::Id {
    library
        .plans(plant)
        .unwrap()
        .into_iter()
        .find(|p| p.task == umbel_core::model::Task::Water)
        .unwrap()
        .id
}

#[test]
fn a_new_plant_is_on_today_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let care = care(&dir);
    let mut library = open(&dir, &at(0));
    let fern = library
        .add_plant(
            NewPlant {
                name: "Fern".into(),
                ..NewPlant::default()
            },
            &at(0),
        )
        .unwrap();
    let today = library.today(&care, &at(0)).unwrap();
    assert_eq!(today.rows.len(), 1);
    assert_eq!(today.rows[0].plant.id, fern);
    assert_eq!(today.rows[0].section, Section::Due);
    assert_eq!(today.rows[0].reason, Reason::NewPlant);

    library.archive_plant(fern, &at(0)).unwrap();
    assert!(
        library.today(&care, &at(0)).unwrap().rows.is_empty(),
        "archived plants leave Today"
    );
}

#[test]
fn snooze_and_undo_after_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let care = care(&dir);
    let mut library = open(&dir, &at(0));
    let fern = library
        .add_plant(
            NewPlant {
                name: "Fern".into(),
                ..NewPlant::default()
            },
            &at(0),
        )
        .unwrap();
    let plan = water_plan(&library, fern);
    let outcome = library
        .snooze(plan, SnoozeChoice::TwoDays, &care, &at(0))
        .unwrap();
    assert_eq!(outcome.event_ids.len(), 1);
    assert_eq!(outcome.after.next_check_on.to_string(), "2027-01-12");
    assert_ne!(outcome.before, outcome.after);
    assert!(library.today(&care, &at(0)).unwrap().rows.is_empty());
    drop(library);

    let mut library = open(&dir, &at(0));
    library.undo(&outcome.event_ids, &at(0)).unwrap();
    assert_eq!(
        library
            .schedule_for(&library.plan(plan).unwrap(), &care, &at(0))
            .unwrap(),
        Some(outcome.before.clone())
    );
    drop(library);

    let mut library = open(&dir, &at(0));
    assert_eq!(
        library
            .schedule_for(&library.plan(plan).unwrap(), &care, &at(0))
            .unwrap(),
        Some(outcome.before)
    );
    let undone: i64 = library
        .conn()
        .query_row(
            "SELECT count(*) FROM event WHERE kind = 'withdraw'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(undone, 1);
}

/// Undo withdraws every event it's given in one transaction; with an id that doesn't
/// exist, none is withdrawn.
#[test]
fn undo_is_all_or_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let care = care(&dir);
    let mut library = open(&dir, &at(0));
    let fern = library
        .add_plant(
            NewPlant {
                name: "Fern".into(),
                ..NewPlant::default()
            },
            &at(0),
        )
        .unwrap();
    let plan = water_plan(&library, fern);
    let skip = library.skip(plan, Some("rained"), &care, &at(0)).unwrap();
    let missing = umbel_core::Id::from_bytes([9; 16]);
    assert!(library.undo(&[skip.event_ids[0], missing], &at(0)).is_err());
    let withdrawn: i64 = library
        .conn()
        .query_row(
            "SELECT count(*) FROM event WHERE kind = 'withdraw'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(withdrawn, 0);
}

#[test]
fn state_change_recomputes() {
    let dir = tempfile::tempdir().unwrap();
    let care = care(&dir);
    let mut library = open(&dir, &at(0));
    let pot = library
        .add_plant(
            NewPlant {
                name: "Pot".into(),
                ..NewPlant::default()
            },
            &at(0),
        )
        .unwrap();
    let plan = water_plan(&library, pot);
    let skip = library.skip(plan, None, &care, &at(0)).unwrap();
    assert_eq!(skip.after.next_check_on.to_string(), "2027-01-14");
    assert!(matches!(skip.message, Reason::Skipped { .. }));

    // Choosing a kind with a longer first check changes the cached schedule.
    library
        .update_plant(
            pot,
            PlantChanges {
                species_id: Some(Some("wfo-1".into())),
                ..PlantChanges::default()
            },
            false,
            &at(0),
        )
        .unwrap();
    let after_kind = library
        .schedule_for(&library.plan(plan).unwrap(), &care, &at(0))
        .unwrap()
        .unwrap();
    assert_eq!(after_kind.next_check_on.to_string(), "2027-01-17");

    // Your values clear it too, and the same schedule comes back after a relaunch.
    library
        .set_dryness_target(pot, Some(DrynessTarget::Half), &at(0))
        .unwrap();
    let cached: i64 = library
        .conn()
        .query_row("SELECT count(*) FROM schedule", [], |r| r.get(0))
        .unwrap();
    assert_eq!(cached, 0);
    let fresh = library
        .schedule_for(&library.plan(plan).unwrap(), &care, &at(0))
        .unwrap();
    drop(library);
    let mut library = open(&dir, &at(0));
    assert_eq!(
        library
            .schedule_for(&library.plan(plan).unwrap(), &care, &at(0))
            .unwrap(),
        fresh
    );

    // Pinning and unpinning change it too, and the pin holds after a relaunch.
    library.pin_schedule(plan, Some(7), &at(0)).unwrap();
    let pinned = library
        .schedule_for(&library.plan(plan).unwrap(), &care, &at(0))
        .unwrap()
        .unwrap();
    assert_eq!(
        pinned.next_check_on.to_string(),
        "2027-01-17",
        "the skip now counts the pinned 7 days"
    );
    assert_eq!(pinned.rhythm_days, 7.0);
    drop(library);
    let mut library = open(&dir, &at(0));
    let reopened = library
        .schedule_for(&library.plan(plan).unwrap(), &care, &at(0))
        .unwrap()
        .unwrap();
    assert_eq!(reopened, pinned);
    assert!(library.pin_schedule(plan, Some(0), &at(0)).is_err());
    library.pin_schedule(plan, None, &at(0)).unwrap();
    let unpinned = library
        .schedule_for(&library.plan(plan).unwrap(), &care, &at(0))
        .unwrap()
        .unwrap();
    assert_eq!(
        unpinned.confidence,
        umbel_core::model::Confidence::FirstGuess
    );
    let roots = library
        .plans(pot)
        .unwrap()
        .into_iter()
        .find(|p| p.task == Task::RootCheck)
        .unwrap();
    assert!(
        library.pin_schedule(roots.id, None, &at(0)).is_err(),
        "other care stays pinned"
    );

    // A recorded change caps the next check and is undone like any event.
    library
        .check_in(plan, Soil::DryEnough, &[], true, &care, &at(0))
        .unwrap();
    let before = library
        .schedule_for(&library.plan(plan).unwrap(), &care, &at(0))
        .unwrap()
        .unwrap();
    let change = library
        .record_change(pot, ChangeWhat::Repotted, &care, &at(1))
        .unwrap()
        .event_ids[0];
    let after = library
        .schedule_for(&library.plan(plan).unwrap(), &care, &at(1))
        .unwrap()
        .unwrap();
    assert!(after.next_check_on <= before.next_check_on);
    assert_eq!(after.confidence, umbel_core::model::Confidence::Learning);
    library.undo(&[change], &at(1)).unwrap();
    let chart = library.rhythm_chart(pot, 30, &care, &at(1)).unwrap();
    assert_eq!(chart.waterings.len(), 1);

    // A hemisphere change clears every schedule.
    library
        .set_settings(&[(SettingKey::Hemisphere, "south")], &at(0))
        .unwrap();
    let cached: i64 = library
        .conn()
        .query_row("SELECT count(*) FROM schedule", [], |r| r.get(0))
        .unwrap();
    assert_eq!(cached, 0);
}

#[test]
fn undo_check_and_watering_after_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let care = care(&dir);
    let mut library = open(&dir, &at(0));
    let fern = library
        .add_plant(
            NewPlant {
                name: "Fern".into(),
                ..NewPlant::default()
            },
            &at(0),
        )
        .unwrap();
    let plan = water_plan(&library, fern);
    let outcome = library
        .check_in(plan, Soil::DryEnough, &[], true, &care, &at(0))
        .unwrap();
    assert_eq!(outcome.event_ids.len(), 2, "the check and the watering");
    assert_eq!(
        outcome.message,
        Reason::Watered {
            next_on: outcome.after.next_check_on
        }
    );
    assert_eq!(outcome.after.next_check_on.to_string(), "2027-01-14");
    let sessions: i64 = library
        .conn()
        .query_row(
            "SELECT count(DISTINCT session_id) FROM event WHERE session_id IS NOT NULL",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(sessions, 1, "both events share one session");
    let today = library.today(&care, &at(0)).unwrap();
    assert_eq!(today.rows[0].section, Section::DoneToday);
    drop(library);

    let mut library = open(&dir, &at(0));
    library.undo(&outcome.event_ids, &at(0)).unwrap();
    drop(library);
    let mut library = open(&dir, &at(0));
    let plan_row = library.plan(plan).unwrap();
    assert_eq!(
        library.schedule_for(&plan_row, &care, &at(0)).unwrap(),
        Some(outcome.before)
    );
    assert_eq!(
        library.today(&care, &at(0)).unwrap().rows[0].reason,
        Reason::NewPlant
    );
}

#[test]
fn check_ins_fit_their_plan() {
    let dir = tempfile::tempdir().unwrap();
    let care = care(&dir);
    let mut library = open(&dir, &at(0));
    let fern = library
        .add_plant(
            NewPlant {
                name: "Fern".into(),
                ..NewPlant::default()
            },
            &at(0),
        )
        .unwrap();
    let plan = water_plan(&library, fern);
    assert!(
        library
            .check_in(plan, Soil::StillDamp, &[], true, &care, &at(0))
            .is_err()
    );
    let damp = library
        .check_in(
            plan,
            Soil::StillDamp,
            &[Symptom::Droopy],
            false,
            &care,
            &at(0),
        )
        .unwrap();
    assert_eq!(damp.message, Reason::CheckRoots);
    assert!(
        library
            .done(plan, Payload::Empty {}, &care, &at(0))
            .is_err(),
        "watering asks about the soil"
    );

    let roots = library
        .plans(fern)
        .unwrap()
        .into_iter()
        .find(|p| p.task == Task::RootCheck)
        .unwrap();
    assert!(
        library
            .check_in(roots.id, Soil::NotSure, &[], false, &care, &at(0))
            .is_err()
    );
    let done = library
        .done(roots.id, Payload::Empty {}, &care, &at(0))
        .unwrap();
    assert_eq!(done.after.next_check_on.to_string(), "2027-07-09");
    let feed = Payload::Feed {
        product: Product::Liquid,
        strength: Strength::Half,
    };
    assert!(
        library.done(roots.id, feed, &care, &at(0)).is_err(),
        "a feed's details are for feeding"
    );
}

#[test]
fn seasons_and_switches() {
    let dir = tempfile::tempdir().unwrap();
    let care = care(&dir);
    let mut library = open(&dir, &at(0));
    let fern = library
        .add_plant(
            NewPlant {
                name: "Fern".into(),
                ..NewPlant::default()
            },
            &at(0),
        )
        .unwrap();
    let plan = water_plan(&library, fern);
    library
        .check_in(plan, Soil::DryEnough, &[], true, &care, &at(0))
        .unwrap();
    let schedule = |library: &mut Library| {
        library
            .schedule_for(&library.plan(plan).unwrap(), &care, &at(0))
            .unwrap()
            .unwrap()
    };
    let none = schedule(&mut library);

    // January in the north lengthens the first guess; in the south it doesn't.
    library
        .set_settings(&[(SettingKey::Hemisphere, "north")], &at(0))
        .unwrap();
    let north = schedule(&mut library);
    assert!(north.next_check_on > none.next_check_on);
    assert!(north.reason.seasonal);
    library
        .set_settings(&[(SettingKey::Hemisphere, "south")], &at(0))
        .unwrap();
    assert_eq!(schedule(&mut library).next_check_on, none.next_check_on);

    // Seasons off for the plant, on every plan.
    library
        .set_settings(&[(SettingKey::Hemisphere, "north")], &at(0))
        .unwrap();
    library.set_seasonal(fern, false, &at(0)).unwrap();
    assert_eq!(schedule(&mut library).next_check_on, none.next_check_on);
    assert!(library.plans(fern).unwrap().iter().all(|p| !p.seasonal));

    // Feeding on starts today; a new kind of care copies the watering plan's seasons.
    library
        .set_task_active(fern, Task::Fertilise, true, &at(0))
        .unwrap();
    let feed = library
        .plans(fern)
        .unwrap()
        .into_iter()
        .find(|p| p.task == Task::Fertilise)
        .unwrap();
    assert!(feed.active);
    assert_eq!(feed.started_on.to_string(), "2027-01-10");
    library
        .set_task_active(fern, Task::Rotate, true, &at(0))
        .unwrap();
    let rotate = library
        .plans(fern)
        .unwrap()
        .into_iter()
        .find(|p| p.task == Task::Rotate)
        .unwrap();
    assert!(!rotate.seasonal, "new_plan_copies_seasonal");
    assert_eq!(rotate.pinned_days, Some(14));
    library
        .set_task_active(fern, Task::Fertilise, false, &at(0))
        .unwrap();
    assert!(
        library
            .today(&care, &at(0))
            .unwrap()
            .rows
            .iter()
            .all(|r| r.task != Task::Fertilise)
    );
    assert!(
        library
            .set_task_active(fern, Task::Water, false, &at(0))
            .is_err()
    );
}

#[test]
fn notes_and_corrections() {
    use umbel_core::history::Status;
    let dir = tempfile::tempdir().unwrap();
    let care = care(&dir);
    let mut library = open(&dir, &at(0));
    let fern = library
        .add_plant(
            NewPlant {
                name: "Fern".into(),
                ..NewPlant::default()
            },
            &at(-3),
        )
        .unwrap();
    let plan = water_plan(&library, fern);
    let watered = library
        .check_in(plan, Soil::DryEnough, &[], true, &care, &at(-2))
        .unwrap();
    let note = library
        .add_note(fern, "  New leaf  ", None, &care, &at(0))
        .unwrap();
    let entries = library.log(fern, None, 50).unwrap();
    assert!(matches!(&entries[0].payload, Payload::Note { text, .. } if text == "New leaf"));
    assert!(library.add_note(fern, "   ", None, &care, &at(0)).is_err());

    // "It was the day before": the watering moves, and so does the next check.
    let done = watered.event_ids[1];
    let before = library
        .schedule_for(&library.plan(plan).unwrap(), &care, &at(0))
        .unwrap()
        .unwrap();
    let fixed = library
        .correct(
            done,
            Some(("2027-01-07".parse().unwrap(), None)),
            &care,
            &at(0),
        )
        .unwrap();
    assert_eq!(
        fixed.after.next_check_on,
        before.next_check_on.plus_days(-1)
    );
    let entries = library.log(fern, None, 50).unwrap();
    let original = entries.iter().find(|e| e.event_id == done).unwrap();
    assert!(matches!(original.status, Status::Corrected { .. }));
    assert!(
        library
            .correct(
                done,
                Some(("2027-01-11".parse().unwrap(), None)),
                &care,
                &at(0)
            )
            .is_err(),
        "not into the future"
    );

    // Removing a note, then undoing the removal.
    let removed = library
        .correct(note.event_ids[0], None, &care, &at(0))
        .unwrap();

    let status = |library: &Library| {
        library
            .log(fern, None, 50)
            .unwrap()
            .into_iter()
            .find(|e| e.event_id == note.event_ids[0])
            .unwrap()
            .status
    };
    assert_eq!(status(&library), Status::Removed);
    library.undo(&removed.event_ids, &at(0)).unwrap();
    assert_eq!(status(&library), Status::Current);
}

#[test]
fn reminders_and_their_record() {
    let dir = tempfile::tempdir().unwrap();
    let care = care(&dir);
    let mut library = open(&dir, &at(0));
    let fern = library
        .add_plant(
            NewPlant {
                name: "Fern".into(),
                ..NewPlant::default()
            },
            &at(0),
        )
        .unwrap();
    library
        .add_plant(
            NewPlant {
                name: "Ivy".into(),
                ..NewPlant::default()
            },
            &at(0),
        )
        .unwrap();
    let days = library
        .reminders("2027-01-10".parse().unwrap(), 3, &care, &at(0))
        .unwrap();
    assert_eq!(days.iter().map(|d| d.plants).collect::<Vec<_>>(), [2, 2, 2]);
    library.archive_plant(fern, &at(0)).unwrap();
    let days = library
        .reminders("2027-01-10".parse().unwrap(), 1, &care, &at(0))
        .unwrap();
    assert_eq!(days[0].plants, 1);

    assert_eq!(library.reminder_record().unwrap(), (vec![], None));
    let request = umbel_core::model::ReminderRequest {
        on: "2027-01-11".parse().unwrap(),
        time: "09:00".into(),
        scheduled: true,
    };
    library
        .set_reminder_record(
            std::slice::from_ref(&request),
            Some("2027-01-10".parse().unwrap()),
            &at(0),
        )
        .unwrap();
    drop(library);
    let library = open(&dir, &at(0));
    assert_eq!(
        library.reminder_record().unwrap(),
        (vec![request], Some("2027-01-10".parse().unwrap()))
    );
}
