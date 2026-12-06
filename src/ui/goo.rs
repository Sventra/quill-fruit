//! A gooey drip: a drop pulled out of one end of a round-capped capsule,
//! or a bar pulled off the top of a wide one, the way a liquid lets go
//! (the reference is a drop pulled out of the end of a record bar). The
//! drop leaves full size, joined to its capsule by a neck that thins to a
//! thread and snaps; the drop then springs back to its rest a little
//! nearer and shrinks from a stretched oval to round. Timings and sizes
//! are measured off that reference, in units of the capsule's thickness.
//!
//! The pieces are distance fields joined with a smooth minimum
//! (`goo_field`): the neck, its fillets and the snap come from how far
//! apart the pieces are and how wide the blend is, not from a drawn waist.
//! The blend is held until the snap and released right after, so the
//! settled shape is exactly the capsule and the drop.
#![deny(clippy::indexing_slicing)]

use super::goo_field::{self, Rect, circle, ellipse, rounded_box, smin, smin_pull};
use gpui_kit::*;
use std::time::Duration;

/// Which end of the anchor the drop leaves from. The AI drop uses the
/// top; the other ends are for the drips that come next.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui) enum Edge {
    Top,
    Right,
    Bottom,
    Left,
}

impl Edge {
    /// The unit step away from the anchor, in screen axes (y down).
    fn direction(self) -> (f32, f32) {
        match self {
            Self::Top => (0.0, -1.0),
            Self::Right => (1.0, 0.0),
            Self::Bottom => (0.0, 1.0),
            Self::Left => (-1.0, 0.0),
        }
    }

    fn vertical(self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }
}

/// One drip: the anchor capsule's box and the end the drop leaves from.
/// The drop's size and resting place follow from the capsule's thickness.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui) struct Drip {
    pub(in crate::ui) edge: Edge,
    /// The anchor box's size; its end at `edge` is a round cap whose
    /// diameter is the box's cross size.
    pub(in crate::ui) anchor: (f32, f32),
}

/// The whole motion, out to settled.
pub(in crate::ui) const DRIP: Duration = Duration::from_millis(900);

/// Going back in: quicker than coming out.
pub(in crate::ui) const DRIP_BACK: Duration = Duration::from_millis(600);

/// Seconds into the motion where the waist snaps.
const SNAP: f32 = 0.23;

/// The settled drop's diameter, in capsule thicknesses.
const DROP: f32 = 0.94;

/// Between the capsule's end and the settled drop, in thicknesses.
const GAP: f32 = 0.18;

/// The drop just after the snap: stretched along the pull.
const SNAP_ALONG: f32 = 1.17;
const SNAP_CROSS: f32 = 1.01;

/// The drop's centre at the snap, from the cap's centre, in thicknesses.
const SNAP_CENTER: f32 = 1.33;

/// The drip at one moment, in the anchor box's coordinates (its top-left
/// corner at 0, 0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui) struct DripFrame {
    /// The drop's box: left, top, width, height (an ellipse in it).
    pub(in crate::ui) drop: Rect,
    /// How wide the capsule and the drop blend into one, in pixels.
    pub(in crate::ui) blend: f32,
    /// How far the drop's content has opened, 0 (a sliver) to 1.
    pub(in crate::ui) content: f32,
    /// The goo's opacity: 1 while it moves, fading out once settled so the
    /// real capsule and drop underneath show.
    pub(in crate::ui) goo: f32,
}

/// Where the drop starts, its centre from the cap's centre, in
/// thicknesses: inside the capsule.
const START: f32 = 0.3;

/// How long after the snap the blend is let go.
const RELEASE: f32 = 0.12;

/// `t` within `[start, end]`, as 0 to 1.
fn span(t: f32, start: f32, end: f32) -> f32 {
    ((t - start) / (end - start)).clamp(0.0, 1.0)
}

fn ease_in_out(t: f32) -> f32 {
    if t < 0.5 {
        2.0 * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
    }
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(2)
}

/// The pull before the snap: slowing, but still moving when the thread
/// breaks (an eased stop would let the neck thicken again just before).
fn pull(t: f32) -> f32 {
    0.7 * ease_out(t) + 0.3 * t
}

