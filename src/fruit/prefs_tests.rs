use super::*;
use crate::settings::AppearancePrefs;

const SOLAR: [u32; 5] = [0xefe6ff, 0xffb8cf, 0xff2a6d, 0x4b4bd8, 0x110d22];
const AURORA: [u32; 5] = [0xd9fff2, 0x7af5c8, 0x20c997, 0x3a5bd9, 0x07121c];
const EMBER: [u32; 5] = [0xfff1d6, 0xffc46b, 0xff5a1f, 0x8a1c3c, 0x140a0a];
const LAGOON: [u32; 5] = [0xe3f6ff, 0x8fd8ff, 0x2f9bff, 0x6a3df0, 0x070c1d];
const MONO: [u32; 5] = [0xf2f2f7, 0xc7c7cc, 0x8e8e93, 0x3a3a3c, 0x0a0a0c];

#[test]
fn defaults_are_off_solar_full_strength() {
    let prefs = FruitPrefs::default();
    assert!(!prefs.enabled);
    assert_eq!(prefs.palette, FruitPalette::Solar);
    assert_eq!(prefs.colors(), SOLAR);
    assert_eq!(prefs.flare(), 1.0);
    assert_eq!(prefs.grain(), 1.0);
    assert_eq!(prefs.glow_from, GlowFrom::Top);
}

#[test]
fn every_preset_has_its_colours() {
    let expected = [
        (FruitPalette::Solar, SOLAR),
        (FruitPalette::Aurora, AURORA),
        (FruitPalette::Ember, EMBER),
        (FruitPalette::Lagoon, LAGOON),
        (FruitPalette::Mono, MONO),
    ];
    assert_eq!(PRESETS, expected);
    for (palette, colors) in expected {
        assert_eq!(FruitPrefs::default().with_palette(palette).colors(), colors);
    }
}

#[test]
fn editing_a_colour_makes_the_palette_custom() {
    let edited = FruitPrefs::default()
        .with_palette(FruitPalette::Aurora)
        .with_color(2, 0x123456);
    assert_eq!(edited.palette, FruitPalette::Custom);
    assert_eq!(
        edited.colors(),
        [0xd9fff2, 0x7af5c8, 0x123456, 0x3a5bd9, 0x07121c]
    );
    assert_eq!(edited.with_color(5, 0xffffff), edited);
}

