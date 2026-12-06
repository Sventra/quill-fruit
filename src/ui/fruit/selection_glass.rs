//! Fruit design's selection bar: while messages are selected, the header's
//! nameplate capsule stretches into a capsule holding the selection's
//! actions, and Cancel is pulled off its end as a drop of goo
//! (`goo::Drip`), settling as a round glass button with a cross (an iOS
//! close button). The header fades out under the glass, and cancelling
//! runs it all backwards.
//!
//! One clock drives it (`SelectionFx::glass`, linear over
//! `SELECTION_GLASS_DURATION`); [`phase`] splits it into the fade, the
//! stretch and the drip.
#![deny(clippy::indexing_slicing)]

use crate::ui::QuillApp;
use crate::ui::goo::{self, Drip, Edge};
use crate::ui::motion::SELECTION_GLASS_DURATION;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use quill::lang::{keys, tr};
use std::cell::Cell;
use std::rc::Rc;

/// The capsule's inset around its buttons (which fill its height), the
/// same on every side, so the filled pill inside is concentric with the
/// glass.
const INSET: f32 = 5.;

/// Seconds into the run: the header fading out as the glass comes up.
const FADE: f32 = 0.08;
/// The nameplate stretching to the actions' width.
const GROW: f32 = 0.26;
/// The actions' labels coming up while it stretches.
const LABELS: (f32, f32) = (0.05, 0.2);
/// Cancel starting to leave the capsule's end.
const DRIP_FROM: f32 = 0.1;
/// Cancel's drip, played faster than the goo's own `DRIP`; it settles as
/// the run ends.
const DRIP_LEN: f32 = 0.55;

/// Where the header bar sits on the flare (across, depth), for the goo's
/// colour.
const HEADER_AT: (f32, f32) = (0.45, 0.06);

/// The run at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui) struct Phase {
    /// The header's opacity under the glass.
    pub(in crate::ui) header: f32,
    /// The glass's own opacity while it takes over from the nameplate's.
    glass: f32,
    /// The capsule's stretch, from the nameplate's width (0) to the
    /// actions' (1), with a little overshoot.
    grow: f32,
    /// The actions' labels' opacity.
    labels: f32,
    /// How far Cancel's drip has run, once it started.
    drip: Option<f32>,
}

fn span(t: f32, start: f32, end: f32) -> f32 {
    ((t - start) / (end - start)).clamp(0.0, 1.0)
}

/// A stretch that runs a touch past its end and settles back, as the
/// liquid's momentum carries it.
fn ease_out_back(t: f32) -> f32 {
    const C1: f32 = 1.2;
    const C3: f32 = C1 + 1.0;
    1.0 + C3 * (t - 1.0).powi(3) + C1 * (t - 1.0).powi(2)
}

/// The run at `progress` (`0` the header, `1` settled).
pub(in crate::ui) fn phase(progress: f32) -> Phase {
    let s = progress.clamp(0.0, 1.0) * SELECTION_GLASS_DURATION.as_secs_f32();
    Phase {
        header: 1.0 - span(s, 0.0, FADE),
        glass: span(s, 0.0, FADE),
        grow: ease_out_back(span(s, 0.0, GROW)),
        labels: span(s, LABELS.0, LABELS.1),
        drip: (s > DRIP_FROM).then(|| span(s, DRIP_FROM, DRIP_FROM + DRIP_LEN)),
    }
}

