//! Settings: one row per key (data-model.md "setting").

use rusqlite::OptionalExtension;
use umbel_core::LocalDate;
use umbel_core::first_run::first_run_finished;
use umbel_core::model::{
    FirstRun, Hemisphere, ReminderRequest, SettingKey, reminder_requests, reminder_requests_text,
};

use crate::error::{Error, Result};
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

    /// The hemisphere the person chose, if they have.
    pub fn hemisphere(&self) -> Result<Option<Hemisphere>> {
        Ok(self
            .setting(SettingKey::Hemisphere)?
            .and_then(|h| Hemisphere::parse(&h)))
    }

    /// The reminders' delivery record (research R7): the requests last made, and the latest
    /// day a reminder fired.
    pub fn reminder_record(&self) -> Result<(Vec<ReminderRequest>, Option<LocalDate>)> {
        let requests = self
            .setting(SettingKey::ReminderRequests)?
            .and_then(|text| reminder_requests(&text))
            .unwrap_or_default();
        let reminded_on = self
            .setting(SettingKey::RemindedOn)?
            .and_then(|text| text.parse().ok());
        Ok((requests, reminded_on))
    }

    /// Records the requests made and the latest day a reminder fired, in one transaction.
    pub fn set_reminder_record(
        &mut self,
        requests: &[ReminderRequest],
        reminded_on: Option<LocalDate>,
        now: &Now,
    ) -> Result<()> {
        let text = reminder_requests_text(requests);
        let day = reminded_on.map(|d| d.to_string());
        let mut values = vec![(SettingKey::ReminderRequests, text.as_str())];
        if let Some(day) = day.as_deref() {
            values.push((SettingKey::RemindedOn, day));
        }
        self.set_settings(&values, now)
    }

    /// Sets `key` to `value` after checking its form.
    pub fn set_setting(&mut self, key: SettingKey, value: &str, now: &Now) -> Result<()> {
        self.set_settings(&[(key, value)], now)
    }

    /// Whether the first run is finished (spec 002; data-model.md "When the first run is
    /// finished").
    pub fn first_run_finished(&self) -> Result<bool> {
        let first_run = self
            .setting(SettingKey::FirstRun)?
            .and_then(|value| FirstRun::parse(&value));
        let has_plants: bool =
            self.conn()
                .query_row("SELECT EXISTS (SELECT 1 FROM plant)", [], |row| row.get(0))?;
        Ok(first_run_finished(
            first_run,
            self.hemisphere()?.is_some(),
            has_plants,
        ))
    }

    /// The hemisphere confirmed in the first run: saved with `first_run = started` in one
    /// transaction, or alone once the first run is done.
    pub fn choose_first_run_hemisphere(&mut self, hemisphere: Hemisphere, now: &Now) -> Result<()> {
        if self.setting(SettingKey::FirstRun)?.as_deref() == Some(FirstRun::Done.as_str()) {
            return self.set_setting(SettingKey::Hemisphere, hemisphere.as_str(), now);
        }
        self.set_settings(
            &[
                (SettingKey::Hemisphere, hemisphere.as_str()),
                (SettingKey::FirstRun, FirstRun::Started.as_str()),
            ],
            now,
        )
    }

    /// Finishes the first run, for good.
    pub fn finish_first_run(&mut self, now: &Now) -> Result<()> {
        self.set_setting(SettingKey::FirstRun, FirstRun::Done.as_str(), now)
    }

    /// Sets several settings in one transaction: all of them or none.
    pub fn set_settings(&mut self, values: &[(SettingKey, &str)], now: &Now) -> Result<()> {
        for (key, value) in values {
            key.check(value)?;
        }
        // A finished first run never starts again (data-model.md `setting.first_run`).
        let restarts = values.iter().any(|(key, value)| {
            *key == SettingKey::FirstRun && *value == FirstRun::Started.as_str()
        });
        if restarts
            && self.setting(SettingKey::FirstRun)?.as_deref() == Some(FirstRun::Done.as_str())
        {
            return Err(Error::Invalid("Setting.value"));
        }
        let hlc = self.tick(now);
        self.write(|tx| {
            for (key, value) in values {
                tx.execute(
                    "INSERT INTO setting (key, value, hlc) VALUES (?1, ?2, ?3)
                     ON CONFLICT (key) DO UPDATE SET value = excluded.value, hlc = excluded.hlc",
                    (key.as_str(), value, hlc.raw() as i64),
                )?;
                if *key == SettingKey::Hemisphere {
                    // Seasons follow the hemisphere, so every schedule is computed again.
                    tx.execute("DELETE FROM schedule", [])?;
                }
            }
            Ok(())
        })
    }
}
