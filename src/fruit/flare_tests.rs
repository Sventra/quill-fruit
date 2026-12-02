use super::*;
use crate::fruit::{FruitPrefs, GlowFrom};

fn spec() -> FlareSpec {
    FlareSpec::from(&FruitPrefs::default())
}

fn calm() -> FlareSpec {
    FlareSpec {
        flare_pct: 0,
        grain_pct: 0,
        ..spec()
    }
}

fn channels(rgb: u32) -> [f32; 3] {
    [
        ((rgb >> 16) & 0xff) as f32 / 255.0,
        ((rgb >> 8) & 0xff) as f32 / 255.0,
        (rgb & 0xff) as f32 / 255.0,
    ]
}

fn close(a: [f32; 3], b: [f32; 3], tolerance: f32) -> bool {
    a.iter()
        .zip(b.iter())
        .all(|(x, y)| (x - y).abs() <= tolerance)
}

/// The BGRA row `y` of a raster.
fn row(raster: &Raster, y: u32) -> &[u8] {
    let stride = raster.width as usize * 4;
    let start = y as usize * stride;
    raster.bgra.get(start..start + stride).expect("row")
}

#[test]
fn the_flare_repeats_every_period() {
    let spec = spec();
    for uv in [(0.1, 0.2), (0.5, 0.35), (0.9, 0.7)] {
        let a = field(&spec, uv, 1.6, 7.0);
        let b = field(&spec, uv, 1.6, 7.0 + FLARE_PERIOD_S);
        assert!((a.d - b.d).abs() < 1e-4, "d at {uv:?}: {} vs {}", a.d, b.d);
        assert!((a.reach - b.reach).abs() < 1e-4, "reach at {uv:?}");
    }
}

#[test]
fn the_glow_edge_is_sky_and_the_far_edge_is_night() {
    let spec = calm();
    let sky = shade(&spec, field(&spec, (0.5, 0.0), 1.6, STILL_T), 0.5, 0.5);
    let night = shade(&spec, field(&spec, (0.5, 1.0), 1.6, STILL_T), 0.5, 0.5);
    assert!(close(sky, channels(0xefe6ff), 2.0 / 255.0), "sky {sky:?}");
    assert!(
        close(night, channels(0x110d22), 2.0 / 255.0),
        "night {night:?}"
    );
}

#[test]
fn glow_from_bottom_mirrors_top() {
    let top = raster(&calm(), 64, 40, STILL_T);
    let bottom = raster(
        &FlareSpec {
            glow_from: GlowFrom::Bottom,
            ..calm()
        },
        64,
        40,
        STILL_T,
    );
    for (a, b) in [(0, 39), (39, 0)] {
        let same = row(&top, a)
            .iter()
            .zip(row(&bottom, b))
            .all(|(x, y)| x.abs_diff(*y) <= 1);
        assert!(same, "top row {a} against bottom row {b}");
    }
}

#[test]
fn no_grain_means_the_noise_is_ignored() {
    let still = FlareSpec {
        grain_pct: 0,
        ..spec()
    };
    for uv in [(0.2, 0.1), (0.5, 0.3), (0.8, 0.6)] {
        let f = field(&still, uv, 1.6, STILL_T);
        assert_eq!(
            shade(&still, f, 0.0, 0.0),
            shade(&still, f, 1.0, 1.0),
            "{uv:?}"
        );
    }
    let grainy = spec();
    let f = field(&grainy, (0.5, 0.3), 1.6, STILL_T);
    assert_ne!(shade(&grainy, f, 0.0, 0.0), shade(&grainy, f, 1.0, 1.0));
}

#[test]
fn no_grain_and_no_flare_means_neighbours_match() {
    // Wide enough that the arc's own gradient moves under 3/255 a pixel.
    let raster = raster(&calm(), 1024, 160, STILL_T);
    for y in 0..raster.height {
        let pixels: Vec<&[u8]> = row(&raster, y).chunks_exact(4).collect();
        for pair in pixels.windows(2) {
            let [a, b] = pair else { continue };
            let near = a.iter().zip(b.iter()).all(|(x, y)| x.abs_diff(*y) <= 3);
            assert!(near, "row {y}: {a:?} next to {b:?}");
        }
    }
}

#[test]
fn raster_at_4k_has_the_full_size_and_finite_pixels() {
    let raster = raster(&spec(), 7680, 4320, STILL_T);
    assert_eq!((raster.width, raster.height), (7680, 4320));
    assert_eq!(raster.bgra.len(), 7680 * 4320 * 4);
    assert!(
        raster
            .bgra
            .chunks_exact(4)
            .all(|px| px.get(3) == Some(&255))
    );
}

#[test]
fn the_raster_is_deterministic() {
    assert_eq!(
        raster(&spec(), 300, 200, STILL_T).bgra,
        raster(&spec(), 300, 200, STILL_T).bgra
    );
}

#[test]
fn night_is_the_last_colour() {
    assert_eq!(night(&spec()), 0x110d22);
}

/// Relative luminance of an sRGB colour (0 to 1 channels).
fn luminance(c: [f32; 3]) -> f32 {
    let lin = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
}

/// White text's contrast over `rgb` darkened by black at `alpha`.
fn white_over(rgb: u32, alpha: f32) -> f32 {
    let darkened = channels(rgb).map(|c| c * (1.0 - alpha));
    1.05 / (luminance(darkened) + 0.05)
}