/// A damped spring from `from` to `to`, `t` seconds after release.
fn spring(from: f32, to: f32, t: f32) -> f32 {
    to + (from - to) * (-3.4 * t).exp() * (7.9 * t).cos()
}

/// The blend held until the snap at `held`, then let go over `RELEASE`;
/// `s` is seconds into the motion.
fn released(held: f32, s: f32) -> f32 {
    held * (1.0 - ease_out(span(s - SNAP, 0.0, RELEASE)))
}

impl Drip {
    /// The cap's centre and the anchor's thickness.
    fn cap_center(&self) -> ((f32, f32), f32) {
        let (dx, dy) = self.edge.direction();
        let (along, cross) = if self.edge.vertical() {
            (self.anchor.1, self.anchor.0)
        } else {
            self.anchor
        };
        let middle = (self.anchor.0 / 2.0, self.anchor.1 / 2.0);
        let inset = along / 2.0 - cross / 2.0;
        ((middle.0 + dx * inset, middle.1 + dy * inset), cross)
    }

    /// An ellipse's box around `center`, `along` the drip's axis and
    /// `cross` it.
    fn ellipse_box(&self, center: (f32, f32), along: f32, cross: f32) -> Rect {
        let (w, h) = if self.edge.vertical() {
            (cross, along)
        } else {
            (along, cross)
        };
        (center.0 - w / 2.0, center.1 - h / 2.0, w, h)
    }

    /// The blend while the drop is pulled: the neck is a thread at the
    /// snap, where the drop stands this far (in thicknesses) off the cap.
    fn held_blend(thick: f32) -> f32 {
        2.0 * (SNAP_CENTER - 0.5 - SNAP_ALONG / 2.0) * thick
    }

    /// The drip at `progress`, 0 (inside the anchor) to 1 (settled).
    pub(in crate::ui) fn frame(&self, progress: f32) -> DripFrame {
        let s = progress.clamp(0.0, 1.0) * DRIP.as_secs_f32();
        let (dir_x, dir_y) = self.edge.direction();
        let (c1, thick) = self.cap_center();
        let rest_center = 0.5 + GAP + DROP / 2.0;
        // Centre (from the cap's centre) and size along and across, in
        // thicknesses.
        let (center, along, cross) = if s < SNAP {
            let u = s / SNAP;
            (
                START + (SNAP_CENTER - START) * pull(u),
                1.0 + (SNAP_ALONG - 1.0) * u,
                1.0 + (SNAP_CROSS - 1.0) * u,
            )
        } else {
            let t = s - SNAP;
            let settle = 1.0 - ease_in_out(span(t, 0.0, 0.45));
            (
                spring(SNAP_CENTER, rest_center, t),
                DROP + (SNAP_ALONG - DROP) * settle,
                DROP + (SNAP_CROSS - DROP) * settle,
            )
        };
        let c2 = (c1.0 + dir_x * center * thick, c1.1 + dir_y * center * thick);
        DripFrame {
            drop: self.ellipse_box(c2, along * thick, cross * thick),
            blend: released(Self::held_blend(thick), s),
            content: ease_out(span(s, 0.27, 0.62)),
            goo: 1.0 - span(s, 0.72, 0.9),
        }
    }
}

/// The box around two boxes, grown by `margin`.
fn around((l1, t1, w1, h1): Rect, (l2, t2, w2, h2): Rect, margin: f32) -> Rect {
    let (left, top) = (l1.min(l2) - margin, t1.min(t2) - margin);
    let (right, bottom) = (
        (l1 + w1).max(l2 + w2) + margin,
        (t1 + h1).max(t2 + h2) + margin,
    );
    (left, top, right - left, bottom - top)
}

/// The whole goo (the anchor capsule and the drop, blended) as one shape
/// in `color`, painted over the anchor box it is measured in: lay it as an
/// absolute, full-size child of that box.
pub(in crate::ui) fn silhouette(drip: Drip, frame: DripFrame, color: Hsla) -> impl IntoElement {
    let (w, h) = drip.anchor;
    let anchor = (0.0, 0.0, w, h);
    let radius = w.min(h) / 2.0;
    let (drop, blend) = (frame.drop, frame.blend);
    let field = move |x, y| {
        smin(
            rounded_box(x, y, anchor, radius),
            ellipse(x, y, drop),
            blend,
        )
    };
    let area = around(anchor, drop, blend + 4.0);
    goo_field::paint(move |_| (field, area), 1.0, color.opacity(frame.goo))
}

