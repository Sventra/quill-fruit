//! The goo's outline as a distance field: each piece (a capsule, a drop) is
//! a signed distance, the pieces are joined with a smooth minimum (the
//! fillet that makes two shapes read as one liquid), and the shape is the
//! field's zero line, traced with marching squares into closed loops and
//! filled as one path. A neck between two pieces then thins and snaps by
//! itself as they move apart, with no hand-drawn waist.
//!
//! The smooth minimum is the quadratic one (Inigo Quilez, "smooth
//! minimum"): two pieces `g` apart, joined with blend `k`, stay connected
//! while `g < k / 2`.
#![deny(clippy::indexing_slicing)]

use gpui_kit::*;
use std::collections::HashMap;

/// A box in the anchor's coordinates: left, top, width, height.
pub(in crate::ui) type Rect = (f32, f32, f32, f32);

/// The smooth minimum of two distances, blended over `k` (0: the plain
/// minimum).
pub(in crate::ui) fn smin(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k / 4.0
}

/// How far `smin` with blend `k` pulls in a piece's tip that stands `p`
/// out of the piece it is joined to.
pub(in crate::ui) fn smin_pull(p: f32, k: f32) -> f32 {
    if k <= 0.0 || p >= k {
        0.0
    } else {
        (k - p.max(0.0)).powi(2) / (4.0 * k)
    }
}

