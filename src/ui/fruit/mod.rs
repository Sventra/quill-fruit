//! Fruit design in the UI (`quill::fruit` holds the rule and the flare).
//! Every place that draws differently asks [`QuillApp::fruit_look`] and
//! passes the answer to `quill::fruit`'s helpers, so with Fruit off each of
//! them draws what it drew before (docs/decisions/fruit-design.md).
#![deny(clippy::indexing_slicing)]

pub(in crate::ui) mod controls;
mod demo;
mod settings_section;

use super::app::QuillApp;
use quill::fruit::{FruitLook, FruitOverride};

impl QuillApp {
    /// What Fruit design draws now: the stored switch, or `QUILL_FRUIT`.
    pub(in crate::ui) fn fruit_look(&self) -> FruitLook {
        quill::fruit::resolve(&self.appearance.fruit, FruitOverride::from_env())
    }
}

#[cfg(test)]
#[cfg(feature = "demo-capture")]
#[path = "fruit_tests.rs"]
mod tests;
