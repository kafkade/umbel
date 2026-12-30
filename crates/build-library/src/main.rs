//! Builds `care-library.db`, the read-only care library bundled with umbel
//! (data-model.md "The care library", research R5).
//!
//! Usage: `build-library [--library DIR] [--out FILE]`. Entries are read from `library/*.yaml`;
//! validation and the entry tables are filled in by task T022. The database is written under a
//! temporary name and moved into place only when complete.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;

const SCHEMA: &str = "
CREATE TABLE meta (
    library_version INTEGER NOT NULL,
    built_on TEXT NOT NULL,
    licence TEXT NOT NULL CHECK (licence = 'CC0-1.0'),
    wfo_release TEXT
);
CREATE TABLE entry (
    species_id TEXT PRIMARY KEY,
    accepted_name TEXT NOT NULL,
    rank TEXT NOT NULL,
    light_group TEXT NOT NULL CHECK (light_group IN ('low', 'medium', 'high')),
    dryness_target TEXT NOT NULL CHECK (dryness_target IN ('top', 'half', 'full')),
    first_check_min INTEGER NOT NULL,
    first_check_max INTEGER NOT NULL,
    recheck_min INTEGER NOT NULL,
    recheck_max INTEGER NOT NULL,
    min_days INTEGER NOT NULL,
    max_days INTEGER NOT NULL,
    rest TEXT NOT NULL CHECK (rest IN ('none', 'winter')),
    humidity_note TEXT,
    temperature_min_c INTEGER,
    CHECK (first_check_min <= first_check_max),
    CHECK (recheck_min <= recheck_max),
    CHECK (min_days <= max_days)
) WITHOUT ROWID;
CREATE TABLE name (
    species_id TEXT NOT NULL REFERENCES entry (species_id),
    name TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('accepted', 'synonym', 'common', 'trade')),
    lang TEXT
);
CREATE INDEX name_lower ON name (lower(name));
CREATE TABLE toxicity (
    species_id TEXT NOT NULL REFERENCES entry (species_id),
    animal TEXT NOT NULL CHECK (animal IN ('cat', 'dog', 'human')),
    status TEXT NOT NULL CHECK (status IN ('toxic', 'non_toxic', 'unknown')),
    part TEXT,
    effects TEXT,
    serious INTEGER,
    PRIMARY KEY (species_id, animal)
) WITHOUT ROWID;
CREATE TABLE source (
    species_id TEXT NOT NULL REFERENCES entry (species_id),
    field TEXT NOT NULL,
    citation TEXT NOT NULL,
    url TEXT,
    accessed_on TEXT,
    evidence TEXT,
    reviewed_on TEXT
);
";

const LIBRARY_VERSION: i64 = 1;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("build-library: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut library = PathBuf::from("library");
    let mut out = PathBuf::from("care-library.db");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--library" => library = args.next().ok_or("--library needs a folder")?.into(),
            "--out" => out = args.next().ok_or("--out needs a file")?.into(),
            other => return Err(format!("unknown argument {other}")),
        }
    }

    let entries = entry_files(&library)?;
    build(&out, &entries)?;
    println!(
        "build-library: wrote {} from {} entries",
        out.display(),
        entries.len()
    );
    Ok(())
}

/// The `*.yaml` files in the library folder, in name order. A missing folder is an empty library.
fn entry_files(library: &Path) -> Result<Vec<PathBuf>, String> {
    if !library.exists() {
        return Ok(Vec::new());
    }
    let mut files: Vec<PathBuf> = fs::read_dir(library)
        .map_err(|e| format!("can't read {}: {e}", library.display()))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "yaml"))
        .collect();
    files.sort();
    Ok(files)
}

fn build(out: &Path, _entries: &[PathBuf]) -> Result<(), String> {
    let partial = out.with_extension("db.partial");
    let _ = fs::remove_file(&partial);
    if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .map_err(|e| format!("can't create {}: {e}", parent.display()))?;
    }

    let db = Connection::open(&partial).map_err(|e| format!("can't create the database: {e}"))?;
    db.execute_batch(SCHEMA)
        .map_err(|e| format!("can't create the tables: {e}"))?;
    db.execute(
        "INSERT INTO meta (library_version, built_on, licence) VALUES (?1, ?2, 'CC0-1.0')",
        (LIBRARY_VERSION, built_on()),
    )
    .map_err(|e| format!("can't write meta: {e}"))?;
    db.close()
        .map_err(|(_, e)| format!("can't close the database: {e}"))?;

    fs::rename(&partial, out).map_err(|e| format!("can't move the database into place: {e}"))
}

/// The build date, `YYYY-MM-DD` in UTC; `SOURCE_DATE_EPOCH` makes it reproducible.
fn built_on() -> String {
    let seconds = std::env::var("SOURCE_DATE_EPOCH")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs() as i64)
        });
    let (year, month, day) = civil_from_days(seconds.div_euclid(86_400));
    format!("{year:04}-{month:02}-{day:02}")
}

/// Days since 1970-01-01 to a proleptic Gregorian date (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_from_days() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(civil_from_days(20_819), (2027, 1, 1));
    }

    #[test]
    fn builds_an_empty_library() {
        let dir = std::env::temp_dir().join(format!("umbel-build-library-{}", std::process::id()));
        let out = dir.join("care-library.db");
        build(&out, &[]).unwrap();
        let db = Connection::open(&out).unwrap();
        let licence: String = db
            .query_row("SELECT licence FROM meta", [], |row| row.get(0))
            .unwrap();
        assert_eq!(licence, "CC0-1.0");
        let entries: i64 = db
            .query_row("SELECT count(*) FROM entry", [], |row| row.get(0))
            .unwrap();
        assert_eq!(entries, 0);
        fs::remove_dir_all(dir).unwrap();
    }
}
