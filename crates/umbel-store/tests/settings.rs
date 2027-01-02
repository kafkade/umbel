//! Settings and their defaults (tasks T019).

use umbel_core::model::{Hemisphere, SettingKey};
use umbel_store::plants::NewPlant;
use umbel_store::{Error, Library, Now};

fn now() -> Now {
    Now {
        utc_ms: 1_798_600_000_000,
        tz: "Australia/Sydney".into(),
    }
}

fn library(dir: &tempfile::TempDir) -> Library {
    Library::open(&dir.path().join("library.db"), &[1; 32], &now())
        .unwrap()
        .0
}

#[test]
fn defaults_until_set() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(&dir);
    assert_eq!(
        library.setting(SettingKey::Reminders).unwrap().as_deref(),
        Some("off")
    );
    assert_eq!(
        library
            .setting(SettingKey::ReminderTime)
            .unwrap()
            .as_deref(),
        Some("09:00")
    );
    assert_eq!(
        library
            .setting(SettingKey::ReminderRequests)
            .unwrap()
            .as_deref(),
        Some("[]")
    );
    assert_eq!(library.setting(SettingKey::Hemisphere).unwrap(), None);
    assert_eq!(library.setting(SettingKey::RemindedOn).unwrap(), None);
}

#[test]
fn set_values_survive_reopening() {
    let dir = tempfile::tempdir().unwrap();
    let mut library = library(&dir);
    library
        .set_setting(SettingKey::Hemisphere, "south", &now())
        .unwrap();
    library
        .set_setting(SettingKey::Hemisphere, "north", &now())
        .unwrap();
    library
        .set_setting(SettingKey::Reminders, "on", &now())
        .unwrap();
    drop(library);
    let library = self::library(&dir);
    assert_eq!(
        library.setting(SettingKey::Hemisphere).unwrap().as_deref(),
        Some("north")
    );
    assert_eq!(
        library.setting(SettingKey::Reminders).unwrap().as_deref(),
        Some("on")
    );
}

#[test]
fn values_of_the_wrong_form_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut library = library(&dir);
    for (key, value) in [
        (SettingKey::Hemisphere, "east"),
        (SettingKey::ReminderTime, "9am"),
        (SettingKey::Reminders, "yes"),
        (SettingKey::RemindedOn, "tomorrow"),
    ] {
        assert_eq!(
            library.set_setting(key, value, &now()),
            Err(Error::Invalid("Setting.value")),
            "{value}"
        );
    }
    assert_eq!(library.setting(SettingKey::Hemisphere).unwrap(), None);
}

// The first run (spec 002 tasks T005; data-model.md `setting.first_run`).

fn first_run(library: &Library) -> Option<String> {
    library.setting(SettingKey::FirstRun).unwrap()
}

#[test]
fn a_new_library_has_not_finished_its_first_run() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(&dir);
    assert_eq!(first_run(&library), None);
    assert!(!library.first_run_finished().unwrap());
}

#[test]
fn choosing_the_hemisphere_starts_the_first_run() {
    let dir = tempfile::tempdir().unwrap();
    let mut library = library(&dir);
    library
        .choose_first_run_hemisphere(Hemisphere::South, &now())
        .unwrap();
    assert_eq!(library.hemisphere().unwrap(), Some(Hemisphere::South));
    assert_eq!(first_run(&library).as_deref(), Some("started"));
    assert!(!library.first_run_finished().unwrap());
    // Only known keys, and nothing holds a region (FR-006).
    let mut statement = library
        .conn()
        .prepare("SELECT key, value FROM setting")
        .unwrap();
    let rows: Vec<(String, String)> = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    for (key, value) in rows {
        assert!(SettingKey::parse(&key).is_some(), "unknown key {key}");
        assert!(
            !["AU", "au", "en_AU"].contains(&value.as_str()),
            "{key} = {value}"
        );
    }
}

#[test]
fn finishing_is_kept_and_never_undone() {
    let dir = tempfile::tempdir().unwrap();
    let mut library = library(&dir);
    library
        .choose_first_run_hemisphere(Hemisphere::North, &now())
        .unwrap();
    library.finish_first_run(&now()).unwrap();
    library.finish_first_run(&now()).unwrap();
    assert_eq!(first_run(&library).as_deref(), Some("done"));
    assert!(library.first_run_finished().unwrap());
    assert_eq!(
        library.set_setting(SettingKey::FirstRun, "started", &now()),
        Err(Error::Invalid("Setting.value"))
    );
    // Choosing the hemisphere again, in Settings or the first run, doesn't restart it.
    library
        .choose_first_run_hemisphere(Hemisphere::South, &now())
        .unwrap();
    assert_eq!(library.hemisphere().unwrap(), Some(Hemisphere::South));
    assert_eq!(first_run(&library).as_deref(), Some("done"));
    drop(library);
    assert!(self::library(&dir).first_run_finished().unwrap());
}

#[test]
fn a_plant_finishes_a_started_first_run() {
    let dir = tempfile::tempdir().unwrap();
    let mut library = library(&dir);
    library
        .choose_first_run_hemisphere(Hemisphere::North, &now())
        .unwrap();
    library
        .add_plant(
            NewPlant {
                name: "Fern".into(),
                ..NewPlant::default()
            },
            &now(),
        )
        .unwrap();
    assert_eq!(first_run(&library).as_deref(), Some("started"));
    assert!(library.first_run_finished().unwrap());
}

#[test]
fn a_library_from_before_the_first_run_counts_as_finished() {
    let dir = tempfile::tempdir().unwrap();
    let mut library = library(&dir);
    library
        .set_setting(SettingKey::Hemisphere, "north", &now())
        .unwrap();
    assert_eq!(first_run(&library), None);
    assert!(library.first_run_finished().unwrap());
}

#[test]
fn a_first_run_value_of_the_wrong_form_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut library = library(&dir);
    for value in ["finished", "", "Done"] {
        assert_eq!(
            library.set_setting(SettingKey::FirstRun, value, &now()),
            Err(Error::Invalid("Setting.value")),
            "{value}"
        );
    }
}
