//! Fruit design's Apple-style touches on the existing chrome: the large
//! title at the top of the chat list (the tab shown, as Messages and Mail
//! title their sidebar).
#![deny(clippy::indexing_slicing)]

use crate::ui::QuillApp;
use crate::ui::chat_list_state::SidebarTab;
use gpui_kit::*;
use quill::lang::{keys, tr};
use quill::layout_style::Look;

/// The large title's size and weight.
const TITLE_PX: f32 = 26.;

impl QuillApp {
    /// The chat list's large title while Fruit draws the cards.
    pub(in crate::ui) fn fruit_large_title(&self) -> Option<AnyElement> {
        if !self.fruit_look().is_on() || self.look() != Look::Cards {
            return None;
        }
        let title = match self.chat_list.tab {
            SidebarTab::Chats => tr(keys::RECENT_CHATS),
            SidebarTab::Contacts => tr(keys::MENU_CONTACTS),
            SidebarTab::Calls => tr(keys::MENU_CALLS),
        };
        Some(
            div()
                .debug_selector(|| "fruit-large-title".into())
                .px_2()
                .pt_1()
                .text_size(px(TITLE_PX))
                .font_weight(FontWeight::BOLD)
                .line_height(relative(1.15))
                .child(title)
                .into_any_element(),
        )
    }
}
