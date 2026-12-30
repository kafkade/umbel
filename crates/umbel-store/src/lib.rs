//! umbel's storage: the person's library (encrypted, through kafkade-store) and the
//! read-only care library. Never opens the person's library without a key.

pub mod error;
pub mod library;
pub mod migrations;
pub mod settings;

pub use error::{Error, Result};
pub use library::{Library, Now, Opening};
