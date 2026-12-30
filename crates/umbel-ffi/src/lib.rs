//! The surface UmbelKit sees (contracts/core-api.md). Generated into Swift by UniFFI.

uniffi::setup_scaffolding!();

/// The version of umbel's Rust code, shown in the app's About details.
#[uniffi::export]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
