//! Sidebar and cached chat-row slots.

use super::super::app::QuillApp;
use super::full;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::*;

impl QuillApp {
    /// The chat list, as a cached slice filling its laid-out column,
    /// with its layer painting the animated content just above it.
    /// Floating: the column owns its gutter on the left, top and bottom,
    /// and the list sits in a card inside it.
    pub(in crate::ui) fn sidebar_slot(&self, cx: &App) -> AnyElement {
        let chrome = self.chrome();
        let gutter = px(chrome.metrics.gutter);
        let column = div()
            .id("sidebar-slot")
            .role(gpui_kit::Role::Group)
            .a11y_tag(quill::agent::ui_driver::redact::REGION_CHAT_LIST)
            .relative()
            .w(gutter + self.list_width() + px(self.folder_rail_width()))
            .flex_none()
            .h_full()
            .pl(gutter)
            .py(gutter);
        let card = super::super::chrome::frames::card(
            div()
                .debug_selector(|| "sidebar-card".into())
                .relative()
                .size_full(),
            &chrome,
            cx.theme(),
            self.card_glass(cx).as_ref(),
        );
        match &self.slices.sidebar {
            Some(parts) => {
                super::super::image_budget::slice_shown(parts.slice.entity_id(), None);
                // When the chat rows live in their own cached `SidebarRows`
                // slice inside `Sidebar`, keep `Sidebar` itself uncached:
                // GPUI's `prepaint_view` sets `window.refreshing = true` while
                // re-rendering a `.cached()` view, which would otherwise force
                // every nested `.cached()` child (`SidebarRows`) to rebuild on
                // every folder-tab underline spring frame.
                let use_rows_slice = self.pane_mode() == super::super::app::PaneMode::Ready
                    && self.chat_list.tab == super::super::chat_list_state::SidebarTab::Chats
                    && !self.search_is_open()
                    && self.slices.sidebar_rows.is_some();
                let sidebar_view = if use_rows_slice {
                    parts.slice.clone().into_any_element()
                } else {
                    parts.slice.clone().cached(full()).into_any_element()
                };
                column
                    .child(card.child(sidebar_view).child(parts.painter.clone().live()))
                    .into_any_element()
            }
            None => column.child(card).into_any_element(),
        }
    }

    /// The chat-rows slice and its own animation layer, embedded inside
    /// `Sidebar` so folder-tab underline spring frames replay cached rows
    /// instead of rebuilding the virtual list.
    pub(in crate::ui) fn sidebar_rows_slot(&self) -> Option<AnyElement> {
        let parts = self.slices.sidebar_rows.as_ref()?;
        super::super::image_budget::slice_shown(parts.slice.entity_id(), None);
        Some(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(parts.slice.clone().cached(full()))
                .child(parts.painter.clone().live())
                .into_any_element(),
        )
    }
}
