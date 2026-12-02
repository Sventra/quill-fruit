//! Settings › Appearance › Fruit design: the switch, then (while it is on)
//! the palette tiles, the colours, the two strengths and where the glow
//! comes from. Each tile shows its palette as the still flare itself.
#![deny(clippy::indexing_slicing)]

use super::controls::FruitDial;
use crate::ui::QuillApp;
use crate::ui::pressable::PressableDiv as _;
use crate::ui::wallpaper::{Wallpaper, paint_wallpaper};
use crate::ui::wallpaper_cache::Slot;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::color_picker::ColorSelect;
use gpui_kit::component::radio::{Radio, RadioGroup};
use gpui_kit::component::slider::Slider;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Sizable as _, StyledExt as _, h_flex};
use gpui_kit::*;
use quill::fruit::flare::FlareSpec;
use quill::fruit::{FruitPalette, FruitPrefs, GlowFrom, PRESETS};
use quill::lang::{Key, keys, tr};

/// A palette tile's flare.
const THUMB: Pixels = px(44.);

const COLOR_NAMES: [Key; 5] = [
    keys::Q_PREFS_FRUIT_SKY,
    keys::Q_PREFS_FRUIT_BLUSH,
    keys::Q_PREFS_FRUIT_FLARE_COLOR,
    keys::Q_PREFS_FRUIT_PULSE,
    keys::Q_PREFS_FRUIT_NIGHT,
];

const GLOWS: [GlowFrom; 2] = [GlowFrom::Top, GlowFrom::Bottom];

fn palette_name(palette: FruitPalette) -> Key {
    match palette {
        FruitPalette::Solar => keys::Q_PREFS_FRUIT_PRESET_SOLAR,
        FruitPalette::Aurora => keys::Q_PREFS_FRUIT_PRESET_AURORA,
        FruitPalette::Ember => keys::Q_PREFS_FRUIT_PRESET_EMBER,
        FruitPalette::Lagoon => keys::Q_PREFS_FRUIT_PRESET_LAGOON,
        FruitPalette::Mono => keys::Q_PREFS_FRUIT_PRESET_MONO,
        FruitPalette::Custom => keys::Q_PREFS_FRUIT_CUSTOM,
    }
}

/// The test selector of a palette tile.
fn palette_selector(palette: FruitPalette) -> &'static str {
    match palette {
        FruitPalette::Solar => "fruit-palette-solar",
        FruitPalette::Aurora => "fruit-palette-aurora",
        FruitPalette::Ember => "fruit-palette-ember",
        FruitPalette::Lagoon => "fruit-palette-lagoon",
        FruitPalette::Mono => "fruit-palette-mono",
        FruitPalette::Custom => "fruit-palette-custom",
    }
}

const COLOR_SELECTORS: [&str; 5] = [
    "fruit-color-0",
    "fruit-color-1",
    "fruit-color-2",
    "fruit-color-3",
    "fruit-color-4",
];

fn dial_text(dial: FruitDial) -> (Key, &'static str) {
    match dial {
        FruitDial::Strength => (keys::Q_PREFS_FRUIT_STRENGTH, "fruit-flare"),
        FruitDial::Grain => (keys::Q_PREFS_FRUIT_GRAIN, "fruit-grain"),
        FruitDial::Bubbles => (keys::Q_PREFS_FRUIT_BUBBLES, "fruit-bubbles"),
        FruitDial::Frost => (keys::Q_PREFS_FRUIT_FROST, "fruit-frost"),
    }
}

fn label(text: &'static str) -> Div {
    div().text_sm().font_medium().child(text)
}

