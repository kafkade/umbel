//! Opening and creating the person's library through kafkade-store (research R1, R2).
//!
//! `open` creates a library only where there is none; any other result leaves the files as
//! they were. A journal that needs repair is reported, and repaired only by `repair`, when the
//! person chooses it (contracts/core-api.md "Library lifecycle").

use std::path::Path;

use kafkade_crypt::{AppId, DatabaseKey};
use kafkade_store::{KeyCheckState, OpenError, Provider, Repair};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior};
use umbel_core::model::Person;
use umbel_core::{Hlc, Id};

use crate::error::{Error, Result};
use crate::migrations::LIBRARY;

/// SQLCipher is built with vendored OpenSSL (the workspace's rusqlite feature).
const PROVIDER: Provider = Provider::OpenSsl;
const APP: &str = "umbel";
/// The local person's name until they choose one.
const ME: &str = "Me";

/// When and where something happens: the device's clock and its IANA time zone, passed in by
/// the app so every write records both.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Now {
    pub utc_ms: i64,
    pub tz: String,
}

/// An open, migrated library.
pub struct Library {
    conn: Connection,
    me: Id,
    hlc: Hlc,
    /// The last id made, so ids made in the same millisecond still come out in order.
    last_id: std::cell::Cell<u128>,
}

impl std::fmt::Debug for Library {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Library(..)")
    }
}

/// How the library was opened, for the app's logs and tests. Never its contents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opening {
    Created,
    Opened,
    Repaired,
}

impl Library {
    /// Opens the library at `path`, creating it only if there is no library there.
    pub fn open(path: &Path, key: &[u8; 32], now: &Now) -> Result<(Library, Opening)> {
        Self::open_with(path, key, now, Repair::Refuse)
    }

    /// Opens the library, repairing a journal if its key check matches the key. Only after
    /// `open` reported `NeedsRepair` and the person chose to repair.
    pub fn repair(path: &Path, key: &[u8; 32], now: &Now) -> Result<(Library, Opening)> {
        Self::open_with(path, key, now, Repair::AllowIfKeyCheckMatches)
    }

    fn open_with(
        path: &Path,
        key: &[u8; 32],
        now: &Now,
        repair: Repair,
    ) -> Result<(Library, Opening)> {
        let key = DatabaseKey::from_bytes(key);
        let app = AppId::new(APP).map_err(|_| Error::Internal("app id"))?;

        let (library, opening) = match kafkade_store::open(path, &key, &app, PROVIDER, repair) {
            Ok(opened) => {
                if opened.key_check == KeyCheckState::NeedsRepair {
                    // The database opened with this key; only the file beside it is missing or
                    // stale (creating stopped after the library was in place).
                    opened.library.repair_key_check(&key, &app)?;
                }
                let opening = if opened.repaired {
                    Opening::Repaired
                } else {
                    Opening::Opened
                };
                (opened.library, opening)
            }
            Err(OpenError::NotFound) => (
                kafkade_store::create(path, &key, &app, PROVIDER)?,
                Opening::Created,
            ),
            Err(error) => return Err(error.into()),
        };

        let mut conn = library.into_connection();
        LIBRARY.migrate(&mut conn)?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        let hlc = Hlc::from_raw(latest_hlc(&conn)?);
        let mut library = Library {
            conn,
            me: Id::from_bytes([0; 16]),
            hlc,
            last_id: std::cell::Cell::new(0),
        };
        library.me = library.ensure_me(now)?;
        Ok((library, opening))
    }

    /// The local person, created with the library and on any open that finds none.
    fn ensure_me(&mut self, now: &Now) -> Result<Id> {
        let found: Option<Vec<u8>> = self
            .conn
            .query_row("SELECT id FROM person WHERE is_me = 1", [], |row| {
                row.get(0)
            })
            .optional()?;
        if let Some(bytes) = found {
            return Id::from_slice(&bytes).ok_or(Error::Damaged);
        }
        let id = self.new_id(now)?;
        let hlc = self.tick(now);
        let name = Person::display_name(ME)?;
        self.write(|tx| {
            tx.execute(
                "INSERT INTO person (id, display_name, is_me, hlc) VALUES (?1, ?2, 1, ?3)",
                (id.as_bytes(), name, hlc.raw() as i64),
            )?;
            Ok(())
        })?;
        Ok(id)
    }

    /// The local person's id, recorded on everything they do.
    pub fn me(&self) -> Id {
        self.me
    }

    /// A new UUIDv7 for `now`, always after the last one made: the log's order is the order
    /// things were written, even within a millisecond (a check and its watering). When the
    /// random bits would sort it earlier, it's the last id plus one (RFC 9562, monotonic
    /// random).
    pub fn new_id(&self, now: &Now) -> Result<Id> {
        let mut random = [0u8; 10];
        getrandom::fill(&mut random).map_err(|_| Error::Internal("random"))?;
        let made = u128::from_be_bytes(*Id::new_v7(now.utc_ms.max(0) as u64, random).as_bytes());
        let last = self.last_id.get();
        let id = if made > last { made } else { last + 1 };
        self.last_id.set(id);
        Ok(Id::from_bytes(id.to_be_bytes()))
    }

    /// The next hybrid logical clock value.
    pub fn tick(&mut self, now: &Now) -> Hlc {
        self.hlc = self.hlc.tick(now.utc_ms.max(0) as u64);
        self.hlc
    }

    /// Runs `body` as one all-or-nothing transaction: every action is saved whole or not at
    /// all (spec "Interruption and recovery").
    pub fn write<T>(&mut self, body: impl FnOnce(&Transaction<'_>) -> Result<T>) -> Result<T> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let value = body(&tx)?;
        tx.commit()?;
        Ok(value)
    }

    /// The connection, for reads.
    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    /// The raw connection, so tests can build damaged or interrupted libraries.
    #[cfg(feature = "test-support")]
    pub fn raw_connection(&mut self) -> &mut Connection {
        &mut self.conn
    }
}

/// The highest clock value written so far, so the clock keeps moving forward across launches.
fn latest_hlc(conn: &Connection) -> Result<u64> {
    let raw: i64 = conn.query_row(
        "SELECT max(coalesce((SELECT max(hlc) FROM person), 0),
                    coalesce((SELECT max(hlc) FROM place), 0),
                    coalesce((SELECT max(hlc) FROM plant), 0),
                    coalesce((SELECT max(hlc) FROM care_plan), 0),
                    coalesce((SELECT max(hlc) FROM photo), 0),
                    coalesce((SELECT max(hlc) FROM setting), 0))",
        [],
        |row| row.get(0),
    )?;
    Ok(raw.max(0) as u64)
}
