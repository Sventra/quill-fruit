//! Fruit design's edit and reply bars: not a header inside the message
//! field but a
//! capsule of its own above it, pulled out of the field's top as goo
//! (`goo::Sheet`): it rises out of the field's middle, its neck thins to a
//! thread and snaps, and it springs out to the field's width, and drawn
//! back in when the edit or reply ends. The goo paints over the field's
//! and the bar's glass (it is their colour) and under the field's content;
//! the glass shows as the goo fades; the bar's content opens from a sliver over everything.
#![deny(clippy::indexing_slicing)]

use crate::ui::QuillApp;
use crate::ui::goo::{self, Sheet};
use crate::ui::surface_reveal::MeasureSize;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// What the bar above the field shows: an edit over a reply, as the
/// composer's own bars stack.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::ui) enum FieldBar {
    Edit(quill::composer::ComposerEdit),
    Reply(quill::composer::ComposerReplyTo),
}

/// Between the bar and the field (the composer's `gap_2`).
const GAP: f32 = 8.0;
/// The bar's content inside its capsule.
const PAD_X: f32 = 14.0;
const PAD_Y: f32 = 6.0;
/// The content's height until it was laid out once.
const CONTENT_GUESS: f32 = 40.0;

impl QuillApp {
    /// The message field's capsule (`field`, its row and what hangs over
    /// it), `height` tall when one line, with the edit or reply bar above
    /// it while one is set.
    pub(in crate::ui) fn fruit_field_capsule(
        &self,
        field: Div,
        height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let state = match (self.chat_ui.pending_edit(), self.chat_ui.reply()) {
            (Some(edit), _) => Some(FieldBar::Edit(edit.for_display())),
            (None, Some(reply)) => Some(FieldBar::Reply(reply.clone())),
            (None, None) => None,
        };
        let drawn = self.follow_bar(&self.frame.surfaces.fruit_field_bar, state, cx);
        let Some(drawn) = drawn else {
            return self
                .capsule_frame(field, cx)
                .rounded(px(height / 2.))
                .into_any_element();
        };
        let progress = goo::demo_drip_at().unwrap_or(drawn.shown);
        let surfaces = &self.frame.surfaces;
        let measured = match drawn.value {
            FieldBar::Edit(_) => surfaces.edit_bar_size.height.clone(),
            FieldBar::Reply(_) => surfaces.reply_bar_size.height.clone(),
        };
        let content = match f32::from(measured.get()) {
            h if h > 0.0 => h,
            _ => CONTENT_GUESS,
        };
        let bar = content + 2.0 * PAD_Y;
        let sheet = Sheet { bar, gap: GAP };
        let frame = sheet.frame(progress);
        let goo = (frame.goo > 0.0)
            .then(|| goo::sheet_silhouette(sheet, frame, height / 2., self.goo_color(cx)));
        // The bar is centred on the field, `bar_span` of its width.
        let side = relative((1. - frame.bar_span) / 2.);
        let across = relative(frame.bar_span);
        // Over glass the field's lens is its own layer under the goo, so it
        // frosts the backdrop and not the goo, and the goo (the glass's
        // colour) covers it until it fades; the field's content stays on
        // top. An opaque card simply covers the goo.
        let (field_glass, field) = match self.card_glass(cx) {
            Some(_) => (
                Some(
                    self.capsule_frame(div().absolute().top_0().left_0().size_full(), cx)
                        .rounded(px(height / 2.)),
                ),
                field
                    .rounded(px(height / 2.))
                    .when_some(crate::ui::fruit::card_ink(), |this, ink| {
                        this.text_color(ink)
                    }),
            ),
            None => (None, self.capsule_frame(field, cx).rounded(px(height / 2.))),
        };
        let glass = (frame.goo < 1.0).then(|| {
            self.capsule_frame(
                div()
                    .absolute()
                    .left(side)
                    .w(across)
                    .top(px(frame.bar_top))
                    .h(px(frame.bar_height)),
                cx,
            )
            .rounded(px(bar / 2.))
        });
        let banner = MeasureSize {
            height: Some(measured),
            width: None,
            child: match &drawn.value {
                FieldBar::Edit(edit) => self.composer_edit_banner(edit, cx).into_any_element(),
                FieldBar::Reply(reply) => self.composer_reply_banner(reply, cx).into_any_element(),
            },
        };
        // Opens from a thin sliver across the bar's middle.
        let label = div()
            .absolute()
            .left(side)
            .w(across)
            .top(px(frame.bar_top))
            .h(px(frame.bar_height))
            .flex()
            .items_center()
            .child(
                div()
                    .w_full()
                    .h(px(frame.bar_height * frame.content))
                    .overflow_hidden()
                    .rounded(px(bar / 2.))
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
                    .children(field_glass)
                    .children(goo)
                    .child(field)
                    .child(label),
            )
            .into_any_element()
    }
}
