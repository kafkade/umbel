//! umbel's records and the rules for their values (data-model.md). The store checks the
//! same rules again in SQL; these give a typed error before anything is written.

use serde::{Deserialize, Serialize};

use crate::ids::Id;
use crate::reason::Explanation;
use crate::time::LocalDate;

/// A value broke a rule; `field` is `Entity.field`, never the value itself, so errors carry
/// no plant names or notes (contracts/core-api.md "Errors").
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("invalid {field}")]
pub struct Invalid {
    pub field: &'static str,
}

fn invalid<T>(field: &'static str) -> Result<T, Invalid> {
    Err(Invalid { field })
}

/// A name of 1 to `max` characters after trimming; returns the trimmed name.
fn name(text: &str, max: usize, field: &'static str) -> Result<String, Invalid> {
    let trimmed = text.trim();
    let count = trimmed.chars().count();
    if count == 0 || count > max || trimmed.chars().any(char::is_control) {
        return invalid(field);
    }
    Ok(trimmed.to_string())
}

/// Text values as stored: one word each, snake_case.
macro_rules! text_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum $name {
            $(#[serde(rename = $text)] $variant),+
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn as_str(self) -> &'static str {
                match self { $($name::$variant => $text),+ }
            }

            pub fn parse(text: &str) -> Option<Self> {
                match text { $($text => Some($name::$variant),)+ _ => None }
            }
        }
    };
}

text_enum!(
    /// `Place.kind`: only rooms in the alpha.
    PlaceKind { Room => "room" }
);
text_enum!(
    /// `Plant.light_group`, `entry.light_group`.
    LightGroup { Low => "low", Medium => "medium", High => "high" }
);
text_enum!(
    /// `CarePlan.dryness_target`, `entry.dryness_target`: how far down the soil dries first.
    DrynessTarget { Top => "top", Half => "half", Full => "full" }
);
text_enum!(
    /// `CarePlan.task`, `Event.task`.
    Task { Water => "water", Fertilise => "fertilise", RootCheck => "root_check", Rotate => "rotate", Mist => "mist" }
);
text_enum!(
    /// `CarePlan.mode`.
    Mode { Learned => "learned", Pinned => "pinned" }
);
text_enum!(
    /// `Event.kind`.
    EventKind {
        Check => "check", Done => "done", Snooze => "snooze", Skip => "skip",
        Change => "change", Note => "note", Withdraw => "withdraw",
    }
);
text_enum!(
    /// A check-in's answer about the soil.
    Soil { DryEnough => "dry_enough", StillDamp => "still_damp", NotSure => "not_sure" }
);
text_enum!(
    /// Optional symptoms with a check-in (spec FR-010).
    Symptom { Droopy => "droopy", YellowLeaves => "yellow_leaves", BrownTips => "brown_tips", Pests => "pests" }
);
text_enum!(
    /// A feed's product.
    Product { Liquid => "liquid", SlowRelease => "slow_release" }
);
text_enum!(
    /// A feed's strength.
    Strength { Half => "half", Quarter => "quarter", Label => "label" }
);
text_enum!(
    /// What changed for a plant (spec FR-019).
    ChangeWhat { Moved => "moved", Repotted => "repotted", NewLight => "new_light" }
);
text_enum!(
    /// `Setting` `hemisphere`.
    Hemisphere { North => "north", South => "south" }
);
text_enum!(
    /// `Setting` `first_run` (spec 002; data-model.md `setting.first_run`).
    FirstRun { Started => "started", Done => "done" }
);
text_enum!(
    /// `Schedule.confidence` (research R4).
    Confidence { FirstGuess => "first_guess", Learning => "learning", Learned => "learned", Pinned => "pinned" }
);
text_enum!(
    /// `entry.rest`: when a plant rests from feeding.
    Rest { None => "none", Winter => "winter" }
);

/// `Person`: who did something. One local person, `is_me`, in the alpha.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: Id,
    pub display_name: String,
    pub is_me: bool,
}

impl Person {
    pub const DISPLAY_NAME_MAX: usize = 60;

