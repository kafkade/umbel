//! Settings and their defaults (tasks T019).

use umbel_core::model::SettingKey;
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
