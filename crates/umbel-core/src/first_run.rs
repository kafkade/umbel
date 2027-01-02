//! When the first run is finished (spec 002 FR-001, FR-011; data-model.md "When the first
//! run is finished"). Computed, never stored as such.

use crate::model::FirstRun;

/// Whether the first run is finished, from the `first_run` setting, whether a hemisphere is
/// chosen and whether the library has any plant (active or archived).
///
/// `done` always finishes it. A plant finishes it too: if the `done` write was lost after
/// the first plant, the person has a plant and mustn't see the welcome again. A library with
/// no `first_run` but a hemisphere was made before the first run existed.
pub fn first_run_finished(
    first_run: Option<FirstRun>,
    hemisphere_chosen: bool,
    has_plants: bool,
) -> bool {
    match first_run {
        Some(FirstRun::Done) => true,
        Some(FirstRun::Started) => has_plants,
        None => hemisphere_chosen || has_plants,
    }
}
