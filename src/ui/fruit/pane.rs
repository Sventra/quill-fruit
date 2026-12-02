//! Fruit design's Paned layout: the conversation in its own glass pane,
//! inset by the gutter like the side panels' card. With Match sidebar glass
//! the pane takes the sidebar's Clear or Tinted glass; without it, a deeper
//! frost of its own.
#![deny(clippy::indexing_slicing)]

use crate::ui::QuillApp;
use crate::ui::glass::GlassRole;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::*;
use quill::fruit::{FruitGlass, FruitLayout, FruitLook};
use quill::layout_style::Look;

/// How much of the frost the pane's own glass keeps (Paned, not matched).
const OWN_FROST: f32 = 0.75;

impl QuillApp {
    /// Whether the conversation sits in its own pane now.
    pub(in crate::ui) fn fruit_paned(&self) -> bool {
        matches!(self.fruit_look(), FruitLook::On(_))
            && self.appearance.fruit.layout == FruitLayout::Paned
            && self.look() == Look::Cards
    }

    /// The pane's glass: the sidebar's, or its own deeper frost.
    fn pane_glass(&self, cx: &App) -> Option<LensStyle> {
        let base = crate::ui::glass::lens(GlassRole::Card, cx)?;
        if self.appearance.fruit.match_glass {
            return Some(base);
        }
        let tinted = crate::ui::glass::recipes::fruit(base, GlassRole::Card, FruitGlass::Tinted);
        Some(match tinted.material {
            LensMaterial::Clear {
                bend,
                frost,
                blur,
                blur_mix,
            } => LensStyle {
                material: LensMaterial::Clear {
                    bend,
                    frost: frost.max(OWN_FROST),
                    blur,
                    blur_mix,
                },
                ..tinted
            },
            _ => tinted,
        })
    }

    /// `slot` (the conversation) as Paned draws it, or as it is.
    pub(in crate::ui) fn fruit_chat_pane(
        &self,
        slot: AnyElement,
        gutter: f32,
        cx: &App,
    ) -> AnyElement {
        if !self.fruit_paned() {
            return slot;
        }
        let chrome = self.chrome();
        div()
            .id("fruit-chat-pane")
            .debug_selector(|| "fruit-chat-pane".into())
            .flex_1()
            .min_w_0()
            .h_full()
            .py(px(gutter))
            .pr(px(gutter))
            .child(crate::ui::chrome::frames::card(
                div().size_full().flex().child(slot),
                &chrome,
                cx.theme(),
                self.pane_glass(cx).as_ref(),
            ))
            .into_any_element()
    }
}
