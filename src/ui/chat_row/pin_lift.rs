//! How a pinned row looks while it is being reordered: it lifts off the
//! list as a card with a shadow, and the slot it will land in shows as a
//! dashed outline. Both follow `PinReorder::lift`, so they grow in on pick
//! up and fade out as the row settles. On a glass list (Floating, Fruit)
//! the card is a floating glass pane with the rows' own corners, as an
//! opaque card would punch a hole in the glass.

use super::*;

/// How the lifted card is drawn: the list's row corners, and the glass it
/// floats as on a glass list (`None`: the solid card).
pub(super) struct LiftLook {
    pub(super) corners: Pixels,
    pub(super) glass: Option<LensStyle>,
}

/// A row of the pinned drag. `dy` is its offset from its slot, `lift` how
/// far it is picked up (0 to 1).
pub(super) fn pin_drag_row(
    row: AnyElement,
    dy: f32,
    lift: f32,
    height: Pixels,
    look: LiftLook,
    cx: &App,
) -> AnyElement {
    if lift <= 0. {
        if dy == 0. {
            return row;
        }
        return div()
            .relative()
            .top(px(dy))
            .w_full()
            .child(row)
            .into_any_element();
    }
    let theme = cx.theme();
    let glass = look.glass.is_some();
    let slot = div()
        .absolute()
        .inset_0()
        .map(|this| match glass {
            true => this.rounded(look.corners),
            false => this.rounded_md(),
        })
        .border_1()
        .border_dashed()
        .border_color(theme.primary.opacity(0.6 * lift))
        .bg(theme.primary.opacity(0.06 * lift));
    let shadow = |alpha: f32, y: f32, blur: f32| BoxShadow {
        color: gpui_kit::black().opacity(alpha * lift),
        offset: point(px(0.), px(y * lift)),
        blur_radius: px(blur * lift),
        spread_radius: px(0.),
        inset: false,
    };
    let card = div().absolute().left_0().right_0().top(px(dy)).h(height);
    let card = match look.glass {
        // The glass under the row fades in as it lifts; the lens draws its
        // own rim and shadow, and the row keeps its ink.
        Some(style) => card.child(
            div()
                .absolute()
                .inset_0()
                .rounded(look.corners)
                .opacity(lift)
                .backdrop_glass(Some(style)),
        ),
        None => card
            .rounded_md()
            .border_1()
            .border_color(theme.border.opacity(lift))
            .bg(theme.sidebar)
            .shadow(vec![shadow(0.08, 1., 2.), shadow(0.16, 8., 24.)]),
    }
    .child(row);
    div()
        .relative()
        .w_full()
        .h(height)
        .child(slot)
        .child(deferred(card).priority(10))
        .into_any_element()
}
