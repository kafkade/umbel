//! umbel's storage: the person's library (encrypted, through kafkade-store) and the
//! read-only care library. Never opens the person's library without a key.

pub mod care_library;
pub mod error;
pub mod events;
#[cfg(feature = "fixtures")]
pub mod fixtures;
pub mod history;
pub mod library;
pub mod migrations;
pub mod overrides;
pub mod photos;
pub mod plans;
pub mod plants;
pub mod schedule;
pub mod settings;

pub use error::{Error, Result};
pub use library::{Library, Now, Opening};
