//! Fruit design's reply bar: not a header inside the message field but a
//! capsule of its own above it, pulled out of the field's top as goo
//! (`goo::Sheet`) the way the AI drop leaves the "+" capsule, and drawn
//! back in when the reply goes. The goo paints under the field's capsule
//! (whose glass is the goo's colour) and over the bar's glass, which shows
//! as the goo fades; the bar's content opens from a sliver over everything.
#![deny(clippy::indexing_slicing)]

use crate::ui::QuillApp;
use crate::ui::goo::{self, Sheet};
use crate::ui::surface_reveal::MeasureSize;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Between the bar and the field (the composer's `gap_2`).
const GAP: f32 = 8.0;
/// The bar's content inside its capsule.
const PAD_X: f32 = 14.0;
const PAD_Y: f32 = 6.0;
/// The content's height until it was laid out once.
const CONTENT_GUESS: f32 = 40.0;

impl QuillApp {
    /// The message field's capsule (`field`, its row and what hangs over
    /// it), `height` tall when one line, with the reply bar above it while
    /// a reply is set.
    pub(in crate::ui) fn fruit_field_capsule(
        &self,
        field: Div,
        height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let drawn = self.follow_bar(
            &self.frame.surfaces.fruit_reply_drop,
            self.chat_ui.reply().cloned(),
            cx,
        );
        let Some(drawn) = drawn else {
            return self
                .capsule_frame(field, cx)
                .rounded(px(height / 2.))
                .into_any_element();
        };
        let progress = goo::demo_drip_at().unwrap_or(drawn.shown);
        let measured = self.frame.surfaces.reply_bar_size.height.clone();
        let content = match f32::from(measured.get()) {
            h if h > 0.0 => h,
            _ => CONTENT_GUESS,
        };
        let bar = content + 2.0 * PAD_Y;
        let frame = Sheet { bar, gap: GAP }.frame(progress);
        let goo = (frame.goo > 0.0).then(|| goo::sheet_silhouette(frame, self.goo_color(cx)));
        let field = self.capsule_frame(field, cx).rounded(px(height / 2.));
        let glass = (frame.goo < 1.0).then(|| {
            self.capsule_frame(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(frame.bar_top))
                    .h(px(frame.bar_height)),
                cx,
            )
            .rounded(px(bar / 2.))
        });
        let banner = MeasureSize {
            height: Some(measured),
            width: None,
            child: self
                .composer_reply_banner(&drawn.value, cx)
                .into_any_element(),
        };
        // Opens from a thin sliver across the bar's middle.
        let label = div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(frame.bar_top))
            .h(px(frame.bar_height))
            .flex()
            .items_center()
            .child(
                div()
                    .w_full()
                    .h(px(frame.bar_height * frame.content))
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .child(div().w_full().flex_none().px(px(PAD_X)).child(banner)),
            );
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(div().flex_none().h(px((bar + GAP) * frame.room)))
            .child(
                div()
                    .relative()
                    .children(glass)
                    .children(goo)
                    .child(field)
                    .child(label),
            )
            .into_any_element()
    }
}