    pub fn display_name(text: &str) -> Result<String, Invalid> {
        name(text, Self::DISPLAY_NAME_MAX, "Person.display_name")
    }
}

/// `Place`: a room the person names and orders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub id: Id,
    pub name: String,
    pub kind: PlaceKind,
    pub sort: i64,
}

impl Place {
    pub const NAME_MAX: usize = 40;
    /// The room a plant goes to when there are none (spec US1.1).
    pub const DEFAULT_NAME: &'static str = "Home";

    pub fn name(text: &str) -> Result<String, Invalid> {
        name(text, Self::NAME_MAX, "Place.name")
    }
}

/// `Plant`: something the person keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plant {
    pub id: Id,
    pub name: String,
    pub place_id: Id,
    /// An accepted WFO id from the care library; `None` uses the general entry.
    pub species_id: Option<String>,
    pub cover_photo_id: Option<Id>,
    pub light_group: Option<LightGroup>,
    pub notes: Option<String>,
    pub archived: bool,
}

impl Plant {
    pub const NAME_MAX: usize = 60;

    pub fn name(text: &str) -> Result<String, Invalid> {
        name(text, Self::NAME_MAX, "Plant.name")
    }

    /// Notes are optional; blank notes are none.
    pub fn notes(text: Option<&str>) -> Option<String> {
        text.map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_string)
    }
}

/// `CarePlan`: one per task for a plant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarePlan {
    pub id: Id,
    pub plant_id: Id,
    pub task: Task,
    pub mode: Mode,
    pub pinned_days: Option<u32>,
    pub dryness_target: Option<DrynessTarget>,
    pub seasonal: bool,
    pub active: bool,
    pub started_on: LocalDate,
}

impl CarePlan {
    pub const PINNED_DAYS: std::ops::RangeInclusive<u32> = 1..=365;
    pub const ROOT_CHECK_DAYS: u32 = 180;
    pub const FERTILISE_DAYS: u32 = 21;

    /// `pinned_days` is 1 to 365 and required exactly when the plan is pinned.
    pub fn check_mode(mode: Mode, pinned_days: Option<u32>) -> Result<(), Invalid> {
        match (mode, pinned_days) {
            (Mode::Pinned, Some(days)) if Self::PINNED_DAYS.contains(&days) => Ok(()),
            (Mode::Learned, None) => Ok(()),
            _ => invalid("CarePlan.pinned_days"),
        }
    }

    /// How often each kind of pinned care comes round when it's first turned on.
    pub fn default_days(task: Task) -> u32 {
        match task {
            Task::Water | Task::Fertilise => 21,
            Task::RootCheck => Self::ROOT_CHECK_DAYS,
            Task::Rotate => 14,
            Task::Mist => 3,
        }
    }

    /// The plans a new plant starts with (data-model.md "care_plan"): watering learned,
    /// a root check every 180 days, and feeding pinned at 21 days but off until turned on.
    pub fn defaults() -> [(Task, Mode, Option<u32>, bool); 3] {
        [
            (Task::Water, Mode::Learned, None, true),
            (
                Task::RootCheck,
                Mode::Pinned,
                Some(Self::ROOT_CHECK_DAYS),
                true,
            ),
            (
                Task::Fertilise,
                Mode::Pinned,
                Some(Self::FERTILISE_DAYS),
                false,
            ),
        ]
    }
}

/// `Event.payload`, by kind (data-model.md "event"). Stored as JSON; read back by kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Payload {
    Check {
        soil: Soil,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        symptoms: Vec<Symptom>,
    },
    Feed {
        product: Product,
        strength: Strength,
    },
    Snooze {
        until: LocalDate,
    },
    Change {
        what: ChangeWhat,
        #[serde(skip_serializing_if = "Option::is_none")]
        to_place_id: Option<Id>,
    },
    Note {
        text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        photo_id: Option<Id>,
    },
    Skip {
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    /// `{}`: a `done` without details, and every `withdraw`.
    Empty {},
}

