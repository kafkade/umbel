//! One `library/*.yaml` file and its checks (data-model.md "The care library").
//!
//! Every care value names at least one source; toxicity is given for cats, dogs and people,
//! and a status other than `unknown` names its source; bands are ordered and inside the
//! limits; ids are accepted World Flora Online ids, except the one `general` entry.

use std::collections::BTreeMap;

use serde::Deserialize;
use umbel_core::model::{DrynessTarget, LibraryEntry, LightGroup, Rest};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryFile {
    pub species_id: String,
    pub accepted_name: String,
    pub rank: String,
    pub light_group: LightGroup,
    pub dryness_target: DrynessTarget,
    /// Days to the first check after watering: `[min, max]`.
    pub first_check: [u32; 2],
    /// Days to the next check after "still damp": `[min, max]`.
    pub recheck: [u32; 2],
    /// The learned rhythm's limits in days: `[min, max]`.
    pub limits: [u32; 2],
    pub rest: Rest,
    #[serde(default)]
    pub humidity_note: Option<String>,
    #[serde(default)]
    pub temperature_min_c: Option<i64>,
    #[serde(default)]
    pub names: Vec<Name>,
    pub toxicity: BTreeMap<String, ToxicityNote>,
    /// Sources by field: `light_group`, `dryness_target`, `first_check`, `recheck`,
    /// `limits`, `rest`, `humidity_note`, `temperature_min_c`, `names`, `toxicity.cat` …
    pub sources: BTreeMap<String, Vec<SourceNote>>,
    /// When the maintainer reviewed this entry; `null` until then.
    #[serde(default)]
    pub reviewed_on: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Name {
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub lang: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToxicityNote {
    pub status: String,
    #[serde(default)]
    pub part: Option<String>,
    #[serde(default)]
    pub effects: Option<String>,
    #[serde(default)]
    pub serious: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceNote {
    pub citation: String,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub accessed_on: Option<String>,
    pub evidence: String,
}

const ANIMALS: [&str; 3] = ["cat", "dog", "human"];
const EVIDENCE: [&str; 4] = ["strong", "consensus", "moderate", "heuristic"];
const NAME_KINDS: [&str; 4] = ["accepted", "synonym", "common", "trade"];

impl EntryFile {
    pub fn parse(text: &str) -> Result<Self, String> {
        serde_saphyr::from_str(text).map_err(|e| e.to_string())
    }

    pub fn is_general(&self) -> bool {
        self.species_id == LibraryEntry::GENERAL
    }

    pub fn entry(&self) -> LibraryEntry {
        LibraryEntry {
            species_id: self.species_id.clone(),
            accepted_name: self.accepted_name.clone(),
            light_group: self.light_group,
            dryness_target: self.dryness_target,
            first_check_min: self.first_check[0],
            first_check_max: self.first_check[1],
            recheck_min: self.recheck[0],
            recheck_max: self.recheck[1],
            min_days: self.limits[0],
            max_days: self.limits[1],
            rest: self.rest,
        }
    }

    /// Every rule an entry must meet; the messages name the entry and the field.
    pub fn check(&self) -> Result<(), String> {
        let fail = |what: String| Err(format!("{}: {what}", self.species_id));

        if !self.is_general() && !is_wfo_id(&self.species_id) {
            return fail("species_id must be a World Flora Online id (wfo-0000000000)".into());
        }
        if self.accepted_name.trim().is_empty() || self.rank.trim().is_empty() {
            return fail("accepted_name and rank are required".into());
        }
        if let Err(invalid) = self.entry().check() {
            return fail(format!("{} is out of order", invalid.field));
        }

        let mut needs_source = vec![
            "light_group",
            "dryness_target",
            "first_check",
            "recheck",
            "limits",
            "rest",
        ];
        if self.humidity_note.is_some() {
            needs_source.push("humidity_note");
        }
        if self.temperature_min_c.is_some() {
            needs_source.push("temperature_min_c");
        }

        if self.is_general() {
            if !self.names.is_empty() {
                return fail("the general entry has no names".into());
            }
        } else {
            needs_source.push("names");
            let accepted: Vec<_> = self.names.iter().filter(|n| n.kind == "accepted").collect();
            if accepted.len() != 1 || accepted[0].name != self.accepted_name {
                return fail(
                    "names needs exactly one accepted name, equal to accepted_name".into(),
                );
            }
        }
        for name in &self.names {
            if !NAME_KINDS.contains(&name.kind.as_str()) || name.name.trim().is_empty() {
                return fail(format!("name {:?} has no valid kind", name.name));
            }
        }

        for animal in ANIMALS {
            let Some(note) = self.toxicity.get(animal) else {
                return fail(format!("toxicity.{animal} is missing"));
            };
            match note.status.as_str() {
                "unknown" => {}
                "toxic" | "non_toxic" => needs_source.push(match animal {
                    "cat" => "toxicity.cat",
                    "dog" => "toxicity.dog",
                    _ => "toxicity.human",
                }),
                other => return fail(format!("toxicity.{animal} status {other:?}")),
            }
        }
        if let Some(extra) = self
            .toxicity
            .keys()
            .find(|k| !ANIMALS.contains(&k.as_str()))
        {
            return fail(format!("toxicity.{extra} isn't cat, dog or human"));
        }

        for field in needs_source {
            if self.sources.get(field).is_none_or(Vec::is_empty) {
                return fail(format!("{field} has no source"));
            }
        }
        for (field, notes) in &self.sources {
            for note in notes {
                if note.citation.trim().is_empty() {
                    return fail(format!("a source for {field} has no citation"));
                }
                if !EVIDENCE.contains(&note.evidence.as_str()) {
                    return fail(format!(
                        "a source for {field} has evidence {:?}",
                        note.evidence
                    ));
                }
            }
        }
        Ok(())
    }
}

/// `wfo-` and ten digits.
fn is_wfo_id(id: &str) -> bool {
    id.strip_prefix("wfo-")
        .is_some_and(|digits| digits.len() == 10 && digits.bytes().all(|b| b.is_ascii_digit()))
}
