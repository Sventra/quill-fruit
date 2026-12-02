//! The one rule for Fruit design: the stored switch and the demo override in,
//! what every window draws out. Feature code never asks whether Fruit is on;
//! the places that differ ask this module (the layout, the glass material,
//! the night theme, the wallpaper), so with Fruit off each of them returns
//! exactly what it returned before Fruit existed.
#![deny(clippy::indexing_slicing)]

use super::flare::FlareSpec;
use super::prefs::FruitPrefs;
use crate::glass::Material;
use crate::layout_style::LayoutStyle;

/// `QUILL_FRUIT`, for demos and captures: it wins over the stored switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FruitOverride {
    Off,
    On,
}

impl FruitOverride {
    /// `off` or `on`, in any case, with spaces around.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "off" => Some(Self::Off),
            "on" => Some(Self::On),
            _ => None,
        }
    }

    /// Read once: it never changes after launch.
    pub fn from_env() -> Option<Self> {
        static VALUE: std::sync::OnceLock<Option<FruitOverride>> = std::sync::OnceLock::new();
        *VALUE.get_or_init(|| {
            std::env::var("QUILL_FRUIT")
                .ok()
                .and_then(|value| Self::parse(&value))
        })
    }
}

/// What every window draws: today's Quill, or Fruit with its flare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FruitLook {
    Off,
    On(FlareSpec),
}

impl FruitLook {
    pub fn is_on(self) -> bool {
        matches!(self, FruitLook::On(_))
    }
}

/// The look in force: the override when one is set, else the switch.
pub fn resolve(prefs: &FruitPrefs, overridden: Option<FruitOverride>) -> FruitLook {
    let on = match overridden {
        Some(FruitOverride::On) => true,
        Some(FruitOverride::Off) => false,
        None => prefs.enabled,
    };
    if on {
        FruitLook::On(FlareSpec::from(prefs))
    } else {
        FruitLook::Off
    }
}

/// The layout a window uses: Floating's cards while Fruit is on, the stored
/// choice otherwise (which is kept, and comes back when Fruit goes off).
pub fn layout(stored: LayoutStyle, look: FruitLook) -> LayoutStyle {
    match look {
        FruitLook::On(_) => LayoutStyle::Floating,
        FruitLook::Off => stored,
    }
}

/// The glass material: glass while Fruit is on. The system's readings
/// (Reduce Transparency, contrast, power) still apply on top, in
/// `crate::glass::resolve`.
pub fn material(stored: Material, look: FruitLook) -> Material {
    match look {
        FruitLook::On(_) => Material::Glass,
        FruitLook::Off => stored,
    }
}

/// Whether the app shows its night theme whatever the schedule says: Fruit
/// is dark only.
pub fn forces_night(look: FruitLook) -> bool {
    look.is_on()
}

#[cfg(test)]
#[path = "resolve_tests.rs"]
mod tests;
