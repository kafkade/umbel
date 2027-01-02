//! When the first run is finished (spec 002 tasks T003; data-model.md "When the first run
//! is finished").

use umbel_core::first_run::first_run_finished;
use umbel_core::model::{FirstRun, SettingKey};

#[test]
fn every_row_of_the_rule() {
    use FirstRun::{Done, Started};
    // (first_run, hemisphere chosen, any plant) -> finished
    let rows = [
        (Some(Done), false, false, true),
        (Some(Done), true, false, true),
        (Some(Done), false, true, true),
        (Some(Done), true, true, true),
        (Some(Started), true, true, true),
        (Some(Started), false, true, true),
        (Some(Started), true, false, false),
        (Some(Started), false, false, false),
        (None, true, false, true),
        (None, true, true, true),
        (None, false, true, true),
        (None, false, false, false),
    ];
    for (first_run, hemisphere, plants, finished) in rows {
        assert_eq!(
            first_run_finished(first_run, hemisphere, plants),
            finished,
            "{first_run:?} hemisphere {hemisphere} plants {plants}"
        );
    }
}

#[test]
fn the_setting_takes_only_its_values() {
    assert_eq!(SettingKey::parse("first_run"), Some(SettingKey::FirstRun));
    assert!(SettingKey::ALL.contains(&SettingKey::FirstRun));
    assert_eq!(SettingKey::FirstRun.default_value(), None);
    for value in ["started", "done"] {
        assert!(SettingKey::FirstRun.check(value).is_ok(), "{value}");
    }
    for value in ["", "Done", "finished", "true", "1"] {
        assert!(SettingKey::FirstRun.check(value).is_err(), "{value}");
    }
}
