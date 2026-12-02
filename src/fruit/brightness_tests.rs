use super::*;
use crate::fruit::{FruitGlass, FruitPrefs, GlowFrom, TextOnGlass};

fn spec() -> FlareSpec {
    FlareSpec::from(&FruitPrefs::default())
}

#[test]
fn the_map_bounds_every_moment_it_was_built_from_and_more() {
    let spec = spec();
    let map = BrightnessMap::new(&spec);
    // Moments between the samples stay inside the band too (with the margin).
    for step in 0..30 {
        let t = step as f32 * 2.0 + 0.7;
        for (u, v) in [(0.2, 0.1), (0.5, 0.4), (0.8, 0.8)] {
            let f = crate::fruit::flare::field(&spec, (u, v), ASPECT, t);
            let l = luminance(crate::fruit::flare::shade(&spec, f, 0.5, 0.5));
            let (low, high) = map.range(v, v, u, u);
            assert!(
                l >= low - 1e-3 && l <= high + 1e-3,
                "{l} not in {low}..{high} at {u},{v}"
            );
        }
    }
}

#[test]
fn solar_is_light_at_the_top_and_dark_at_the_bottom() {
    let map = BrightnessMap::new(&spec());
    let (top_low, _) = map.range(0.0, 0.05, 0.0, 1.0);
    let (_, bottom_high) = map.range(0.9, 1.0, 0.0, 1.0);
    assert!(top_low > 0.4, "{top_low}");
    // The flames reach the bottom with Pulse at their brightest, still dark.
    assert!(
        bottom_high < 0.2 && bottom_high < top_low / 2.0,
        "{bottom_high}"
    );
    let bottom = BrightnessMap::new(&FlareSpec {
        glow_from: GlowFrom::Bottom,
        ..spec()
    });
    assert!(bottom.range(0.95, 1.0, 0.0, 1.0).0 > 0.4);
}

#[test]
fn white_rows_over_a_bright_moment_get_just_enough_shade() {
    let map = BrightnessMap::new(&spec());
    // Partway down Solar the flare is sometimes too dark for dark text and
    // sometimes too light for white: white stays, over a shade.
    let mid = row_tone(&map, (0.3, 0.36), FruitGlass::Clear, TextOnGlass::Auto);
    assert_eq!(mid.ink, Ink::Theme);
    assert!(mid.shade > 0.0 && mid.shade < 1.0, "{}", mid.shade);
    let (_, brightest) = map.range(0.3, 0.36, 0.0, 1.0);
    let seen = brightest * 0.85 * (1.0 - mid.shade);
    assert!(1.05 / (seen + 0.05) >= 4.5 - 1e-3, "{seen}");
    // At the bottom white reads as it is.
    assert_eq!(
        row_tone(&map, (0.9, 0.96), FruitGlass::Clear, TextOnGlass::Auto).shade,
        0.0
    );
    // Dark rows and Tinted glass need no shade.
    assert_eq!(
        row_tone(&map, (0.0, 0.06), FruitGlass::Clear, TextOnGlass::Auto).shade,
        0.0
    );
    assert_eq!(
        row_tone(&map, (0.3, 0.36), FruitGlass::Tinted, TextOnGlass::Auto).shade,
        0.0
    );
}

#[test]
fn rows_over_clear_glass_go_dark_only_where_dark_text_always_reads() {
    let map = BrightnessMap::new(&spec());
    let row = |v: f32| row_ink(&map, (v, v + 0.06), FruitGlass::Clear, TextOnGlass::Auto);
    assert_eq!(row(0.0), Ink::Dark);
    assert_eq!(row(0.85), Ink::Theme);
    // Tinted glass and the fixed choices never ask the map.
    assert_eq!(
        row_ink(&map, (0.0, 0.06), FruitGlass::Tinted, TextOnGlass::Auto),
        Ink::Theme
    );
    assert_eq!(
        row_ink(&map, (0.9, 0.96), FruitGlass::Clear, TextOnGlass::Dark),
        Ink::Dark
    );
    assert_eq!(
        row_ink(&map, (0.0, 0.06), FruitGlass::Clear, TextOnGlass::Light),
        Ink::Theme
    );
}
