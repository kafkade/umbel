//! Library matching and the values in use (tasks T021).

use umbel_core::lookup::{Candidate, Origin, care_values, normalise, rank};
use umbel_core::model::{DrynessTarget, LibraryEntry, LightGroup, Rest};

fn name(species: &str, name: &str, kind: &str, accepted: &str) -> Candidate {
    Candidate {
        species_id: species.into(),
        name: name.into(),
        kind: kind.into(),
        accepted_name: accepted.into(),
    }
}

fn library() -> Vec<Candidate> {
    vec![
        name(
            "wfo-1",
            "Epipremnum aureum",
            "accepted",
            "Epipremnum aureum",
        ),
        name("wfo-1", "Devil's ivy", "common", "Epipremnum aureum"),
        name("wfo-1", "Golden pothos", "common", "Epipremnum aureum"),
        name("wfo-1", "Scindapsus aureus", "synonym", "Epipremnum aureum"),
        name("wfo-2", "Hedera helix", "accepted", "Hedera helix"),
        name("wfo-2", "English ivy", "common", "Hedera helix"),
        name(
            "wfo-3",
            "Scindapsus pictus",
            "accepted",
            "Scindapsus pictus",
        ),
        name("wfo-3", "Satin pothos", "common", "Scindapsus pictus"),
    ]
}

#[test]
fn a_common_name_finds_its_kind() {
    let found = rank("devil’s  IVY", &library(), 10);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].accepted_name, "Epipremnum aureum");
    assert_eq!(found[0].matched_name, "Devil's ivy");
}

#[test]
fn a_synonym_shows_its_accepted_name() {
    let found = rank("scindapsus aureus", &library(), 10);
    assert_eq!(found[0].species_id, "wfo-1");
    assert_eq!(found[0].accepted_name, "Epipremnum aureum");
    assert_eq!(found[0].matched_kind, "synonym");
}

#[test]
fn several_kinds_are_all_offered_closest_first() {
    let found = rank("ivy", &library(), 10);
    let ids: Vec<_> = found.iter().map(|m| m.species_id.as_str()).collect();
    assert_eq!(
        ids,
        ["wfo-1", "wfo-2"],
        "both ivies, never one picked silently"
    );

    let found = rank("pothos", &library(), 10);
    assert_eq!(found.len(), 2);
    let found = rank("scindapsus", &library(), 10);
    assert_eq!(
        found[0].species_id, "wfo-3",
        "an accepted name before a synonym"
    );
    assert_eq!(found.len(), 2);
    assert_eq!(rank("ivy", &library(), 1).len(), 1);
}

#[test]
fn nothing_for_blank_or_unknown_text() {
    assert!(rank("  ", &library(), 10).is_empty());
    assert!(rank("cactus", &library(), 10).is_empty());
    assert_eq!(normalise("  Devil’s   Ivy "), "devil's ivy");
}

#[test]
fn your_values_win_over_the_library() {
    let entry = LibraryEntry {
        species_id: "wfo-1".into(),
        accepted_name: "Epipremnum aureum".into(),
        light_group: LightGroup::Medium,
        dryness_target: DrynessTarget::Top,
        first_check_min: 3,
        first_check_max: 5,
        recheck_min: 2,
        recheck_max: 3,
        min_days: 2,
        max_days: 14,
        rest: Rest::None,
    };
    let library_only = care_values(&entry, None, None, None);
    assert_eq!(library_only.light_group.value, LightGroup::Medium);
    assert_eq!(library_only.light_group.origin, Origin::Library);
    assert_eq!(library_only.pinned_days, None);

    let yours = care_values(
        &entry,
        Some(LightGroup::Low),
        Some(DrynessTarget::Half),
        Some(10),
    );
    assert_eq!(yours.light_group.value, LightGroup::Low);
    assert_eq!(yours.light_group.origin, Origin::Yours);
    assert_eq!(yours.dryness_target.value, DrynessTarget::Half);
    assert_eq!(yours.pinned_days.unwrap().value, 10);
}
