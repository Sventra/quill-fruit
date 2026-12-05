//! A gooey drip: a drop pulled out of one end of a round-capped capsule
//! (the "record button out of the bar" motion). The drop leaves full size
//! with a waist that pinches to a thread and snaps; the drop then shrinks
//! from a stretched oval to round, recoiling toward the capsule while the
//! capsule's end bulges after it and springs back. Timings and sizes are
//! measured off that reference, in units of the capsule's thickness.
//!
//! Pure geometry plus one painter (`silhouette`): the capsule, the waist and
//! the drop are one shape with one fill (nonzero winding, so overlaps
//! don't show), which any capsule can drip from any end.
#![deny(clippy::indexing_slicing)]

use gpui_kit::*;
use std::f32::consts::PI;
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

/// The capsule end's bulge after the drop, at most.
const BULGE: f32 = 0.085;

/// The drip at one moment, in the anchor box's coordinates (its top-left
/// corner at 0, 0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui) struct DripFrame {
    /// The drop's box: left, top, width, height (an ellipse in it).
    pub(in crate::ui) drop: (f32, f32, f32, f32),
    /// The anchor's cap, bulged toward the drop: an ellipse's box.
    pub(in crate::ui) cap: (f32, f32, f32, f32),
    /// The waist between the cap and the drop, until it snaps.
    pub(in crate::ui) neck: Option<Neck>,
    /// How far the drop's content has opened, 0 (a sliver) to 1.
    pub(in crate::ui) content: f32,
    /// The goo's opacity: 1 while it moves, fading out once settled so the
    /// real capsule and drop underneath show.
    pub(in crate::ui) goo: f32,
}

/// A metaball waist: from `a1` on the cap to `b1` on the drop, across, and
/// from `b2` back to `a2`, each side a cubic curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui) struct Neck {
    a1: (f32, f32),
    a1_handle: (f32, f32),
    b1: (f32, f32),
    b1_handle: (f32, f32),
    b2: (f32, f32),
    b2_handle: (f32, f32),
    a2: (f32, f32),
    a2_handle: (f32, f32),
}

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

fn at(center: (f32, f32), radius: f32, angle: f32) -> (f32, f32) {
    (
        center.0 + radius * angle.cos(),
        center.1 + radius * angle.sin(),
    )
}

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt()
}

/// The metaball waist between two circles. `spread` (0 to 1) is how much
/// of each circle it holds: 0 pinches it to a thread. `None` when one
/// circle is inside the other.
fn metaball(c1: (f32, f32), r1: f32, c2: (f32, f32), r2: f32, spread: f32) -> Option<Neck> {
    const HANDLE: f32 = 2.4;
    let d = distance(c1, c2);
    if d <= (r1 - r2).abs() || d <= f32::EPSILON {
        return None;
    }
    let (u1, u2) = if d < r1 + r2 {
        (
            ((r1 * r1 + d * d - r2 * r2) / (2.0 * r1 * d))
                .clamp(-1.0, 1.0)
                .acos(),
            ((r2 * r2 + d * d - r1 * r1) / (2.0 * r2 * d))
                .clamp(-1.0, 1.0)
                .acos(),
        )
    } else {
        (0.0, 0.0)
    };
    let between = (c2.1 - c1.1).atan2(c2.0 - c1.0);
    let max_spread = ((r1 - r2) / d).clamp(-1.0, 1.0).acos();
    let angle1 = between + u1 + (max_spread - u1) * spread;
    let angle2 = between - u1 - (max_spread - u1) * spread;
    let angle3 = between + PI - u2 - (PI - u2 - max_spread) * spread;
    let angle4 = between - PI + u2 + (PI - u2 - max_spread) * spread;
    let p1 = at(c1, r1, angle1);
    let p2 = at(c1, r1, angle2);
    let p3 = at(c2, r2, angle3);
    let p4 = at(c2, r2, angle4);
    let handle =
        (spread * HANDLE).min(distance(p1, p3) / (r1 + r2)) * (d * 2.0 / (r1 + r2)).min(1.0);
    Some(Neck {
        a1: p1,
        a1_handle: at(p1, r1 * handle, angle1 - PI / 2.0),
        b1: p3,
        b1_handle: at(p3, r2 * handle, angle3 + PI / 2.0),
        b2: p4,
        b2_handle: at(p4, r2 * handle, angle4 - PI / 2.0),
        a2: p2,
        a2_handle: at(p2, r1 * handle, angle2 + PI / 2.0),
    })
}

