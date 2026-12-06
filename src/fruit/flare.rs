//! The flare: Fruit design's background. Five colours bowed along an arc,
//! softened into a glow, and scattered by grain into flame-like streaks,
//! with bursts that swell and fall back. One formula, here in Rust; the
//! moving background's shaders port it line by line, and this one draws
//! the still frame (the window's wallpaper while nothing moves) and every
//! check that reads the background (docs/decisions/fruit-design.md).
//!
//! Time enters only through a phase that turns once every
//! [`FLARE_PERIOD_S`], so the flare repeats exactly: what it does over one
//! period is everything it will ever do.
#![deny(clippy::indexing_slicing)]

use super::prefs::{Colors, FruitPrefs, GlowFrom};
use crate::wallpaper_raster::Raster;
use std::f32::consts::TAU;

/// One full cycle of the flare's motion, in seconds of its clock.
pub const FLARE_PERIOD_S: f32 = 60.0;
/// The moment the still frame shows.
pub const STILL_T: f32 = 3.0;
/// The field is worked out on a grid this many pixels apart and
/// interpolated between: it is soft, and the grain gives the detail.
pub const FIELD_DOWNSCALE: u32 = 4;

/// What draws the flare: the resolved colours and strengths. Whole numbers,
/// so it can key the wallpaper cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FlareSpec {
    pub colors: Colors,
    pub flare_pct: u16,
    pub grain_pct: u16,
    pub glow_from: GlowFrom,
}

impl From<&FruitPrefs> for FlareSpec {
    fn from(prefs: &FruitPrefs) -> Self {
        Self {
            colors: prefs.colors(),
            flare_pct: (prefs.flare() * 100.0).round() as u16,
            grain_pct: (prefs.grain() * 100.0).round() as u16,
            glow_from: prefs.glow_from,
        }
    }
}

impl FlareSpec {
    fn flare(&self) -> f32 {
        f32::from(self.flare_pct.min(200)) / 100.0
    }

    fn grain(&self) -> f32 {
        f32::from(self.grain_pct.min(200)) / 100.0
    }
}

/// The far edge's colour, standing for the whole flare where one colour is
/// needed (what shows while the still frame renders).
pub fn night(spec: &FlareSpec) -> u32 {
    let [.., night] = spec.colors;
    night
}

/// The flare at one point before grain: `d` is where the point falls in
/// the bands (below 0 is sky, above about 0.85 night), `reach` how far the
/// flares stretch the bands there.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Field {
    pub d: f32,
    pub reach: f32,
}

fn fract(x: f32) -> f32 {
    x - x.floor()
}

