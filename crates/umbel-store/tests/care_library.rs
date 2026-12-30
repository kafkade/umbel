//! Reading the bundled care library (tasks T020; US1's tests in T031 add more).

use rusqlite::Connection;
use umbel_store::care_library::{CareLibrary, SCHEMA};

fn library(dir: &tempfile::TempDir) -> CareLibrary {
    let path = dir.path().join("care-library.db");
    let db = Connection::open(&path).unwrap();
    db.execute_batch(SCHEMA).unwrap();
    db.execute_batch(
        "INSERT INTO meta VALUES (1, '2027-01-01', 'CC0-1.0', NULL);
         INSERT INTO entry VALUES ('wfo-0000000001', 'Epipremnum aureum', 'species', 'medium',
             'top', 3, 5, 2, 3, 2, 14, 'none', NULL, NULL);
         INSERT INTO name VALUES ('wfo-0000000001', 'Epipremnum aureum', 'accepted', NULL),
             ('wfo-0000000001', 'Devil''s ivy', 'common', 'en'),
             ('wfo-0000000001', '100% pothos', 'trade', 'en');
         INSERT INTO toxicity VALUES ('wfo-0000000001', 'cat', 'toxic', 'leaves', 'drooling', 0);",
    )
    .unwrap();
    drop(db);
    CareLibrary::open(&path).unwrap()
}

#[test]
fn names_are_found_ignoring_case() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(&dir);
    let found = library.candidates("DEVIL’S").unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].accepted_name, "Epipremnum aureum");
    assert_eq!(found[0].kind, "common");
    assert!(library.candidates("   ").unwrap().is_empty());
}

#[test]
fn wildcards_in_the_text_are_literal() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(&dir);
    assert_eq!(library.candidates("100%").unwrap().len(), 1);
    assert!(library.candidates("%").unwrap().len() == 1);
    assert!(library.candidates("_").unwrap().is_empty());
}

#[test]
fn an_entry_comes_with_its_names_and_toxicity() {
    let dir = tempfile::tempdir().unwrap();
    let library = library(&dir);
    let details = library.entry("wfo-0000000001").unwrap().unwrap();
    assert_eq!(details.common_names, ["Devil's ivy"]);
    assert_eq!(details.toxicity[0].status, "toxic");
    assert_eq!(library.entry("general").unwrap(), None);
    assert_eq!(library.version().unwrap(), 1);
}

#[test]
fn a_database_without_the_cc0_licence_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("other.db");
    let db = Connection::open(&path).unwrap();
    db.execute_batch("CREATE TABLE meta (licence TEXT); INSERT INTO meta VALUES ('proprietary');")
        .unwrap();
    drop(db);
    assert!(CareLibrary::open(&path).is_err());
}