/// A wide drip: a bar pulled off the top of a wide capsule (the reply bar
/// out of the message field). It rises out of the capsule's middle as a
/// short blob that widens as it goes; a small bump on each side (the
/// "nubs") holds the neck to one central thread, which snaps on the round
/// drop's clock (`DRIP`, `SNAP`, the same spring), and the bar then
/// springs out to the capsule's width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui) struct Sheet {
    /// The settled bar's height.
    pub(in crate::ui) bar: f32,
    /// Between the settled bar and the anchor's top.
    pub(in crate::ui) gap: f32,
}

/// The sheet at one moment, in the anchor box's coordinates (its top-left
/// at 0, 0; the bar lies above it, at negative y).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui) struct SheetFrame {
    /// The bar's top and height.
    pub(in crate::ui) bar_top: f32,
    pub(in crate::ui) bar_height: f32,
    /// The bar's width as a share of the anchor's, centred on it.
    pub(in crate::ui) bar_span: f32,
    /// How far each nub stands out of its capsule (negative: inside).
    pub(in crate::ui) nub: f32,
    /// How wide the bar and the anchor blend into one at the middle.
    pub(in crate::ui) blend: f32,
    /// How far the bar's content has opened, 0 (a sliver) to 1.
    pub(in crate::ui) content: f32,
    /// The goo's opacity, as `DripFrame::goo`.
    pub(in crate::ui) goo: f32,
    /// How much of the bar's room the layout keeps, 0 to 1.
    pub(in crate::ui) room: f32,
}

/// The bar's overshoot past its rest at the snap, in gaps.
const SHEET_OVERSHOOT: f32 = 1.6;
/// The bar's stretch along the pull at the snap.
const SHEET_STRETCH: f32 = 0.12;
/// The bar's width, as a share of the anchor's, as it leaves and at the
/// snap.
const SHEET_START_SPAN: f32 = 0.22;
const SHEET_SNAP_SPAN: f32 = 0.45;
/// Seconds after the snap by which the bar is exactly the anchor's width
/// (before the goo fades into the glass).
const SPAN_SETTLE: f32 = 0.45;
/// The sheet's field is traced every this many pixels: a wide field is
/// many samples a frame, and at these radii 2 px is still well under a
/// pixel off the true outline.
const SHEET_STEP: f32 = 2.0;
/// How far each nub stands out at the snap, in gaps.
const NUB: f32 = 0.375;

impl Sheet {
    /// The blend that joins each nub to its capsule: the nub hides inside
    /// at `-nub_blend`.
    fn nub_blend(&self) -> f32 {
        self.gap
    }

    /// The blend while the bar is pulled: the neck between the nubs is a
    /// thread at the snap.
    fn held_blend(&self) -> f32 {
        let tip = NUB * self.gap;
        let apart = self.gap * SHEET_OVERSHOOT - 2.0 * tip - 2.0 * smin_pull(tip, self.nub_blend());
        2.0 * apart.max(0.0)
    }

    /// The sheet at `progress`, 0 (inside the anchor) to 1 (settled).
    pub(in crate::ui) fn frame(&self, progress: f32) -> SheetFrame {
        let s = progress.clamp(0.0, 1.0) * DRIP.as_secs_f32();
        let rest_bottom = -self.gap;
        let snap_bottom = -self.gap * SHEET_OVERSHOOT;
        let hidden = -self.nub_blend();
        let tip = NUB * self.gap;
        let (bottom, stretch, bar_span, nub) = if s < SNAP {
            let u = s / SNAP;
            // Out of the anchor's middle.
            let start = self.bar / 2.0;
            (
                start + (snap_bottom - start) * ease_out(u),
                SHEET_STRETCH * u,
                SHEET_START_SPAN + (SHEET_SNAP_SPAN - SHEET_START_SPAN) * ease_out(u),
                hidden + (tip - hidden) * ease_out(u),
            )
        } else {
            let t = s - SNAP;
            let settle = 1.0 - ease_in_out(span(t, 0.0, 0.45));
            (
                spring(snap_bottom, rest_bottom, t),
                SHEET_STRETCH * settle,
                // Damped to exactly full width before the glass shows.
                1.0 + (SHEET_SNAP_SPAN - 1.0)
                    * (-7.0 * t).exp()
                    * (6.0 * t).cos()
                    * (1.0 - span(t, 0.0, SPAN_SETTLE)),
                // Back inside on the blend's clock, so no bump outlives it.
                tip + (hidden - tip) * ease_out(span(t, 0.0, RELEASE)),
            )
        };
        let height = self.bar * (1.0 + stretch);
        SheetFrame {
            bar_top: bottom - height,
            bar_height: height,
            bar_span,
            nub,
            blend: released(self.held_blend(), s),
            content: ease_out(span(s, 0.27, 0.62)),
            goo: 1.0 - span(s, 0.72, 0.9),
            room: ease_out(span(s, 0.0, SNAP + 0.1)),
        }
    }
}

