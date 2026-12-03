//! A gooey drip: a drop that swells out of one end of a round-capped
//! capsule, held to it by a metaball neck that pinches thin and snaps,
//! then wobbles from stretched to round as it settles beside it (the
//! "record button out of the bar" motion). Pure geometry plus one
//! painter, so any capsule can drip anything: put the drop and its neck
//! under the anchor, so the drop comes out from inside it.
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

/// One drip's shape: the anchor's round end, the drop it ends as and the
/// space left between them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui) struct Drip {
    pub(in crate::ui) edge: Edge,
    /// The anchor box's size; the drop leaves from the round cap at the
    /// `edge` end, whose diameter is the box's cross size.
    pub(in crate::ui) anchor: (f32, f32),
    /// The settled drop's width and height.
    pub(in crate::ui) drop: (f32, f32),
    /// Between the anchor's end and the settled drop.
    pub(in crate::ui) gap: f32,
}

/// The whole motion: out, snap and settle.
pub(in crate::ui) const DRIP: Duration = Duration::from_millis(780);

/// Where the neck snaps, as a share of the motion.
const SNAP: f32 = 0.34;

/// The drip at one moment, in the anchor box's coordinates (its top-left
/// corner at 0, 0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui) struct DripFrame {
    /// The drop's box: left, top, width, height.
    pub(in crate::ui) drop: (f32, f32, f32, f32),
    /// The neck between the anchor's cap and the drop, while they hold.
    pub(in crate::ui) neck: Option<Neck>,
    /// How far the drop's content has come in, 0 to 1.
    pub(in crate::ui) content: f32,
}

/// A metaball bridge: from `a1` on the anchor's cap to `b1` on the drop,
/// across, and from `b2` back to `a2`, each side a cubic curve.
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

fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

/// `t` within `[start, end]`, as 0 to 1.
fn span(t: f32, start: f32, end: f32) -> f32 {
    ((t - start) / (end - start)).clamp(0.0, 1.0)
}

