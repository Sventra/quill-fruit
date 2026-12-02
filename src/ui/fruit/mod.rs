//! Fruit design in the UI (`quill::fruit` holds the rule and the flare).
//! Every place that draws differently asks [`QuillApp::fruit_look`] and
//! passes the answer to `quill::fruit`'s helpers, so with Fruit off each of
//! them draws what it drew before (docs/decisions/fruit-design.md).
#![deny(clippy::indexing_slicing)]

mod chrome;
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

thread_local! {
    /// Fruit's rounder message bubbles, while Fruit is on.
    static BUBBLE_RADIUS: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
}

/// Message bubbles' corner radius under Fruit (Messages-like).
const FRUIT_BUBBLE_RADIUS: f32 = 18.;

/// The bubble radius Fruit sets, if on.
pub(in crate::ui) fn bubble_radius() -> Option<gpui_kit::Pixels> {
    BUBBLE_RADIUS.with(std::cell::Cell::get).map(gpui_kit::px)
}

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
        let radius = self.fruit_look().is_on().then_some(FRUIT_BUBBLE_RADIUS);
        BUBBLE_RADIUS.with(|cell| cell.set(radius));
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