#[test]
fn the_strip_scrim_makes_white_labels_readable_over_every_preset() {
    for (palette, colors) in crate::fruit::PRESETS {
        for glow_from in [GlowFrom::Top, GlowFrom::Bottom] {
            let spec = FlareSpec {
                colors,
                glow_from,
                ..spec()
            };
            let alpha = strip_scrim_alpha(&spec);
            let under: &[u32] = match glow_from {
                GlowFrom::Top => colors.get(..2).expect("sky and blush"),
                GlowFrom::Bottom => colors.get(4..).expect("night"),
            };
            for rgb in under {
                assert!(
                    white_over(*rgb, alpha) >= 4.5,
                    "{palette:?} {glow_from:?} #{rgb:06x} at {alpha}"
                );
            }
        }
    }
}

#[test]
fn no_scrim_where_the_strip_is_already_dark() {
    // Solar glowing from the bottom: the strip sits on Night.
    let bottom = FlareSpec {
        glow_from: GlowFrom::Bottom,
        ..spec()
    };
    assert_eq!(strip_scrim_alpha(&bottom), 0.0);
    // A dark sky needs nothing either.
    let dark = FlareSpec {
        colors: [0x101018, 0x181820, 0x402040, 0x202060, 0x050508],
        ..spec()
    };
    assert_eq!(strip_scrim_alpha(&dark), 0.0);
}

#[test]
fn the_scrim_is_no_darker_than_it_needs() {
    // Without grain there is no margin for it.
    let alpha = strip_scrim_alpha(&FlareSpec {
        grain_pct: 0,
        ..spec()
    });
    assert!(alpha > 0.0);
    assert!(white_over(0xefe6ff, alpha - 0.05) < 4.5);
}

#[test]
fn bubble_alpha_is_the_persons_unless_white_text_needs_more() {
    let fill = 0x2d333b;
    assert_eq!(bubble_alpha(&spec(), fill, 0.4, false), 0.4);
    let guarded = bubble_alpha(&spec(), fill, 0.15, true);
    assert!(guarded > 0.15);
    // White text holds 4.5:1 over the brightest colour a bubble sits on
    // (Blush to Night), seen through the bubble.
    let blended = |bg: u32| {
        let (f, b) = (channels(fill), channels(bg));
        [0, 1, 2].map(|i| f[i] * guarded + b[i] * (1.0 - guarded))
    };
    for bg in spec().colors.iter().skip(1) {
        assert!(1.05 / (luminance(blended(*bg)) + 0.05) >= 4.5, "#{bg:06x}");
    }
    // A dark palette needs no help.
    let dark = FlareSpec {
        colors: [0x101018, 0x181820, 0x201828, 0x101830, 0x050508],
        ..spec()
    };
    assert_eq!(bubble_alpha(&dark, fill, 0.15, true), 0.15);
}

#[test]
fn auto_ink_is_dark_only_over_clear_glass_on_a_light_palette() {
    use crate::fruit::{FruitGlass, TextOnGlass};
    let light = FlareSpec {
        colors: [0xf2f2f7, 0xe6e6ee, 0xd0d0dc, 0xb8b8c8, 0xa0a0b0],
        ..spec()
    };
    assert!(ink_is_dark(&light, FruitGlass::Clear, TextOnGlass::Auto));
    assert!(!ink_is_dark(&light, FruitGlass::Tinted, TextOnGlass::Auto));
    assert!(!ink_is_dark(&spec(), FruitGlass::Clear, TextOnGlass::Auto));
    assert!(ink_is_dark(&spec(), FruitGlass::Tinted, TextOnGlass::Dark));
    assert!(!ink_is_dark(&light, FruitGlass::Clear, TextOnGlass::Light));
}

/// The GPU's flare against this formula: `QUILL_FLARE_CAPTURE` names a
/// `ready-fruit` capture made with `QUILL_FRUIT_CLOCK=3`, Solar, Calm and
/// no glow scrim reaching the checked region (the right margin, where only
/// the flare shows). Run by hand with `--ignored`.
#[test]
#[ignore]
fn the_gpu_flare_matches_the_formula() {
    let Ok(path) = std::env::var("QUILL_FLARE_CAPTURE") else {
        return;
    };
    let capture = image::open(&path).expect("capture").to_rgba8();
    let (w, h) = capture.dimensions();
    let cpu = raster(&spec(), w, h, STILL_T);
    let (mut sum, mut count, mut worst) = (0u64, 0u64, 0u8);
    for y in (h / 4)..(h * 85 / 100) {
        for x in (w * 93 / 100)..(w * 99 / 100) {
            let gpu = capture.get_pixel(x, y).0;
            let at = ((y * w + x) * 4) as usize;
            let [b, g, r] = [cpu.bgra[at], cpu.bgra[at + 1], cpu.bgra[at + 2]];
            for (a, c) in [(gpu[0], r), (gpu[1], g), (gpu[2], b)] {
                let d = a.abs_diff(c);
                sum += u64::from(d);
                count += 1;
                worst = worst.max(d);
            }
        }
    }
    let mean = sum as f64 / count as f64;
    println!("mean {mean:.2}/255, worst {worst}/255 over {count} channels");
    assert!(mean < 6.0, "mean {mean:.2}");
}

#[test]
fn the_flare_clock_stays_within_one_period_and_steps_by_ticks() {
    // Days of Lively motion: still inside one period after STILL_T, and two
    // ticks apart are one tick of time apart.
    let days = 6.0 * 24.0 * 3600.0;
    for elapsed in [0.0, 59.9, 3600.5, days] {
        let t = clock(elapsed, 2.2, 30);
        assert!(
            (STILL_T..STILL_T + FLARE_PERIOD_S).contains(&t),
            "{elapsed}: {t}"
        );
    }
    let a = clock(days, 2.2, 30);
    let b = clock(days + 1.0 / (2.2 * 30.0), 2.2, 30);
    let step = (b - a).rem_euclid(FLARE_PERIOD_S);
    assert!((step - 1.0 / 30.0).abs() < 1e-3, "{step}");
}
