//! What the person picked for Fruit design, saved in appearance_prefs.json
//! with the other appearance choices. Every field has a default and is
//! clamped when read, so a file from an older build, or one edited by hand,
//! still loads (docs/decisions/fruit-design.md).
#![deny(clippy::indexing_slicing)]

use serde::{Deserialize, Serialize};

/// The highest flare strength and grain, in percent.
const MAX_PCT: u16 = 200;

/// The background's five colours, from the glow's edge to the far side:
/// Sky, Blush, Flare, Pulse, Night (0xRRGGBB).
pub type Colors = [u32; 5];

/// The named palettes, or the person's own five colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FruitPalette {
    #[default]
    Solar,
    Aurora,
    Ember,
    Lagoon,
    Mono,
    Custom,
}

/// The edge the glow comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GlowFrom {
    #[default]
    Top,
    Bottom,
}

/// The presets' colours, in the order Settings shows them.
pub const PRESETS: [(FruitPalette, Colors); 5] = [
    (
        FruitPalette::Solar,
        [0xefe6ff, 0xffb8cf, 0xff2a6d, 0x4b4bd8, 0x110d22],
    ),
    (
        FruitPalette::Aurora,
        [0xd9fff2, 0x7af5c8, 0x20c997, 0x3a5bd9, 0x07121c],
    ),
    (
        FruitPalette::Ember,
        [0xfff1d6, 0xffc46b, 0xff5a1f, 0x8a1c3c, 0x140a0a],
    ),
    (
        FruitPalette::Lagoon,
        [0xe3f6ff, 0x8fd8ff, 0x2f9bff, 0x6a3df0, 0x070c1d],
    ),
    (
        FruitPalette::Mono,
        [0xf2f2f7, 0xc7c7cc, 0x8e8e93, 0x3a3a3c, 0x0a0a0c],
    ),
];

/// A preset's colours; `Custom` has none of its own.
fn preset(palette: FruitPalette) -> Option<Colors> {
    PRESETS
        .iter()
        .find(|(name, _)| *name == palette)
        .map(|(_, colors)| *colors)
}

/// Solar's colours, the default everywhere a palette is missing.
const SOLAR: Colors = [0xefe6ff, 0xffb8cf, 0xff2a6d, 0x4b4bd8, 0x110d22];

/// Appearance › Fruit design. Off by default. Read field by field
/// ([`FruitPrefs::deserialize`]): a missing or malformed field takes its
/// default and the others still load, and so does the rest of the
/// appearance file around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct FruitPrefs {
    /// The switch.
    pub enabled: bool,
    pub palette: FruitPalette,
    /// The person's own colours, used while `palette` is `Custom`.
    pub custom: Colors,
    /// How far the flares reach, percent (0 to 200).
    pub flare_pct: u16,
    /// How much grain scatters the bands, percent (0 to 200).
    pub grain_pct: u16,
    pub glow_from: GlowFrom,
}

impl Default for FruitPrefs {
    fn default() -> Self {
        Self {
            enabled: false,
            palette: FruitPalette::Solar,
            custom: SOLAR,
            flare_pct: 100,
            grain_pct: 100,
            glow_from: GlowFrom::Top,
        }
    }
}

impl<'de> Deserialize<'de> for FruitPrefs {
    /// Never fails: a hand-edited value this build can't read (a negative
    /// or huge strength, a colour written as text, a palette it doesn't
    /// know, or no object at all) takes that field's default, so one bad
    /// value can't reset the person's whole appearance file.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde_json::Value;
        let value = Value::deserialize(deserializer)?;
        let fallback = Self::default();
        let field = |name: &str| value.get(name).cloned();
        fn parse<T: serde::de::DeserializeOwned>(value: &Value, name: &str) -> Option<T> {
            serde_json::from_value(value.get(name)?.clone()).ok()
        }
        let pct = |name: &str, default: u16| {
            field(name)
                .and_then(|v| v.as_u64())
                .map_or(default, |n| n.min(u64::from(MAX_PCT)) as u16)
        };
        Ok(Self {
            enabled: field("enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(fallback.enabled),
            palette: parse(&value, "palette").unwrap_or(fallback.palette),
            custom: parse(&value, "custom").unwrap_or(fallback.custom),
            flare_pct: pct("flare_pct", fallback.flare_pct),
            grain_pct: pct("grain_pct", fallback.grain_pct),
            glow_from: parse(&value, "glow_from").unwrap_or(fallback.glow_from),
        })
    }
}

impl FruitPrefs {
    /// The five colours in force, each masked to 0xRRGGBB.
    pub fn colors(&self) -> Colors {
        preset(self.palette)
            .unwrap_or(self.custom)
            .map(|rgb| rgb & 0xFF_FFFF)
    }

    /// Flare strength, 0.0 to 2.0.
    pub fn flare(&self) -> f32 {
        f32::from(self.flare_pct.min(MAX_PCT)) / 100.0
    }

    /// Grain, 0.0 to 2.0.
    pub fn grain(&self) -> f32 {
        f32::from(self.grain_pct.min(MAX_PCT)) / 100.0
    }

    /// One colour changed: the palette becomes `Custom`, starting from the
    /// colours shown. An index past the fifth changes nothing.
    pub fn with_color(self, index: usize, rgb: u32) -> Self {
        let mut custom = self.colors();
        let Some(slot) = custom.get_mut(index) else {
            return self;
        };
        *slot = rgb & 0xFF_FFFF;
        Self {
            palette: FruitPalette::Custom,
            custom,
            ..self
        }
    }

    /// Custom, starting from the colours shown now.
    pub fn as_custom(self) -> Self {
        Self {
            palette: FruitPalette::Custom,
            custom: self.colors(),
            ..self
        }
    }

    /// A palette chosen; the custom colours are kept for when Custom is
    /// chosen again.
    pub fn with_palette(self, palette: FruitPalette) -> Self {
        Self { palette, ..self }
    }
}

#[cfg(test)]
#[path = "prefs_tests.rs"]
mod tests;