/// The whole sheet goo (the anchor, the bar, the nubs and the neck) as one
/// shape in `color`, over the anchor box it is measured in: lay it as an
/// absolute, full-size child of that box. `radius` rounds the anchor's
/// corners.
pub(in crate::ui) fn sheet_silhouette(
    sheet: Sheet,
    frame: SheetFrame,
    radius: f32,
    color: Hsla,
) -> impl IntoElement {
    goo_field::paint(
        move |(w, h)| {
            let bar_w = w * frame.bar_span;
            let bar = ((w - bar_w) / 2.0, frame.bar_top, bar_w, frame.bar_height);
            let area = around((0.0, 0.0, w, h), bar, frame.blend + 8.0);
            (sheet_field(sheet, frame, (w, h), radius), area)
        },
        SHEET_STEP,
        color.opacity(frame.goo),
    )
}

/// The sheet's distance field over an anchor `size` big.
fn sheet_field(
    sheet: Sheet,
    frame: SheetFrame,
    (w, h): (f32, f32),
    radius: f32,
) -> impl Fn(f32, f32) -> f32 + 'static {
    let cx = w / 2.0;
    let bar_w = w * frame.bar_span;
    let bar = ((w - bar_w) / 2.0, frame.bar_top, bar_w, frame.bar_height);
    let bar_bottom = frame.bar_top + frame.bar_height;
    let nub_r = sheet.bar.min(2.0 * radius) * 0.3;
    let nub_blend = sheet.nub_blend();
    // The neck's blend is widest at the middle, falling off to the nubs'.
    let sigma = nub_r.max(bar_w / 8.0);
    let anchor = (0.0, 0.0, w, h);
    move |x, y| {
        let off = (x - cx) / sigma;
        // Past four sigmas the neck's blend is below the nubs' anyway.
        let k = if off.abs() < 4.0 {
            nub_blend.max(frame.blend * (-off * off / 2.0).exp())
        } else {
            nub_blend
        };
        let low = smin(
            rounded_box(x, y, anchor, radius),
            circle(x, y, (cx, nub_r - frame.nub), nub_r),
            nub_blend,
        );
        let high = smin(
            rounded_box(x, y, bar, sheet.bar / 2.0),
            circle(x, y, (cx, bar_bottom + frame.nub - nub_r), nub_r),
            nub_blend,
        );
        smin(low, high, k)
    }
}

