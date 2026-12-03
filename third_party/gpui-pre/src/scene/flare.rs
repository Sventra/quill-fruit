// Added by the Quill project (2026). See third_party/gpui-pre/QUILL-CHANGES.md.
//! QUILL: a procedural flare fill, drawn by its own shader on every backend
//! (Quill's Fruit design background; docs/decisions/fruit-design.md).
//!
//! The fragment shaders are line-by-line ports of `quill::fruit::flare`:
//! five colours bowed along an arc, a domain-warped noise field for
//! flame-like streaks, two travelling bursts and grain, at time `time`.
//! The primitive reads nothing under it, so it batches and draws like a
//! quad.

use super::{DrawOrder, Primitive};
use crate::{Bounds, ContentMask, ScaledPixels};

/// One flare over `bounds`, clipped by `content_mask`.
#[derive(Debug, Copy, Clone, PartialEq)]
#[repr(C)]
pub struct FlareQuad {
    /// The quad's place in the scene's drawing order.
    pub order: DrawOrder,
    /// Aligns `bounds` to 8 bytes.
    pub pad: u32,
    /// Where the flare is drawn, device pixels.
    pub bounds: Bounds<ScaledPixels>,
    /// The clip in force where it was painted.
    pub content_mask: ContentMask<ScaledPixels>,
    /// The five colours, sRGB 0..1 with alpha 1: Sky, Blush, Flare, Pulse,
    /// Night.
    pub colors: [[f32; 4]; 5],
    /// The flare's clock, seconds; it repeats every 60.
    pub time: f32,
    /// Flare strength, 0..2.
    pub flare: f32,
    /// Grain, 0..2.
    pub grain: f32,
    /// 0: the glow comes from the top; 1: from the bottom.
    pub glow_from_bottom: u32,
    /// Device pixels per logical pixel, so the grain keeps its size on
    /// screen.
    pub scale_factor: f32,
    /// Keeps the struct a multiple of 8 bytes.
    pub pad2: u32,
}

impl From<FlareQuad> for Primitive {
    fn from(flare: FlareQuad) -> Self {
        Primitive::Flare(flare)
    }
}

/// What a flare draws, as `Window::paint_flare` takes it.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct FlareStyle {
    /// Sky, Blush, Flare, Pulse, Night, in sRGB.
    pub colors: [crate::Rgba; 5],
    /// The flare's clock, seconds; it repeats every 60.
    pub time: f32,
    /// Flare strength, 0..2.
    pub flare: f32,
    /// Grain, 0..2.
    pub grain: f32,
    /// Whether the glow comes from the bottom edge.
    pub glow_from_bottom: bool,
}
