//! Opening, creating and repairing the library (tasks T018).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use umbel_core::model::SettingKey;
use umbel_store::{Error, Library, Now, Opening};

const KEY: [u8; 32] = [7; 32];
const OTHER_KEY: [u8; 32] = [8; 32];

fn now() -> Now {
    Now {
        utc_ms: 1_798_600_000_000,
        tz: "Europe/London".into(),
    }
}

fn library_path(dir: &Path) -> PathBuf {
    dir.join("library.db")
}

/// Every file of the library, with its bytes.
fn files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut all: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let path = e.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, fs::read(&path).unwrap())
        })
        .collect();
    all.sort();
    all
}

fn people(library: &Library) -> (i64, i64) {
    library
        .conn()
        .query_row(
            "SELECT count(*), coalesce(sum(is_me), 0) FROM person",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap()
}

#[test]
fn creates_then_reopens_with_one_person() {
    let dir = tempfile::tempdir().unwrap();
    let path = library_path(dir.path());

    let (library, opening) = Library::open(&path, &KEY, &now()).unwrap();
    assert_eq!(opening, Opening::Created);
    let me = library.me();
    assert_eq!(people(&library), (1, 1));
    drop(library);

    let (library, opening) = Library::open(&path, &KEY, &now()).unwrap();
    assert_eq!(opening, Opening::Opened);
    assert_eq!(library.me(), me);
    assert_eq!(people(&library), (1, 1));
}

#[test]
fn the_file_is_encrypted() {
    let dir = tempfile::tempdir().unwrap();
    let path = library_path(dir.path());
    let (mut library, _) = Library::open(&path, &KEY, &now()).unwrap();
    library
        .set_setting(SettingKey::ReminderTime, "07:45", &now())
        .unwrap();
    drop(library);
    let bytes = fs::read(&path).unwrap();
    assert!(!bytes.starts_with(b"SQLite format 3"));
    let found = |needle: &[u8]| bytes.windows(needle.len()).any(|w| w == needle);
    assert!(!found(b"07:45"));
    assert!(!found(b"reminder_time"));
}

#[test]
fn a_wrong_key_is_refused_and_nothing_changes() {
    let dir = tempfile::tempdir().unwrap();
    let path = library_path(dir.path());
    drop(Library::open(&path, &KEY, &now()).unwrap());
    let before = files(dir.path());

    let err = Library::open(&path, &OTHER_KEY, &now()).unwrap_err();
    assert_eq!(err, Error::WrongKeyOrDamaged);
    assert_eq!(
        files(dir.path()),
        before,
        "a refused open never replaces the library"
    );
    let err = Library::repair(&path, &OTHER_KEY, &now()).unwrap_err();
    assert_eq!(err, Error::WrongKeyOrDamaged);
    assert_eq!(files(dir.path()), before);
}

#[test]
fn an_unencrypted_file_is_never_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let path = library_path(dir.path());
    fs::write(&path, b"").unwrap();
    let before = files(dir.path());
    assert_eq!(
        Library::open(&path, &KEY, &now()).unwrap_err(),
        Error::NotEncrypted
    );
    assert_eq!(files(dir.path()), before);
}

