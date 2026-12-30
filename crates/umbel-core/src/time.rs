//! Local calendar days. Each record keeps a UTC time and the IANA zone it happened in; the
//! schedule counts local calendar days, so travelling or a clock change never moves a date
//! by a day (spec edge case "Time zones").

use std::str::FromStr;

use chrono::{Datelike, Days, NaiveDate, TimeZone, Utc};
use chrono_tz::Tz;

/// A day in the person's local calendar, `YYYY-MM-DD` at the boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalDate(NaiveDate);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TimeError {
    #[error("not a date")]
    BadDate,
    #[error("not a time zone")]
    BadZone,
    #[error("time out of range")]
    OutOfRange,
}

impl LocalDate {
    pub fn from_ymd(year: i32, month: u32, day: u32) -> Option<Self> {
        NaiveDate::from_ymd_opt(year, month, day).map(Self)
    }

    /// The local date at `utc_ms` in the zone `tz` (an IANA name such as `Europe/London`).
    pub fn at(utc_ms: i64, tz: &str) -> Result<Self, TimeError> {
        let zone = Tz::from_str(tz).map_err(|_| TimeError::BadZone)?;
        let instant = Utc
            .timestamp_millis_opt(utc_ms)
            .single()
            .ok_or(TimeError::OutOfRange)?;
        Ok(Self(instant.with_timezone(&zone).date_naive()))
    }

    /// Whole local days from `self` to `later`; negative if `later` is earlier.
    pub fn days_until(self, later: LocalDate) -> i64 {
        (later.0 - self.0).num_days()
    }

    pub fn plus_days(self, days: i64) -> Self {
        let moved = if days >= 0 {
            self.0.checked_add_days(Days::new(days.unsigned_abs()))
        } else {
            self.0.checked_sub_days(Days::new(days.unsigned_abs()))
        };
        Self(moved.unwrap_or(self.0))
    }

    /// The UTC milliseconds of `hour:minute` on this day in `tz`. In a gap made by a clock
    /// change, the first valid time after it.
    pub fn utc_ms_at(self, hour: u32, minute: u32, tz: &str) -> Result<i64, TimeError> {
        let zone = Tz::from_str(tz).map_err(|_| TimeError::BadZone)?;
        let mut local = self
            .0
            .and_hms_opt(hour, minute, 0)
            .ok_or(TimeError::OutOfRange)?;
        for _ in 0..4 {
            if let Some(instant) = zone.from_local_datetime(&local).earliest() {
                return Ok(instant.timestamp_millis());
            }
            local += chrono::Duration::minutes(30);
        }
        Err(TimeError::OutOfRange)
    }

    /// The day of the year, 1 to 366.
    pub fn ordinal(self) -> u32 {
        self.0.ordinal()
    }

    pub fn year(self) -> i32 {
        self.0.year()
    }
}

impl std::fmt::Display for LocalDate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0.format("%Y-%m-%d"))
    }
}

impl FromStr for LocalDate {
    type Err = TimeError;

    fn from_str(text: &str) -> Result<Self, TimeError> {
        if text.len() != 10 {
            return Err(TimeError::BadDate);
        }
        NaiveDate::parse_from_str(text, "%Y-%m-%d")
            .map(Self)
            .map_err(|_| TimeError::BadDate)
    }
}

/// Whether `tz` is an IANA zone name umbel knows.
pub fn is_zone(tz: &str) -> bool {
    Tz::from_str(tz).is_ok()
}

impl serde::Serialize for LocalDate {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> serde::Deserialize<'de> for LocalDate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(rfc3339: &str) -> i64 {
        chrono::DateTime::parse_from_rfc3339(rfc3339)
            .unwrap()
            .timestamp_millis()
    }

    fn date(text: &str) -> LocalDate {
        text.parse().unwrap()
    }

    #[test]
    fn text_round_trip() {
        assert_eq!(date("2027-03-28").to_string(), "2027-03-28");
        assert_eq!("2027-3-28".parse::<LocalDate>(), Err(TimeError::BadDate));
        assert_eq!("2027-02-30".parse::<LocalDate>(), Err(TimeError::BadDate));
    }

    #[test]
    fn local_date_follows_the_zone() {
        // 01:00 UTC is still the evening before in New York.
        let instant = ms("2027-01-10T01:00:00Z");
        assert_eq!(
            LocalDate::at(instant, "America/New_York"),
            Ok(date("2027-01-09"))
        );
        assert_eq!(
            LocalDate::at(instant, "Europe/London"),
            Ok(date("2027-01-10"))
        );
        assert_eq!(
            LocalDate::at(instant, "Mars/Olympus"),
            Err(TimeError::BadZone)
        );
    }

    #[test]
    fn a_clock_change_doesnt_move_a_day() {
        // Watered at 23:30 the night before the clocks go forward in London (28 March 2027),
        // checked at 00:30 two nights later: two calendar days, though fewer than 48 hours.
        let watered = LocalDate::at(ms("2027-03-27T23:30:00Z"), "Europe/London").unwrap();
        let checked = LocalDate::at(ms("2027-03-28T23:30:00Z"), "Europe/London").unwrap();
        assert_eq!(watered, date("2027-03-27"));
        assert_eq!(checked, date("2027-03-29"));
        assert_eq!(watered.days_until(checked), 2);
    }

    #[test]
    fn travelling_counts_each_days_own_calendar() {
        // Watered in New York on the evening of 9 January, checked in London on the morning
        // of 11 January: two days, by each place's calendar.
        let watered = LocalDate::at(ms("2027-01-10T01:00:00Z"), "America/New_York").unwrap();
        let checked = LocalDate::at(ms("2027-01-11T09:00:00Z"), "Europe/London").unwrap();
        assert_eq!(watered.days_until(checked), 2);
    }

    #[test]
    fn local_times_round_trip_through_utc() {
        let day = date("2027-03-28");
        let noon = day.utc_ms_at(12, 0, "Europe/London").unwrap();
        assert_eq!(LocalDate::at(noon, "Europe/London"), Ok(day));
        // 01:30 doesn't exist in London that morning; the next valid time is used.
        let gap = day.utc_ms_at(1, 30, "Europe/London").unwrap();
        assert_eq!(LocalDate::at(gap, "Europe/London"), Ok(day));
    }

    #[test]
    fn adding_days_crosses_months_and_years() {
        assert_eq!(date("2027-12-30").plus_days(3), date("2028-01-02"));
        assert_eq!(date("2028-03-01").plus_days(-1), date("2028-02-29"));
        assert_eq!(date("2028-02-29").ordinal(), 60);
    }
}
