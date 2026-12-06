//! Fruit design in the UI (`quill::fruit` holds the rule and the flare).
//! Every place that draws differently asks [`QuillApp::fruit_look`] and
//! passes the answer to `quill::fruit`'s helpers, so with Fruit off each of
//! them draws what it drew before (docs/decisions/fruit-design.md).
#![deny(clippy::indexing_slicing)]

pub(in crate::ui) mod ai_drop;
mod chrome;
pub(in crate::ui) mod controls;
mod demo;
pub(in crate::ui) mod frost;
pub(in crate::ui) mod ink;
mod motion;
mod options;
mod pane;
mod reply_drop;
pub(in crate::ui) mod selection_glass;
pub(in crate::ui) use reply_drop::FieldBar;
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
/// dark-mode system palette, so every kit component (dialogs, menus,
/// popovers, inputs, switches, sliders, lists, tables, tooltips) reads as
/// macOS / iOS rather than the Telegram palette underneath. The accent the
/// person chose stays: only the neutrals, fills, separators and status
/// colours change.
pub(in crate::ui) fn theme_colors(colors: &mut gpui_kit::component::theme::ThemeColor) {
    use apple::*;
    let white = |alpha: f32| gpui_kit::hsla(0., 0., 1., alpha);
    // Grounds: the base, then grouped cells and raised surfaces.
    colors.background = rgb(BG_SECONDARY);
    colors.popover = rgb(BG_TERTIARY);
    colors.popover_foreground = rgb(LABEL);
    colors.accordion = rgb(BG_SECONDARY);
    colors.group_box = rgb(BG_TERTIARY);
    colors.group_box_foreground = rgb(LABEL);
    colors.list = rgb(BG_SECONDARY);
    colors.list_even = rgb(BG_SECONDARY);
    colors.list_head = rgb(BG_SECONDARY);
    colors.table = rgb(BG_SECONDARY);
    colors.table_even = rgb(BG_SECONDARY);
    colors.table_head = rgb(BG_TERTIARY);
    colors.table_foot = rgb(BG_TERTIARY);
    colors.title_bar = rgb(BG_SECONDARY);
    colors.status_bar = rgb(BG_SECONDARY);
    colors.tab = rgb(BG_SECONDARY);
    colors.tab_bar = rgb(BG_SECONDARY);
    colors.description_list_label = rgb(BG_TERTIARY);
    // Labels.
    colors.foreground = rgb(LABEL);
    colors.caret = rgb(BLUE);
    colors.sidebar_foreground = rgb(LABEL);
    colors.accent_foreground = rgb(LABEL);
    colors.secondary_foreground = rgb(LABEL);
    colors.button_foreground = rgb(LABEL);
    colors.button_secondary_foreground = rgb(LABEL);
    colors.tab_active_foreground = rgb(LABEL);
    colors.muted_foreground = gpui_kit::hsla(240. / 360., 0.3, 0.94, SECONDARY_LABEL);
    colors.tab_foreground = gpui_kit::hsla(240. / 360., 0.3, 0.94, SECONDARY_LABEL);
    colors.table_head_foreground = gpui_kit::hsla(240. / 360., 0.3, 0.94, SECONDARY_LABEL);
    colors.table_foot_foreground = gpui_kit::hsla(240. / 360., 0.3, 0.94, SECONDARY_LABEL);
    colors.description_list_label_foreground =
        gpui_kit::hsla(240. / 360., 0.3, 0.94, SECONDARY_LABEL);
    // Separators and outlines: hairlines, not strokes.
    colors.border = white(SEPARATOR);
    colors.input = white(INPUT_EDGE);
    colors.sidebar_border = white(SEPARATOR);
    colors.title_bar_border = white(SEPARATOR);
    colors.status_bar_border = white(SEPARATOR);
    colors.table_row_border = white(SEPARATOR);
    colors.window_border = white(SEPARATOR);
    // Fills: Apple's grey fills for controls, white washes for hover and
    // press instead of the palette's dark grey squares.
    colors.muted = fill(FILL_TERTIARY);
    colors.secondary = fill(FILL_TERTIARY);
    colors.button_secondary = fill(FILL_TERTIARY);
    colors.button_secondary_hover = fill(FILL_SECONDARY);
    colors.button_secondary_active = fill(FILL_PRIMARY);
    colors.tab_bar_segmented = fill(FILL_TERTIARY);
    colors.tab_active = fill(FILL_PRIMARY);
    colors.skeleton = fill(FILL_QUATERNARY);
    colors.accent = white(HOVER_WASH);
    colors.secondary_hover = white(HOVER_WASH);
    colors.secondary_active = white(PRESS_WASH);
    colors.button = gpui_kit::transparent_black();
    colors.button_hover = white(HOVER_WASH);
    colors.button_active = white(PRESS_WASH);
    colors.list_hover = white(HOVER_WASH);
    colors.table_hover = white(HOVER_WASH);
    // A selected row or cell: Apple's soft selection fill, not a tint of
    // the palette's blue.
    colors.list_active = white(SELECTED_WASH);
    colors.table_active = white(SELECTED_WASH);
    colors.drop_target = colors.primary.opacity(0.22);
    colors.sidebar_accent = white(HOVER_WASH);
    colors.sidebar_accent_foreground = rgb(LABEL);
    // Controls: the system's green switch with a white knob, a white
    // slider thumb, the selection in the accent.
    colors.switch = rgb(GREEN);
    colors.switch_thumb = rgb(LABEL);
    colors.slider_thumb = rgb(LABEL);
    colors.selection = colors.primary.opacity(0.4);
    colors.ring = colors.primary.opacity(0.6);
    colors.link = rgb(BLUE);
    colors.link_hover = rgb(BLUE);
    colors.link_active = rgb(BLUE);
    colors.scrollbar = gpui_kit::transparent_black();
    colors.scrollbar_thumb = white(0.28);
    colors.scrollbar_thumb_hover = white(0.42);
    colors.overlay = gpui_kit::hsla(0., 0., 0., 0.48);
    // Status colours.
    colors.danger = rgb(RED);
    colors.button_danger = rgb(RED);
    colors.button_danger_foreground = rgb(LABEL);
    colors.success = rgb(GREEN);
    colors.button_success = rgb(GREEN);
    colors.warning = rgb(ORANGE);
    colors.button_warning = rgb(ORANGE);
    colors.info = rgb(BLUE);
    colors.button_info = rgb(BLUE);
    colors.red = rgb(RED);
    colors.green = rgb(GREEN);
    colors.blue = rgb(BLUE);
    colors.yellow = rgb(YELLOW);
    colors.magenta = rgb(PINK);
    colors.cyan = rgb(TEAL);
}