mod wire {
    use super::*;

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Check {
        pub soil: Soil,
        #[serde(default)]
        pub symptoms: Vec<Symptom>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Feed {
        pub product: Product,
        pub strength: Strength,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Snooze {
        pub until: LocalDate,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Change {
        pub what: ChangeWhat,
        #[serde(default)]
        pub to_place_id: Option<Id>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Note {
        pub text: String,
        #[serde(default)]
        pub photo_id: Option<Id>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Skip {
        #[serde(default)]
        pub reason: Option<String>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Empty {}
}

impl Payload {
    /// Whether this payload fits an event of `kind` for `task`.
    pub fn fits(&self, kind: EventKind, task: Option<Task>) -> bool {
        match (kind, self) {
            (EventKind::Check, Payload::Check { .. }) => task == Some(Task::Water),
            (EventKind::Done, Payload::Empty {}) => true,
            (EventKind::Done, Payload::Feed { .. }) => task == Some(Task::Fertilise),
            (EventKind::Snooze, Payload::Snooze { .. }) => true,
            (EventKind::Skip, Payload::Skip { .. }) => true,
            (EventKind::Change, Payload::Change { what, to_place_id }) => {
                to_place_id.is_none() || *what == ChangeWhat::Moved
            }
            (EventKind::Note, Payload::Note { text, .. }) => !text.trim().is_empty(),
            (EventKind::Withdraw, Payload::Empty {}) => true,
            _ => false,
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    /// Reads a stored payload for an event of `kind`; unknown fields are refused.
    pub fn from_json(kind: EventKind, text: &str) -> Result<Self, Invalid> {
        fn read<T: for<'de> Deserialize<'de>>(text: &str) -> Result<T, Invalid> {
            serde_json::from_str(text).or_else(|_| invalid("Event.payload"))
        }
        Ok(match kind {
            EventKind::Check => {
                let wire::Check { soil, symptoms } = read(text)?;
                Payload::Check { soil, symptoms }
            }
            EventKind::Done => match read::<wire::Feed>(text) {
                Ok(wire::Feed { product, strength }) => Payload::Feed { product, strength },
                Err(_) => {
                    let wire::Empty {} = read(text)?;
                    Payload::Empty {}
                }
            },
            EventKind::Snooze => {
                let wire::Snooze { until } = read(text)?;
                Payload::Snooze { until }
            }
            EventKind::Skip => {
                let wire::Skip { reason } = read(text)?;
                Payload::Skip { reason }
            }
            EventKind::Change => {
                let wire::Change { what, to_place_id } = read(text)?;
                Payload::Change { what, to_place_id }
            }
            EventKind::Note => {
                let wire::Note { text, photo_id } = read(text)?;
                Payload::Note { text, photo_id }
            }
            EventKind::Withdraw => {
                let wire::Empty {} = read(text)?;
                Payload::Empty {}
            }
        })
    }
}

/// `Event`: something that happened. Never updated; corrected by a `withdraw`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub id: Id,
    pub plant_id: Id,
    pub task: Option<Task>,
    pub kind: EventKind,
    pub occurred_at: i64,
    pub tz: String,
    pub person_id: Id,
    pub session_id: Option<Id>,
    pub supersedes_id: Option<Id>,
    pub payload: Payload,
}

impl Event {
    /// The rules between `Event.kind`, `Event.task`, `Event.payload` and the links.
    pub fn check(&self) -> Result<(), Invalid> {
        let task_rule = match self.kind {
            EventKind::Change | EventKind::Note => self.task.is_none(),
            EventKind::Withdraw => true,
            _ => self.task.is_some(),
        };
        if !task_rule {
            return invalid("Event.task");
        }
        if !self.payload.fits(self.kind, self.task) {
            return invalid("Event.payload");
        }
        if (self.kind == EventKind::Withdraw) != self.supersedes_id.is_some() {
            return invalid("Event.supersedes_id");
        }
        if !crate::time::is_zone(&self.tz) {
            return invalid("Event.tz");
        }
        Ok(())
    }
}

/// `Photo` metadata; the image bytes stay in the store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Photo {
    pub id: Id,
    pub plant_id: Id,
    pub taken_at: i64,
    pub tz: String,
    pub width: u32,
    pub height: u32,
    pub caption: Option<String>,
}

impl Photo {
    pub const IMAGE_MAX_PX: u32 = 2_048;
    pub const THUMB_MAX_PX: u32 = 256;
}

/// `Setting.key` and the form of each `Setting.value`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingKey {
    Hemisphere,
    Reminders,
    ReminderTime,
    ReminderRequests,
    RemindedOn,
    FirstRun,
}

impl SettingKey {
    pub const ALL: &'static [SettingKey] = &[
        SettingKey::Hemisphere,
        SettingKey::Reminders,
        SettingKey::ReminderTime,
        SettingKey::ReminderRequests,
        SettingKey::RemindedOn,
        SettingKey::FirstRun,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            SettingKey::Hemisphere => "hemisphere",
            SettingKey::Reminders => "reminders",
            SettingKey::ReminderTime => "reminder_time",
            SettingKey::ReminderRequests => "reminder_requests",
            SettingKey::RemindedOn => "reminded_on",
            SettingKey::FirstRun => "first_run",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|key| key.as_str() == text)
    }

    /// The value used until the person sets one; `None` for no value yet.
    pub fn default_value(self) -> Option<&'static str> {
        match self {
            SettingKey::Reminders => Some("off"),
            SettingKey::ReminderTime => Some("09:00"),
            SettingKey::ReminderRequests => Some("[]"),
            SettingKey::Hemisphere | SettingKey::RemindedOn | SettingKey::FirstRun => None,
        }
    }

    /// Whether `value` has this key's form (data-model.md "setting").
    pub fn check(self, value: &str) -> Result<(), Invalid> {
        let ok = match self {
            SettingKey::Hemisphere => Hemisphere::parse(value).is_some(),
            SettingKey::Reminders => matches!(value, "on" | "off"),
            SettingKey::ReminderTime => clock_time(value).is_some(),
            SettingKey::RemindedOn => value.parse::<LocalDate>().is_ok(),
            SettingKey::ReminderRequests => reminder_requests(value).is_some(),
            SettingKey::FirstRun => FirstRun::parse(value).is_some(),
        };
        if ok { Ok(()) } else { invalid("Setting.value") }
    }
}

/// `HH:MM`, 24-hour, as minutes after midnight.
pub fn clock_time(text: &str) -> Option<u32> {
    let (hours, minutes) = text.split_once(':')?;
    if hours.len() != 2 || minutes.len() != 2 {
        return None;
    }
    let hours: u32 = hours.parse().ok()?;
    let minutes: u32 = minutes.parse().ok()?;
    (hours < 24 && minutes < 60).then_some(hours * 60 + minutes)
}

/// One recorded reminder request (research R7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderRequest {
    pub on: LocalDate,
    pub time: String,
    pub scheduled: bool,
}

/// Writes requests as the `reminder_requests` value.
pub fn reminder_requests_text(requests: &[ReminderRequest]) -> String {
    serde_json::to_string(requests).unwrap_or_else(|_| "[]".to_string())
}

/// The `reminder_requests` value: a JSON list of requests.
pub fn reminder_requests(text: &str) -> Option<Vec<ReminderRequest>> {
    let list: Vec<ReminderRequest> = serde_json::from_str(text).ok()?;
    list.iter()
        .all(|r| clock_time(&r.time).is_some())
        .then_some(list)
}

/// `Schedule`: the cached, computed next check for a plan. Never the source of truth.
#[derive(Clone, Debug, PartialEq)]
pub struct Schedule {
    pub plan_id: Id,
    pub next_check_on: LocalDate,
    pub window_from: LocalDate,
    pub window_to: LocalDate,
    pub rhythm_days: f64,
    pub confidence: Confidence,
    pub reason: Explanation,
}

/// One kind of plant in the care library (`entry`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryEntry {
    pub species_id: String,
    pub accepted_name: String,
    pub light_group: LightGroup,
    pub dryness_target: DrynessTarget,
    pub first_check_min: u32,
    pub first_check_max: u32,
    pub recheck_min: u32,
    pub recheck_max: u32,
    pub min_days: u32,
    pub max_days: u32,
    pub rest: Rest,
}

