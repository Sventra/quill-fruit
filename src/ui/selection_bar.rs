//! The bar that replaces the conversation header while messages are
//! selected: Forward N, Delete N, Copy, Download, Save, Save as HTML,
//! Unpin, Report N and Cancel (tdesktop `TopBarWidget` selection mode).
//! Each button is built in its own function, so a debug build does not
//! reserve all of them in one frame (docs/decisions/main-thread-stack.md).
#![deny(clippy::indexing_slicing)]

use super::app::QuillApp;
use super::motion::SelectionActions;
use gpui_kit::component::button::*;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use quill::ids::ChatId;
use quill::lang::{keys, tr, tr_with};

impl QuillApp {
    /// The bar, slid `slide` (`0..=1`) of the way in over the header (under
    /// Fruit's capsules, the glass's run, `SelectionFx::glass`).
    #[inline(never)]
    pub(super) fn selection_bar(
        &self,
        chat_id: ChatId,
        slide: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let count = self
            .frame
            .motion
            .selection
            .try_borrow()
            .map_or(0, |fx| fx.last_count);
        // Web K's selection plate buttons are pills (`.chat-input-plate-button`).
        let rounded = super::chrome::bars::action_rounding(self.chrome_metrics());
        let capsules = self.fruit_header_capsules();
        let look = Look {
            rounded,
            capsule: capsules.then(|| Ink {
                danger: cx.theme().danger,
                label: crate::ui::fruit::card_ink(),
            }),
        };
        let shown = self.selection_actions(chat_id);
        let mut actions: Vec<AnyElement> = Vec::new();
        if shown.forward {
            actions.push(selection_forward_button(count, look, cx));
        }
        actions.push(selection_delete_button(count, look, cx));
        actions.push(selection_copy_button(look, cx));
        if shown.download {
            actions.push(selection_download_button(look, cx));
        }
        if shown.save {
            actions.push(selection_save_button(look, cx));
        }
        if shown.html {
            actions.push(
                look.apply(self.selection_html_button(cx), Tone::Plain)
                    .into_any_element(),
            );
        }
        if shown.unpin {
            actions.push(selection_unpin_button(look, cx));
        }
        if shown.report {
            actions.push(selection_report_button(count, look, cx));
        }
        if capsules {
            // Fruit design: the actions grow out of the header's nameplate
            // and Cancel drips off their capsule (`fruit::selection_glass`).
            return self.fruit_selection_glass(slide, actions, cx);
        }
        let cancel = selection_cancel_button(look, cx);
        div()
            .id("selection-bar")
            .absolute()
            .left_0()
            .right_0()
            .h_full()
            .occlude()
            .flex()
            .items_center()
            .gap_2()
            .top(relative(-(1. - slide)))
            .px_4()
            .bg(cx.theme().background)
            .border_b_1()
            .border_color(cx.theme().border)
            .children(actions)
            .child(div().flex_1())
            .child(cancel)
            .into_any_element()
    }
}

impl QuillApp {
    /// The bar's optional buttons: the selection's, or while the bar goes
    /// away (the selection already gone), the last ones it showed.
    fn selection_actions(&self, chat_id: ChatId) -> SelectionActions {
        let motion = &self.frame.motion.selection;
        if !self.selecting_in(chat_id) {
            return motion
                .try_borrow()
                .map_or_else(|_| SelectionActions::default(), |fx| fx.last_actions);
        }
        let actions = SelectionActions {
            forward: self.selection_forwardable(chat_id),
            download: !self.selection_missing_files(chat_id).is_empty(),
            save: self.selection_has_media(chat_id),
            html: self.selection_html_target(chat_id).is_some(),
            unpin: self.selection_unpinnable(chat_id),
            report: self.selection_reportable(chat_id),
        };
        // A re-entrant frame keeps the last ones.
        if let Ok(mut fx) = motion.try_borrow_mut() {
            fx.last_actions = actions;
        }
        actions
    }
}

/// How the bar's buttons are drawn: the kit's own (Forward and Delete
/// filled), or as labels on Fruit's glass capsules.
#[derive(Clone, Copy)]
struct Look {
    rounded: ButtonRounded,
    /// The labels' colours while the buttons sit in a glass capsule.
    capsule: Option<Ink>,
}

#[derive(Clone, Copy)]
struct Ink {
    danger: Hsla,
    /// The capsule's own ink (Clear glass over a pale flare), else the
    /// theme's.
    label: Option<Hsla>,
}

/// What a button does, for its colour.
#[derive(Clone, Copy)]
enum Tone {
    /// The main action (Forward).
    Accent,
    /// The destructive one (Delete).
    Danger,
    Plain,
}

