//! The person's library's migrations, applied by kafkade-store's runner. The runner marks the
//! file with this set's name in `application_id` and keeps the last step in `user_version`.

use kafkade_store::{Migration, MigrationSet};

static STEPS: &[Migration] = &[Migration {
    step: 1,
    name: "library",
    sql: include_str!("../migrations/0001_library.sql"),
}];

/// Never renamed: the name marks every umbel library.
pub static LIBRARY: MigrationSet = MigrationSet::new("umbel-library", STEPS);

#[cfg(test)]
mod tests {
    use super::*;

    /// Released steps never change. Update a fingerprint only for a step not yet released.
    #[test]
    fn released_steps_never_change() {
        LIBRARY.check().unwrap();
        assert_eq!(LIBRARY.fingerprints(), [(1, 10_934_732_724_236_347_173)]);
    }
}
