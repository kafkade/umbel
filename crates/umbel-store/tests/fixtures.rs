//! The fixtures load as documented (tasks T026).

use std::time::Instant;

use rusqlite::Connection;
use umbel_core::LocalDate;
use umbel_core::model::SettingKey;
use umbel_core::today::Section;
use umbel_store::care_library::{CareLibrary, SCHEMA};
use umbel_store::fixtures::Fixture;
use umbel_store::{Error, Library, Now};

fn now() -> Now {
    Now {
        utc_ms: 1_798_600_000_000,
        tz: "Europe/London".into(),
    }
}

fn today() -> LocalDate {
    "2027-01-01".parse().unwrap()
}

fn count(library: &Library, sql: &str) -> i64 {
    library.conn().query_row(sql, [], |row| row.get(0)).unwrap()
}

fn load(fixture: Fixture) -> (tempfile::TempDir, Library) {
    let dir = tempfile::tempdir().unwrap();
    let (mut library, _) = Library::open(&dir.path().join("library.db"), &[2; 32], &now()).unwrap();
    library.load_fixture(fixture, today(), &now()).unwrap();
    (dir, library)
}

/// The last watering of each plant, as days before today.
fn days_since_watering(library: &Library) -> Vec<i64> {
    let mut statement = library
        .conn()
        .prepare(
            "SELECT max(occurred_at) FROM event WHERE kind = 'done' AND task = 'water'
             GROUP BY plant_id ORDER BY plant_id",
        )
        .unwrap();
    let mut days: Vec<i64> = statement
        .query_map([], |row| row.get::<_, i64>(0))
        .unwrap()
        .map(|ms| {
            let day = LocalDate::at(ms.unwrap(), "Europe/London").unwrap();
            day.days_until(today())
        })
        .collect();
    days.sort();
    days
}

#[test]
fn today_mixed_has_two_due_one_earlier_one_later() {
    let (_dir, library) = load(Fixture::TodayMixed);
    assert_eq!(count(&library, "SELECT count(*) FROM plant"), 4);
    assert_eq!(days_since_watering(&library), [1, 4, 4, 7]);
    assert_eq!(count(&library, "SELECT count(*) FROM care_plan"), 12);
    assert_eq!(
        count(
            &library,
            "SELECT count(*) FROM care_plan WHERE task = 'fertilise' AND active = 0"
        ),
        4
    );
}

#[test]
fn twenty_plants_has_five_due() {
    let (_dir, library) = load(Fixture::TwentyPlants);
    let days = days_since_watering(&library);
    assert_eq!(days.len(), 20);
    assert_eq!(days.iter().filter(|&&d| d == 4).count(), 5);
}

/// Five on Today in midwinter too: the fixture's due plants don't move with the seasons.
#[test]
fn twenty_plants_has_five_on_today_in_midwinter() {
    let dir = tempfile::tempdir().unwrap();
    let care = dir.path().join("care-library.db");
    let db = Connection::open(&care).unwrap();
    db.execute_batch(SCHEMA).unwrap();
    db.execute_batch(
        "INSERT INTO meta VALUES (1, '2027-01-01', 'CC0-1.0', NULL);
         INSERT INTO entry VALUES ('general', 'Any house plant', 'general', 'medium',
             'top', 3, 5, 2, 3, 2, 14, 'none', NULL, NULL);",
    )
    .unwrap();
    drop(db);
    let care = CareLibrary::open(&care).unwrap();
    let now = now();
    let day = LocalDate::at(now.utc_ms, &now.tz).unwrap();
    let (mut library, _) = Library::open(&dir.path().join("library.db"), &[2; 32], &now).unwrap();
    library
        .load_fixture(Fixture::TwentyPlants, day, &now)
        .unwrap();
    library
        .set_settings(&[(SettingKey::Hemisphere, "north")], &now)
        .unwrap();
    let today = library.today(&care, &now).unwrap();
    let due = today
        .rows
        .iter()
        .filter(|r| r.section == Section::Due)
        .count();
    assert_eq!(
        due,
        5,
        "{:?}",
        today.rows.iter().map(|r| &r.plant.name).collect::<Vec<_>>()
    );
}

#[test]
fn two_hundred_plants_has_two_years_and_fifty_photos() {
    let started = Instant::now();
    let (_dir, library) = load(Fixture::TwoHundredPlants);
    println!("loaded in {:?}", started.elapsed());
    assert_eq!(count(&library, "SELECT count(*) FROM plant"), 200);
    assert_eq!(count(&library, "SELECT count(*) FROM place"), 8);
    assert_eq!(count(&library, "SELECT count(*) FROM photo"), 50);
    let oldest: i64 = count(&library, "SELECT min(occurred_at) FROM event");
    let span = LocalDate::at(oldest, "Europe/London")
        .unwrap()
        .days_until(today());
    assert!(span >= 725, "two years of history, found {span} days");
    assert!(count(&library, "SELECT count(*) FROM event") > 50_000);
}

#[test]
fn fixtures_load_only_into_an_empty_library() {
    let (_dir, mut library) = load(Fixture::TodayMixed);
    assert_eq!(
        library.load_fixture(Fixture::TwentyPlants, today(), &now()),
        Err(Error::Invalid("fixture"))
    );
    assert_eq!(Fixture::parse("today-mixed"), Some(Fixture::TodayMixed));
    assert_eq!(Fixture::parse("everything"), None);
}

/// A fixture library opens on Today: the hemisphere is chosen and the first run is done
/// (spec 002 tasks T005; data-model.md "Fixtures").
#[test]
fn fixtures_have_finished_their_first_run() {
    for fixture in [
        Fixture::TodayMixed,
        Fixture::CareDue,
        Fixture::TwentyPlants,
        Fixture::TwoHundredPlants,
    ] {
        let (_dir, library) = load(fixture);
        assert_eq!(
            library.setting(SettingKey::Hemisphere).unwrap().as_deref(),
            Some("north"),
            "{fixture:?}"
        );
        assert_eq!(
            library.setting(SettingKey::FirstRun).unwrap().as_deref(),
            Some("done"),
            "{fixture:?}"
        );
        assert!(library.first_run_finished().unwrap(), "{fixture:?}");
    }
}