/// The signed distance from `(x, y)` to a box with corners rounded by
/// `radius`.
pub(in crate::ui) fn rounded_box(x: f32, y: f32, (left, top, w, h): Rect, radius: f32) -> f32 {
    let r = radius.min(w / 2.0).min(h / 2.0).max(0.0);
    let qx = (x - left - w / 2.0).abs() - w / 2.0 + r;
    let qy = (y - top - h / 2.0).abs() - h / 2.0 + r;
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

/// The (approximate) signed distance to an ellipse in its box; close to
/// exact for the near-round drops the goo uses.
pub(in crate::ui) fn ellipse(x: f32, y: f32, (left, top, w, h): Rect) -> f32 {
    let (rx, ry) = ((w / 2.0).max(0.01), (h / 2.0).max(0.01));
    let u = (x - left - rx) / rx;
    let v = (y - top - ry) / ry;
    (u.hypot(v) - 1.0) * rx.min(ry)
}

/// The signed distance to a circle.
pub(in crate::ui) fn circle(x: f32, y: f32, (cx, cy): (f32, f32), r: f32) -> f32 {
    (x - cx).hypot(y - cy) - r
}

/// A point where the zero line crosses a grid edge. Edges are numbered
/// `2 * (row * columns + column)`, plus 1 for the one going down.
type EdgeId = usize;

/// The two neighbours of a crossing along the line.
#[derive(Default, Clone, Copy)]
struct Links {
    a: Option<EdgeId>,
    b: Option<EdgeId>,
}

impl Links {
    fn add(&mut self, other: EdgeId) {
        if self.a.is_none() {
            self.a = Some(other);
        } else {
            self.b = Some(other);
        }
    }

    fn next(&self, came_from: Option<EdgeId>) -> Option<EdgeId> {
        match (self.a, self.b) {
            (Some(a), b) if Some(a) == came_from => b,
            (a, _) => a,
        }
    }
}

/// The zero line of `field` inside `area`, sampled every `step`, as closed
/// loops. `area` must hold the shape with a margin (the field positive on
/// its border), or a loop comes back open.
pub(in crate::ui) fn contour(
    field: impl Fn(f32, f32) -> f32,
    (left, top, w, h): Rect,
    step: f32,
) -> Vec<Vec<(f32, f32)>> {
    let step = step.max(0.25);
    let columns = (w / step).ceil().max(1.0) as usize + 1;
    let rows = (h / step).ceil().max(1.0) as usize + 1;
    let at = |i: usize, j: usize| (left + i as f32 * step, top + j as f32 * step);
    let values: Vec<f32> = (0..rows)
        .flat_map(|j| (0..columns).map(move |i| (i, j)))
        .map(|(i, j)| {
            let (x, y) = at(i, j);
            field(x, y)
        })
        .collect();
    let value = |i: usize, j: usize| values.get(j * columns + i).copied().unwrap_or(1.0);
    let mut points: HashMap<EdgeId, (f32, f32)> = HashMap::new();
    let mut links: HashMap<EdgeId, Links> = HashMap::new();
    let mut crossing = |id: EdgeId| {
        points.entry(id).or_insert_with(|| {
            let n = id / 2;
            let (i, j) = (n % columns, n / columns);
            let (bi, bj) = if id % 2 == 1 { (i, j + 1) } else { (i + 1, j) };
            let (a, b) = (value(i, j), value(bi, bj));
            let t = if (a - b).abs() > f32::EPSILON {
                (a / (a - b)).clamp(0.0, 1.0)
            } else {
                0.5
            };
            let ((ax, ay), (bx, by)) = (at(i, j), at(bi, bj));
            (ax + (bx - ax) * t, ay + (by - ay) * t)
        });
    };
    let mut segments: Vec<(EdgeId, EdgeId)> = Vec::new();
    for j in 0..rows.saturating_sub(1) {
        for i in 0..columns.saturating_sub(1) {
            let corners = [
                value(i, j),
                value(i + 1, j),
                value(i + 1, j + 1),
                value(i, j + 1),
            ];
            let case = corners
                .iter()
                .enumerate()
                .fold(0u8, |case, (bit, v)| case | (u8::from(*v < 0.0) << bit));
            let up = 2 * (j * columns + i);
            let down = 2 * ((j + 1) * columns + i);
            let left_edge = up + 1;
            let right_edge = 2 * (j * columns + i + 1) + 1;
            let inside_middle = corners.iter().sum::<f32>() < 0.0;
            let pairs: &[(EdgeId, EdgeId)] = match case {
                1 | 14 => &[(left_edge, up)],
                2 | 13 => &[(up, right_edge)],
                4 | 11 => &[(right_edge, down)],
                8 | 7 => &[(down, left_edge)],
                3 | 12 => &[(left_edge, right_edge)],
                6 | 9 => &[(up, down)],
                5 if inside_middle => &[(left_edge, down), (up, right_edge)],
                5 => &[(left_edge, up), (right_edge, down)],
                10 if inside_middle => &[(left_edge, up), (right_edge, down)],
                10 => &[(left_edge, down), (up, right_edge)],
                _ => &[],
            };
            segments.extend_from_slice(pairs);
        }
    }
    for &(a, b) in &segments {
        crossing(a);
        crossing(b);
        links.entry(a).or_default().add(b);
        links.entry(b).or_default().add(a);
    }
    let mut loops = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for &(start, _) in &segments {
        if seen.contains(&start) {
            continue;
        }
        let mut lp = Vec::new();
        let (mut previous, mut current) = (None, Some(start));
        while let Some(id) = current {
            if !seen.insert(id) {
                break;
            }
            if let Some(p) = points.get(&id) {
                lp.push(*p);
            }
            let next = links.get(&id).and_then(|l| l.next(previous));
            previous = Some(id);
            current = next;
        }
        if lp.len() > 2 {
            loops.push(lp);
        }
    }
    loops
}

/// A field's zero line as one path in `color` (even-odd, so a hole stays a
/// hole), on an element laid out as an absolute, full-size child of the box
/// the field is measured in. `shape` gets that box's size and gives the
/// field and the area to trace it over, in the box's coordinates (it may
/// reach outside the box).
pub(in crate::ui) fn paint<F: Fn(f32, f32) -> f32>(
    shape: impl Fn((f32, f32)) -> (F, Rect) + 'static,
    step: f32,
    color: Hsla,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let origin = bounds.origin;
            let point_at = |(x, y): (f32, f32)| point(origin.x + px(x), origin.y + px(y));
            let size = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            let (field, area) = shape(size);
            let mut path = PathBuilder::fill();
            for lp in contour(field, area, step) {
                let mut points = lp.into_iter();
                if let Some(first) = points.next() {
                    path.move_to(point_at(first));
                    for p in points {
                        path.line_to(point_at(p));
                    }
                    path.close();
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::{contour, rounded_box, smin};

    fn area(lp: &[(f32, f32)]) -> f32 {
        lp.iter()
            .zip(lp.iter().cycle().skip(1))
            .map(|(a, b)| a.0 * b.1 - b.0 * a.1)
            .sum::<f32>()
            .abs()
            / 2.0
    }

    #[test]
    fn a_circle_traces_as_one_closed_loop_of_its_area() {
        let loops = contour(|x, y| x.hypot(y) - 20.0, (-30.0, -30.0, 60.0, 60.0), 1.0);
        assert_eq!(loops.len(), 1);
        let a = loops.first().map(|l| area(l)).unwrap_or(0.0);
        let want = std::f32::consts::PI * 400.0;
        assert!((a - want).abs() < want * 0.01, "{a} vs {want}");
    }

    #[test]
    fn two_circles_join_while_closer_than_half_the_blend() {
        let pair = |gap: f32| {
            let field = move |x: f32, y: f32| {
                smin(
                    (x + 10.0 + gap / 2.0).hypot(y) - 10.0,
                    (x - 10.0 - gap / 2.0).hypot(y) - 10.0,
                    12.0,
                )
            };
            contour(field, (-40.0, -20.0, 80.0, 40.0), 0.5).len()
        };
        assert_eq!(pair(5.0), 1);
        assert_eq!(pair(7.0), 2);
    }

    #[test]
    fn a_rounded_box_is_zero_on_its_edge() {
        let b = (0.0, 0.0, 100.0, 40.0);
        assert!(rounded_box(50.0, 0.0, b, 20.0).abs() < 1e-4);
        assert!(rounded_box(50.0, 20.0, b, 20.0) < 0.0);
        assert!(rounded_box(0.0, 0.0, b, 20.0) > 0.0);
    }
}
