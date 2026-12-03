//! The live controls of Settings › Appearance › Fruit design: the two
//! sliders and the five colour pickers. The prefs are the truth; the
//! sliders are built from them, and rebuilt whenever the prefs move without
//! them. A drag saves on release only: each saved value draws the flare
//! again on the wallpaper thread, so a value per drag step would queue
//! renders for nothing. The pickers need a window, so they are built when
//! the person asks to edit the colours (the click carries one), and dropped
//! when a preset replaces the colours they show.
#![deny(clippy::indexing_slicing)]

use crate::ui::QuillApp;
use gpui_kit::component::color_picker::{ColorPickerEvent, ColorPickerState};
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::*;
use quill::fruit::FruitPrefs;

/// Which of the two sliders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui) enum FruitDial {
    Strength,
    Grain,
    Bubbles,
    Frost,
}

impl FruitDial {
    pub(super) const ALL: [FruitDial; 4] = [
        FruitDial::Strength,
        FruitDial::Grain,
        FruitDial::Bubbles,
        FruitDial::Frost,
    ];

    /// The slider's range, percent.
    fn range(self) -> (f32, f32) {
        match self {
            FruitDial::Strength | FruitDial::Grain => (0., 200.),
            FruitDial::Bubbles => (15., 100.),
            FruitDial::Frost => (0., 100.),
        }
    }

    pub(super) fn pct(self, prefs: &FruitPrefs) -> u16 {
        match self {
            FruitDial::Strength => prefs.flare_pct.min(200),
            FruitDial::Grain => prefs.grain_pct.min(200),
            FruitDial::Bubbles => prefs.bubble_pct.clamp(15, 100),
            FruitDial::Frost => prefs.frost_pct.min(100),
        }
    }

    fn with(self, prefs: FruitPrefs, pct: u16) -> FruitPrefs {
        match self {
            FruitDial::Strength => FruitPrefs {
                flare_pct: pct,
                ..prefs
            },
            FruitDial::Grain => FruitPrefs {
                grain_pct: pct,
                ..prefs
            },
            FruitDial::Bubbles => FruitPrefs {
                bubble_pct: pct.clamp(15, 100),
                ..prefs
            },
            FruitDial::Frost => FruitPrefs {
                frost_pct: pct.min(100),
                ..prefs
            },
        }
    }
}

/// The sliders, and the strengths they were built from.
pub(super) struct FruitSliders {
    built_from: (u16, u16, u16, u16),
    pub(super) dials: Vec<(FruitDial, Entity<SliderState>)>,
}

/// The section's controls, kept with the rest of Settings' state.
#[derive(Default)]
pub(in crate::ui) struct FruitControls {
    pub(super) sliders: Option<FruitSliders>,
    pub(super) pickers: Option<Vec<Entity<ColorPickerState>>>,
}

fn strengths(prefs: &FruitPrefs) -> (u16, u16, u16, u16) {
    (
        FruitDial::Strength.pct(prefs),
        FruitDial::Grain.pct(prefs),
        FruitDial::Bubbles.pct(prefs),
        FruitDial::Frost.pct(prefs),
    )
}

fn to_rgb(color: Hsla) -> u32 {
    let rgba = color.to_rgb();
    let byte = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u32;
    (byte(rgba.r) << 16) | (byte(rgba.g) << 8) | byte(rgba.b)
}

impl QuillApp {
    /// Build the sliders for the prefs, unless they already show them.
    /// Called as the Appearance page renders.
    pub(in crate::ui) fn sync_fruit_controls(&mut self, cx: &mut Context<Self>) {
        let fruit = self.appearance.fruit;
        let controls = &self.preferences.fruit_controls;
        if controls
            .sliders
            .as_ref()
            .is_some_and(|sliders| sliders.built_from == strengths(&fruit))
        {
            return;
        }
        let dials = FruitDial::ALL
            .into_iter()
            .map(|dial| {
                let slider = cx.new(|_| {
                    SliderState::new()
                        .min(dial.range().0)
                        .max(dial.range().1)
                        .step(5.)
                        .default_value(f32::from(dial.pct(&fruit)))
                });
                cx.subscribe(&slider, move |this, _, event: &SliderEvent, cx| {
                    if let SliderEvent::Release(value) = event {
                        let (low, high) = dial.range();
                        let pct = value.end().round().clamp(low, high) as u16;
                        let fruit = dial.with(this.appearance.fruit, pct);
                        // The sliders already show it: keep them (and the
                        // keyboard focus on them) rather than build new ones.
                        if let Some(sliders) = this.preferences.fruit_controls.sliders.as_mut() {
                            sliders.built_from = strengths(&fruit);
                        }
                        this.set_appearance(cx, |a| a.fruit = fruit);
                    }
                })
                .detach();
                (dial, slider)
            })
            .collect();
        self.preferences.fruit_controls.sliders = Some(FruitSliders {
            built_from: strengths(&fruit),
            dials,
        });
    }

    /// "Edit colours": the palette becomes Custom from the colours shown,
    /// and a picker per colour appears.
    pub(super) fn edit_fruit_colors(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_appearance(cx, |a| a.fruit = a.fruit.as_custom());
        let colors = self.appearance.fruit.colors();
        let pickers = colors
            .into_iter()
            .enumerate()
            .map(|(index, rgb_value)| {
                let picker = cx.new(|cx| {
                    ColorPickerState::new(window, cx).default_value(Hsla::from(rgb(rgb_value)))
                });
                cx.subscribe_in(
                    &picker,
                    window,
                    move |this, _, event: &ColorPickerEvent, _, cx| {
                        if let ColorPickerEvent::Change(Some(color)) = event {
                            this.set_fruit_color(index, to_rgb(*color), cx);
                        }
                    },
                )
                .detach();
                picker
            })
            .collect();
        self.preferences.fruit_controls.pickers = Some(pickers);
        cx.notify();
    }

    /// One colour changed (a picker's commit).
    pub(in crate::ui) fn set_fruit_color(
        &mut self,
        index: usize,
        rgb: u32,
        cx: &mut Context<Self>,
    ) {
        self.set_appearance(cx, |a| a.fruit = a.fruit.with_color(index, rgb));
    }

    /// A palette tile: the pickers go, since they show the old colours.
    pub(super) fn choose_fruit_palette(
        &mut self,
        palette: quill::fruit::FruitPalette,
        cx: &mut Context<Self>,
    ) {
        if palette != quill::fruit::FruitPalette::Custom {
            self.preferences.fruit_controls.pickers = None;
        }
        self.set_appearance(cx, |a| a.fruit = a.fruit.with_palette(palette));
    }
}
