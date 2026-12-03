//! Fruit design's AI button: instead of sitting on top of the attach
//! button inside its capsule, it drips out of the top of the round "+"
//! capsule (`goo::Drip`): a glass drop swells out on a metaball neck that
//! snaps, wobbles round and settles above it. Its hint is an ordinary
//! hover tooltip rather than the classic look's bubble that waits for the
//! first use.
#![deny(clippy::indexing_slicing)]

use crate::ui::QuillApp;
use crate::ui::goo::{self, DRIP, Drip, Edge};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::*;

/// The round attach capsule's side (`conversation_part1::FRUIT_CAPSULE`).
const CAPSULE: f32 = 44.;

/// The AI drop: as wide as the capsule, a little shorter, 10 pt above it.
const AI_DRIP: Drip = Drip {
    edge: Edge::Top,
    anchor: (CAPSULE, CAPSULE),
    drop: (CAPSULE, 34.),
    gap: 10.,
};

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
    elapsed: std::time::Duration,
    frame: goo::DripFrame,
}

impl QuillApp {
    /// The round attach capsule holding `left` (the bot menu and the attach
    /// column), with the AI drop coming out of its top while the field
    /// wants it. The drop lies under the capsule, so it comes out from
    /// inside it; the neck lies over both, covering their rims where they
    /// meet.
    pub(in crate::ui) fn fruit_attach_capsule(
        &self,
        left: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let drip = self.fruit_ai_drip(cx);
        let color = self.drip_color(cx);
        let neck = drip.as_ref().and_then(|drip| drip.frame.neck);

        let capsule = self.capsule_frame(
            div()
                .debug_selector(|| "fruit-attach-capsule".into())
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .min_h(px(CAPSULE))
                .min_w(px(CAPSULE))
                .children(left),
            cx,
        );
        let drop = drip.map(|drip| {
            let (left, top, width, height) = drip.frame.drop;
            self.capsule_frame(
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .w(px(width))
                    .h(px(height))
                    .child(
                        self.ai_compose_drop_button(drip.elapsed, cx)
                            .opacity(drip.frame.content),
                    ),
                cx,
            )
        });
        div()
            .relative()
            .flex_none()
            .children(drop)
            .child(capsule)
            .children(neck.map(|neck| goo::neck(neck, color, AI_DRIP.vertical())))
            .into_any_element()
    }

    /// Where the AI drop is now, while the field wants the button.
    fn fruit_ai_drip(&self, cx: &mut Context<Self>) -> Option<AiDrip> {
        let elapsed = self.ai_compose_button_elapsed(cx)?;
        let progress = if let Some(at) = demo_drip_at() {
            at
        } else if cx.reduce_motion() {
            1.0
        } else {
            (elapsed.as_secs_f32() / DRIP.as_secs_f32()).min(1.0)
        };
        if progress < 1.0 {
            self.request_animation_tick(60, cx);
        }
        Some(AiDrip {
            elapsed,
            frame: AI_DRIP.frame(progress),
        })
    }

    /// The goo's fill: the glass card's tint, made near-solid to read as the
    /// frosted glass it joins, or the plain card's surface.
    fn drip_color(&self, cx: &App) -> Hsla {
        match self.card_glass(cx) {
            Some(lens) => {
                let tint = lens.surface;
                Hsla { a: 0.6, ..tint }
            }
            None => cx.theme().popover,
        }
    }
}
