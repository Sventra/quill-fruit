//! Frost behind Fruit design's message bubbles. A bubble over the flare
//! shows the flare through its translucent fill; frost draws, under that
//! fill and inside the bubble's rounded shape, the same flare at the same
//! moment with less of its grain, so the text sits on a calmer patch. It is
//! drawn by the flare shader (`Window::paint_flare`), lined up with the
//! window's own flare, and costs one small quad per visible bubble: no
//! backdrop is copied and no glass is involved.
#![deny(clippy::indexing_slicing)]

use gpui_kit::*;
use quill::fruit::flare::FlareSpec;

/// The flare the window drew this frame, and how much the bubbles frost it.
#[derive(Clone, Copy)]
struct Drawn {
    spec: FlareSpec,
    time: f32,
    frost: f32,
}

thread_local! {
    static DRAWN: std::cell::Cell<Option<Drawn>> = const { std::cell::Cell::new(None) };
}

/// The window's backdrop says which flare it drew (`None`: no flare).
pub(in crate::ui) fn note_drawn(drawn: Option<(FlareSpec, f32)>, frost: f32) {
    DRAWN.with(|cell| {
        cell.set(drawn.map(|(spec, time)| Drawn { spec, time, frost }));
    });
}

/// The frost under a bubble with corners of `radius`, or nothing while no
/// flare is drawn or frost is off.
pub(in crate::ui) fn bubble_frost(radius: Pixels) -> Option<AnyElement> {
    let drawn = DRAWN.with(std::cell::Cell::get)?;
    if drawn.frost <= 0.0 {
        return None;
    }
    let mut style = super::motion::flare_style(&drawn.spec, drawn.time);
    style.grain *= 1.0 - drawn.frost;
    Some(
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let whole = Bounds::new(point(px(0.), px(0.)), window.viewport_size());
                window.with_rounded_content_mask(bounds, Corners::all(radius), |window| {
                    window.paint_flare(whole, &style);
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element(),
    )
}