/// Apple's dark-mode system colours (Human Interface Guidelines).
mod apple {
    pub(super) const BG_SECONDARY: u32 = 0x1c1c1e;
    pub(super) const BG_TERTIARY: u32 = 0x2c2c2e;
    pub(super) const LABEL: u32 = 0xffffff;
    pub(super) const BLUE: u32 = 0x0a84ff;
    pub(super) const GREEN: u32 = 0x30d158;
    pub(super) const RED: u32 = 0xff453a;
    pub(super) const ORANGE: u32 = 0xff9f0a;
    pub(super) const YELLOW: u32 = 0xffd60a;
    pub(super) const PINK: u32 = 0xff375f;
    pub(super) const TEAL: u32 = 0x64d2ff;
    /// secondaryLabel `rgba(235,235,245,.6)`, a touch stronger over glass.
    pub(super) const SECONDARY_LABEL: f32 = 0.68;
    /// separator: white at this alpha over the dark grounds.
    pub(super) const SEPARATOR: f32 = 0.12;
    /// A text field's edge: barely there, the fill carries it.
    pub(super) const INPUT_EDGE: f32 = 0.10;
    /// systemFill .. quaternarySystemFill: `rgba(120,120,128,a)`.
    pub(super) const FILL_PRIMARY: f32 = 0.36;
    pub(super) const FILL_SECONDARY: f32 = 0.32;
    pub(super) const FILL_TERTIARY: f32 = 0.24;
    pub(super) const FILL_QUATERNARY: f32 = 0.18;
    /// Hover and press: white washes.
    pub(super) const HOVER_WASH: f32 = 0.10;
    pub(super) const PRESS_WASH: f32 = 0.16;
    /// A selected row (the mockup's lit chat row).
    pub(super) const SELECTED_WASH: f32 = 0.14;

