//! Fruit design (Settings › Appearance › Fruit design): glass chrome over a
//! grainy flare in colours the person picks. The stored choice, the one rule
//! that turns it into what every window draws, and the flare formula. Pure
//! data and pure functions; the UI side is `ui/fruit`
//! (docs/decisions/fruit-design.md).
#![deny(clippy::indexing_slicing)]

pub mod brightness;
pub mod flare;
pub mod prefs;
pub mod resolve;

pub use prefs::is_integrated_gpu;
pub use prefs::{
    FruitGlass, FruitLayout, FruitMotion, FruitPalette, FruitPrefs, GlowFrom, PRESETS, TextOnGlass,
};
pub use resolve::{FruitLook, FruitOverride, forces_night, layout, material, resolve};