fn hash(x: f32, y: f32) -> f32 {
    let (mut px, mut py) = (fract(x * 123.34), fract(y * 456.21));
    let dot = px * (px + 45.32) + py * (py + 45.32);
    px += dot;
    py += dot;
    fract(px * py)
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn noise(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (ux, uy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    mix(
        mix(hash(ix, iy), hash(ix + 1.0, iy), ux),
        mix(hash(ix, iy + 1.0), hash(ix + 1.0, iy + 1.0), ux),
        uy,
    )
}

fn fbm(mut x: f32, mut y: f32) -> f32 {
    let (mut value, mut amplitude) = (0.0, 0.5);
    for _ in 0..5 {
        value += amplitude * noise(x, y);
        x = x * 2.03 + 1.7;
        y = y * 2.03 + 9.2;
        amplitude *= 0.5;
    }
    value
}

/// Contrast white text needs over the title strip (WCAG AA for body text).
const STRIP_CONTRAST: f32 = 4.5;

fn luminance(rgb: [f32; 3]) -> f32 {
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

/// How much black the window's title strip lays over the flare, 0 to 1,
/// so its white labels and window buttons read: the least, in steps of
/// 0.05, that gives white text [`STRIP_CONTRAST`] over the brightest colour
/// that can sit under the strip (Sky and Blush when the glow comes from the
/// top, Night when it comes from the bottom), with room for the film grain.
/// 0 where the strip is already dark enough.
pub fn strip_scrim_alpha(spec: &FlareSpec) -> f32 {
    let [sky, blush, .., night] = spec.colors;
    let under: &[u32] = match spec.glow_from {
        GlowFrom::Top => &[sky, blush],
        GlowFrom::Bottom => &[night],
    };
    let grain = 0.03 * spec.grain();
    let brightest = under
        .iter()
        .map(|rgb| channels(*rgb).map(|c| (c + grain).min(1.0)))
        .fold(
            [0.0f32; 3],
            |a, b| {
                if luminance(b) > luminance(a) { b } else { a }
            },
        );
    let white_over = |alpha: f32| 1.05 / (luminance(brightest.map(|c| c * (1.0 - alpha))) + 0.05);
    (0..=20)
        .map(|step| step as f32 * 0.05)
        .find(|alpha| white_over(*alpha) >= STRIP_CONTRAST)
        .unwrap_or(1.0)
}

/// A message bubble's opacity: `wanted`, or with `keep_readable` the
/// least above it (in steps of 0.05) at which white text holds
/// [`STRIP_CONTRAST`] over the brightest colour a bubble can sit on (Blush
/// to Night: Sky lies under the header or the composer), seen through a
/// bubble of `fill`.
pub fn bubble_alpha(spec: &FlareSpec, fill: u32, wanted: f32, keep_readable: bool) -> f32 {
    let wanted = wanted.clamp(0.0, 1.0);
    if !keep_readable {
        return wanted;
    }
    let [_, behind @ ..] = spec.colors;
    let fill = channels(fill);
    let reads = |alpha: f32| {
        behind.iter().all(|rgb| {
            let bg = channels(*rgb);
            let mixed = [0, 1, 2].map(|i| {
                fill.get(i).copied().unwrap_or(0.0) * alpha
                    + bg.get(i).copied().unwrap_or(0.0) * (1.0 - alpha)
            });
            1.05 / (luminance(mixed) + 0.05) >= STRIP_CONTRAST
        })
    };
    if reads(wanted) {
        return wanted;
    }
    (0..=20)
        .map(|step| step as f32 * 0.05)
        .find(|alpha| *alpha >= wanted && reads(*alpha))
        .unwrap_or(1.0)
}

/// Whether text on Fruit's glass cards is dark. Light and Dark are the
/// person's fixed choice; Auto is dark only over Clear glass when the
/// palette is light on the whole (Tinted glass is a deep frost: white text
/// always reads there). One ink per card, so it never flickers.
pub fn ink_is_dark(
    spec: &FlareSpec,
    glass: super::prefs::FruitGlass,
    text: super::prefs::TextOnGlass,
) -> bool {
    use super::prefs::{FruitGlass, TextOnGlass};
    match (text, glass) {
        (TextOnGlass::Dark, _) => true,
        (TextOnGlass::Light, _) | (TextOnGlass::Auto, FruitGlass::Tinted) => false,
        (TextOnGlass::Auto, FruitGlass::Clear) => {
            // The colour under the middle of a full-height card: the bands
            // take about 20, 10, 15, 15 and 40% of the height.
            let [_, _, _, pulse, _] = spec.colors;
            // Dark text wins once that backdrop is brighter than the point
            // where black and white text have equal contrast.
            luminance(channels(pulse)) > 0.18
        }
    }
}

/// The flare's clock after `elapsed` seconds of motion at `speed`, stepped
/// to ticks of `fps` and wrapped to one period after [`STILL_T`]. Worked
/// out in f64, so hours of motion keep it exact; the shaders' grain hashes
/// the time and turns blocky once it reaches the thousands in f32.
pub fn clock(elapsed: f64, speed: f32, fps: u32) -> f32 {
    let fps = f64::from(fps.max(1));
    let tick = (elapsed * f64::from(speed) * fps).floor();
    let t = (tick / fps).rem_euclid(f64::from(FLARE_PERIOD_S));
    STILL_T + t as f32
}

/// The flare's field at `uv` (`uv.1` is 0 at the edge the glow comes from),
/// for an area `aspect` times as wide as it is tall, at time `t`.
pub fn field(spec: &FlareSpec, uv: (f32, f32), aspect: f32, t: f32) -> Field {
    let phase = TAU * fract(t / FLARE_PERIOD_S);
    let (cos, sin) = (phase.cos(), phase.sin());
    let (x, v) = uv;
    let arc = 0.16 + 0.10 * (1.0 - (2.0 * x - 1.0).powi(2));
    let (qx, qy) = (x * aspect * 2.2 + 0.6 * cos, v * 0.8 + 0.6 * sin);
    let warp = fbm(
        qx + fbm(qx * 1.6 + 0.4 * cos, qy * 1.6 + 0.4 * sin),
        qy + fbm(qx * 1.3 - 0.3 * cos, qy * 1.3 - 0.3 * sin),
    );
    let streak = fbm(
        x * aspect * 7.0 + warp * 2.2 + 0.25 * cos,
        v * 1.1 + 1.15 * sin,
    );
    let b1 = (0.5 + 0.5 * (5.0 * phase + 4.0 * x + 3.0 * warp).sin()).powi(6);
    let b2 = (0.5 + 0.5 * (3.0 * phase - 6.5 * x + 1.3 + 2.0 * warp).sin()).powi(9);
    let streak2 = streak * streak;
    let reach = spec.flare() * (0.06 + 0.30 * streak2 + 0.35 * (b1 + b2) * streak2);
    Field {
        d: (v - arc) / (0.55 + reach),
        reach,
    }
}

fn channels(rgb: u32) -> [f32; 3] {
    [
        ((rgb >> 16) & 0xff) as f32 / 255.0,
        ((rgb >> 8) & 0xff) as f32 / 255.0,
        (rgb & 0xff) as f32 / 255.0,
    ]
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The five colours along the bands, mixed in sRGB as the reference does.
fn ramp(colors: &Colors, s: f32) -> [f32; 3] {
    let [c0, c1, c2, c3, c4] = colors.map(channels);
    let steps = [
        (c1, smoothstep(-0.10, 0.05, s)),
        (c2, smoothstep(0.04, 0.20, s)),
        (c3, smoothstep(0.20, 0.42, s)),
        (c4, smoothstep(0.42, 0.85, s)),
    ];
    steps.iter().fold(c0, |color, (next, t)| {
        [
            mix(color[0], next[0], *t),
            mix(color[1], next[1], *t),
            mix(color[2], next[2], *t),
        ]
    })
}

/// The colour (sRGB, 0 to 1) of a point whose field is `field`, with two
/// grain noises in 0 to 1: `scatter` moves the point across the bands, as
/// sprayed pigment would, and `film` is fine grain over the colour.
pub fn shade(spec: &FlareSpec, field: Field, scatter: f32, film: f32) -> [f32; 3] {
    let grain = spec.grain();
    let s = field.d + (scatter - 0.5) * 0.07 * grain - field.reach * 0.25;
    ramp(&spec.colors, s).map(|c| (c + (film - 0.5) * 0.06 * grain).clamp(0.0, 1.0))
}

/// The flare's colour (sRGB, 0 to 1) at `uv` before grain, as [`field`]
/// and [`shade`] work it out: what one spot of the backdrop looks like.
pub fn color_at(spec: &FlareSpec, uv: (f32, f32), aspect: f32, t: f32) -> [f32; 3] {
    shade(spec, field(spec, uv, aspect, t), 0.5, 0.5)
}

/// The field worked out on a coarse grid, laid out from the glow's edge so
/// both edges draw the same way.
struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Field>,
}

impl Grid {
    fn new(spec: &FlareSpec, width: u32, height: u32, aspect: f32, t: f32) -> Self {
        let gw = width.div_ceil(FIELD_DOWNSCALE).max(1) as usize;
        let gh = height.div_ceil(FIELD_DOWNSCALE).max(1) as usize;
        let mut cells = Vec::with_capacity(gw * gh);
        for gy in 0..gh {
            let v = (gy as f32 + 0.5) / gh as f32;
            for gx in 0..gw {
                let u = (gx as f32 + 0.5) / gw as f32;
                cells.push(field(spec, (u, v), aspect, t));
            }
        }
        Self {
            width: gw,
            height: gh,
            cells,
        }
    }

    fn cell(&self, x: usize, y: usize) -> Field {
        self.cells
            .get(y * self.width + x)
            .copied()
            .unwrap_or_default()
    }

    /// Bilinear between the four nodes around `uv`.
    fn at(&self, u: f32, v: f32) -> Field {
        let axis = |coord: f32, len: usize| {
            let g = (coord * len as f32 - 0.5).clamp(0.0, (len - 1) as f32);
            let i0 = g.floor() as usize;
            (i0, (i0 + 1).min(len - 1), g - i0 as f32)
        };
        let (x0, x1, fx) = axis(u, self.width);
        let (y0, y1, fy) = axis(v, self.height);
        let lerp = |a: Field, b: Field, t: f32| Field {
            d: mix(a.d, b.d, t),
            reach: mix(a.reach, b.reach, t),
        };
        lerp(
            lerp(self.cell(x0, y0), self.cell(x1, y0), fx),
            lerp(self.cell(x0, y1), self.cell(x1, y1), fx),
            fy,
        )
    }
}

/// The flare over a `width` x `height` pixel area at time `t`, as BGRA rows
/// from the top.
pub fn raster(spec: &FlareSpec, width: u32, height: u32, t: f32) -> Raster {
    let mut out = Raster::black(width, height);
    if width == 0 || height == 0 {
        return out;
    }
    let aspect = width as f32 / height as f32;
    let grid = Grid::new(spec, width, height, aspect, t);
    let stride = width as usize * 4;
    for (y, row) in out.bgra.chunks_exact_mut(stride).enumerate() {
        let from_top = (y as f32 + 0.5) / height as f32;
        let v = match spec.glow_from {
            GlowFrom::Top => from_top,
            GlowFrom::Bottom => 1.0 - from_top,
        };
        for (x, px) in row.chunks_exact_mut(4).enumerate() {
            let u = (x as f32 + 0.5) / width as f32;
            let (fx, fy) = (x as f32, y as f32);
            let scatter = hash(fx, fy);
            let film = hash(fy * 1.3, fx * 1.3 + t);
            let [r, g, b] = shade(spec, grid.at(u, v), scatter, film);
            let byte = |c: f32| (c * 255.0).round() as u8;
            px.copy_from_slice(&[byte(b), byte(g), byte(r), 255]);
        }
    }
    out
}

#[cfg(test)]
#[path = "flare_tests.rs"]
mod tests;
