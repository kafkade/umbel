//! `UmbelError` (contracts/core-api.md "Errors"). No error carries plant names, notes or keys.

use std::panic::{AssertUnwindSafe, catch_unwind};

use umbel_store::Error;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, uniffi::Error)]
pub enum UmbelError {
    #[error("wrong key or damaged")]
    WrongKeyOrDamaged,
    #[error("damaged")]
    Damaged,
    #[error("needs repair")]
    NeedsRepair,
    #[error("not encrypted")]
    NotEncrypted,
    #[error("busy")]
    Busy,
    #[error("can't write")]
    CantWrite,
    #[error("unsupported version")]
    UnsupportedVersion,
    #[error("not found")]
    NotFound,
    #[error("invalid {field}")]
    Invalid { field: String },
    #[error("place not empty")]
    PlaceNotEmpty,
    #[error("storage full")]
    StorageFull,
    #[error("internal: {what}")]
    Internal { what: String },
}

impl From<Error> for UmbelError {
    fn from(error: Error) -> Self {
        match error {
            Error::WrongKeyOrDamaged => UmbelError::WrongKeyOrDamaged,
            Error::Damaged => UmbelError::Damaged,
            Error::NeedsRepair => UmbelError::NeedsRepair,
            Error::NotEncrypted => UmbelError::NotEncrypted,
            Error::Busy => UmbelError::Busy,
            Error::CantWrite => UmbelError::CantWrite,
            Error::UnsupportedVersion => UmbelError::UnsupportedVersion,
            Error::NotFound => UmbelError::NotFound,
            Error::Invalid(field) => UmbelError::Invalid {
                field: field.to_string(),
            },
            Error::PlaceNotEmpty => UmbelError::PlaceNotEmpty,
            Error::StorageFull => UmbelError::StorageFull,
            Error::Internal(what) => UmbelError::Internal {
                what: what.to_string(),
            },
        }
    }
}

impl From<umbel_core::Invalid> for UmbelError {
    fn from(invalid: umbel_core::Invalid) -> Self {
        UmbelError::Invalid {
            field: invalid.field.to_string(),
        }
    }
}

pub(crate) fn invalid(field: &str) -> UmbelError {
    UmbelError::Invalid {
        field: field.to_string(),
    }
}

/// Runs `body`, turning a panic into `UmbelError::Internal` (research R3).
pub(crate) fn guard<T>(body: impl FnOnce() -> Result<T, UmbelError>) -> Result<T, UmbelError> {
    catch_unwind(AssertUnwindSafe(body)).unwrap_or_else(|_| {
        Err(UmbelError::Internal {
            what: "panic".to_string(),
        })
    })
}