/// A damped spring from `from` to `to`, `t` seconds after release.
fn spring(from: f32, to: f32, t: f32) -> f32 {
    to + (from - to) * (-3.4 * t).exp() * (7.9 * t).cos()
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
    fn ellipse_box(&self, center: (f32, f32), along: f32, cross: f32) -> (f32, f32, f32, f32) {
        let (w, h) = if self.edge.vertical() {
            (cross, along)
        } else {
            (along, cross)
        };
        (center.0 - w / 2.0, center.1 - h / 2.0, w, h)
    }

    /// The drip at `progress`, 0 (inside the anchor) to 1 (settled).
    pub(in crate::ui) fn frame(&self, progress: f32) -> DripFrame {
        let s = progress.clamp(0.0, 1.0) * DRIP.as_secs_f32();
        let (dir_x, dir_y) = self.edge.direction();
        let (c1, thick) = self.cap_center();
        let r1 = thick / 2.0;
        let rest_center = 0.5 + GAP + DROP / 2.0;
        // Centre (from the cap's centre), size along and across, the
        // cap's bulge, all in thicknesses.
        let (center, along, cross, bulge) = if s < SNAP {
            let u = s / SNAP;
            (
                0.3 + (SNAP_CENTER - 0.3) * ease_out(u),
                1.0 + (SNAP_ALONG - 1.0) * u,
                1.0 + (SNAP_CROSS - 1.0) * u,
                0.0,
            )
        } else {
            let t = s - SNAP;
            let settle = 1.0 - ease_in_out(span(t, 0.0, 0.45));
            (
                spring(SNAP_CENTER, rest_center, t),
                DROP + (SNAP_ALONG - DROP) * settle,
                DROP + (SNAP_CROSS - DROP) * settle,
                BULGE * (PI * span(t, 0.0, 0.6)).sin(),
            )
        };
        let c2 = (c1.0 + dir_x * center * thick, c1.1 + dir_y * center * thick);
        let neck = (s < SNAP)
            .then(|| {
                // The waist holds the drop wide, then pinches to a thread.
                let spread = 0.55 * (1.0 - (s / SNAP).powi(2));
                metaball(c1, r1, c2, thick * cross.min(along) / 2.0, spread)
            })
            .flatten();
        let cap_center = (
            c1.0 + dir_x * bulge * thick / 2.0,
            c1.1 + dir_y * bulge * thick / 2.0,
        );
        DripFrame {
            drop: self.ellipse_box(c2, along * thick, cross * thick),
            cap: self.ellipse_box(cap_center, (1.0 + bulge) * thick, thick),
            neck,
            content: ease_out(span(s, 0.27, 0.62)),
            goo: 1.0 - span(s, 0.72, 0.9),
        }
    }
}

fn shoelace(points: &[(f32, f32)]) -> f32 {
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| a.0 * b.1 - b.0 * a.1)
        .sum()
}