impl QuillApp {
    pub(in crate::ui) fn appearance_fruit_section(&self, cx: &mut Context<Self>) -> AnyElement {
        let fruit = self.appearance.fruit;
        let name = tr(keys::Q_PREFS_FRUIT_DESIGN);
        let control = Switch::new("appearance-fruit-design-switch")
            .checked(fruit.enabled)
            .accessibility_label(name)
            .on_click(cx.listener(|this, &on, _, cx| {
                this.set_appearance(cx, |a| a.fruit.enabled = on);
            }));
        let row = h_flex()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap_0p5()
                    .child(div().text_sm().child(name))
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(tr(keys::Q_PREFS_FRUIT_DESIGN_ABOUT)),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .debug_selector(|| "appearance-fruit-design".into())
                    .child(control),
            );
        let options = fruit.enabled.then(|| {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(self.fruit_palettes(&fruit, cx))
                .child(self.fruit_colors(&fruit, cx))
                .child(self.fruit_dials(cx))
                .child(self.fruit_glow(&fruit, cx))
                .child(self.fruit_options(cx))
        });
        let section = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(row)
            .children(options)
            .into_any_element();
        self.setting_spot(&["appearance.fruit_design"], section, cx)
    }

    fn fruit_palettes(&self, fruit: &FruitPrefs, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let tiles = PRESETS
            .iter()
            .map(|(palette, _)| *palette)
            .chain([FruitPalette::Custom])
            .map(|palette| {
                let shown = FlareSpec::from(&fruit.with_palette(palette));
                let selected = fruit.palette == palette;
                let flare = Wallpaper::Flare(shown);
                div()
                    .id(palette_selector(palette))
                    .debug_selector(move || palette_selector(palette).into())
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .cursor_pointer()
                    .role(Role::Button)
                    .aria_label(format!(
                        "{}{}",
                        tr(palette_name(palette)),
                        if selected {
                            tr(keys::Q_MISC_SELECTED)
                        } else {
                            ""
                        }
                    ))
                    .tab_index(0)
                    .focus_ring_visible(&theme)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.choose_fruit_palette(palette, cx);
                    }))
                    .child(paint_wallpaper(
                        div()
                            .relative()
                            .size(THUMB)
                            .rounded(theme.radius_lg)
                            .overflow_hidden()
                            .border_2()
                            .border_color(if selected {
                                theme.primary
                            } else {
                                theme.border
                            }),
                        Some(&flare),
                        0,
                        Slot::Thumb,
                    ))
                    .child(
                        div()
                            .text_xs()
                            .text_color(if selected {
                                theme.foreground
                            } else {
                                theme.muted_foreground
                            })
                            .child(tr(palette_name(palette))),
                    )
            });
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(label(tr(keys::Q_PREFS_FRUIT_PALETTE)))
            .child(h_flex().flex_wrap().gap_3().children(tiles))
            .into_any_element()
    }

    fn fruit_colors(&self, fruit: &FruitPrefs, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let pickers = self
            .preferences
            .fruit_controls
            .pickers
            .as_ref()
            .filter(|_| fruit.palette == FruitPalette::Custom);
        let body = match pickers {
            Some(pickers) => h_flex()
                .flex_wrap()
                .gap_3()
                .children(pickers.iter().zip(COLOR_NAMES).zip(COLOR_SELECTORS).map(
                    |((picker, name), selector)| {
                        div()
                            .debug_selector(move || selector.into())
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().text_xs().child(tr(name)))
                            .child(
                                ColorSelect::new(picker)
                                    .accessibility_label(tr(name))
                                    .w(px(120.)),
                            )
                    },
                ))
                .into_any_element(),
            None => h_flex()
                .gap_2()
                .children(fruit.colors().into_iter().map(|color| {
                    div()
                        .size(px(22.))
                        .rounded_full()
                        .border_1()
                        .border_color(theme.border)
                        .bg(rgb(color))
                }))
                .child(
                    div().debug_selector(|| "fruit-colors-edit".into()).child(
                        Button::new("fruit-colors-edit")
                            .label(tr(keys::Q_PREFS_FRUIT_EDIT_COLORS))
                            .ghost()
                            .small()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.edit_fruit_colors(window, cx);
                            })),
                    ),
                )
                .into_any_element(),
        };
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(label(tr(keys::Q_PREFS_FRUIT_COLORS)))
            .child(body)
            .into_any_element()
    }

    fn fruit_dials(&self, cx: &mut Context<Self>) -> AnyElement {
        let fruit = self.appearance.fruit;
        let muted = cx.theme().muted_foreground;
        let rows = self
            .preferences
            .fruit_controls
            .sliders
            .iter()
            .flat_map(|sliders| sliders.dials.iter())
            .map(|(dial, slider)| {
                let (name, selector) = dial_text(*dial);
                div()
                    .debug_selector(move || selector.into())
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        h_flex()
                            .justify_between()
                            .gap_2()
                            .child(div().text_sm().child(tr(name)))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(muted)
                                    .child(format!("{}%", dial.pct(&fruit))),
                            ),
                    )
                    .child(Slider::new(slider).accessibility_label(tr(name)))
            });
        div()
            .grid()
            .grid_cols(2)
            .gap_x_6()
            .gap_y_3()
            .children(rows)
            .into_any_element()
    }

    fn fruit_glow(&self, fruit: &FruitPrefs, cx: &mut Context<Self>) -> AnyElement {
        let group = RadioGroup::horizontal("fruit-glow-from")
            .selected_index(GLOWS.iter().position(|glow| *glow == fruit.glow_from))
            .child(Radio::new("fruit-glow-top").label(tr(keys::Q_PREFS_FRUIT_TOP)))
            .child(Radio::new("fruit-glow-bottom").label(tr(keys::Q_PREFS_FRUIT_BOTTOM)))
            .on_click(cx.listener(|this, &ix, _, cx| {
                if let Some(glow) = GLOWS.get(ix).copied() {
                    this.set_appearance(cx, |a| a.fruit.glow_from = glow);
                }
            }));
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(label(tr(keys::Q_PREFS_FRUIT_GLOW_FROM)))
            .child(group)
            .into_any_element()
    }

    /// "Managed by Fruit design" under a row Fruit overrides while it is on.
    pub(in crate::ui) fn fruit_manages_note(
        &self,
        selector: &'static str,
        cx: &App,
    ) -> Option<AnyElement> {
        self.fruit_look().is_on().then(|| {
            div()
                .debug_selector(move || selector.into())
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(tr(keys::Q_PREFS_FRUIT_MANAGES))
                .into_any_element()
        })
    }
}
