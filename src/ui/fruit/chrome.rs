//! Fruit design's Apple-style touches on the existing chrome: the large
//! title at the top of the chat list (the tab shown, as Messages and Mail
//! title their sidebar).
#![deny(clippy::indexing_slicing)]

use crate::ui::QuillApp;
use crate::ui::chat_list_state::SidebarTab;
use gpui_kit::*;
use quill::lang::{keys, tr};

/// The large title's size and weight.
const TITLE_PX: f32 = 26.;
/// The window buttons over a pale flare: Fruit's dark ink.
const STRIP_INK: u32 = 0x15121e;

impl QuillApp {
    /// Whether the header floats as capsules (Fruit's Open layout over
    /// cards; Paned keeps it inside the pane).
    pub(in crate::ui) fn fruit_header_capsules(&self) -> bool {
        self.fruit_look().is_on()
            && self.draws_cards()
            && self.appearance.fruit.layout == quill::fruit::FruitLayout::Open
    }

    /// Whether the chat list wears Fruit's sidebar: the large title, the
    /// search above the folder chips, and the white fills.
    pub(in crate::ui) fn fruit_large_title_shown(&self) -> bool {
        self.fruit_look().is_on() && self.draws_cards()
    }

    /// The window buttons' ink on Fruit's bare strip: dark where the
    /// flare's edge there is too pale for white (the scrim's test), else
    /// the theme's own.
    pub(in crate::ui) fn fruit_strip_ink(&self) -> Option<Hsla> {
        let quill::fruit::FruitLook::On(spec) = self.fruit_look() else {
            return None;
        };
        (self.fruit_large_title_shown() && quill::fruit::flare::strip_scrim_alpha(&spec) > 0.)
            .then(|| rgb(STRIP_INK).into())
    }

    /// The chat list's large title while Fruit draws the cards.
    pub(in crate::ui) fn fruit_large_title(&self) -> Option<AnyElement> {
        if !self.fruit_large_title_shown() {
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

    /// A search field as Fruit draws it: a capsule with a white wash, the
    /// magnifier inside and the borderless field after it (the mockup's
    /// search). `field` is the kit `Textarea`, already sized.
    pub(in crate::ui) fn fruit_search_capsule(
        &self,
        field: gpui_kit::component::input::Textarea,
        cx: &App,
    ) -> Div {
        use gpui_kit::component::theme::ActiveTheme as _;
        div()
            .flex()
            .items_center()
            .gap_1()
            .pl_3()
            .rounded_full()
            .bg(super::fill(super::FILL_SEARCH))
            .child(
                gpui_kit::component::Icon::new(gpui_kit::assets::IconName::Search)
                    .size(px(15.))
                    .text_color(cx.theme().muted_foreground),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(field.border_0().bg(gpui_kit::transparent_black())),
            )
    }
}