/// A library copied in the middle of a transaction, with its hot journal: as if the app
/// stopped mid-write. `open` reports it and changes nothing; only `repair` mends it.
#[test]
fn a_journal_that_needs_repair_is_changed_only_by_repair() {
    let work = tempfile::tempdir().unwrap();
    let source = library_path(work.path());
    let (mut library, _) = Library::open(&source, &KEY, &now()).unwrap();
    let conn = library.raw_connection();
    conn.execute_batch(
        "PRAGMA cache_size = 2;
         BEGIN;
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 2000)
         INSERT INTO person (id, display_name, is_me, hlc)
             SELECT randomblob(16), printf('%.50c', 'x'), 0, 0 FROM n;",
    )
    .unwrap();
    let journal = PathBuf::from(format!("{}-journal", source.display()));
    assert!(fs::metadata(&journal).unwrap().len() > 0, "a hot journal");

    let dir = tempfile::tempdir().unwrap();
    let path = library_path(dir.path());
    fs::copy(&source, &path).unwrap();
    fs::copy(&journal, format!("{}-journal", path.display())).unwrap();
    fs::copy(
        format!("{}.kchk", source.display()),
        format!("{}.kchk", path.display()),
    )
    .unwrap();
    conn.execute_batch("ROLLBACK;").unwrap();
    let before = files(dir.path());

    assert_eq!(
        Library::open(&path, &KEY, &now()).unwrap_err(),
        Error::NeedsRepair
    );
    assert_eq!(files(dir.path()), before, "open never repairs");

    let (library, opening) = Library::repair(&path, &KEY, &now()).unwrap();
    assert_eq!(opening, Opening::Repaired);
    assert_eq!(people(&library), (1, 1), "the unfinished write is undone");
}

const CHILD: &str = "UMBEL_STORE_CHILD_LIBRARY";

/// The child half of `a_write_is_whole_or_not_at_all`: starts a write and dies inside it.
#[test]
fn child_dies_mid_write() {
    let Ok(path) = std::env::var(CHILD) else {
        return;
    };
    let (mut library, _) = Library::open(Path::new(&path), &KEY, &now()).unwrap();
    let _: umbel_store::Result<()> = library.write(|tx| {
        tx.execute(
            "INSERT INTO setting (key, value, hlc) VALUES ('reminder_time', '06:00', 1)",
            [],
        )?;
        std::process::abort();
    });
}

#[test]
fn a_write_is_whole_or_not_at_all() {
    let dir = tempfile::tempdir().unwrap();
    let path = library_path(dir.path());
    drop(Library::open(&path, &KEY, &now()).unwrap());

    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child_dies_mid_write", "--nocapture"])
        .env(CHILD, &path)
        .status()
        .unwrap();
    assert!(!status.success(), "the child should have died mid-write");

    let (library, _) = match Library::open(&path, &KEY, &now()) {
        Err(Error::NeedsRepair) => Library::repair(&path, &KEY, &now()).unwrap(),
        other => other.unwrap(),
    };
    assert_eq!(
        library
            .setting(SettingKey::ReminderTime)
            .unwrap()
            .as_deref(),
        Some("09:00"),
        "the interrupted write left nothing behind"
    );
}

#[test]
fn running_out_of_space_saves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = library_path(dir.path());
    let (mut library, _) = Library::open(&path, &KEY, &now()).unwrap();
    library
        .raw_connection()
        .execute_batch("PRAGMA max_page_count = 1;")
        .unwrap();
    // A large but valid value: many recorded reminder requests.
    let requests: Vec<String> = (0..2_000)
        .map(|_| r#"{"on":"2027-01-02","time":"09:00","scheduled":true}"#.to_string())
        .collect();
    let value = format!("[{}]", requests.join(","));

    let err = library
        .set_setting(SettingKey::ReminderRequests, &value, &now())
        .unwrap_err();
    assert_eq!(err, Error::StorageFull);
    assert_eq!(
        library
            .setting(SettingKey::ReminderRequests)
            .unwrap()
            .as_deref(),
        Some("[]")
    );
}

/// Ids made in the same millisecond still come out in order, so the log keeps the order
/// things were written in (a check before its watering).
#[test]
fn ids_are_ordered_within_a_millisecond() {
    let dir = tempfile::tempdir().unwrap();
    let now = umbel_store::Now {
        utc_ms: 1_799_582_400_000,
        tz: "Europe/London".into(),
    };
    let (library, _) =
        umbel_store::Library::open(&dir.path().join("library.db"), &[4; 32], &now).unwrap();
    let ids: Vec<_> = (0..500).map(|_| library.new_id(&now).unwrap()).collect();
    assert!(ids.windows(2).all(|w| w[0].as_bytes() < w[1].as_bytes()));
    assert!(ids.iter().all(|id| id.unix_ms() == 1_799_582_400_000));
}
