//! The library lifecycle and settings (contracts/core-api.md "Library lifecycle",
//! "Settings").

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use umbel_core::model::{self, SettingKey, clock_time};
use zeroize::Zeroize;

use crate::error::{UmbelError, guard, invalid};

/// When and where an action happens: the device clock and its IANA time zone.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Now {
    pub utc_ms: i64,
    pub tz: String,
}

impl Now {
    pub(crate) fn store(&self) -> Result<umbel_store::Now, UmbelError> {
        if !umbel_core::time::is_zone(&self.tz) {
            return Err(invalid("Now.tz"));
        }
        Ok(umbel_store::Now {
            utc_ms: self.utc_ms,
            tz: self.tz.clone(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Opening {
    Created,
    Opened,
    Repaired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Hemisphere {
    North,
    South,
}

impl Hemisphere {
    fn model(self) -> model::Hemisphere {
        match self {
            Hemisphere::North => model::Hemisphere::North,
            Hemisphere::South => model::Hemisphere::South,
        }
    }

    fn from_model(value: model::Hemisphere) -> Self {
        match value {
            model::Hemisphere::North => Hemisphere::North,
            model::Hemisphere::South => Hemisphere::South,
        }
    }
}

/// The person's settings (data-model.md "setting").
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Settings {
    /// `None` until the first launch's choice.
    pub hemisphere: Option<Hemisphere>,
    pub reminders_on: bool,
    /// `HH:MM`, 24-hour.
    pub reminder_time: String,
    /// Whether this library's first run is finished (spec 002; data-model.md "When the
    /// first run is finished").
    pub first_run_finished: bool,
}

/// The hemisphere the device's region code suggests, or `None` (spec 002 FR-006; research
/// R3). Pure: no library, nothing stored.
#[uniffi::export]
pub fn suggested_hemisphere(region: String) -> Option<Hemisphere> {
    umbel_core::regions::suggested_hemisphere(&region).map(Hemisphere::from_model)
}

/// The person's open library. One per app; UmbelKit's actor holds it.
#[derive(uniffi::Object)]
pub struct UmbelLibrary {
    inner: Mutex<umbel_store::Library>,
    pub(crate) care: Mutex<Option<umbel_store::care_library::CareLibrary>>,
    opening: Opening,
}

/// Takes the key's bytes, checks there are 32, and wipes the caller's copy.
fn take_key(mut key: Vec<u8>) -> Result<[u8; 32], UmbelError> {
    let result = <[u8; 32]>::try_from(key.as_slice()).map_err(|_| invalid("key"));
    key.zeroize();
    result
}

fn open_with(
    path: String,
    key: Vec<u8>,
    now: Now,
    repair: bool,
) -> Result<Arc<UmbelLibrary>, UmbelError> {
    let mut key = take_key(key)?;
    let now = now.store()?;
    let path = Path::new(&path);
    let result = if repair {
        umbel_store::Library::repair(path, &key, &now)
    } else {
        umbel_store::Library::open(path, &key, &now)
    };
    key.zeroize();
    let (library, opening) = result?;
    Ok(Arc::new(UmbelLibrary {
        inner: Mutex::new(library),
        care: Mutex::new(None),
        opening: match opening {
            umbel_store::Opening::Created => Opening::Created,
            umbel_store::Opening::Opened => Opening::Opened,
            umbel_store::Opening::Repaired => Opening::Repaired,
        },
    }))
}

#[uniffi::export]
impl UmbelLibrary {
    /// Opens the library at `path` with `key` (32 bytes), creating it only where there is
    /// none. Never repairs, never creates over an existing library.
    #[uniffi::constructor]
    pub fn open(path: String, key: Vec<u8>, now: Now) -> Result<Arc<Self>, UmbelError> {
        guard(|| open_with(path, key, now, false))
    }

    /// Opens the library, repairing a journal if the key check matches. Only after `open`
    /// reported `NeedsRepair` and the person chose to repair.
    #[uniffi::constructor]
    pub fn repair(path: String, key: Vec<u8>, now: Now) -> Result<Arc<Self>, UmbelError> {
        guard(|| open_with(path, key, now, true))
    }

    /// Whether this open created, opened or repaired the library.
    pub fn opening(&self) -> Opening {
        self.opening
    }

    /// The local person's id.
    pub fn me(&self) -> Result<String, UmbelError> {
        guard(|| Ok(self.lock()?.me().to_string()))
    }

    pub fn settings(&self) -> Result<Settings, UmbelError> {
        guard(|| {
            let library = self.lock()?;
            let text = |key| library.setting(key).map_err(UmbelError::from);
            let hemisphere = text(SettingKey::Hemisphere)?
                .as_deref()
                .and_then(model::Hemisphere::parse)
                .map(Hemisphere::from_model);
            Ok(Settings {
                hemisphere,
                reminders_on: text(SettingKey::Reminders)?.as_deref() == Some("on"),
                reminder_time: text(SettingKey::ReminderTime)?.unwrap_or_default(),
                first_run_finished: library.first_run_finished()?,
            })
        })
    }

    pub fn set_hemisphere(&self, hemisphere: Hemisphere, now: Now) -> Result<(), UmbelError> {
        guard(|| {
            let now = now.store()?;
            self.lock()?
                .set_setting(SettingKey::Hemisphere, hemisphere.model().as_str(), &now)?;
            Ok(())
        })
    }

    /// The hemisphere confirmed in the first run, with `first_run = started` in one
    /// transaction (only the hemisphere once the first run is done).
    pub fn choose_first_run_hemisphere(
        &self,
        hemisphere: Hemisphere,
        now: Now,
    ) -> Result<(), UmbelError> {
        guard(|| {
            let now = now.store()?;
            self.lock()?
                .choose_first_run_hemisphere(hemisphere.model(), &now)?;
            Ok(())
        })
    }

    /// Finishes the first run, for good; again changes nothing.
    pub fn finish_first_run(&self, now: Now) -> Result<(), UmbelError> {
        guard(|| {
            let now = now.store()?;
            self.lock()?.finish_first_run(&now)?;
            Ok(())
        })
    }

    /// Loads a fixture (`today-mixed`, `twenty-plants`, `two-hundred-plants`) into an empty
    /// library as of `today`. Only in builds with the `fixtures` feature (debug builds);
    /// elsewhere it changes nothing and reports `NotFound`.
    pub fn load_fixture(&self, name: String, today: String, now: Now) -> Result<(), UmbelError> {
        guard(|| {
            #[cfg(feature = "fixtures")]
            {
                let fixture = umbel_store::fixtures::Fixture::parse(&name)
                    .ok_or_else(|| invalid("fixture"))?;
                let today = today.parse().map_err(|_| invalid("today"))?;
                let now = now.store()?;
                self.lock()?.load_fixture(fixture, today, &now)?;
                Ok(())
            }
            #[cfg(not(feature = "fixtures"))]
            {
                let _ = (name, today, now);
                Err(UmbelError::NotFound)
            }
        })
    }

    /// Turns reminders on or off at `time` (`HH:MM`).
    pub fn set_reminders(&self, on: bool, time: String, now: Now) -> Result<(), UmbelError> {
        guard(|| {
            if clock_time(&time).is_none() {
                return Err(invalid("Setting.value"));
            }
            let now = now.store()?;
            let switch = if on { "on" } else { "off" };
            self.lock()?.set_settings(
                &[
                    (SettingKey::ReminderTime, &time),
                    (SettingKey::Reminders, switch),
                ],
                &now,
            )?;
            Ok(())
        })
    }
}

impl UmbelLibrary {
    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, umbel_store::Library>, UmbelError> {
        self.inner.lock().map_err(|_| UmbelError::Internal {
            what: "library lock".to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> Now {
        Now {
            utc_ms: 1_798_600_000_000,
            tz: "Europe/Madrid".into(),
        }
    }

    fn path(dir: &tempfile::TempDir) -> String {
        dir.path().join("library.db").to_string_lossy().into_owned()
    }

    #[test]
    fn opens_creates_and_keeps_settings() {
        let dir = tempfile::tempdir().unwrap();
        let library = UmbelLibrary::open(path(&dir), vec![5; 32], now()).unwrap();
        assert_eq!(library.opening(), Opening::Created);
        let me = library.me().unwrap();
        assert!(me.parse::<umbel_core::Id>().is_ok());
        assert_eq!(
            library.settings().unwrap(),
            Settings {
                hemisphere: None,
                reminders_on: false,
                reminder_time: "09:00".into(),
                first_run_finished: false,
            }
        );
        library.set_hemisphere(Hemisphere::South, now()).unwrap();
        library.set_reminders(true, "07:30".into(), now()).unwrap();
        drop(library);

        let library = UmbelLibrary::open(path(&dir), vec![5; 32], now()).unwrap();
        assert_eq!(library.opening(), Opening::Opened);
        assert_eq!(library.me().unwrap(), me);
        let settings = library.settings().unwrap();
        assert_eq!(settings.hemisphere, Some(Hemisphere::South));
        assert!(settings.reminders_on);
        assert_eq!(settings.reminder_time, "07:30");
    }

    #[test]
    fn the_first_run_starts_and_finishes() {
        let dir = tempfile::tempdir().unwrap();
        let library = UmbelLibrary::open(path(&dir), vec![5; 32], now()).unwrap();
        library
            .choose_first_run_hemisphere(Hemisphere::South, now())
            .unwrap();
        let settings = library.settings().unwrap();
        assert_eq!(settings.hemisphere, Some(Hemisphere::South));
        assert!(!settings.first_run_finished);
        library.finish_first_run(now()).unwrap();
        library.finish_first_run(now()).unwrap();
        assert!(library.settings().unwrap().first_run_finished);
        assert_eq!(suggested_hemisphere("AU".into()), Some(Hemisphere::South));
        assert_eq!(suggested_hemisphere("EC".into()), None);
    }

    #[test]
    fn bad_input_is_invalid_not_a_crash() {
        let dir = tempfile::tempdir().unwrap();
        let short = UmbelLibrary::open(path(&dir), vec![5; 31], now()).err();
        assert_eq!(short, Some(invalid("key")));
        let lost = Now {
            utc_ms: 0,
            tz: "Atlantis/Capital".into(),
        };
        assert_eq!(
            UmbelLibrary::open(path(&dir), vec![5; 32], lost).err(),
            Some(invalid("Now.tz"))
        );
        let library = UmbelLibrary::open(path(&dir), vec![5; 32], now()).unwrap();
        assert_eq!(
            library.set_reminders(true, "25:00".into(), now()),
            Err(invalid("Setting.value"))
        );
        assert!(!library.settings().unwrap().reminders_on);
    }

    #[test]
    fn a_wrong_key_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        drop(UmbelLibrary::open(path(&dir), vec![5; 32], now()).unwrap());
        let err = UmbelLibrary::open(path(&dir), vec![6; 32], now()).err();
        assert_eq!(err, Some(UmbelError::WrongKeyOrDamaged));
    }

    #[test]
    fn a_panic_becomes_an_internal_error() {
        let result: Result<(), UmbelError> = guard(|| panic!("a bug"));
        assert_eq!(
            result,
            Err(UmbelError::Internal {
                what: "panic".into()
            })
        );
    }
}
