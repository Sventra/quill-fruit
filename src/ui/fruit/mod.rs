//! Fruit design in the UI (`quill::fruit` holds the rule and the flare).
//! Every place that draws differently asks [`QuillApp::fruit_look`] and
//! passes the answer to `quill::fruit`'s helpers, so with Fruit off each of
//! them draws what it drew before (docs/decisions/fruit-design.md).
#![deny(clippy::indexing_slicing)]

mod chrome;
pub(in crate::ui) mod controls;
mod demo;
pub(in crate::ui) mod frost;
pub(in crate::ui) mod ink;
mod motion;
mod options;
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

thread_local! {
    /// Whether the GPU is integrated, once a window has said.
    static INTEGRATED_GPU: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// The mockup's control fills: the tab strip, the search field and an
/// idle folder chip.
pub(in crate::ui) const FILL_TABS: f32 = 0.07;
pub(in crate::ui) const FILL_SEARCH: f32 = 0.08;
pub(in crate::ui) const FILL_CHIP: f32 = 0.07;

/// A control's fill on Fruit glass: white over the tint, or black where the
/// glass wears dark ink (Apple's fills follow the text).
pub(in crate::ui) fn fill(alpha: f32) -> gpui_kit::Hsla {
    let lightness = if card_ink().is_some() { 0. } else { 1. };
    gpui_kit::hsla(0., 0., lightness, alpha)
}

/// The ink cards draw their text in, if Fruit sets one.
pub(in crate::ui) fn card_ink() -> Option<gpui_kit::Hsla> {
    CARD_INK.with(std::cell::Cell::get)
}

impl QuillApp {
    /// Whether this machine's GPU is integrated (false until a window has
    /// reported its GPU).
    pub(in crate::ui) fn fruit_integrated_gpu(&self) -> bool {
        INTEGRATED_GPU.with(std::cell::Cell::get).unwrap_or(false)
    }

    /// Ask the open windows for the GPU's name, once.
    pub(in crate::ui) fn probe_fruit_gpu(&self, cx: &mut gpui_kit::App) {
        if INTEGRATED_GPU.with(std::cell::Cell::get).is_some() {
            return;
        }
        let found = cx.windows().into_iter().find_map(|handle| {
            handle
                .update(cx, |_, window, _| window.gpu_specs())
                .ok()
                .flatten()
                .map(|specs| quill::fruit::is_integrated_gpu(&specs.device_name))
        });
        if let Some(integrated) = found {
            INTEGRATED_GPU.with(|cell| cell.set(Some(integrated)));
        }
    }

    /// Fruit's text on glass, from the prefs (`apply_appearance`).
    pub(in crate::ui) fn sync_fruit_ink(&self) {
        let fruit = self.appearance.fruit;
        ink::sync(self.fruit_look(), fruit.glass, fruit.text);
        // The cards' own text: dark only when chosen. Auto over Clear glass
        // is decided row by row (`ink`).
        let ink = match self.fruit_look() {
            FruitLook::On(_) if fruit.text == quill::fruit::TextOnGlass::Dark => {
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