/// `QUILL_DRIP_AT=<0..1>` (demo-capture builds): every drip holds at that
/// point of its motion, so a capture can show a single frame of it.
pub(in crate::ui) fn demo_drip_at() -> Option<f32> {
    #[cfg(feature = "demo-capture")]
    {
        static AT: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
        *AT.get_or_init(|| std::env::var("QUILL_DRIP_AT").ok()?.trim().parse().ok())
    }
    #[cfg(not(feature = "demo-capture"))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{DRIP, DROP, Drip, Edge, GAP, SNAP, Sheet};
    use crate::ui::goo_field::{contour, ellipse, rounded_box, smin};

    fn up() -> Drip {
        Drip {
            edge: Edge::Top,
            anchor: (44.0, 44.0),
        }
    }

    fn center(b: (f32, f32, f32, f32)) -> (f32, f32) {
        (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0)
    }

    /// How many separate pieces the drip's goo is at `progress`.
    fn pieces(progress: f32) -> usize {
        let frame = up().frame(progress);
        let field = |x, y| {
            smin(
                rounded_box(x, y, (0.0, 0.0, 44.0, 44.0), 22.0),
                ellipse(x, y, frame.drop),
                frame.blend,
            )
        };
        contour(field, (-30.0, -100.0, 104.0, 160.0), 0.5).len()
    }

    #[test]
    fn the_drop_leaves_full_size_and_settles_round_above_the_anchor() {
        let (_, _, w, h) = up().frame(0.0).drop;
        assert!((w - 44.0).abs() < 0.5 && (h - 44.0).abs() < 0.5, "{w}x{h}");
        let (left, top, w, h) = up().frame(1.0).drop;
        assert!(
            (w - 44.0 * DROP).abs() < 0.5 && (h - 44.0 * DROP).abs() < 0.5,
            "{w}x{h}"
        );
        assert!((left + w / 2.0 - 22.0).abs() < 0.01);
        let gap = 0.0 - (top + h);
        assert!((gap - 44.0 * GAP).abs() < 0.8, "gap {gap}");
        assert_eq!(up().frame(1.0).blend, 0.0);
    }

    #[test]
    fn one_piece_until_the_snap_then_two_that_never_join_again() {
        let snap = SNAP / DRIP.as_secs_f32();
        for n in 0..20 {
            let p = snap * n as f32 / 20.0;
            assert_eq!(pieces(p * 0.97), 1, "at {p}");
        }
        for n in 0..=40 {
            let p = snap + 0.01 + (1.0 - snap - 0.01) * n as f32 / 40.0;
            assert_eq!(pieces(p), 2, "at {p}");
        }
        let (_, _, w, h) = up().frame(snap + 0.01).drop;
        assert!(h > w * 1.1, "stretched along the pull: {w}x{h}");
    }

    #[test]
    fn the_content_opens_after_the_snap_and_the_goo_fades_at_the_end() {
        assert_eq!(up().frame(0.2).content, 0.0);
        assert_eq!(up().frame(1.0).content, 1.0);
        assert_eq!(up().frame(0.5).goo, 1.0);
        assert_eq!(up().frame(1.0).goo, 0.0);
    }

    #[test]
    fn a_right_drip_travels_right() {
        let drip = Drip {
            edge: Edge::Right,
            anchor: (120.0, 40.0),
        };
        let (x, y) = center(drip.frame(1.0).drop);
        assert!(
            (x - (120.0 + 40.0 * GAP + 40.0 * DROP / 2.0)).abs() < 0.8,
            "{x}"
        );
        assert!((y - 20.0).abs() < 0.01);
    }

    fn sheet() -> Sheet {
        Sheet {
            bar: 48.0,
            gap: 8.0,
        }
    }

    /// How many separate pieces the sheet's goo is at `progress`, over a
    /// 400 x 44 field.
    fn sheet_pieces(progress: f32) -> usize {
        let frame = sheet().frame(progress);
        let field = super::sheet_field(sheet(), frame, (400.0, 44.0), 22.0);
        contour(field, (-40.0, -110.0, 480.0, 170.0), 1.0).len()
    }

    #[test]
    fn a_sheet_rises_from_inside_snaps_and_settles_a_gap_above() {
        let start = sheet().frame(0.0);
        assert!(start.bar_top + start.bar_height > 0.0, "starts inside");
        let snap = SNAP / DRIP.as_secs_f32();
        assert_eq!(sheet_pieces(snap * 0.6), 1);
        assert_eq!(sheet_pieces(snap * 0.95), 1);
        for n in 0..=20 {
            let p = snap + 0.01 + (1.0 - snap - 0.01) * n as f32 / 20.0;
            assert_eq!(sheet_pieces(p), 2, "at {p}");
        }
        let rest = sheet().frame(1.0);
        assert!((rest.bar_top + rest.bar_height + 8.0).abs() < 0.5);
        assert!((rest.bar_height - 48.0).abs() < 0.5);
        assert!((rest.bar_span - 1.0).abs() < 1e-4, "{}", rest.bar_span);
        assert!(rest.nub < -7.9, "nubs back inside: {}", rest.nub);
        let released = sheet().frame((SNAP + super::RELEASE) / DRIP.as_secs_f32());
        assert!(released.nub < -7.9, "nubs hidden once the blend is let go");
        assert_eq!((rest.goo, rest.content, rest.room), (0.0, 1.0, 1.0));
    }
}