fn ease_in_out(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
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

/// The metaball bridge between two circles, or `None` once they are
/// further apart than `reach` or one sits inside the other.
fn metaball(c1: (f32, f32), r1: f32, c2: (f32, f32), r2: f32, reach: f32) -> Option<Neck> {
    const SPREAD: f32 = 0.5;
    const HANDLE: f32 = 2.4;
    let d = distance(c1, c2);
    // Close in, the bridge would cover the anchor's middle: the drop is
    // still inside it there.
    if d > reach || d <= (r1 - r2).abs() || d < (r1 + r2) * 0.45 {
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
    let angle1 = between + u1 + (max_spread - u1) * SPREAD;
    let angle2 = between - u1 - (max_spread - u1) * SPREAD;
    let angle3 = between + PI - u2 - (PI - u2 - max_spread) * SPREAD;
    let angle4 = between - PI + u2 + (PI - u2 - max_spread) * SPREAD;
    let p1 = at(c1, r1, angle1);
    let p2 = at(c1, r1, angle2);
    let p3 = at(c2, r2, angle3);
    let p4 = at(c2, r2, angle4);
    let handle =
        (SPREAD * HANDLE).min(distance(p1, p3) / (r1 + r2)) * (d * 2.0 / (r1 + r2)).min(1.0);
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

impl Drip {
    /// Size along the drip's axis and across it.
    fn axial(&self, size: (f32, f32)) -> (f32, f32) {
        if self.edge.vertical() {
            (size.1, size.0)
        } else {
            size
        }
    }

    /// The drip at `progress`, 0 (inside the anchor) to 1 (settled).
    pub(in crate::ui) fn frame(&self, progress: f32) -> DripFrame {
        let p = progress.clamp(0.0, 1.0);
        let (dx, dy) = self.edge.direction();
        let (anchor_along, cap) = self.axial(self.anchor);
        let (drop_along, drop_cross) = self.axial(self.drop);
        let r1 = cap / 2.0;
        // The cap's centre: the anchor's end, less its radius.
        let middle = (self.anchor.0 / 2.0, self.anchor.1 / 2.0);
        let inset = anchor_along / 2.0 - r1;
        let c1 = (middle.0 + dx * inset, middle.1 + dy * inset);
        // Size: the cap's own round first, the settled drop's later.
        let grow = ease_out(span(p, 0.25, 0.8));
        let base_along = lerp(cap, drop_along, grow);
        let base_cross = lerp(cap, drop_cross, grow);
        // Stretch along the axis: pulled long until the neck snaps, then
        // a damped wobble back to round.
        let stretch = if p < SNAP {
            1.0 + 0.16 * ease_out(span(p, 0.1, SNAP))
        } else {
            let t = (p - SNAP) * DRIP.as_secs_f32();
            1.0 + 0.16 * (-7.0 * t).exp() * (16.0 * t).cos()
        };
        let along = base_along * stretch;
        let cross = base_cross / stretch.sqrt();
        // Travel: out from the cap's centre to the settled place.
        let settled = r1 + self.gap + drop_along / 2.0;
        let travel = settled * ease_in_out(span(p, 0.0, 0.42));
        let c2 = (c1.0 + dx * travel, c1.1 + dy * travel);
        let (width, height) = if self.edge.vertical() {
            (cross, along)
        } else {
            (along, cross)
        };
        // The neck holds until just short of the settled place.
        let r2 = cross.min(along) / 2.0;
        let reach = r1 + r2 + self.gap * 0.6;
        let neck = (p < SNAP + 0.04)
            .then(|| metaball(c1, r1, c2, r2, reach))
            .flatten();
        DripFrame {
            drop: (c2.0 - width / 2.0, c2.1 - height / 2.0, width, height),
            neck,
            content: span(p, 0.5, 0.88),
        }
    }
}

fn cubic(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    (
        a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0,
        a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1,
    )
}

/// Where a sampled curve crosses `v` on the axis `axis` picks (0 for x, 1
/// for y): the other coordinate there.
fn cross_at(curve: &[(f32, f32)], axis: usize, v: f32) -> Option<f32> {
    let along = |p: (f32, f32)| if axis == 0 { p.0 } else { p.1 };
    let across = |p: (f32, f32)| if axis == 0 { p.1 } else { p.0 };
    curve.windows(2).find_map(|pair| {
        let [a, b] = pair else { return None };
        let (va, vb) = (along(*a), along(*b));
        let inside = (va <= v && v <= vb) || (vb <= v && v <= va);
        inside.then(|| {
            let t = if (vb - va).abs() < f32::EPSILON {
                0.0
            } else {
                (v - va) / (vb - va)
            };
            across(*a) + (across(*b) - across(*a)) * t
        })
    })
}

impl Neck {
    /// The neck as slices one pixel deep across the drip's axis: each
    /// `(along, from, to)`, in the anchor box's coordinates.
    fn slices(&self, vertical: bool) -> Vec<(f32, f32, f32)> {
        const STEPS: usize = 48;
        let sample = |p0, p1, p2, p3| -> Vec<(f32, f32)> {
            (0..=STEPS)
                .map(|i| cubic(p0, p1, p2, p3, i as f32 / STEPS as f32))
                .collect()
        };
        let one = sample(self.a1, self.a1_handle, self.b1_handle, self.b1);
        let other = sample(self.a2, self.a2_handle, self.b2_handle, self.b2);
        let axis = usize::from(vertical);
        let along = |p: (f32, f32)| if vertical { p.1 } else { p.0 };
        let ends = [self.a1, self.a2, self.b1, self.b2].map(along);
        let low = ends.iter().copied().fold(f32::INFINITY, f32::min).floor();
        let high = ends
            .iter()
            .copied()
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil();
        let mut slices = Vec::new();
        let mut v = low;
        while v < high {
            let mid = v + 0.5;
            if let (Some(a), Some(b)) = (cross_at(&one, axis, mid), cross_at(&other, axis, mid)) {
                slices.push((v, a.min(b), a.max(b)));
            }
            v += 1.0;
        }
        slices
    }
}

/// The neck, painted with `color` over the anchor box it is measured in:
/// lay it as an absolute, full-size child of that box, after the anchor,
/// so it covers both rims where they meet and the two read as one shape.
/// Painted as one-pixel slices: this renderer draws no paths here.
pub(in crate::ui) fn neck(neck: Neck, color: Hsla, vertical: bool) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let origin = bounds.origin;
            for (v, from, to) in neck.slices(vertical) {
                let slice = if vertical {
                    Bounds::new(
                        point(origin.x + px(from), origin.y + px(v)),
                        size(px(to - from), px(1.)),
                    )
                } else {
                    Bounds::new(
                        point(origin.x + px(v), origin.y + px(from)),
                        size(px(1.), px(to - from)),
                    )
                };
                window.paint_quad(fill(slice, color));
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl Drip {
    /// Whether the drip runs up or down, so its neck slices are rows.
    pub(in crate::ui) fn vertical(&self) -> bool {
        self.edge.vertical()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn up() -> Drip {
        Drip {
            edge: Edge::Top,
            anchor: (44.0, 44.0),
            drop: (44.0, 34.0),
            gap: 10.0,
        }
    }

    #[test]
    fn the_drop_starts_inside_the_anchor_and_settles_above_it() {
        let (left, top, w, h) = up().frame(0.0).drop;
        assert!((left + w / 2.0 - 22.0).abs() < 0.01 && (top + h / 2.0 - 22.0).abs() < 0.01);
        let (left, top, w, h) = up().frame(1.0).drop;
        assert!((w - 44.0).abs() < 0.5 && (h - 34.0).abs() < 0.5, "{w}x{h}");
        assert!((left - 0.0).abs() < 0.5, "{left}");
        assert!((top + h - (-10.0)).abs() < 0.5, "bottom {}", top + h);
    }

    #[test]
    fn the_neck_holds_while_pulling_out_then_snaps() {
        assert!(up().frame(0.22).neck.is_some());
        assert!(up().frame(0.6).neck.is_none());
        assert!(up().frame(1.0).neck.is_none());
        assert_eq!(up().frame(1.0).content, 1.0);
    }

    #[test]
    fn a_right_drip_travels_right() {
        let drip = Drip {
            edge: Edge::Right,
            anchor: (120.0, 40.0),
            drop: (40.0, 40.0),
            gap: 10.0,
        };
        let (left, top, _, h) = drip.frame(1.0).drop;
        assert!((left - 130.0).abs() < 0.5, "{left}");
        assert!((top + h / 2.0 - 20.0).abs() < 0.5);
    }
}
