//! Fruit design's AI button: instead of sitting on top of the attach
//! button inside its capsule, it drips out of the round "+" capsule as a
//! glass drop of its own: a bead rises from the capsule's top on a neck
//! that pinches off, then springs into a small pill above it, like the
//! iPhone's Dynamic Island. Its hint is an ordinary hover tooltip rather
//! than the classic look's bubble that waits for the first use.
#![deny(clippy::indexing_slicing)]

use crate::ui::QuillApp;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::time::Duration;

/// The round attach capsule's side (`conversation_part1::FRUIT_CAPSULE`).
const CAPSULE: f32 = 44.;
/// The finished pill.
const PILL_W: f32 = CAPSULE;
const PILL_H: f32 = 34.;
/// Between the capsule's top and the pill's bottom.
const GAP: f32 = 8.;
/// The whole drop, from the first bead to the settled pill.
pub(in crate::ui) const DROP: Duration = Duration::from_millis(620);

/// Linear interpolation.
fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

/// `t` within `[start, end]`, as 0 to 1.
fn span(t: f32, start: f32, end: f32) -> f32 {
    ((t - start) / (end - start)).clamp(0.0, 1.0)
}

/// An underdamped spring from 0 to 1: it overshoots a little and settles.
fn spring(t: f32) -> f32 {
    if t >= 1.0 {
        return 1.0;
    }
    1.0 - (-6.0 * t).exp() * (10.0 * t).cos()
}

/// Ease out: fast first, gentle at the end.
fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

/// Where the drop is at `progress` (0 to 1): the bead's box, measured from
/// the capsule's bottom-left corner, the neck's width under it, and how
/// visible the pill's label is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui) struct DropFrame {
    pub(in crate::ui) left: f32,
    pub(in crate::ui) bottom: f32,
    pub(in crate::ui) width: f32,
    pub(in crate::ui) height: f32,
    pub(in crate::ui) neck: f32,
    pub(in crate::ui) label: f32,
}

pub(in crate::ui) fn drop_frame(progress: f32) -> DropFrame {
    let p = progress.clamp(0.0, 1.0);
    // Rise: the bead leaves the capsule's top and springs to its place.
    let rise = spring(span(p, 0.0, 0.85));
    // Grow: a round bead widens into the pill once it has risen.
    let grow = ease_out(span(p, 0.25, 0.75));
    let width = lerp(18.0, PILL_W, grow);
    let height = lerp(18.0, PILL_H, spring(span(p, 0.1, 0.9)));
    let bottom = lerp(CAPSULE - height * 0.6, CAPSULE + GAP, rise);
    // The neck holds the bead to the capsule, thins and pinches off.
    let neck = lerp(12.0, 0.0, ease_out(span(p, 0.15, 0.5)));
    DropFrame {
        left: (CAPSULE - width) / 2.0,
        bottom,
        width,
        height,
        neck,
        label: span(p, 0.5, 0.85),
    }
}

impl QuillApp {
    /// The round attach capsule holding `left` (the bot menu and the attach
    /// column), with the AI drop above it while the field wants it.
    pub(in crate::ui) fn fruit_attach_capsule(
        &self,
        left: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let capsule = self.capsule_frame(
            div()
                .debug_selector(|| "fruit-attach-capsule".into())
                .flex()
                .items_center()
                .justify_center()
                .min_h(px(CAPSULE))
                .min_w(px(CAPSULE))
                .children(left),
            cx,
        );
        div()
            .relative()
            .flex_none()
            .child(capsule)
            .children(self.fruit_ai_drop(cx))
            .into_any_element()
    }

    /// The AI button as a drop out of the attach capsule.
    fn fruit_ai_drop(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let elapsed = self.ai_compose_button_elapsed(cx)?;
        let reduce_motion = cx.reduce_motion();
        let progress = if reduce_motion {
            1.0
        } else {
            (elapsed.as_secs_f32() / DROP.as_secs_f32()).min(1.0)
        };
        if progress < 1.0 {
            self.request_animation_tick(60, cx);
        }
        let frame = drop_frame(progress);
        let neck_top = frame.bottom + frame.height / 2.0;
        let neck = (frame.neck > 0.5 && neck_top > CAPSULE).then(|| {
            self.capsule_frame(
                div()
                    .absolute()
                    .left(px((CAPSULE - frame.neck) / 2.0))
                    .bottom(px(CAPSULE - 6.0))
                    .w(px(frame.neck))
                    .h(px(neck_top - CAPSULE + 6.0)),
                cx,
            )
        });
        let pill = self.capsule_frame(
            div()
                .id("composer-ai-drop")
                .debug_selector(|| "composer-ai".into())
                .absolute()
                .left(px(frame.left))
                .bottom(px(frame.bottom))
                .w(px(frame.width))
                .h(px(frame.height))
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .child(
                    self.ai_compose_drop_button(elapsed, cx)
                        .opacity(frame.label),
                ),
            cx,
        );
        Some(
            div()
                .children(neck)
                .child(pill)
                .when(progress < 1.0, |this| {
                    this.debug_selector(|| "composer-ai-dropping".into())
                })
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drop_settles_as_a_pill_above_the_capsule_with_no_neck() {
        let end = drop_frame(1.0);
        assert!((end.width - PILL_W).abs() < 0.01);
        assert!((end.height - PILL_H).abs() < 0.01);
        assert!((end.bottom - (CAPSULE + GAP)).abs() < 0.01);
        assert_eq!(end.neck, 0.0);
        assert_eq!(end.label, 1.0);
    }

    #[test]
    fn the_drop_starts_as_a_bead_on_the_capsule() {
        let start = drop_frame(0.0);
        assert!(start.width < 20.0 && start.bottom < CAPSULE);
        assert!(start.neck > 10.0);
        assert_eq!(start.label, 0.0);
    }
}