/// The whole goo (the anchor box, its bulged cap, the waist and the drop)
/// as one shape in `color`, painted over the anchor box it is measured in:
/// lay it as an absolute, full-size child of that box. Every piece winds
/// the same way and the fill is nonzero, so overlaps merge into one.
pub(in crate::ui) fn silhouette(drip: Drip, frame: DripFrame, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let origin = bounds.origin;
            let point_at = |(x, y): (f32, f32)| point(origin.x + px(x), origin.y + px(y));
            let mut path = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions {
                fill_rule: FillRule::NonZero,
            }));
            // The anchor box itself, as a capsule: its cross size rounds it.
            let (w, h) = drip.anchor;
            let radius = w.min(h) / 2.0;
            if (w - h).abs() < 0.5 {
                path_ellipse(&mut path, &point_at, (0.0, 0.0, w, h));
            } else if w > h {
                path_ellipse(&mut path, &point_at, (0.0, 0.0, h, h));
                path_ellipse(&mut path, &point_at, (w - h, 0.0, h, h));
                path_rect(&mut path, &point_at, (radius, 0.0, w - h, h));
            } else {
                path_ellipse(&mut path, &point_at, (0.0, 0.0, w, w));
                path_ellipse(&mut path, &point_at, (0.0, h - w, w, w));
                path_rect(&mut path, &point_at, (0.0, radius, w, h - w));
            }
            path_ellipse(&mut path, &point_at, frame.cap);
            path_ellipse(&mut path, &point_at, frame.drop);
            if let Some(neck) = frame.neck {
                let forward = shoelace(&[neck.a1, neck.b1, neck.b2, neck.a2]) >= 0.0;
                let (from, to) = if forward {
                    (
                        [neck.a1, neck.a1_handle, neck.b1_handle, neck.b1],
                        [neck.b2, neck.b2_handle, neck.a2_handle, neck.a2],
                    )
                } else {
                    (
                        [neck.a2, neck.a2_handle, neck.b2_handle, neck.b2],
                        [neck.b1, neck.b1_handle, neck.a1_handle, neck.a1],
                    )
                };
                let [p0, h0, h1, p1] = from;
                let [q0, k0, k1, q1] = to;
                path.move_to(point_at(p0));
                path.cubic_bezier_to(point_at(p1), point_at(h0), point_at(h1));
                path.line_to(point_at(q0));
                path.cubic_bezier_to(point_at(q1), point_at(k0), point_at(k1));
                path.close();
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color.opacity(frame.goo));
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// An ellipse in its box, clockwise on screen.
fn path_ellipse(
    path: &mut PathBuilder,
    point_at: &impl Fn((f32, f32)) -> Point<Pixels>,
    (left, top, w, h): (f32, f32, f32, f32),
) {
    let (rx, ry) = (w / 2.0, h / 2.0);
    let (cx, cy) = (left + rx, top + ry);
    let radii = point(px(rx), px(ry));
    path.move_to(point_at((cx + rx, cy)));
    path.arc_to(radii, px(0.), false, true, point_at((cx - rx, cy)));
    path.arc_to(radii, px(0.), false, true, point_at((cx + rx, cy)));
    path.close();
}

/// A rectangle, wound like the ellipses (clockwise on screen).
fn path_rect(
    path: &mut PathBuilder,
    point_at: &impl Fn((f32, f32)) -> Point<Pixels>,
    (left, top, w, h): (f32, f32, f32, f32),
) {
    path.move_to(point_at((left, top)));
    path.line_to(point_at((left + w, top)));
    path.line_to(point_at((left + w, top + h)));
    path.line_to(point_at((left, top + h)));
    path.close();
}

/// A wide drip: a bar pulled off the top of a wide capsule (the reply bar
/// out of the message field). A round drop's waist would pinch the whole
/// width to one point; here the waist is a band between the two capsules'
/// straight parts that thins from both sides to a thread, on the round
/// drop's clock (`DRIP`, `SNAP`, the same spring).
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
    /// The bar's top and height (it spans the anchor's width).
    pub(in crate::ui) bar_top: f32,
    pub(in crate::ui) bar_height: f32,
    /// How far the anchor's top bulges up after the snap.
    pub(in crate::ui) bulge: f32,
    /// The waist's half-width at its narrowest, as a share of the
    /// straight part's; `None` once it has snapped.
    pub(in crate::ui) waist: Option<f32>,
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

impl Sheet {
    /// The sheet at `progress`, 0 (inside the anchor) to 1 (settled).
    pub(in crate::ui) fn frame(&self, progress: f32) -> SheetFrame {
        let s = progress.clamp(0.0, 1.0) * DRIP.as_secs_f32();
        let rest_bottom = -self.gap;
        let snap_bottom = -self.gap * SHEET_OVERSHOOT;
        let (bottom, stretch, bulge, waist) = if s < SNAP {
            let u = s / SNAP;
            // Out of the anchor's middle, the waist thinning to a thread.
            let start = self.bar / 2.0;
            (
                start + (snap_bottom - start) * ease_out(u),
                SHEET_STRETCH * u,
                0.0,
                Some(1.0 - u * u),
            )
        } else {
            let t = s - SNAP;
            let settle = 1.0 - ease_in_out(span(t, 0.0, 0.45));
            (
                spring(snap_bottom, rest_bottom, t),
                SHEET_STRETCH * settle,
                BULGE * self.bar * (PI * span(t, 0.0, 0.6)).sin(),
                None,
            )
        };
        let height = self.bar * (1.0 + stretch);
        SheetFrame {
            bar_top: bottom - height,
            bar_height: height,
            bulge,
            waist,
            content: ease_out(span(s, 0.27, 0.62)),
            goo: 1.0 - span(s, 0.72, 0.9),
            room: ease_out(span(s, 0.0, SNAP + 0.1)),
        }
    }
}

