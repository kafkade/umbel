//! The bundled care library, `care-library.db`: public, read-only, replaced whole by an app
//! update (data-model.md "The care library", research R5). Never holds anything personal.

use std::path::Path;

use rusqlite::{Connection, OpenFlags, OptionalExtension};
use umbel_core::lookup::Candidate;
use umbel_core::model::{DrynessTarget, LibraryEntry, LightGroup, Rest};

use crate::error::{Error, Result};

/// The care library's tables, written by `build-library` and read here.
pub const SCHEMA: &str = include_str!("care_library.sql");

/// One animal's toxicity note (data-model.md "toxicity").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toxicity {
    pub animal: String,
    pub status: String,
    pub part: Option<String>,
    pub effects: Option<String>,
    pub serious: bool,
}

/// Where a value came from (data-model.md "source").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub field: String,
    pub citation: String,
    pub url: Option<String>,
    pub accessed_on: Option<String>,
    pub evidence: Option<String>,
    pub reviewed_on: Option<String>,
}

/// An entry with everything shown on a plant's care details.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryDetails {
    pub entry: LibraryEntry,
    pub common_names: Vec<String>,
    pub humidity_note: Option<String>,
    pub temperature_min_c: Option<i64>,
    pub toxicity: Vec<Toxicity>,
    pub sources: Vec<Source>,
}

/// The open care library.
pub struct CareLibrary {
    conn: Connection,
}

impl CareLibrary {
    /// Opens `care-library.db` read-only.
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|_| Error::Internal("care library"))?;
        let licence: String = conn
            .query_row("SELECT licence FROM meta", [], |row| row.get(0))
            .map_err(|_| Error::Internal("care library"))?;
        if licence != "CC0-1.0" {
            return Err(Error::Internal("care library"));
        }
        Ok(Self { conn })
    }

    /// The library's version, from `meta`.
    pub fn version(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("SELECT library_version FROM meta", [], |row| row.get(0))?)
    }

    /// Every name containing `text`, ignoring case, with its entry's accepted name: the
    /// candidates `umbel_core::lookup::rank` orders.
    pub fn candidates(&self, text: &str) -> Result<Vec<Candidate>> {
        let needle = umbel_core::lookup::normalise(text);
        if needle.is_empty() {
            return Ok(Vec::new());
        }
        let pattern = format!(
            "%{}%",
            needle
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        );
        let mut statement = self.conn.prepare_cached(
            "SELECT n.species_id, n.name, n.kind, e.accepted_name
             FROM name n JOIN entry e USING (species_id)
             WHERE lower(n.name) LIKE ?1 ESCAPE '\\'",
        )?;
        let rows = statement.query_map([pattern], |row| {
            Ok(Candidate {
                species_id: row.get(0)?,
                name: row.get(1)?,
                kind: row.get(2)?,
                accepted_name: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// The entry for `species_id`, with its names, toxicity and sources.
    pub fn entry(&self, species_id: &str) -> Result<Option<EntryDetails>> {
        type Raw = (
            String,
            String,
            String,
            String,
            [u32; 6],
            String,
            Option<String>,
            Option<i64>,
        );
        let raw: Option<Raw> = self
            .conn
            .query_row(
                "SELECT species_id, accepted_name, light_group, dryness_target,
                        first_check_min, first_check_max, recheck_min, recheck_max,
                        min_days, max_days, rest, humidity_note, temperature_min_c
                 FROM entry WHERE species_id = ?1",
                [species_id],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        [
                            row.get(4)?,
                            row.get(5)?,
                            row.get(6)?,
                            row.get(7)?,
                            row.get(8)?,
                            row.get(9)?,
                        ],
                        row.get(10)?,
                        row.get(11)?,
                        row.get(12)?,
                    ))
                },
            )
            .optional()?;
        let Some((id, accepted_name, light, dryness, days, rest, humidity_note, temperature_min_c)) =
            raw
        else {
            return Ok(None);
        };
        let broken = || Error::Internal("care library");
        let entry = LibraryEntry {
            species_id: id,
            accepted_name,
            light_group: LightGroup::parse(&light).ok_or_else(broken)?,
            dryness_target: DrynessTarget::parse(&dryness).ok_or_else(broken)?,
            first_check_min: days[0],
            first_check_max: days[1],
            recheck_min: days[2],
            recheck_max: days[3],
            min_days: days[4],
            max_days: days[5],
            rest: Rest::parse(&rest).ok_or_else(broken)?,
        };
        entry.check().map_err(|_| broken())?;

        let common_names = self.strings(
            "SELECT name FROM name WHERE species_id = ?1 AND kind = 'common' ORDER BY name",
            species_id,
        )?;
        let mut statement = self.conn.prepare_cached(
            "SELECT animal, status, part, effects, coalesce(serious, 0)
             FROM toxicity WHERE species_id = ?1 ORDER BY animal",
        )?;
        let toxicity = statement
            .query_map([species_id], |row| {
                Ok(Toxicity {
                    animal: row.get(0)?,
                    status: row.get(1)?,
                    part: row.get(2)?,
                    effects: row.get(3)?,
                    serious: row.get::<_, i64>(4)? != 0,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        let mut statement = self.conn.prepare_cached(
            "SELECT field, citation, url, accessed_on, evidence, reviewed_on
             FROM source WHERE species_id = ?1 ORDER BY field, citation",
        )?;
        let sources = statement
            .query_map([species_id], |row| {
                Ok(Source {
                    field: row.get(0)?,
                    citation: row.get(1)?,
                    url: row.get(2)?,
                    accessed_on: row.get(3)?,
                    evidence: row.get(4)?,
                    reviewed_on: row.get(5)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;

        Ok(Some(EntryDetails {
            entry,
            common_names,
            humidity_note,
            temperature_min_c,
            toxicity,
            sources,
        }))
    }

    fn strings(&self, sql: &str, species_id: &str) -> Result<Vec<String>> {
        let mut statement = self.conn.prepare_cached(sql)?;
        let rows = statement.query_map([species_id], |row| row.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}
