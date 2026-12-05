//! Fruit design's notification card, after macOS: a rounded translucent
//! card, the chat's photo with the app's badge, the name with "now" on
//! its line, two lines of message, the message's photo on the right, and
//! a round close button at the top-left corner only while hovered.

use super::*;

/// Inside the card's edge.
const PAD: f32 = 14.0;
/// The chat's photo, and the app badge on its corner.
pub(super) const PHOTO: f32 = 44.0;
const BADGE: f32 = 18.0;
/// The message's photo on the right.
const THUMB: f32 = 40.0;
/// The hover close button.
const CLOSE: f32 = 20.0;

impl NotifyView {
    /// The card's own fill: a translucent tint over the system's blur
    /// (the window asks for it, with rounded corners and the system's
    /// hairline edge).
    pub(super) fn fruit_card(
        root: Stateful<Div>,
        theme: &gpui_kit::component::theme::Theme,
    ) -> Stateful<Div> {
        root.bg(theme.popover.opacity(0.62))
    }

    /// One Fruit glass lens over the whole card (the bevel and sheen of
    /// the liquid glass look); a single lens keeps the popup cheap.
    pub(super) fn fruit_glass(root: Stateful<Div>, cx: &App) -> Stateful<Div> {
        match crate::ui::glass::lens(crate::ui::glass::GlassRole::Card, cx) {
            Some(lens) => root.backdrop_glass(Some(lens)),
            None => root,
        }
    }

    pub(super) fn render_fruit_message(
        &self,
        title: SharedString,
        body: SharedString,
        picture: AnyElement,
        media: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme = cx.theme();
        let hovered = self.hovered;
        div()
            .relative()
            .h(px(MIN_HEIGHT))
            .w_full()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(PAD))
            .child(
                div()
                    .relative()
                    .flex_none()
                    .size(px(PHOTO))
                    .child(
                        div()
                            .size(px(PHOTO))
                            .rounded_full()
                            .overflow_hidden()
                            .child(picture),
                    )
                    .child(logo_sized(BADGE).absolute().right(px(-3.)).bottom(px(-3.))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_sm()
                                    .font_medium()
                                    .text_color(theme.foreground.opacity(0.9))
                                    .truncate()
                                    .child(title),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .text_xs()
                                    .text_color(theme.muted_foreground.opacity(0.8))
                                    .child(tr(keys::Q_MISC_NOTIFY_NOW)),
                            ),
                    )
                    .child(
                        div()
                            .text_sm()
                            .mt(px(1.))
                            .line_height(px(18.))
                            .text_color(theme.foreground.opacity(0.68))
                            .line_clamp(2)
                            .text_ellipsis()
                            .child(body),
                    ),
            )
            .when_some(media, |this, media| {
                this.child(
                    img(media)
                        .flex_none()
                        .size(px(THUMB))
                        .rounded(px(8.))
                        .object_fit(ObjectFit::Cover),
                )
            })
            .when(hovered, |this| {
                this.child(
                    div()
                        .id("notify-close")
                        .absolute()
                        .left(px(4.))
                        .top(px(4.))
                        .size(px(CLOSE))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(theme.secondary)
                        .border_1()
                        .border_color(theme.border)
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.secondary_hover))
                        .child(
                            Icon::new(gpui_kit::assets::IconName::X)
                                .size(px(10.))
                                .text_color(theme.muted_foreground),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.send(ViewEvent::Close, cx);
                        })),
                )
            })
            .when(self.actions_visible(), |this| {
                this.child(
                    div().absolute().right(px(PAD)).bottom(px(8.)).child(
                        Button::new("notify-reply")
                            .xsmall()
                            .rounded(ButtonRounded::Size(px(10.)))
                            .label(tr(keys::Q_MISC_REPLY))
                            .on_click(cx.listener(|this, _, window, cx| {
                                cx.stop_propagation();
                                this.open_reply(window, cx);
                            })),
                    ),
                )
            })
    }
}
