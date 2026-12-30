//! What the store reports (contracts/core-api.md "Errors"). Errors name a field or a case,
//! never a value: no plant names, notes or keys.

use kafkade_store::OpenError;
use umbel_core::Invalid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("the library doesn't open: the wrong key, or damage")]
    WrongKeyOrDamaged,
    #[error("the library is damaged")]
    Damaged,
    #[error("the library needs a repair before it can be read")]
    NeedsRepair,
    #[error("the library isn't encrypted")]
    NotEncrypted,
    #[error("another app holds the library")]
    Busy,
    #[error("the library can't be written")]
    CantWrite,
    #[error("the library is from a newer umbel")]
    UnsupportedVersion,
    #[error("not found")]
    NotFound,
    #[error("invalid {0}")]
    Invalid(&'static str),
    #[error("a place with plants can't be removed")]
    PlaceNotEmpty,
    #[error("the device is out of storage")]
    StorageFull,
    #[error("internal error: {0}")]
    Internal(&'static str),
}

pub type Result<T> = std::result::Result<T, Error>;

impl From<Invalid> for Error {
    fn from(invalid: Invalid) -> Self {
        Error::Invalid(invalid.field)
    }
}

impl From<OpenError> for Error {
    fn from(error: OpenError) -> Self {
        match error {
            OpenError::ProbablyWrongKey
            | OpenError::WrongKeyOrDamaged
            | OpenError::KeyCheckNewer => Error::WrongKeyOrDamaged,
            OpenError::ProbablyDamaged => Error::Damaged,
            OpenError::NeedsRepair => Error::NeedsRepair,
            OpenError::NotEncrypted => Error::NotEncrypted,
            OpenError::Busy => Error::Busy,
            OpenError::CantWrite => Error::CantWrite,
            OpenError::NotFound => Error::NotFound,
            OpenError::File(std::io::ErrorKind::StorageFull) => Error::StorageFull,
            OpenError::Database(code) if code & 0xff == rusqlite::ffi::SQLITE_FULL => {
                Error::StorageFull
            }
            OpenError::UnsafeEngine(_) => Error::Internal("unsafe database code"),
            _ => Error::Internal("opening failed"),
        }
    }
}

impl From<kafkade_store::StoreError> for Error {
    fn from(error: kafkade_store::StoreError) -> Self {
        use kafkade_store::StoreError as S;
        match error {
            S::Ahead { .. } => Error::UnsupportedVersion,
            S::AnotherSet | S::UnmarkedNotEmpty | S::UnmarkedNumbered { .. } => Error::Damaged,
            S::ReadOnly => Error::CantWrite,
            S::StepFailed { cause, .. } | S::Database(cause) => cause.into(),
            _ => Error::Internal("migration failed"),
        }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        use rusqlite::ErrorCode;
        match error.sqlite_error_code() {
            Some(ErrorCode::DiskFull) => Error::StorageFull,
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Error::Busy,
            Some(ErrorCode::ReadOnly) => Error::CantWrite,
            Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => Error::Damaged,
            Some(ErrorCode::ConstraintViolation) => Error::Invalid("constraint"),
            _ if matches!(error, rusqlite::Error::QueryReturnedNoRows) => Error::NotFound,
            _ => Error::Internal("database"),
        }
    }
}
