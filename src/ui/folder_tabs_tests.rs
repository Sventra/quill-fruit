//! The folder tabs' sliding indicator: it springs when the selection moves
//! and jumps when only the selected tab's width changes (a badge appearing),
//! which is what tdesktop does (`DiscreteSlider::setSelectedSection` animates,
//! `ChatsFiltersTabs::setUnreadCount` does not).

use gpui_kit::IntoElement;
use gpui_kit::component::Root;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AppContext, Context, Entity, ParentElement, Render, Styled, TestAppContext, VisualTestContext,
    Window, div, px, size,
};
use std::time::Duration;

struct Strip {
    selected: usize,
    badge: bool,
    jitter: f32,
}

impl Render for Strip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let badge_width = (if self.badge { 40. } else { 4. }) + self.jitter;
        div().w(px(500.)).child(
            TabBar::new("test-folder-tabs")
                .underline()
                .selected_index(self.selected)
                .child(
                    Tab::new()
                        .label("All")
                        .suffix(div().w(px(badge_width)).h(px(10.))),
                )
                .child(Tab::new().label("Work"))
                .child(Tab::new().label("News")),
        )
    }
}

fn frame(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(16));
    cx.run_until_parked();
    cx.update(|window, cx| window.render_frame(cx));
}

/// Draws one frame without invalidating `Entity::cached` views (unlike
/// `render_frame`, which calls `window.refresh()`).
fn draw_frame(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(16));
    cx.update(|window, cx| {
        window.simulate_next_frame(cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn open(cx: &mut TestAppContext) -> Option<(VisualTestContext, Entity<Strip>)> {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.set_reduce_motion(false);
    });
    let mut view = None;
    let handle = cx.open_window(size(px(600.), px(200.)), |window, cx| {
        let strip = cx.new(|_| Strip {
            selected: 0,
            badge: false,
            jitter: 0.,
        });
        view = Some(strip.clone());
        Root::new(strip, window, cx)
    });
    let mut vcx = VisualTestContext::from_window(handle.into(), cx);
    for _ in 0..4 {
        frame(&mut vcx);
    }
    view.map(|strip| (vcx, strip))
}

#[gpui_kit::test]
fn indicator_jumps_when_a_badge_resizes_the_selected_tab(cx: &mut TestAppContext) {
    let Some((mut vcx, strip)) = open(cx) else {
        panic!("window did not open");
    };
    let before = vcx.debug_bounds("tab-indicator").expect("indicator drawn");
    strip.update(&mut vcx, |s, cx| {
        s.badge = true;
        cx.notify();
    });
    // Only a few 16 ms frames pass: a 280 ms spring would still be near the
    // old width.
    for _ in 0..4 {
        frame(&mut vcx);
    }
    let after = vcx.debug_bounds("tab-indicator").expect("indicator drawn");
    assert!(
        (after.size.width - (before.size.width + px(36.))).abs() < px(1.),
        "indicator width {:?} should match the resized tab (was {:?})",
        after.size.width,
        before.size.width
    );
}

#[gpui_kit::test]
fn indicator_still_springs_when_the_selection_moves(cx: &mut TestAppContext) {
    let Some((mut vcx, strip)) = open(cx) else {
        panic!("window did not open");
    };
    let start = vcx.debug_bounds("tab-indicator").expect("indicator drawn");
    strip.update(&mut vcx, |s, cx| {
        s.selected = 2;
        cx.notify();
    });
    for _ in 0..3 {
        frame(&mut vcx);
    }
    let mid = vcx.debug_bounds("tab-indicator").expect("indicator drawn");
    assert!(mid.origin.x > start.origin.x, "indicator moves");
    for _ in 0..60 {
        frame(&mut vcx);
    }
    let end = vcx.debug_bounds("tab-indicator").expect("indicator drawn");
    assert!(
        end.origin.x > mid.origin.x,
        "still travelling after 3 frames"
    );
}

#[gpui_kit::test]
fn indicator_ignores_subpixel_bounds_jitter_mid_spring(cx: &mut TestAppContext) {
    let Some((mut vcx, strip)) = open(cx) else {
        panic!("window did not open");
    };
    strip.update(&mut vcx, |s, cx| {
        s.selected = 2;
        cx.notify();
    });
    for _ in 0..2 {
        frame(&mut vcx);
    }
    let before_jitter = vcx.debug_bounds("tab-indicator").expect("indicator drawn");
    // Subpixel width change (<= 0.5 px) while a selection spring is running
    // must not bump the jump counter and snap the indicator to the target.
    strip.update(&mut vcx, |s, cx| {
        s.jitter = 0.25;
        cx.notify();
    });
    frame(&mut vcx);
    let after_jitter = vcx.debug_bounds("tab-indicator").expect("indicator drawn");
    for _ in 0..60 {
        frame(&mut vcx);
    }
    let settled = vcx.debug_bounds("tab-indicator").expect("indicator drawn");
    assert!(
        after_jitter.origin.x >= before_jitter.origin.x,
        "indicator should not rewind on subpixel jitter"
    );
    assert!(
        settled.origin.x - after_jitter.origin.x > px(5.),
        "subpixel jitter should keep the spring running instead of snapping ({after_jitter:?} vs {settled:?})"
    );
}

#[gpui_kit::test]
fn classic_folder_switch_keeps_sidebar_rows_cached_while_indicator_springs(
    cx: &mut TestAppContext,
) {
    use super::FolderSlotKind;
    use crate::ui::app::QuillApp;
    use crate::ui::appearance::own_appearance_prefs;
    use crate::ui::keybindings::bind_keys;
    use crate::ui::screenshot_demo::ScreenshotDemo;
    use crate::ui::shell::QuillShell;
    use gpui_kit::Focusable;
    use quill::layout_style::LayoutStyle;

    let _prefs = own_appearance_prefs("quill-classic-folder-switch");
    quill::settings::use_isolated_app_root(quill::scratch::process_dir(
        "quill-classic-folder-switch",
    ));
    cx.update(gpui_kit::init);
    cx.update(|cx| cx.set_reduce_motion(false));
    cx.update(bind_keys);
    let slot = std::rc::Rc::new(std::cell::RefCell::new(None));
    let slot_in = slot.clone();
    let handle = cx.open_window(size(px(1200.), px(800.)), move |window, cx| {
        let view = cx.new(|cx| {
            QuillApp::new_with_demo(window, cx, None, Some(ScreenshotDemo::named("ready-chats")))
        });
        *slot_in.borrow_mut() = Some(view.clone());
        let focus = view.focus_handle(cx);
        window.focus(&focus, cx);
        let shell = cx.new(|_| QuillShell::new(view));
        Root::new(shell, window, cx)
    });
    let app: Entity<QuillApp> = slot.borrow().clone().expect("app");
    let mut vcx = VisualTestContext::from_window(handle.into(), cx);
    app.update(&mut vcx, |app, cx| {
        app.set_appearance(cx, |appearance| appearance.layout = LayoutStyle::Classic);
    });
    for _ in 0..4 {
        draw_frame(&mut vcx);
    }
    vcx.run_until_parked();

    let start = vcx.debug_bounds("tab-indicator").expect("indicator drawn");
    let renders_before = app.read_with(&vcx, |app, _| app.slices.sidebar_rows_renders());

    // Switch to the Unread folder slot via the folder-tab action path.
    app.update(&mut vcx, |app, cx| {
        app.select_folder_slot(FolderSlotKind::Unread, cx);
    });
    draw_frame(&mut vcx);
    let renders_after_switch = app.read_with(&vcx, |app, _| app.slices.sidebar_rows_renders());
    assert!(
        renders_after_switch > renders_before && renders_after_switch <= renders_before + 2,
        "switching folder tab should re-render SidebarRows for the new list ({renders_before} -> {renders_after_switch})"
    );

    // Subsequent underline spring frames must NOT rebuild SidebarRows.
    for _ in 0..3 {
        draw_frame(&mut vcx);
    }
    let mid = vcx.debug_bounds("tab-indicator").expect("indicator drawn");
    assert!(
        mid.origin.x > start.origin.x,
        "underline indicator should spring toward Unread ({start:?} -> {mid:?})"
    );
    for _ in 0..25 {
        draw_frame(&mut vcx);
    }
    let end = vcx.debug_bounds("tab-indicator").expect("indicator drawn");
    assert!(
        end.origin.x > mid.origin.x,
        "underline indicator should continue settling smoothly ({mid:?} -> {end:?})"
    );
    let renders_after_spring = app.read_with(&vcx, |app, _| app.slices.sidebar_rows_renders());
    assert_eq!(
        renders_after_spring, renders_after_switch,
        "underline spring frames must replay cached SidebarRows instead of rebuilding chat rows"
    );
}
