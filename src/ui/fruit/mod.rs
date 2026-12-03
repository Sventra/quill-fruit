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

/// Fruit's colours over the app theme (always dark under Fruit): Apple's
/// secondary label for muted text, so subtitles and hints read over the
/// glass, and white washes for hover and press instead of the palette's
/// dark grey squares.
pub(in crate::ui) fn theme_colors(colors: &mut gpui_kit::component::theme::ThemeColor) {
    use gpui_kit::hsla;
    colors.muted_foreground = hsla(240. / 360., 0.3, 0.94, SECONDARY_LABEL);
    colors.accent = hsla(0., 0., 1., HOVER_WASH);
    colors.secondary_hover = hsla(0., 0., 1., HOVER_WASH);
    colors.secondary_active = hsla(0., 0., 1., PRESS_WASH);
    colors.button_hover = hsla(0., 0., 1., HOVER_WASH);
    colors.button_active = hsla(0., 0., 1., PRESS_WASH);
    colors.list_hover = hsla(0., 0., 1., HOVER_WASH);
}

/// Apple's secondary label (`rgba(235,235,245,.6)`), a touch stronger.
const SECONDARY_LABEL: f32 = 0.68;
/// Hover and press: white washes.
const HOVER_WASH: f32 = 0.12;
const PRESS_WASH: f32 = 0.18;

/// A control's fill on Fruit glass: white over the tint, or black where the
/// glass wears dark ink (Apple's fills follow the text).
pub(in crate::ui) fn fill(alpha: f32) -> gpui_kit::Hsla {
    let lightness = if card_ink().is_some() { 0. } else { 1. };
    gpui_kit::hsla(0., 0., lightness, alpha)
}

/// How far a media-led bubble's text sits from its edge (sender name,
/// caption, reactions): Quill's 8 pt, or 12 pt under Fruit, whose 18 pt
/// bubble corners would otherwise curve into the first and last line.
pub(in crate::ui) fn media_text_inset() -> gpui_kit::Pixels {
    match bubble_radius() {
        Some(_) => gpui_kit::px(FRUIT_MEDIA_INSET),
        None => gpui_kit::px(MEDIA_INSET),
    }
}

const MEDIA_INSET: f32 = 8.;
const FRUIT_MEDIA_INSET: f32 = 12.;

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
