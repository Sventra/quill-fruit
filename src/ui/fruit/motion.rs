//! Fruit design's moving flare. While motion is on, the window's backdrop
//! paints the flare with the renderer's flare shader (`Window::paint_flare`,
//! the same formula as `quill::fruit::flare`, worked out on the GPU for
//! every pixel) over the still flare, and asks the frame clock for the next
//! tick at Calm's 15 or Lively's 30 frames a second, only while the window
//! has focus: unfocused, the flare holds its frame, and its clock pauses so a repaint
//! behind another app draws that same frame. The tick stops behind
//! another app, in a hidden window and when nothing asks; Reduce Motion,
//! battery saving and Motion Off draw the still flare alone, so glass
//! reuses its backdrop. A renderer whose flare shader can't build draws
//! nothing here, and the still flare under it shows.
#![deny(clippy::indexing_slicing)]

use crate::ui::QuillApp;
use gpui_kit::*;
use quill::fruit::flare::{FlareSpec, STILL_T};
use quill::fruit::{FruitLook, FruitMotion, GlowFrom};
use std::time::Instant;

/// The flare's own clock: it runs only while a window has focus, so a
/// repaint behind another app shows the moment it stopped at.
#[derive(Clone, Copy)]
enum FlareClock {
    Running { since: Instant, banked: f64 },
    Paused { banked: f64 },
}

impl FlareClock {
    /// Seconds of motion so far, running or pausing it as `active` says.
    fn advance(self, active: bool, now: Instant) -> (Self, f64) {
        match (self, active) {
            (Self::Running { since, banked }, true) => {
                (self, banked + now.duration_since(since).as_secs_f64())
            }
            (Self::Running { since, banked }, false) => {
                let banked = banked + now.duration_since(since).as_secs_f64();
                (Self::Paused { banked }, banked)
            }
            (Self::Paused { banked }, true) => (Self::Running { since: now, banked }, banked),
            (Self::Paused { banked }, false) => (self, banked),
        }
    }
}

thread_local! {
    static CLOCK: std::cell::Cell<FlareClock> =
        const { std::cell::Cell::new(FlareClock::Paused { banked: 0.0 }) };
}

/// `QUILL_FRUIT_CLOCK=<seconds>` (demo-capture builds): the flare holds at
/// that moment, so a capture can be compared with the CPU's picture.
fn demo_clock() -> Option<f32> {
    #[cfg(feature = "demo-capture")]
    {
        static CLOCK: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
        *CLOCK.get_or_init(|| std::env::var("QUILL_FRUIT_CLOCK").ok()?.trim().parse().ok())
    }
    #[cfg(not(feature = "demo-capture"))]
    {
        None
    }
}

/// Frames a second and how fast the flare's clock runs, for a motion.
fn pace(motion: FruitMotion) -> Option<(u32, f32)> {
    match motion {
        FruitMotion::Off => None,
        FruitMotion::Calm => Some((15, 1.0)),
        FruitMotion::Lively => Some((30, 2.2)),
    }
}

/// What the shader draws for `spec` at `time`.
pub(in crate::ui) fn flare_style(spec: &FlareSpec, time: f32) -> FlareStyle {
    FlareStyle {
        colors: spec.colors.map(rgb),
        time,
        flare: f32::from(spec.flare_pct.min(200)) / 100.0,
        grain: f32::from(spec.grain_pct.min(200)) / 100.0,
        glow_from_bottom: spec.glow_from == GlowFrom::Bottom,
    }
}

impl QuillApp {
    /// Whether the flare moves now: its spec, frames a second and speed.
    pub(in crate::ui) fn fruit_motion(&self) -> Option<(FlareSpec, u32, f32)> {
        let FruitLook::On(spec) = self.fruit_look() else {
            return None;
        };
        if quill::power_saving::reduce_motion_now() || quill::battery_saving::forcing() {
            return None;
        }
        let motion = self
            .appearance
            .fruit
            .motion_for(self.fruit_integrated_gpu());
        pace(motion).map(|(fps, speed)| (spec, fps, speed))
    }

    /// The moving flare over the still one, and the next tick.
    pub(in crate::ui) fn fruit_motion_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let frost = self.appearance.fruit.frost();
        let Some((spec, fps, speed)) = self.fruit_motion() else {
            // Still: the bubbles frost the still flare's moment.
            let still = match self.fruit_look() {
                FruitLook::On(spec) => Some((spec, demo_clock().unwrap_or(STILL_T))),
                FruitLook::Off => None,
            };
            super::frost::note_drawn(still, frost);
            return None;
        };
        let active = self.frame.window_active.get();
        let elapsed = CLOCK.with(|cell| {
            let (next, elapsed) = cell.get().advance(active, Instant::now());
            cell.set(next);
            elapsed
        });
        // The clock steps once a tick, so every window draws the same moment.
        let time = demo_clock().unwrap_or_else(|| {
            quill::fruit::flare::clock(elapsed, speed, fps)
        });
        let style = flare_style(&spec, time);
        super::frost::note_drawn(Some((spec, time)), frost);
        // Behind another window the flare holds its frame: no ticks at all,
        // rather than the background clock's slow ones. Focus coming back
        // renders, and the next frame asks again.
        if active {
            self.request_animation_tick(fps, cx);
        }
        Some(
            div()
                .debug_selector(|| "fruit-motion".into())
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| window.paint_flare(bounds, &style),
                    )
                    .size_full(),
                )
                .into_any_element(),
        )
    }
}