/// The whole sheet goo (the anchor, its bulge, the waist and the bar) as
/// one shape in `color`, over the anchor box it is measured in: lay it as
/// an absolute, full-size child of that box.
pub(in crate::ui) fn sheet_silhouette(frame: SheetFrame, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let origin = bounds.origin;
            let point_at = |(x, y): (f32, f32)| point(origin.x + px(x), origin.y + px(y));
            let mut path = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions {
                fill_rule: FillRule::NonZero,
            }));
            let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            path_capsule(&mut path, &point_at, (0.0, 0.0, w, h));
            path_capsule(
                &mut path,
                &point_at,
                (0.0, frame.bar_top, w, frame.bar_height),
            );
            if frame.bulge > 0.0 {
                let bw = w * 0.7;
                path_ellipse(&mut path, &point_at, ((w - bw) / 2.0, -frame.bulge, bw, h));
            }
            if let Some(waist) = frame.waist {
                // Between the capsules' straight parts, its sides drawn in
                // toward the middle; clockwise like the capsules.
                let cx = w / 2.0;
                let end = (w / 2.0 - h / 2.0).max(0.0);
                let narrow = end * waist;
                let (low, high) = (h / 2.0, frame.bar_top + frame.bar_height / 2.0);
                let mid = (low + high) / 2.0;
                if high < low {
                    path.move_to(point_at((cx - end, low)));
                    path.cubic_bezier_to(
                        point_at((cx - end, high)),
                        point_at((cx - narrow, mid)),
                        point_at((cx - narrow, mid)),
                    );
                    path.line_to(point_at((cx + end, high)));
                    path.cubic_bezier_to(
                        point_at((cx + end, low)),
                        point_at((cx + narrow, mid)),
                        point_at((cx + narrow, mid)),
                    );
                    path.close();
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color.opacity(frame.goo));
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// A capsule in its box (round ends on its shorter side), clockwise.
fn path_capsule(
    path: &mut PathBuilder,
    point_at: &impl Fn((f32, f32)) -> Point<Pixels>,
    (left, top, w, h): (f32, f32, f32, f32),
) {
    let d = w.min(h);
    if w >= h {
        path_ellipse(path, point_at, (left, top, d, d));
        path_ellipse(path, point_at, (left + w - d, top, d, d));
        path_rect(path, point_at, (left + d / 2.0, top, w - d, h));
    } else {
        path_ellipse(path, point_at, (left, top, d, d));
        path_ellipse(path, point_at, (left, top + h - d, d, d));
        path_rect(path, point_at, (left, top + d / 2.0, w, h - d));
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

    fn up() -> Drip {
        Drip {
            edge: Edge::Top,
            anchor: (44.0, 44.0),
        }
    }

    fn center(b: (f32, f32, f32, f32)) -> (f32, f32) {
        (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0)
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
    }

    #[test]
    fn the_waist_holds_until_the_snap_then_the_drop_is_an_oval() {
        let snap = SNAP / DRIP.as_secs_f32();
        assert!(up().frame(snap * 0.5).neck.is_some());
        assert!(up().frame(snap + 0.01).neck.is_none());
        let (_, _, w, h) = up().frame(snap + 0.01).drop;
        assert!(h > w * 1.1, "stretched along the pull: {w}x{h}");
    }

    #[test]
    fn the_cap_bulges_after_the_drop_and_springs_back() {
        let snap = SNAP / DRIP.as_secs_f32();
        let (_, _, _, h) = up().frame(snap + 0.3 / DRIP.as_secs_f32()).cap;
        assert!(h > 44.0 + 2.0, "bulged: {h}");
        let (_, _, _, h) = up().frame(1.0).cap;
        assert!((h - 44.0).abs() < 0.5, "back: {h}");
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

    #[test]
    fn a_sheet_rises_from_inside_snaps_and_settles_a_gap_above() {
        let sheet = Sheet {
            bar: 48.0,
            gap: 8.0,
        };
        let start = sheet.frame(0.0);
        assert!(start.bar_top + start.bar_height > 0.0, "starts inside");
        assert_eq!(start.waist, Some(1.0));
        let snap = SNAP / DRIP.as_secs_f32();
        assert!(sheet.frame(snap + 0.01).waist.is_none());
        let rest = sheet.frame(1.0);
        assert!((rest.bar_top + rest.bar_height + 8.0).abs() < 0.5);
        assert!((rest.bar_height - 48.0).abs() < 0.5);
        assert_eq!((rest.goo, rest.content, rest.room), (0.0, 1.0, 1.0));
    }
}
