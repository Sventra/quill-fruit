//! Settings › Appearance › Fruit design: the look's choices (layout, glass,
//! text on glass, bubbles, motion), each a row of radios or a switch.
#![deny(clippy::indexing_slicing)]

use crate::ui::QuillApp;
use gpui_kit::component::h_flex;
use gpui_kit::component::radio::{Radio, RadioGroup};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::*;
use quill::fruit::{FruitGlass, FruitLayout, FruitMotion, FruitPrefs, TextOnGlass};
use quill::lang::{Key, keys, tr};
use quill::settings::AppearancePrefs;

/// One choice row: its label, its radios and what each sets.
fn choice<T: Copy + PartialEq + 'static>(
    id: &'static str,
    title: Key,
    options: &'static [(T, Key)],
    current: T,
    set: fn(&mut FruitPrefs, T),
    cx: &mut Context<QuillApp>,
) -> AnyElement {
    let group = RadioGroup::horizontal(id)
        .selected_index(options.iter().position(|(value, _)| *value == current))
        .children(
            options
                .iter()
                .enumerate()
                .map(|(ix, (_, name))| Radio::new((id, ix)).label(tr(*name))),
        )
        .on_click(cx.listener(move |this, &ix, _, cx| {
            if let Some((value, _)) = options.get(ix).copied() {
                this.set_appearance(cx, |a: &mut AppearancePrefs| set(&mut a.fruit, value));
            }
        }));
    div()
        .debug_selector(move || id.into())
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .child(tr(title)),
        )
        .child(group)
        .into_any_element()
}

/// One switch row.
fn toggle(
    id: &'static str,
    title: Key,
    about: Key,
    on: bool,
    set: fn(&mut FruitPrefs, bool),
    cx: &mut Context<QuillApp>,
) -> AnyElement {
    h_flex()
        .gap_4()
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(div().text_sm().child(tr(title)))
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(tr(about)),
                ),
        )
        .child(
            div().flex_none().debug_selector(move || id.into()).child(
                Switch::new(id)
                    .checked(on)
                    .accessibility_label(tr(title))
                    .on_click(cx.listener(move |this, &value, _, cx| {
                        this.set_appearance(cx, |a| set(&mut a.fruit, value));
                    })),
            ),
        )
        .into_any_element()
}

const LAYOUTS: &[(FruitLayout, Key)] = &[
    (FruitLayout::Open, keys::Q_PREFS_FRUIT_OPEN),
    (FruitLayout::Paned, keys::Q_PREFS_FRUIT_PANED),
];
const GLASSES: &[(FruitGlass, Key)] = &[
    (FruitGlass::Clear, keys::Q_PREFS_FRUIT_CLEAR),
    (FruitGlass::Tinted, keys::Q_PREFS_FRUIT_TINTED),
];
const TEXTS: &[(TextOnGlass, Key)] = &[
    (TextOnGlass::Auto, keys::Q_PREFS_FRUIT_AUTO),
    (TextOnGlass::Light, keys::Q_PREFS_FRUIT_LIGHT),
    (TextOnGlass::Dark, keys::Q_PREFS_FRUIT_DARK),
];
const MOTIONS: &[(FruitMotion, Key)] = &[
    (FruitMotion::Off, keys::Q_PREFS_FRUIT_OFF),
    (FruitMotion::Calm, keys::Q_PREFS_FRUIT_CALM),
    (FruitMotion::Lively, keys::Q_PREFS_FRUIT_LIVELY),
];

impl QuillApp {
    /// The look's rows, under the palette.
    pub(super) fn fruit_options(&self, cx: &mut Context<Self>) -> AnyElement {
        let fruit = self.appearance.fruit;
        let motion = fruit.motion_for(self.fruit_integrated_gpu());
        let mut rows = div().flex().flex_col().gap_4().child(choice(
            "fruit-layout",
            keys::Q_PREFS_FRUIT_CONVERSATION,
            LAYOUTS,
            fruit.layout,
            |f, v| f.layout = v,
            cx,
        ));
        if fruit.layout == FruitLayout::Paned {
            rows = rows.child(toggle(
                "fruit-match-glass",
                keys::Q_PREFS_FRUIT_MATCH_GLASS,
                keys::Q_PREFS_FRUIT_MATCH_GLASS_ABOUT,
                fruit.match_glass,
                |f, v| f.match_glass = v,
                cx,
            ));
        }
        rows.child(choice(
            "fruit-glass",
            keys::Q_PREFS_FRUIT_GLASS,
            GLASSES,
            fruit.glass,
            |f, v| f.glass = v,
            cx,
        ))
        .child(choice(
            "fruit-text",
            keys::Q_PREFS_FRUIT_TEXT,
            TEXTS,
            fruit.text,
            |f, v| f.text = v,
            cx,
        ))
        .child(toggle(
            "fruit-keep-readable",
            keys::Q_PREFS_FRUIT_KEEP_READABLE,
            keys::Q_PREFS_FRUIT_KEEP_READABLE_ABOUT,
            fruit.keep_readable,
            |f, v| f.keep_readable = v,
            cx,
        ))
        .child(choice(
            "fruit-motion",
            keys::Q_PREFS_FRUIT_MOTION,
            MOTIONS,
            motion,
            |f, v| f.motion = Some(v),
            cx,
        ))
        .into_any_element()
    }
}