#[test]
fn a_file_without_fruit_loads_fruit_off() {
    let prefs: AppearancePrefs = serde_json::from_str(r#"{"layout":"floating"}"#).expect("prefs");
    assert_eq!(prefs.fruit, FruitPrefs::default());
    assert_eq!(prefs.layout, crate::layout_style::LayoutStyle::Floating);
}

#[test]
fn hand_edited_values_are_clamped_or_defaulted() {
    let json = r#"{"fruit":{"enabled":true,"palette":"banana","flare_pct":900,"grain_pct":201,"glow_from":"sideways","custom":[4294967295,0,0,0,0]}}"#;
    let prefs: AppearancePrefs = serde_json::from_str(json).expect("prefs");
    let fruit = prefs.fruit;
    assert!(fruit.enabled);
    assert_eq!(fruit.palette, FruitPalette::Solar);
    assert_eq!(fruit.flare(), 2.0);
    assert_eq!(fruit.grain(), 2.0);
    assert_eq!(fruit.glow_from, GlowFrom::Top);
    let custom = FruitPrefs {
        palette: FruitPalette::Custom,
        ..fruit
    };
    assert_eq!(custom.colors().first().copied(), Some(0xFFFFFF));
}

#[test]
fn prefs_round_trip() {
    let prefs = FruitPrefs {
        enabled: true,
        palette: FruitPalette::Custom,
        custom: [1, 2, 3, 4, 5],
        flare_pct: 35,
        grain_pct: 160,
        glow_from: GlowFrom::Bottom,
        glass: FruitGlass::Clear,
        text: TextOnGlass::Dark,
        bubble_pct: 40,
        frost_pct: 25,
        keep_readable: false,
        layout: FruitLayout::Paned,
        match_glass: true,
        motion: Some(FruitMotion::Off),
    };
    let json = serde_json::to_string(&prefs).expect("json");
    let back: FruitPrefs = serde_json::from_str(&json).expect("back");
    assert_eq!(back, prefs);
}

#[test]
fn as_custom_keeps_the_colours_shown() {
    let lagoon = FruitPrefs::default().with_palette(FruitPalette::Lagoon);
    let custom = lagoon.as_custom();
    assert_eq!(custom.palette, FruitPalette::Custom);
    assert_eq!(custom.colors(), LAGOON);
    assert_eq!(custom.as_custom(), custom);
}

#[test]
fn a_malformed_fruit_keeps_the_rest_of_the_file() {
    let json = r##"{"layout":"floating","font_size_px":17,"fruit":{"enabled":true,"flare_pct":-5,"grain_pct":70000,"custom":["#fff"],"palette":"aurora"}}"##;
    let prefs: AppearancePrefs = serde_json::from_str(json).expect("the file still loads");
    assert_eq!(prefs.layout, crate::layout_style::LayoutStyle::Floating);
    assert_eq!(prefs.font_size_px, 17);
    let fruit = prefs.fruit;
    assert!(fruit.enabled);
    assert_eq!(fruit.palette, FruitPalette::Aurora);
    assert_eq!(fruit.flare(), 1.0);
    assert_eq!(fruit.grain(), 2.0);
    assert_eq!(fruit.custom, SOLAR);
}

#[test]
fn a_fruit_that_is_not_an_object_reads_as_off() {
    for value in ["5", "\"on\"", "null", "[true]"] {
        let json = format!(r#"{{"layout":"floating","fruit":{value}}}"#);
        let prefs: AppearancePrefs = serde_json::from_str(&json).expect("loads");
        assert_eq!(
            prefs.layout,
            crate::layout_style::LayoutStyle::Floating,
            "{value}"
        );
        assert_eq!(prefs.fruit, FruitPrefs::default(), "{value}");
    }
}

#[test]
fn the_look_options_default_and_load_leniently() {
    let d = FruitPrefs::default();
    assert_eq!(
        (
            d.glass,
            d.text,
            d.bubble_pct,
            d.keep_readable,
            d.layout,
            d.match_glass,
            d.motion
        ),
        (
            FruitGlass::Tinted,
            TextOnGlass::Auto,
            70,
            true,
            FruitLayout::Open,
            false,
            None
        )
    );
    let json = r#"{"glass":"clear","text":"dark","bubble_pct":3,"layout":"paned","match_glass":true,"motion":"lively","keep_readable":"no"}"#;
    let p: FruitPrefs = serde_json::from_str(json).expect("loads");
    assert_eq!(p.glass, FruitGlass::Clear);
    assert_eq!(p.text, TextOnGlass::Dark);
    assert_eq!(p.bubble_pct, 15);
    assert_eq!(p.layout, FruitLayout::Paned);
    assert!(p.match_glass && p.keep_readable);
    assert_eq!(p.motion, Some(FruitMotion::Lively));
}

#[test]
fn motion_defaults_by_gpu_until_chosen() {
    let d = FruitPrefs::default();
    assert_eq!(d.motion_for(true), FruitMotion::Off);
    assert_eq!(d.motion_for(false), FruitMotion::Calm);
    let chosen = FruitPrefs {
        motion: Some(FruitMotion::Lively),
        ..d
    };
    assert_eq!(chosen.motion_for(true), FruitMotion::Lively);
}

#[test]
fn integrated_gpus_are_told_from_their_names() {
    for name in [
        "Intel(R) UHD Graphics 620",
        "Intel(R) Iris(R) Xe Graphics",
        "AMD Radeon(TM) Graphics",
        "Apple M2",
    ] {
        assert!(is_integrated_gpu(name), "{name}");
    }
    for name in [
        "NVIDIA GeForce RTX 4070",
        "AMD Radeon RX 7800 XT",
        "Intel(R) Arc(TM) A770 Graphics",
    ] {
        assert!(!is_integrated_gpu(name), "{name}");
    }
}

#[test]
fn frost_defaults_to_sixty_and_clamps() {
    assert_eq!(FruitPrefs::default().frost(), 0.6);
    let p: FruitPrefs = serde_json::from_str(r#"{"frost_pct":400}"#).expect("loads");
    assert_eq!(p.frost(), 1.0);
    let q: FruitPrefs = serde_json::from_str(r#"{"frost_pct":-3}"#).expect("loads");
    assert_eq!(q.frost(), 0.6);
}