impl Look {
    /// `button` in the bar's look. On glass the buttons are labels with no
    /// fill of their own (one lens per group, never glass on glass), the
    /// destructive one in red as Apple's toolbars mark it, and the main
    /// action the one filled pill.
    fn apply(self, button: Button, tone: Tone) -> Button {
        let button = button.rounded(self.rounded);
        match (self.capsule, tone) {
            (None, Tone::Accent | Tone::Danger) => button.primary(),
            (None, Tone::Plain) => button.ghost(),
            // The one filled pill on the glass, as the folder strip marks
            // its chosen chip: an accent label alone is too faint there.
            (Some(_), Tone::Accent) => button.primary().h_full(),
            (Some(ink), tone) => {
                let button = button
                    .ghost()
                    .h_full()
                    .px_3()
                    .bg(transparent_black())
                    .border_color(transparent_black());
                match tone {
                    Tone::Danger => button.text_color(ink.danger),
                    Tone::Accent | Tone::Plain => {
                        button.when_some(ink.label, |b, c| b.text_color(c))
                    }
                }
            }
        }
    }
}

#[inline(never)]
fn selection_forward_button(count: usize, look: Look, cx: &mut Context<QuillApp>) -> AnyElement {
    look.apply(Button::new("selection-forward"), Tone::Accent)
        .label(tr_with(
            keys::Q_CHAT_FORWARD_2,
            &[("count", &count.to_string())],
        ))
        .on_click(cx.listener(|this, _, window, cx| {
            this.open_forward_picker(window, cx);
        }))
        .into_any_element()
}

#[inline(never)]
fn selection_delete_button(count: usize, look: Look, cx: &mut Context<QuillApp>) -> AnyElement {
    look.apply(Button::new("selection-delete"), Tone::Danger)
        .label(tr_with(
            keys::Q_CHAT_DELETE,
            &[("count", &count.to_string())],
        ))
        .on_click(cx.listener(|this, _, window, cx| {
            this.confirm_delete_selection(window, cx);
        }))
        .into_any_element()
}

#[inline(never)]
fn selection_copy_button(look: Look, cx: &mut Context<QuillApp>) -> AnyElement {
    look.apply(Button::new("selection-copy"), Tone::Plain)
        .label(tr(keys::Q_CHAT_COPY_AS_TEXT))
        .tooltip(tr(keys::CONTEXT_COPY_SELECTED_ITEMS))
        .on_click(cx.listener(|this, _, _, cx| {
            this.copy_selection_text(cx);
        }))
        .into_any_element()
}

#[inline(never)]
fn selection_download_button(look: Look, cx: &mut Context<QuillApp>) -> AnyElement {
    look.apply(Button::new("selection-download"), Tone::Plain)
        .label(tr(keys::Q_CHAT_DOWNLOAD))
        .tooltip(tr(keys::Q_CHAT_DOWNLOAD_SELECTED))
        .on_click(cx.listener(|this, _, _, cx| {
            this.download_selection(cx);
        }))
        .into_any_element()
}

#[inline(never)]
fn selection_save_button(look: Look, cx: &mut Context<QuillApp>) -> AnyElement {
    look.apply(Button::new("selection-save"), Tone::Plain)
        .label(tr(keys::SETTINGS_SAVE))
        .tooltip(tr(keys::Q_CHAT_SAVE_SELECTED))
        .on_click(cx.listener(|this, _, _, cx| {
            this.save_selection(cx);
        }))
        .into_any_element()
}

#[inline(never)]
fn selection_unpin_button(look: Look, cx: &mut Context<QuillApp>) -> AnyElement {
    look.apply(Button::new("selection-unpin"), Tone::Plain)
        .label(tr(keys::CONTEXT_UNPIN_FROM_TOP))
        .tooltip(tr(keys::Q_CHAT_UNPIN_SELECTED))
        .on_click(cx.listener(move |this, _, window, cx| {
            if let Some(draft) = this.forward_draft() {
                this.confirm_unpin(
                    draft.from_chat_id,
                    draft.message_ids,
                    crate::ui::pin_box::UnpinOrigin::Selection,
                    window,
                    cx,
                );
            }
        }))
        .into_any_element()
}

#[inline(never)]
fn selection_report_button(count: usize, look: Look, cx: &mut Context<QuillApp>) -> AnyElement {
    look.apply(Button::new("selection-report"), Tone::Plain)
        .label(tr_with(
            keys::Q_CHAT_REPORT_2,
            &[("count", &count.to_string())],
        ))
        .on_click(cx.listener(|this, _, window, cx| {
            this.report_selection(window, cx);
        }))
        .into_any_element()
}

#[inline(never)]
fn selection_cancel_button(look: Look, cx: &mut Context<QuillApp>) -> AnyElement {
    look.apply(Button::new("selection-cancel"), Tone::Plain)
        .label(tr(keys::CANCEL))
        .on_click(cx.listener(|this, _, window, cx| {
            this.end_selection(window, cx);
        }))
        .into_any_element()
}
