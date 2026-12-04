//! Fruit design's AI button: instead of sitting on top of the attach
//! button inside its capsule, it is pulled out of the top of the round "+"
//! capsule as a drop of goo (`goo::Drip`): the capsule, its waist and the
//! drop are one shape until the waist snaps, the capsule's end bulges and
//! springs back, and the drop wobbles round while its label opens from a
//! sliver. Settled, the goo fades into the glass capsule and glass drop
//! under it. When the field stops wanting the button the motion runs
//! backwards and the drop goes back in. Its hint is an ordinary hover
//! tooltip.
#![deny(clippy::indexing_slicing)]

use crate::ui::QuillApp;
use crate::ui::goo::{self, DRIP, Drip, Edge};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::time::{Duration, Instant};

/// The round attach capsule's side (`conversation_part1::FRUIT_CAPSULE`).
const CAPSULE: f32 = 44.;

/// The AI drop leaves the capsule's top.
const AI_DRIP: Drip = Drip {
    edge: Edge::Top,
    anchor: (CAPSULE, CAPSULE),
};

/// Going back in is quicker than coming out.
const BACK: Duration = Duration::from_millis(600);

/// Where the AI drop's motion stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui) enum DripStage {
    /// In the capsule: nothing drawn.
    Gone,
    /// Coming out (or out), as if it started at this instant.
    Out(Instant),
    /// Going back in since `since`, from `from` of the way out.
    Back { since: Instant, from: f32 },
}

impl DripStage {
    /// The next stage, and how far out the drop is (`None` once gone).
    fn step(self, wanted: bool, now: Instant) -> (Self, Option<f32>) {
        let out = |start: Instant| (now - start).as_secs_f32() / DRIP.as_secs_f32();
        let back =
            |since: Instant, from: f32| from - (now - since).as_secs_f32() / BACK.as_secs_f32();
        match (wanted, self) {
            (true, Self::Gone) => (Self::Out(now), Some(0.0)),
            (true, Self::Out(start)) => (self, Some(out(start).min(1.0))),
            (true, Self::Back { since, from }) => {
                let p = back(since, from).max(0.0);
                let start = now - DRIP.mul_f32(p);
                (Self::Out(start), Some(p))
            }
            (false, Self::Out(start)) => {
                let from = out(start).min(1.0);
                (Self::Back { since: now, from }, Some(from))
            }
            (false, Self::Back { since, from }) => match back(since, from) {
                p if p > 0.0 => (self, Some(p)),
                _ => (Self::Gone, None),
            },
            (false, Self::Gone) => (Self::Gone, None),
        }
    }
}

/// `QUILL_DRIP_AT=<0..1>` (demo-capture builds): the drop holds at that
/// point of its motion, so a capture can show a single frame of it.
fn demo_drip_at() -> Option<f32> {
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

/// The AI drop at one moment, and how long the button has shown.
struct AiDrip {
    elapsed: Duration,
    frame: goo::DripFrame,
    /// Whether the field still wants it (not going back in).
    wanted: bool,
}

impl QuillApp {
    /// The round attach capsule holding `left` (the bot menu and the attach
    /// column), with the AI drop pulled out of its top while the field
    /// wants it. The goo paints inside the capsule, over its glass and
    /// under the "+"; the drop's label lies over everything; the glass
    /// drop lies under, showing as the goo fades.
    pub(in crate::ui) fn fruit_attach_capsule(
        &self,
        left: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let drip = self.fruit_ai_drip(cx);
        let color = self.goo_color(cx);
        let goo = drip
            .as_ref()
            .filter(|drip| drip.frame.goo > 0.0)
            .map(|drip| goo::silhouette(AI_DRIP, drip.frame, color));
        let capsule = self.capsule_frame(
            div()
                .debug_selector(|| "fruit-attach-capsule".into())
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .min_h(px(CAPSULE))
                .min_w(px(CAPSULE))
                .children(goo)
                .children(left),
            cx,
        );
        let glass_drop = drip
            .as_ref()
            .filter(|drip| drip.frame.goo < 1.0)
            .map(|drip| {
                let (left, top, width, height) = drip.frame.drop;
                self.capsule_frame(
                    div()
                        .absolute()
                        .left(px(left))
                        .top(px(top))
                        .w(px(width))
                        .h(px(height)),
                    cx,
                )
            });
        let label = drip.map(|drip| {
            let (left, top, width, height) = drip.frame.drop;
            let open = drip.frame.content;
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(width))
                .h(px(height))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    // Opens from a thin sliver across the middle.
                    div()
                        .w_full()
                        .h(px(height * open))
                        .overflow_hidden()
                        .rounded_full()
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .w_full()
                                .h(px(height))
                                .flex_none()
                                .when(drip.wanted, |this| {
                                    this.child(self.ai_compose_drop_button(drip.elapsed, cx))
                                }),
                        ),
                )
        });
        div()
            .relative()
            .flex_none()
            .children(glass_drop)
            .child(capsule)
            .children(label)
            .into_any_element()
    }

    /// Where the AI drop is now: coming out while the field wants the
    /// button, going back in for a moment after.
    fn fruit_ai_drip(&self, cx: &mut Context<Self>) -> Option<AiDrip> {
        let elapsed = self.ai_compose_button_elapsed(cx);
        let wanted = elapsed.is_some();
        let cell = &self.composer_ui.ai_drip;
        let (stage, progress) = cell.get().step(wanted, Instant::now());
        cell.set(stage);
        let progress = match demo_drip_at() {
            Some(at) => at,
            None if cx.reduce_motion() => {
                if wanted {
                    1.0
                } else {
                    cell.set(DripStage::Gone);
                    return None;
                }
            }
            None => progress?,
        };
        if progress < 1.0 || matches!(stage, DripStage::Back { .. }) {
            self.request_animation_tick(60, cx);
        }
        Some(AiDrip {
            elapsed: elapsed.unwrap_or_default(),
            frame: AI_DRIP.frame(progress),
            wanted,
        })
    }

    /// The goo's fill: the glass capsule's look made solid (its tint over
    /// the window's background), or the plain card's surface.
    fn goo_color(&self, cx: &App) -> Hsla {
        match self.card_glass(cx) {
            Some(lens) => cx.theme().background.blend(lens.surface),
            None => cx.theme().popover,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DripStage;
    use std::time::{Duration, Instant};

    #[test]
    fn the_drop_comes_out_goes_back_and_turns_around_midway() {
        let t0 = Instant::now();
        let ms = |n: u64| t0 + Duration::from_millis(n);
        let (stage, p) = DripStage::Gone.step(true, t0);
        assert_eq!(p, Some(0.0));
        let (stage, p) = stage.step(true, ms(450));
        assert!((p.unwrap_or(0.0) - 0.5).abs() < 0.01);
        // Unwanted halfway: back in from there.
        let (stage, p) = stage.step(false, ms(450));
        assert!((p.unwrap_or(0.0) - 0.5).abs() < 0.01);
        let (stage, p) = stage.step(false, ms(600));
        assert!((p.unwrap_or(0.0) - 0.25).abs() < 0.01);
        // Wanted again: out again from where it was.
        let (stage, p) = stage.step(true, ms(600));
        assert!((p.unwrap_or(0.0) - 0.25).abs() < 0.01);
        let (stage, _) = stage.step(false, ms(700));
        let (stage, p) = stage.step(false, ms(2000));
        assert_eq!((stage, p), (DripStage::Gone, None));
    }
}
