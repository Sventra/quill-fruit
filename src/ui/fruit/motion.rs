//! Fruit design's moving flare. While motion is on, the window's backdrop
//! lays a small frame of the flare (drawn on the CPU from the same formula
//! as the still one, grain included) over the still flare, scaled to the
//! window, and asks the frame clock for the next tick at Calm's 15 or
//! Lively's 30 frames a second. The clock stops behind another app, in a
//! hidden window and when nothing asks; Reduce Motion, battery saving and
//! Motion Off draw the still flare alone, so glass reuses its backdrop.
#![deny(clippy::indexing_slicing)]

use crate::ui::QuillApp;
use gpui_kit::*;
use quill::fruit::flare::{FlareSpec, STILL_T, raster};
use quill::fruit::{FruitLook, FruitMotion};
use std::sync::Arc;
use std::time::Instant;

/// The moving frame's size, scaled to the window: the flare is soft.
const FRAME_W: u32 = 480;
const FRAME_H: u32 = 300;

/// One drawn frame and what it was drawn for.
struct Frame {
    key: (FlareSpec, u32),
    image: Arc<RenderImage>,
}

thread_local! {
    static FRAME: std::cell::Cell<Option<Frame>> = const { std::cell::Cell::new(None) };
    static START: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

/// Frames a second and how fast the flare's clock runs, for a motion.
fn pace(motion: FruitMotion) -> Option<(u32, f32)> {
    match motion {
        FruitMotion::Off => None,
        FruitMotion::Calm => Some((15, 1.0)),
        FruitMotion::Lively => Some((30, 2.2)),
    }
}

fn image_of(spec: &FlareSpec, t: f32) -> Arc<RenderImage> {
    let frame = raster(spec, FRAME_W, FRAME_H, t);
    // GPUI images take BGRA in an RGBA container: the raster's order.
    let buffer = image::RgbaImage::from_raw(frame.width, frame.height, frame.bgra)
        .unwrap_or_else(|| image::RgbaImage::new(1, 1));
    Arc::new(RenderImage::new(smallvec::SmallVec::from_buf([
        image::Frame::new(buffer),
    ])))
}

impl QuillApp {
    /// Whether the flare moves now.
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

    /// The moving frame over the still flare, and the next tick.
    pub(in crate::ui) fn fruit_motion_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let Some((spec, fps, speed)) = self.fruit_motion() else {
            if let Some(old) = FRAME.with(std::cell::Cell::take) {
                cx.drop_image(old.image, None);
            }
            return None;
        };
        let start = START.with(|cell| {
            let at = cell.get().unwrap_or_else(Instant::now);
            cell.set(Some(at));
            at
        });
        let seconds = start.elapsed().as_secs_f32() * speed;
        let tick = (seconds * fps as f32) as u32;
        let key = (spec, tick);
        let current = FRAME.with(std::cell::Cell::take);
        let image = match current {
            Some(frame) if frame.key == key => frame.image,
            stale => {
                if let Some(old) = stale {
                    cx.drop_image(old.image, None);
                }
                image_of(&spec, STILL_T + tick as f32 / fps as f32)
            }
        };
        FRAME.with(|cell| {
            cell.set(Some(Frame {
                key,
                image: image.clone(),
            }))
        });
        self.request_animation_tick(fps, cx);
        Some(
            img(image)
                .debug_selector(|| "fruit-motion".into())
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .object_fit(ObjectFit::Fill)
                .into_any_element(),
        )
    }
}
