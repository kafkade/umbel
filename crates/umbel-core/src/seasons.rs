//! Seasons (research R4 "Seasons", spec D3 = A; FR-021 to FR-023): a modest lengthening of
//! intervals in the darker months, and a feeding rest. Only from the hemisphere the person
//! chose; umbel never uses location.

use crate::model::Hemisphere;
use crate::time::LocalDate;

/// How much longer intervals get at midwinter.
pub const DEPTH: f64 = 0.25;

/// Midwinter's day of the year: 21 December in the north, 21 June in the south.
fn midwinter(hemisphere: Hemisphere) -> f64 {
    match hemisphere {
        Hemisphere::North => 355.0,
        Hemisphere::South => 172.0,
    }
}

/// How wintry a day is: 1 at midwinter, 0 at midsummer, following the cosine of the day of
/// the year.
pub fn winter(date: LocalDate, hemisphere: Hemisphere) -> f64 {
    let angle =
        2.0 * std::f64::consts::PI * (f64::from(date.ordinal()) - midwinter(hemisphere)) / 365.25;
    (1.0 + angle.cos()) / 2.0
}

/// The factor intervals are multiplied by: `1 + 0.25·w(date)`, or 1 with no hemisphere.
pub fn factor(date: LocalDate, hemisphere: Option<Hemisphere>) -> f64 {
    hemisphere.map_or(1.0, |h| 1.0 + DEPTH * winter(date, h))
}

/// The darker half of the year, equinox to equinox, when a plant that rests isn't fed.
pub fn resting(date: LocalDate, hemisphere: Hemisphere) -> bool {
    winter(date, hemisphere) >= 0.5
}

/// The first day on or after `date` outside the rest.
pub fn rest_ends(date: LocalDate, hemisphere: Hemisphere) -> LocalDate {
    (0..=366)
        .map(|n| date.plus_days(n))
        .find(|d| !resting(*d, hemisphere))
        .unwrap_or(date)
}
