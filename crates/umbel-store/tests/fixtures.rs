//! The fixtures load as documented (tasks T026).

use std::time::Instant;

use umbel_core::LocalDate;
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
