//! Builds `care-library.db`, the read-only care library bundled with umbel
//! (data-model.md "The care library", research R5).
//!
//! Usage: `build-library [--library DIR] [--out FILE]`. Reads and checks every
//! `library/*.yaml` (see `entry.rs`), then writes the database under a temporary name and moves
//! it into place only when complete. The `general` entry is required.

mod entry;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use entry::EntryFile;
use rusqlite::{Connection, params};
use umbel_store::care_library::SCHEMA;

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

    let files = entry_files(&library)?;
    let count = build(&out, &files)?;
    println!(
        "build-library: wrote {} from {count} entries",
        out.display()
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

/// Reads and checks every entry file; the first problem stops the build.
fn read_entries(files: &[PathBuf]) -> Result<Vec<EntryFile>, String> {
    let mut entries = Vec::new();
    for file in files {
        let text =
            fs::read_to_string(file).map_err(|e| format!("can't read {}: {e}", file.display()))?;
        let entry = EntryFile::parse(&text).map_err(|e| format!("{}: {e}", file.display()))?;
        entry.check()?;
        if entries
            .iter()
            .any(|e: &EntryFile| e.species_id == entry.species_id)
        {
            return Err(format!("{}: two entries for one species", entry.species_id));
        }
        entries.push(entry);
    }
    if !entries.iter().any(EntryFile::is_general) {
        return Err("the general entry (library/general.yaml) is missing".into());
    }
    Ok(entries)
}

fn build(out: &Path, files: &[PathBuf]) -> Result<usize, String> {
    let entries = read_entries(files)?;
    let partial = out.with_extension("db.partial");
    let _ = fs::remove_file(&partial);
    if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .map_err(|e| format!("can't create {}: {e}", parent.display()))?;
    }

    let mut db =
        Connection::open(&partial).map_err(|e| format!("can't create the database: {e}"))?;
    db.execute_batch(SCHEMA)
        .map_err(|e| format!("can't create the tables: {e}"))?;
    let tx = db.transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO meta (library_version, built_on, licence) VALUES (?1, ?2, 'CC0-1.0')",
        (LIBRARY_VERSION, built_on()),
    )
    .map_err(|e| format!("can't write meta: {e}"))?;
    for entry in &entries {
        write_entry(&tx, entry).map_err(|e| format!("{}: {e}", entry.species_id))?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    db.close()
        .map_err(|(_, e)| format!("can't close the database: {e}"))?;

    fs::rename(&partial, out).map_err(|e| format!("can't move the database into place: {e}"))?;
    Ok(entries.len())
}

fn write_entry(tx: &rusqlite::Transaction<'_>, e: &EntryFile) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO entry (species_id, accepted_name, rank, light_group, dryness_target,
             first_check_min, first_check_max, recheck_min, recheck_max, min_days, max_days,
             rest, humidity_note, temperature_min_c)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            e.species_id,
            e.accepted_name,
            e.rank,
            e.light_group.as_str(),
            e.dryness_target.as_str(),
            e.first_check[0],
            e.first_check[1],
            e.recheck[0],
            e.recheck[1],
            e.limits[0],
            e.limits[1],
            e.rest.as_str(),
            e.humidity_note,
            e.temperature_min_c,
        ],
    )?;
    for name in &e.names {
        tx.execute(
            "INSERT INTO name (species_id, name, kind, lang) VALUES (?1, ?2, ?3, ?4)",
            params![e.species_id, name.name, name.kind, name.lang],
        )?;
    }
    for (animal, note) in &e.toxicity {
        tx.execute(
            "INSERT INTO toxicity (species_id, animal, status, part, effects, serious)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                e.species_id,
                animal,
                note.status,
                note.part,
                note.effects,
                note.serious
            ],
        )?;
    }
    for (field, notes) in &e.sources {
        for note in notes {
            tx.execute(
                "INSERT INTO source (species_id, field, citation, url, accessed_on, evidence, reviewed_on)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    e.species_id,
                    field,
                    note.citation,
                    note.url,
                    note.accessed_on,
                    note.evidence,
                    e.reviewed_on,
                ],
            )?;
        }
    }
    Ok(())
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

    const GENERAL: &str = include_str!("../../../library/general.yaml");

    fn write(dir: &Path, name: &str, text: &str) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, text).unwrap();
        path
    }

    #[test]
    fn builds_the_general_entry() {
        let dir = tempfile::tempdir().unwrap();
        let general = write(dir.path(), "general.yaml", GENERAL);
        let out = dir.path().join("care-library.db");
        assert_eq!(build(&out, &[general]), Ok(1));

        let library = umbel_store::care_library::CareLibrary::open(&out).unwrap();
        let details = library.entry("general").unwrap().unwrap();
        assert_eq!(details.toxicity.len(), 3);
        assert!(details.toxicity.iter().all(|t| t.status == "unknown"));
        assert!(!details.sources.is_empty());
        assert!(library.entry("wfo-0000000000").unwrap().is_none());
    }

    #[test]
    fn the_general_entry_is_required() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("care-library.db");
        let err = build(&out, &[]).unwrap_err();
        assert!(err.contains("general entry"), "{err}");
        assert!(!out.exists());
    }

    fn broken(change: impl Fn(&str) -> String) -> String {
        let dir = tempfile::tempdir().unwrap();
        let file = write(dir.path(), "general.yaml", &change(GENERAL));
        build(&dir.path().join("out.db"), &[file]).unwrap_err()
    }

    #[test]
    fn broken_entries_are_refused() {
        let unsourced = broken(|t| {
            let start = t.find("  rest:\n").unwrap();
            let end = start + t[start..].find("\n  limits:").unwrap();
            format!("{}{}", &t[..start], &t[end + 1..])
        });
        assert!(unsourced.contains("rest has no source"), "{unsourced}");

        let no_cat = broken(|t| t.replace("  cat:\n    status: unknown\n", ""));
        assert!(no_cat.contains("toxicity.cat is missing"), "{no_cat}");

        let unordered = broken(|t| t.replace("recheck: [2, 3]", "recheck: [4, 3]"));
        assert!(unordered.contains("entry.recheck_min"), "{unordered}");

        let unknown_field = broken(|t| format!("{t}\ncolour: green\n"));
        assert!(unknown_field.contains("colour"), "{unknown_field}");

        let not_wfo = broken(|t| t.replace("species_id: general", "species_id: pothos"));
        assert!(not_wfo.contains("World Flora Online"), "{not_wfo}");
    }
}
