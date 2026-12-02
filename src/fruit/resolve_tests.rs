use super::*;
use crate::fruit::flare::FlareSpec;
use crate::glass::Material;
use crate::layout_style::LayoutStyle;

fn prefs(enabled: bool) -> FruitPrefs {
    FruitPrefs {
        enabled,
        ..FruitPrefs::default()
    }
}

fn on() -> FruitLook {
    FruitLook::On(FlareSpec::from(&prefs(true)))
}

#[test]
fn the_switch_decides_unless_overridden() {
    let rows = [
        (false, None, false),
        (true, None, true),
        (true, Some(FruitOverride::Off), false),
        (false, Some(FruitOverride::On), true),
    ];
    for (enabled, overridden, expect_on) in rows {
        let look = resolve(&prefs(enabled), overridden);
        assert_eq!(look.is_on(), expect_on, "{enabled} {overridden:?}");
        if expect_on {
            assert_eq!(look, FruitLook::On(FlareSpec::from(&prefs(enabled))));
        } else {
            assert_eq!(look, FruitLook::Off);
        }
    }
}

#[test]
fn off_keeps_every_stored_choice() {
    assert_eq!(
        layout(LayoutStyle::Classic, FruitLook::Off),
        LayoutStyle::Classic
    );
    assert_eq!(
        layout(LayoutStyle::Floating, FruitLook::Off),
        LayoutStyle::Floating
    );
    assert_eq!(material(Material::Solid, FruitLook::Off), Material::Solid);
    assert_eq!(material(Material::Glass, FruitLook::Off), Material::Glass);
    assert!(!forces_night(FruitLook::Off));
}

#[test]
fn on_draws_floating_glass_at_night() {
    assert_eq!(layout(LayoutStyle::Classic, on()), LayoutStyle::Floating);
    assert_eq!(material(Material::Solid, on()), Material::Glass);
    assert!(forces_night(on()));
}

#[test]
fn override_parses_off_and_on_only() {
    assert_eq!(FruitOverride::parse(" ON "), Some(FruitOverride::On));
    assert_eq!(FruitOverride::parse("off"), Some(FruitOverride::Off));
    assert_eq!(FruitOverride::parse("force"), None);
}