impl LibraryEntry {
    /// The id of the general entry, for plants without a kind.
    pub const GENERAL: &'static str = "general";

    /// The bands are ordered and the limits hold the bands (data-model.md "entry").
    pub fn check(&self) -> Result<(), Invalid> {
        if self.first_check_min == 0 || self.first_check_min > self.first_check_max {
            return invalid("entry.first_check_min");
        }
        if self.recheck_min == 0 || self.recheck_min > self.recheck_max {
            return invalid("entry.recheck_min");
        }
        if self.min_days == 0 || self.min_days > self.max_days {
            return invalid("entry.min_days");
        }
        if self.first_check_min < self.min_days || self.first_check_max > self.max_days {
            return invalid("entry.max_days");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u8) -> Id {
        Id::from_bytes([n; 16])
    }

    #[test]
    fn names_are_trimmed_and_bounded() {
        assert_eq!(Plant::name("  Fern  "), Ok("Fern".to_string()));
        assert_eq!(
            Plant::name("   "),
            Err(Invalid {
                field: "Plant.name"
            })
        );
        assert!(Plant::name(&"a".repeat(60)).is_ok());
        assert!(Plant::name(&"a".repeat(61)).is_err());
        assert!(Place::name(&"é".repeat(40)).is_ok());
        assert_eq!(
            Place::name(&"é".repeat(41)),
            Err(Invalid {
                field: "Place.name"
            })
        );
        assert!(Person::display_name("Me").is_ok());
        assert!(Plant::name("Fern\u{0}").is_err());
    }

    #[test]
    fn stored_text_round_trips() {
        for task in Task::ALL {
            assert_eq!(Task::parse(task.as_str()), Some(*task));
        }
        for kind in EventKind::ALL {
            assert_eq!(EventKind::parse(kind.as_str()), Some(*kind));
        }
        assert_eq!(Task::RootCheck.as_str(), "root_check");
        assert_eq!(
            Confidence::parse("first_guess"),
            Some(Confidence::FirstGuess)
        );
        assert_eq!(LightGroup::parse("bright"), None);
    }

    #[test]
    fn pinned_days_are_required_exactly_when_pinned() {
        assert!(CarePlan::check_mode(Mode::Pinned, Some(1)).is_ok());
        assert!(CarePlan::check_mode(Mode::Pinned, Some(365)).is_ok());
        assert!(CarePlan::check_mode(Mode::Pinned, Some(0)).is_err());
        assert!(CarePlan::check_mode(Mode::Pinned, Some(366)).is_err());
        assert!(CarePlan::check_mode(Mode::Pinned, None).is_err());
        assert!(CarePlan::check_mode(Mode::Learned, Some(7)).is_err());
        assert!(CarePlan::check_mode(Mode::Learned, None).is_ok());
    }

    #[test]
    fn payloads_have_the_documented_json() {
        let check = Payload::Check {
            soil: Soil::StillDamp,
            symptoms: vec![Symptom::Droopy],
        };
        assert_eq!(
            check.to_json(),
            r#"{"soil":"still_damp","symptoms":["droopy"]}"#
        );
        assert_eq!(
            Payload::from_json(EventKind::Check, &check.to_json()),
            Ok(check)
        );
        let snooze = Payload::Snooze {
            until: "2027-01-02".parse().unwrap(),
        };
        assert_eq!(snooze.to_json(), r#"{"until":"2027-01-02"}"#);
        assert_eq!(Payload::Empty {}.to_json(), "{}");
        assert_eq!(Payload::Skip { reason: None }.to_json(), "{}");
        assert_eq!(
            Payload::from_json(EventKind::Done, "{}"),
            Ok(Payload::Empty {})
        );
        assert_eq!(
            Payload::from_json(EventKind::Done, r#"{"product":"liquid","strength":"half"}"#),
            Ok(Payload::Feed {
                product: Product::Liquid,
                strength: Strength::Half
            })
        );
        assert!(Payload::from_json(EventKind::Check, r#"{"soil":"wet"}"#).is_err());
        assert!(Payload::from_json(EventKind::Skip, r#"{"soil":"dry_enough"}"#).is_err());
        assert!(Payload::from_json(EventKind::Withdraw, r#"{"until":"2027-01-02"}"#).is_err());
    }

    fn event(kind: EventKind, task: Option<Task>, payload: Payload) -> Event {
        Event {
            id: id(1),
            plant_id: id(2),
            task,
            kind,
            occurred_at: 0,
            tz: "Europe/London".into(),
            person_id: id(3),
            session_id: None,
            supersedes_id: (kind == EventKind::Withdraw).then(|| id(4)),
            payload,
        }
    }

    #[test]
    fn events_follow_the_kind_rules() {
        let check = Payload::Check {
            soil: Soil::DryEnough,
            symptoms: vec![],
        };
        assert!(
            event(EventKind::Check, Some(Task::Water), check.clone())
                .check()
                .is_ok()
        );
        assert_eq!(
            event(EventKind::Check, Some(Task::Fertilise), check).check(),
            Err(Invalid {
                field: "Event.payload"
            })
        );
        let note = Payload::Note {
            text: "new leaf".into(),
            photo_id: None,
        };
        assert!(event(EventKind::Note, None, note.clone()).check().is_ok());
        assert_eq!(
            event(EventKind::Note, Some(Task::Water), note).check(),
            Err(Invalid {
                field: "Event.task"
            })
        );
        assert!(
            event(EventKind::Withdraw, None, Payload::Empty {})
                .check()
                .is_ok()
        );
        let mut stray = event(EventKind::Done, Some(Task::Water), Payload::Empty {});
        stray.supersedes_id = Some(id(9));
        assert_eq!(
            stray.check(),
            Err(Invalid {
                field: "Event.supersedes_id"
            })
        );
        let mut lost = event(EventKind::Done, Some(Task::Water), Payload::Empty {});
        lost.tz = "Nowhere".into();
        assert_eq!(lost.check(), Err(Invalid { field: "Event.tz" }));
    }

    #[test]
    fn settings_have_their_forms() {
        assert!(SettingKey::Hemisphere.check("south").is_ok());
        assert!(SettingKey::Hemisphere.check("east").is_err());
        assert!(SettingKey::ReminderTime.check("09:00").is_ok());
        assert!(SettingKey::ReminderTime.check("9:00").is_err());
        assert!(SettingKey::ReminderTime.check("24:00").is_err());
        assert!(SettingKey::RemindedOn.check("2027-01-02").is_ok());
        assert!(
            SettingKey::ReminderRequests
                .check(r#"[{"on":"2027-01-02","time":"09:00","scheduled":true}]"#)
                .is_ok()
        );
        assert!(
            SettingKey::ReminderRequests
                .check(r#"[{"on":"2027-01-02","time":"9"}]"#)
                .is_err()
        );
        assert_eq!(
            SettingKey::parse("reminder_time"),
            Some(SettingKey::ReminderTime)
        );
        assert_eq!(SettingKey::Reminders.default_value(), Some("off"));
        assert_eq!(SettingKey::Hemisphere.default_value(), None);
    }

    #[test]
    fn library_bands_must_be_ordered() {
        let mut entry = LibraryEntry {
            species_id: "general".into(),
            accepted_name: "General".into(),
            light_group: LightGroup::Medium,
            dryness_target: DrynessTarget::Half,
            first_check_min: 3,
            first_check_max: 5,
            recheck_min: 2,
            recheck_max: 3,
            min_days: 2,
            max_days: 21,
            rest: Rest::Winter,
        };
        assert!(entry.check().is_ok());
        entry.recheck_min = 4;
        assert_eq!(
            entry.check(),
            Err(Invalid {
                field: "entry.recheck_min"
            })
        );
    }
}