    pub(super) fn rgb(color: u32) -> gpui_kit::Hsla {
        gpui_kit::rgb(color).into()
    }

    /// Apple's grey fill `rgba(120,120,128,alpha)`.
    pub(super) fn fill(alpha: f32) -> gpui_kit::Hsla {
        let mut color: gpui_kit::Hsla = gpui_kit::rgb(0x787880).into();
        color.a = alpha;
        color
    }
}

/// Apple's corner radii: controls, and large surfaces (dialogs, sheets,
/// popovers, notifications).
pub(in crate::ui) const RADIUS: f32 = 10.;
pub(in crate::ui) const RADIUS_LARGE: f32 = 14.;
/// The kit's own, restored when Fruit is off.
pub(in crate::ui) const KIT_RADIUS: f32 = 6.;
pub(in crate::ui) const KIT_RADIUS_LARGE: f32 = 8.;
/// A dialog's padding: Apple's alerts and sheets, and the kit's.
pub(in crate::ui) const DIALOG_PADDING: f32 = 20.;
pub(in crate::ui) const KIT_DIALOG_PADDING: f32 = 16.;

/// A control's fill on Fruit glass: white over the tint, or black where the
/// glass wears dark ink (Apple's fills follow the text).
pub(in crate::ui) fn fill(alpha: f32) -> gpui_kit::Hsla {
    let lightness = if card_ink().is_some() { 0. } else { 1. };
    gpui_kit::hsla(0., 0., lightness, alpha)
}

/// A pill that sits straight on the flare (day separators, service
/// messages): the mockup's dark tint, so its white text reads over the
/// palest sky. `None` without Fruit.
pub(in crate::ui) fn service_fill() -> Option<gpui_kit::Hsla> {
    is_on().then(|| {
        let mut tint: gpui_kit::Hsla = gpui_kit::rgb(SERVICE_TINT).into();
        tint.a = SERVICE_ALPHA;
        tint
    })
}

const SERVICE_TINT: u32 = 0x120e1e;
const SERVICE_ALPHA: f32 = 0.6;

/// Whether Fruit design is drawing now (set with its bubble radius in
/// `sync_fruit_ink`): for builders that have no `QuillApp` at hand.
pub(in crate::ui) fn is_on() -> bool {
    bubble_radius().is_some()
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

/// Text on Fruit's glass cards, `None` without Fruit: the card's ink
/// (dark where the glass is clear over a pale sky), or Apple's label.
pub(in crate::ui) fn card_label() -> Option<gpui_kit::Hsla> {
    is_on().then(|| card_ink().unwrap_or_else(|| apple::rgb(apple::LABEL)))
}

/// Secondary text on Fruit's glass cards (subtitles, hints), `None`
/// without Fruit: the card's ink or label, at Apple's secondary strength.
pub(in crate::ui) fn card_secondary_label() -> Option<gpui_kit::Hsla> {
    card_label().map(|ink| ink.opacity(SECONDARY_LABEL_SHARE))
}

/// How strong secondary text is against its label.
const SECONDARY_LABEL_SHARE: f32 = 0.72;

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
