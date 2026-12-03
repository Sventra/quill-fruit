//! How light the flare gets behind each part of the window, over its whole
//! animation: a coarse grid of the darkest and brightest luminance each cell
//! reaches across one period. Text on Clear glass picks its ink from it, so
//! a row's ink follows the band it sits in and never flickers as a flare
//! passes (docs/decisions/fruit-design.md, "Text on glass").
#![deny(clippy::indexing_slicing)]

use super::flare::{FLARE_PERIOD_S, FlareSpec, field, shade};
use super::prefs::{FruitGlass, TextOnGlass};

/// The grid's size; the flare is soft, so a coarse grid holds it.
const COLUMNS: usize = 24;
const ROWS: usize = 40;
/// Moments sampled over one period.
const MOMENTS: usize = 24;
/// The shape the map is worked out for: a typical window.
pub const ASPECT: f32 = 1.6;
/// Room for what falls between the samples (in cells and in time) and for
/// the grain.
const MARGIN: f32 = 0.06;
/// The share of the backdrop's luminance Clear glass passes; its frost is
/// the dark theme's card colour.
const CLEAR_PASS: f32 = 0.85;
/// The contrast dark text needs to be chosen (WCAG AA for body text).
const DARK_INK_CONTRAST: f32 = 4.5;

/// Relative luminance of an sRGB colour (0 to 1 channels).
pub fn luminance(rgb: [f32; 3]) -> f32 {
    let linear = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let [r, g, b] = rgb.map(linear);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The darkest and brightest luminance of each cell over one period.
/// Rows count from the window's top whatever edge the glow comes from.
#[derive(Debug, Clone, PartialEq)]
pub struct BrightnessMap {
    low: Vec<f32>,
    high: Vec<f32>,
}

impl BrightnessMap {
    pub fn new(spec: &FlareSpec) -> Self {
        let mut low = vec![f32::MAX; COLUMNS * ROWS];
        let mut high = vec![f32::MIN; COLUMNS * ROWS];
        let flat = FlareSpec {
            grain_pct: 0,
            ..*spec
        };
        for moment in 0..MOMENTS {
            let t = moment as f32 * FLARE_PERIOD_S / MOMENTS as f32;
            for row in 0..ROWS {
                let from_top = (row as f32 + 0.5) / ROWS as f32;
                let v = match spec.glow_from {
                    super::GlowFrom::Top => from_top,
                    super::GlowFrom::Bottom => 1.0 - from_top,
                };
                for column in 0..COLUMNS {
                    let u = (column as f32 + 0.5) / COLUMNS as f32;
                    let l = luminance(shade(&flat, field(&flat, (u, v), ASPECT, t), 0.5, 0.5));
                    let at = row * COLUMNS + column;
                    if let (Some(lo), Some(hi)) = (low.get_mut(at), high.get_mut(at)) {
                        *lo = lo.min(l);
                        *hi = hi.max(l);
                    }
                }
            }
        }
        // A cell's neighbours bound what lies between their centres.
        let spread = |values: &[f32], pick: fn(f32, f32) -> f32| {
            (0..ROWS * COLUMNS)
                .map(|at| {
                    let (row, column) = (at / COLUMNS, at % COLUMNS);
                    let mut value = values.get(at).copied().unwrap_or(0.0);
                    for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                        let (r, c) = (row as i32 + dr, column as i32 + dc);
                        if (0..ROWS as i32).contains(&r) && (0..COLUMNS as i32).contains(&c) {
                            let near = values.get(r as usize * COLUMNS + c as usize).copied();
                            value = pick(value, near.unwrap_or(value));
                        }
                    }
                    value
                })
                .collect::<Vec<f32>>()
        };
        let low = spread(&low, f32::min)
            .into_iter()
            .map(|l| (l - MARGIN).max(0.0))
            .collect();
        let high = spread(&high, f32::max)
            .into_iter()
            .map(|h| (h + MARGIN).min(1.0))
            .collect();
        Self { low, high }
    }

    /// The darkest and brightest luminance over the region from `v0` to
    /// `v1` down the window and `u0` to `u1` across it (0 to 1 each).
    pub fn range(&self, v0: f32, v1: f32, u0: f32, u1: f32) -> (f32, f32) {
        let cell = |x: f32, n: usize| ((x.clamp(0.0, 1.0) * n as f32) as usize).min(n - 1);
        let (r0, r1) = (cell(v0.min(v1), ROWS), cell(v0.max(v1), ROWS));
        let (c0, c1) = (cell(u0.min(u1), COLUMNS), cell(u0.max(u1), COLUMNS));
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for row in r0..=r1 {
            for column in c0..=c1 {
                let at = row * COLUMNS + column;
                low = low.min(self.low.get(at).copied().unwrap_or(0.0));
                high = high.max(self.high.get(at).copied().unwrap_or(1.0));
            }
        }
        (low, high)
    }
}

/// The ink a line of text on glass takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    /// The theme's own (light, in Fruit's dark theme).
    Theme,
    Dark,
}

/// A row's ink, and how much black it lays under its text (0 to 1) so
/// that light text reads where it has to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowTone {
    pub ink: Ink,
    pub shade: f32,
}

/// The contrast light text needs.
const LIGHT_INK_CONTRAST: f32 = 4.5;

/// [`row_ink`], with the shade light text needs over Clear glass where the
/// flare's brightest moment is too light for it: just enough black that
/// white holds [`LIGHT_INK_CONTRAST`]. Tinted glass is a deep frost and
/// needs none.
pub fn row_tone(
    map: &BrightnessMap,
    rows: (f32, f32),
    glass: FruitGlass,
    text: TextOnGlass,
) -> RowTone {
    let ink = row_ink(map, rows, glass, text);
    let shade = match (ink, glass) {
        (Ink::Theme, FruitGlass::Clear) => {
            let (_, brightest) = map.range(rows.0, rows.1, 0.0, 1.0);
            let seen = brightest * CLEAR_PASS;
            // White on `seen` darkened by `shade`: 1.05 / (seen (1 - shade) + 0.05).
            let most = 1.05 / LIGHT_INK_CONTRAST - 0.05;
            if seen <= most {
                0.0
            } else {
                (1.0 - most / seen).clamp(0.0, 1.0)
            }
        }
        (Ink::Theme, FruitGlass::Tinted) | (Ink::Dark, _) => 0.0,
    };
    RowTone { ink, shade }
}

/// The ink of text in a row spanning `rows` (from the window's top, 0 to 1)
/// of a card at full width: dark only over Clear glass, and only where dark
/// text holds [`DARK_INK_CONTRAST`] at the darkest moment of the flare.
pub fn row_ink(map: &BrightnessMap, rows: (f32, f32), glass: FruitGlass, text: TextOnGlass) -> Ink {
    match (text, glass) {
        (TextOnGlass::Dark, _) => Ink::Dark,
        (TextOnGlass::Light, _) | (TextOnGlass::Auto, FruitGlass::Tinted) => Ink::Theme,
        (TextOnGlass::Auto, FruitGlass::Clear) => {
            let (darkest, _) = map.range(rows.0, rows.1, 0.0, 1.0);
            let seen = darkest * CLEAR_PASS;
            if (seen + 0.05) / 0.05 >= DARK_INK_CONTRAST {
                Ink::Dark
            } else {
                Ink::Theme
            }
        }
    }
}

#[cfg(test)]
#[path = "brightness_tests.rs"]
mod tests;