/// An invisible layer that reports its box's size into `cell` as it lays
/// out.
fn measure(cell: Rc<Cell<(f32, f32)>>) -> impl IntoElement {
    canvas(
        move |bounds, _, _| {
            cell.set((f32::from(bounds.size.width), f32::from(bounds.size.height)));
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

/// [`measure`] for the header's nameplate: its width only.
pub(in crate::ui) fn measure_width(cell: Rc<Cell<f32>>) -> impl IntoElement {
    canvas(
        move |bounds, _, _| cell.set(f32::from(bounds.size.width)),
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

impl QuillApp {
    /// The selection bar as Fruit's glass, `progress` of the way out: the
    /// capsule of `actions` grown from the nameplate, and Cancel pulled
    /// off its end.
    pub(in crate::ui) fn fruit_selection_glass(
        &self,
        progress: f32,
        actions: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let phase = phase(goo::demo_drip_at().unwrap_or(progress));
        let motion = &self.frame.motion;
        let (natural, thick) = motion.selection_actions.get();
        // Unknown for the first frame: the capsule takes its own width,
        // and nothing drips until it is measured.
        let width = (natural > 0.0 && thick > 0.0).then(|| {
            let from = match motion.nameplate_width.get() {
                w if w > 0.0 => w,
                _ => thick,
            };
            from + (natural - from) * phase.grow
        });
        let drip = width.zip(phase.drip).map(|(width, at)| {
            let drip = Drip {
                edge: Edge::Right,
                anchor: (width, thick),
            };
            (drip, drip.frame(at))
        });
        let color = self.goo_color_at(HEADER_AT, cx);
        let goo = drip
            .filter(|(_, frame)| frame.goo > 0.0)
            .map(|(drip, frame)| goo::silhouette(drip, frame, color));
        let row = div()
            .relative()
            .flex_none()
            .h_full()
            .p(px(INSET))
            .flex()
            .items_center()
            .opacity(phase.labels)
            .children(actions)
            .child(measure(motion.selection_actions.clone()));
        let capsule = self.capsule_frame(
            div()
                .debug_selector(|| "fruit-selection-actions".into())
                .relative()
                .flex_none()
                .h_full()
                .when_some(width, |this, width| this.w(px(width)))
                .opacity(phase.glass)
                .children(goo)
                .child(
                    // A flex box, so the row keeps its own width (what it
                    // measures) however wide the capsule is.
                    div()
                        .h_full()
                        .flex()
                        .when(width.is_some(), |this| this.w_full())
                        .overflow_hidden()
                        .rounded_full()
                        .child(row),
                ),
            cx,
        );
        let glass_drop = drip.filter(|(_, frame)| frame.goo < 1.0).map(|(_, frame)| {
            let (left, top, width, height) = frame.drop;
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
        let cancel = drip.map(|(_, frame)| {
            let (left, top, width, height) = frame.drop;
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
                    // Opens from a sliver across the middle, as the AI
                    // drop's label does.
                    div()
                        .w_full()
                        .h(px(height * frame.content))
                        .overflow_hidden()
                        .rounded_full()
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .w_full()
                                .h(px(height))
                                .flex_none()
                                .child(cancel_button(cx)),
                        ),
                )
        });
        div()
            .id("selection-bar")
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h_full()
            .occlude()
            .flex()
            .items_center()
            .child(
                div()
                    .relative()
                    .flex_none()
                    .h_full()
                    .children(glass_drop)
                    .child(capsule)
                    .children(cancel),
            )
            .into_any_element()
    }
}

/// Cancel as the settled drop: a cross filling the round glass.
#[inline(never)]
fn cancel_button(cx: &mut Context<QuillApp>) -> AnyElement {
    let ink = crate::ui::fruit::card_ink();
    Button::new("selection-cancel")
        .icon(IconName::Close)
        .ghost()
        .rounded_full()
        .size_full()
        .bg(transparent_black())
        .border_color(transparent_black())
        .when_some(ink, |this, ink| this.text_color(ink))
        .tooltip(tr(keys::CANCEL))
        .on_click(cx.listener(|this, _, window, cx| {
            this.end_selection(window, cx);
        }))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{DRIP_FROM, DRIP_LEN, phase};
    use crate::ui::motion::SELECTION_GLASS_DURATION;

    #[test]
    fn the_drip_settles_as_the_run_ends() {
        let end = DRIP_FROM + DRIP_LEN;
        assert!((end - SELECTION_GLASS_DURATION.as_secs_f32()).abs() < 1e-3);
        assert!(phase(1.0).drip.is_some_and(|d| (d - 1.0).abs() < 1e-5));
    }

    #[test]
    fn the_header_shows_at_rest_and_the_glass_when_settled() {
        let rest = phase(0.0);
        assert_eq!((rest.header, rest.glass, rest.drip), (1.0, 0.0, None));
        let settled = phase(1.0);
        assert_eq!(
            (settled.header, settled.glass, settled.labels),
            (0.0, 1.0, 1.0)
        );
        assert!((settled.grow - 1.0).abs() < 1e-5);
    }

    #[test]
    fn the_stretch_overshoots_a_little_and_settles() {
        let peak = (0..=100)
            .map(|i| phase(i as f32 / 100.0).grow)
            .fold(0.0_f32, f32::max);
        assert!(peak > 1.0 && peak < 1.15, "{peak}");
    }
}
