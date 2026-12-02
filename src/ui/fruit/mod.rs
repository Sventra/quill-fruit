//! Fruit design in the UI (`quill::fruit` holds the rule and the flare).
//! Every place that draws differently asks [`QuillApp::fruit_look`] and
//! passes the answer to `quill::fruit`'s helpers, so with Fruit off each of
//! them draws what it drew before (docs/decisions/fruit-design.md).
#![deny(clippy::indexing_slicing)]

pub(in crate::ui) mod controls;
mod demo;
mod pane;
mod settings_section;

use super::app::QuillApp;
use quill::fruit::{FruitLook, FruitOverride};

thread_local! {
    /// Text colour on Fruit's glass cards, when it isn't the theme's.
    static CARD_INK: std::cell::Cell<Option<gpui_kit::Hsla>> = const { std::cell::Cell::new(None) };
}

/// Fruit's dark ink for text on glass cards.
const DARK_INK: u32 = 0x15121e;

/// The ink cards draw their text in, if Fruit sets one.
pub(in crate::ui) fn card_ink() -> Option<gpui_kit::Hsla> {
    CARD_INK.with(std::cell::Cell::get)
}

impl QuillApp {
    /// Fruit's text on glass, from the prefs (`apply_appearance`).
    pub(in crate::ui) fn sync_fruit_ink(&self) {
        let ink = match self.fruit_look() {
            FruitLook::On(spec)
                if quill::fruit::flare::ink_is_dark(
                    &spec,
                    self.appearance.fruit.glass,
                    self.appearance.fruit.text,
                ) =>
            {
                Some(gpui_kit::rgb(DARK_INK).into())
            }
            FruitLook::On(_) | FruitLook::Off => None,
        };
        CARD_INK.with(|cell| cell.set(ink));
    }

    /// What Fruit design draws now: the stored switch, or `QUILL_FRUIT`.
    pub(in crate::ui) fn fruit_look(&self) -> FruitLook {
        quill::fruit::resolve(&self.appearance.fruit, FruitOverride::from_env())
    }
}

#[cfg(test)]
#[cfg(feature = "demo-capture")]
#[path = "fruit_tests.rs"]
mod tests;
