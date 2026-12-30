//! Finding a plant's kind in the care library, and the care values in use for a plant
//! (spec FR-027, FR-029). The store fetches candidate names; this orders them. Pure.

use serde::Serialize;

use crate::model::{DrynessTarget, LibraryEntry, LightGroup};

/// A name from the care library that contains the searched text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub species_id: String,
    /// The name that matched, as written in the library.
    pub name: String,
    /// `accepted`, `synonym`, `common` or `trade` (data-model.md name.kind).
    pub kind: String,
    pub accepted_name: String,
}

/// One kind of plant offered for the searched text: its accepted name and the name that
/// matched. A synonym or trade name always shows the accepted name beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    pub species_id: String,
    pub accepted_name: String,
    pub matched_name: String,
    pub matched_kind: String,
}

/// Lower case, typographic apostrophes as plain ones, single spaces: how names are compared.
pub fn normalise(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\u{2019}' | '\u{2018}' | '`' => '\'',
            c => c,
        })
        .collect::<String>()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn closeness(name: &str, needle: &str) -> Option<u8> {
    let name = normalise(name);
    if name == needle {
        Some(0)
    } else if name.starts_with(needle) {
        Some(1)
    } else if name.split(' ').any(|word| word.starts_with(needle)) {
        Some(2)
    } else if name.contains(needle) {
        Some(3)
    } else {
        None
    }
}

fn kind_order(kind: &str) -> u8 {
    match kind {
        "accepted" => 0,
        "common" => 1,
        "synonym" => 2,
        "trade" => 3,
        _ => 4,
    }
}

/// Orders `candidates` for `text`: one match per kind of plant, by its closest name (exact,
/// then starting with the text, then a word starting with it, then containing it), then by
/// the kind of name, then alphabetically. Every kind that matches is offered; the person
/// chooses, umbel never picks silently between them.
pub fn rank(text: &str, candidates: &[Candidate], limit: usize) -> Vec<Match> {
    let needle = normalise(text);
    if needle.is_empty() {
        return Vec::new();
    }
    let mut best: Vec<((u8, u8, String), &Candidate)> = Vec::new();
    for candidate in candidates {
        let Some(close) = closeness(&candidate.name, &needle) else {
            continue;
        };
        let key = (
            close,
            kind_order(&candidate.kind),
            normalise(&candidate.name),
        );
        match best
            .iter_mut()
            .find(|(_, c)| c.species_id == candidate.species_id)
        {
            Some(slot) if key < slot.0 => *slot = (key, candidate),
            Some(_) => {}
            None => best.push((key, candidate)),
        }
    }
    best.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.species_id.cmp(&b.1.species_id)));
    best.into_iter()
        .take(limit)
        .map(|(_, c)| Match {
            species_id: c.species_id.clone(),
            accepted_name: c.accepted_name.clone(),
            matched_name: c.name.clone(),
            matched_kind: c.kind.clone(),
        })
        .collect()
}

/// Whose value is in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Origin {
    /// The person's own value for this plant (data-model.md Plant.light_group,
    /// CarePlan.dryness_target, CarePlan.pinned_days).
    Yours,
    /// The care library's, for the plant's kind or the general entry.
    Library,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Value<T> {
    pub value: T,
    pub origin: Origin,
}

fn choose<T>(yours: Option<T>, library: T) -> Value<T> {
    match yours {
        Some(value) => Value {
            value,
            origin: Origin::Yours,
        },
        None => Value {
            value: library,
            origin: Origin::Library,
        },
    }
}

/// The care values in use for a plant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CareValues {
    pub light_group: Value<LightGroup>,
    pub dryness_target: Value<DrynessTarget>,
    /// The watering plan's pinned interval, when the person pinned one.
    pub pinned_days: Option<Value<u32>>,
}

/// The person's own values win over the library's; an updated library never changes
/// them, because they live in the person's library (spec FR-029, ADR 0002 D-09).
pub fn care_values(
    entry: &LibraryEntry,
    light_group: Option<LightGroup>,
    dryness_target: Option<DrynessTarget>,
    pinned_days: Option<u32>,
) -> CareValues {
    CareValues {
        light_group: choose(light_group, entry.light_group),
        dryness_target: choose(dryness_target, entry.dryness_target),
        pinned_days: pinned_days.map(|days| Value {
            value: days,
            origin: Origin::Yours,
        }),
    }
}
