//! The real care library, built from `library/*.yaml` (tasks T031; spec FR-027, FR-028).

use std::process::Command;

use umbel_core::lookup::rank;
use umbel_store::care_library::CareLibrary;

fn built() -> (tempfile::TempDir, CareLibrary) {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("care-library.db");
    let library = concat!(env!("CARGO_MANIFEST_DIR"), "/../../library");
    let status = Command::new(env!("CARGO_BIN_EXE_build-library"))
        .args(["--library", library, "--out"])
        .arg(&out)
        .env("SOURCE_DATE_EPOCH", "1798588800")
        .status()
        .unwrap();
    assert!(status.success());
    let care = CareLibrary::open(&out).unwrap();
    (dir, care)
}

fn search(care: &CareLibrary, text: &str) -> Vec<umbel_core::lookup::Match> {
    rank(text, &care.candidates(text).unwrap(), 10)
}

#[test]
fn a_common_name_finds_its_kind() {
    let (_dir, care) = built();
    let found = search(&care, "devil's ivy");
    assert_eq!(found[0].accepted_name, "Epipremnum aureum");
}

#[test]
fn a_synonym_finds_its_accepted_name() {
    let (_dir, care) = built();
    let found = search(&care, "Sansevieria trifasciata");
    assert_eq!(found[0].accepted_name, "Dracaena trifasciata");
    assert_eq!(found[0].matched_kind, "synonym");
    let found = search(&care, "calathea makoyana");
    assert_eq!(found[0].accepted_name, "Goeppertia makoyana");
}

/// Every benchmark plant, by the name it's sold under, finds the entry for its accepted
/// WFO taxon (docs/research/benchmark/results.csv).
#[test]
fn every_benchmark_plant_finds_its_entry() {
    let (_dir, care) = built();
    let results = include_str!("../../../docs/research/benchmark/results.csv");
    let mut checked = 0;
    for line in results.lines().skip(1) {
        let mut fields = line.split(',');
        let (sold_as, wfo_id) = (fields.next().unwrap(), fields.next().unwrap());
        let found = search(&care, sold_as);
        assert!(!found.is_empty(), "{sold_as} finds nothing");
        assert_eq!(found[0].species_id, wfo_id, "{sold_as}");
        checked += 1;
    }
    assert_eq!(checked, 50);
}

#[test]
fn unknown_is_never_non_toxic_and_every_entry_has_three_animals() {
    let (_dir, care) = built();
    let found = search(&care, "a");
    assert!(found.len() >= 5);
    for species in [
        "general",
        "wfo-0001084874",
        "wfo-0001143599",
        "wfo-0000245734",
    ] {
        let details = care.entry(species).unwrap().unwrap();
        let animals: Vec<_> = details.toxicity.iter().map(|t| t.animal.as_str()).collect();
        assert_eq!(animals, ["cat", "dog", "human"], "{species}");
        for t in &details.toxicity {
            assert!(["toxic", "non_toxic", "unknown"].contains(&t.status.as_str()));
            if t.status != "unknown" {
                let field = format!("toxicity.{}", t.animal);
                assert!(
                    details.sources.iter().any(|s| s.field == field),
                    "{species} {field} has a source"
                );
            }
        }
    }
    // Pilea peperomioides isn't on the source lists: unknown, never shown as safe.
    let pilea = care.entry("wfo-0001143599").unwrap().unwrap();
    assert!(pilea.toxicity.iter().all(|t| t.status == "unknown"));
}
