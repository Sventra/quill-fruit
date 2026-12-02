//! Fruit design in the UI: the switch draws Floating's cards with glass and a
//! dark theme over the flare, and turning it off gives every stored choice
//! back.

use crate::ui::app::QuillApp;
use crate::ui::appearance::own_appearance_prefs;
use crate::ui::keybindings::bind_keys;
use crate::ui::screenshot_demo::ScreenshotDemo;
use crate::ui::shell::QuillShell;
use gpui_kit::component::Root;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext, Entity, TestAppContext, VisualTestContext, px, size};
use quill::app_theme::{BuiltinTheme, ThemeId};
use quill::glass::Material;
use quill::layout_style::{Chrome, FLOATING, LayoutStyle};
use quill::settings::{AutoNight, ThemeChoice};

fn new_app(cx: &mut TestAppContext, width: f32) -> (Entity<QuillApp>, VisualTestContext) {
    quill::settings::use_isolated_app_root(quill::scratch::process_dir("quill-fruit-ui"));
    cx.update(gpui_kit::init);
    cx.update(bind_keys);
    crate::ui::interface_zoom::set_initial_zoom(1.);
    let slot = std::rc::Rc::new(std::cell::RefCell::new(None));
    let slot_in = slot.clone();
    let demo = ScreenshotDemo::named("ready-chats");
    let handle = cx.open_window(size(px(width), px(1900.)), move |window, cx| {
        let view = cx.new(|cx| QuillApp::new_with_demo(window, cx, None, Some(demo)));
        *slot_in.borrow_mut() = Some(view.clone());
        let shell = cx.new(|_| QuillShell::new(view));
        Root::new(shell, window, cx)
    });
    let app: Entity<QuillApp> = slot.borrow().clone().expect("app");
    let mut vcx = VisualTestContext::from_window(handle.into(), cx);
    frames(&mut vcx);
    (app, vcx)
}

fn frames(vcx: &mut VisualTestContext) {
    vcx.run_until_parked();
    for _ in 0..3 {
        vcx.update(|window, cx| window.render_frame(cx));
    }
}

fn chrome(app: &Entity<QuillApp>, vcx: &mut VisualTestContext) -> Chrome {
    app.read_with(vcx, |app, _| app.chrome())
}

fn is_dark(vcx: &mut VisualTestContext) -> bool {
    vcx.update(|_, cx| cx.theme().is_dark())
}

fn is_glass(vcx: &mut VisualTestContext) -> bool {
    vcx.update(|_, cx| crate::ui::glass::look(cx).is_glass())
}

/// Classic, solid, light, no schedule: everything Fruit has to override.
fn light_classic(app: &Entity<QuillApp>, vcx: &mut VisualTestContext) {
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |appearance| {
            appearance.layout = LayoutStyle::Classic;
            appearance.material = Material::Solid;
            appearance.theme = ThemeChoice::Light;
            appearance.auto_night = AutoNight::Off;
        });
    });
    frames(vcx);
}

fn set_fruit(app: &Entity<QuillApp>, vcx: &mut VisualTestContext, enabled: bool) {
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |appearance| appearance.fruit.enabled = enabled);
    });
    frames(vcx);
}

#[gpui_kit::test]
fn fruit_on_draws_cards_glass_and_dark(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-on");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    light_classic(&app, vcx);
    assert_eq!(chrome(&app, vcx), Chrome::CLASSIC);
    assert!(!is_dark(vcx));

    set_fruit(&app, vcx, true);
    assert_eq!(chrome(&app, vcx).metrics, &FLOATING);
    assert!(is_glass(vcx));
    assert!(is_dark(vcx));
    let stored = QuillApp::load_appearance();
    assert_eq!(stored.layout, LayoutStyle::Classic);
    assert_eq!(stored.material, Material::Solid);
    assert_eq!(stored.theme, ThemeChoice::Light);
}

#[gpui_kit::test]
fn a_light_night_theme_falls_back_to_quill_dark(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-light-night");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    light_classic(&app, vcx);
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |appearance| {
            appearance.night_theme = ThemeId::Builtin(BuiltinTheme::Day);
        });
    });
    set_fruit(&app, vcx, true);
    assert!(is_dark(vcx));
    let id = app.update(vcx, |app, cx| app.resolve_app_theme(true, cx).0);
    assert_eq!(id, ThemeId::default_night());
}

#[gpui_kit::test]
fn high_contrast_wins_over_fruit(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-contrast");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |appearance| appearance.theme = ThemeChoice::HighContrast);
    });
    set_fruit(&app, vcx, true);
    assert!(vcx.update(|_, _| crate::ui::chat_theme::high_contrast()));
    let hc = app.read_with(vcx, |app, _| {
        app.preferences
            .appearance_applied
            .as_ref()
            .map(|(_, _, hc, _, _)| *hc)
    });
    assert_eq!(hc, Some(true));
}

fn flare_behind(app: &Entity<QuillApp>, vcx: &mut VisualTestContext, chat: Option<i64>) -> bool {
    app.update(vcx, |app, cx| {
        matches!(
            app.chat_look(chat, cx).wallpaper,
            Some(crate::ui::wallpaper::Wallpaper::Flare(_))
        )
    })
}

#[gpui_kit::test]
fn fruit_replaces_every_chat_wallpaper(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-wallpaper");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    let open = app.read_with(vcx, |app, _| app.open_chat_id().map(|chat| chat.0));
    assert!(!flare_behind(&app, vcx, None));
    set_fruit(&app, vcx, true);
    assert!(flare_behind(&app, vcx, None));
    assert!(flare_behind(&app, vcx, open));
    assert!(flare_behind(&app, vcx, Some(777_000)));
}

#[gpui_kit::test]
fn turning_fruit_off_restores_the_window(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-restore");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    light_classic(&app, vcx);
    let snapshot = |app: &Entity<QuillApp>, vcx: &mut VisualTestContext| {
        let wallpaper = app.update(vcx, |app, cx| app.chat_look(None, cx).wallpaper);
        (chrome(app, vcx), is_glass(vcx), is_dark(vcx), wallpaper)
    };
    let before = snapshot(&app, vcx);
    let stored_before = QuillApp::load_appearance();
    set_fruit(&app, vcx, true);
    assert_ne!(snapshot(&app, vcx), before);
    set_fruit(&app, vcx, false);
    assert_eq!(snapshot(&app, vcx), before);
    let stored_after = QuillApp::load_appearance();
    assert_eq!(
        quill::settings::AppearancePrefs {
            fruit: stored_before.fruit,
            ..stored_after
        },
        stored_before
    );
}

#[gpui_kit::test]
fn a_narrow_window_keeps_the_flare(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-narrow");
    let (app, mut vcx) = new_app(cx, 560.);
    let vcx = &mut vcx;
    set_fruit(&app, vcx, true);
    assert_eq!(chrome(&app, vcx), Chrome::CLASSIC);
    assert!(flare_behind(&app, vcx, None));
}
