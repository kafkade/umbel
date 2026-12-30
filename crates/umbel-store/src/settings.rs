//! Settings: one row per key (data-model.md "setting").

use rusqlite::OptionalExtension;
use umbel_core::model::SettingKey;

use crate::error::Result;
use crate::library::{Library, Now};

impl Library {
    /// The value of `key`, or its default; `None` when it has neither (the hemisphere before
    /// the first launch's choice).
    pub fn setting(&self, key: SettingKey) -> Result<Option<String>> {
        let stored: Option<String> = self
            .conn()
            .query_row(
                "SELECT value FROM setting WHERE key = ?1",
                [key.as_str()],
                |row| row.get(0),
            )
            .optional()?;
        Ok(stored.or_else(|| key.default_value().map(str::to_string)))
    }

    /// Sets `key` to `value` after checking its form.
    pub fn set_setting(&mut self, key: SettingKey, value: &str, now: &Now) -> Result<()> {
        self.set_settings(&[(key, value)], now)
    }

    /// Sets several settings in one transaction: all of them or none.
    pub fn set_settings(&mut self, values: &[(SettingKey, &str)], now: &Now) -> Result<()> {
        for (key, value) in values {
            key.check(value)?;
        }
        let hlc = self.tick(now);
        self.write(|tx| {
            for (key, value) in values {
                tx.execute(
                    "INSERT INTO setting (key, value, hlc) VALUES (?1, ?2, ?3)
                     ON CONFLICT (key) DO UPDATE SET value = excluded.value, hlc = excluded.hlc",
                    (key.as_str(), value, hlc.raw() as i64),
                )?;
            }
            Ok(())
        })
    }
}
