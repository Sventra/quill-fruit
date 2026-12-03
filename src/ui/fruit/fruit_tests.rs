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
    new_app_sized(cx, width, 2600.)
}

fn new_app_sized(
    cx: &mut TestAppContext,
    width: f32,
    height: f32,
) -> (Entity<QuillApp>, VisualTestContext) {
    quill::settings::use_isolated_app_root(quill::scratch::process_dir("quill-fruit-ui"));
    cx.update(gpui_kit::init);
    cx.update(bind_keys);
    crate::ui::interface_zoom::set_initial_zoom(1.);
    let slot = std::rc::Rc::new(std::cell::RefCell::new(None));
    let slot_in = slot.clone();
    let demo = ScreenshotDemo::named("ready-chats");
    let handle = cx.open_window(size(px(width), px(height)), move |window, cx| {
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
        app.set_appearance(cx, |appearance| {
            appearance.theme = ThemeChoice::HighContrast
        });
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

fn click(vcx: &mut VisualTestContext, selector: &'static str) {
    let bounds = vcx.debug_bounds(selector).expect(selector);
    vcx.simulate_click(bounds.center(), gpui_kit::Modifiers::default());
    frames(vcx);
}

fn open_appearance(app: &Entity<QuillApp>, vcx: &mut VisualTestContext) {
    app.update(vcx, |app, cx| {
        app.open_settings(Some(quill::settings_catalog::Page::Appearance), cx)
    });
    frames(vcx);
}

#[gpui_kit::test]
fn the_switch_writes_the_pref(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-switch");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    open_appearance(&app, vcx);
    assert!(vcx.debug_bounds("fruit-palette-solar").is_none());
    click(vcx, "appearance-fruit-design");
    assert!(QuillApp::load_appearance().fruit.enabled);
    assert!(vcx.debug_bounds("fruit-palette-solar").is_some());
    click(vcx, "appearance-fruit-design");
    assert!(!QuillApp::load_appearance().fruit.enabled);
    assert!(vcx.debug_bounds("fruit-palette-solar").is_none());
}

#[gpui_kit::test]
fn a_preset_sets_the_palette(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-preset");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    set_fruit(&app, vcx, true);
    open_appearance(&app, vcx);
    click(vcx, "fruit-palette-ember");
    assert_eq!(
        QuillApp::load_appearance().fruit.palette,
        quill::fruit::FruitPalette::Ember
    );
}

#[gpui_kit::test]
fn a_colour_edit_makes_it_custom(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-colour");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    set_fruit(&app, vcx, true);
    open_appearance(&app, vcx);
    click(vcx, "fruit-colors-edit");
    assert!(vcx.debug_bounds("fruit-color-2").is_some());
    app.update(vcx, |app, cx| app.set_fruit_color(2, 0x123456, cx));
    frames(vcx);
    let fruit = QuillApp::load_appearance().fruit;
    assert_eq!(fruit.palette, quill::fruit::FruitPalette::Custom);
    assert_eq!(fruit.colors().get(2).copied(), Some(0x123456));
}

#[gpui_kit::test]
fn layout_and_glass_say_fruit_manages_them(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-manages");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    light_classic(&app, vcx);
    set_fruit(&app, vcx, true);
    open_appearance(&app, vcx);
    for note in [
        "fruit-manages-layout",
        "fruit-manages-glass",
        "fruit-manages-night",
    ] {
        assert!(vcx.debug_bounds(note).is_some(), "{note}");
    }
    click(
        vcx,
        crate::ui::appearance::tile_selector(LayoutStyle::Floating),
    );
    assert_eq!(QuillApp::load_appearance().layout, LayoutStyle::Classic);
    click(vcx, "appearance-glass-switch");
    assert_eq!(QuillApp::load_appearance().material, Material::Solid);
}

/// The Flare strength slider's entity, as the section built it.
fn strength_slider(
    app: &Entity<QuillApp>,
    vcx: &mut VisualTestContext,
) -> Entity<gpui_kit::component::slider::SliderState> {
    app.read_with(vcx, |app, _| {
        app.preferences
            .fruit_controls
            .sliders
            .as_ref()
            .and_then(|sliders| {
                sliders
                    .dials
                    .iter()
                    .find(|(dial, _)| *dial == super::controls::FruitDial::Strength)
                    .map(|(_, slider)| slider.clone())
            })
            .expect("strength slider")
    })
}

#[gpui_kit::test]
fn a_slider_step_saves_and_keeps_the_slider(cx: &mut TestAppContext) {
    use gpui_kit::component::slider::{SliderEvent, SliderValue};
    let _prefs = own_appearance_prefs("quill-fruit-slider");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    set_fruit(&app, vcx, true);
    open_appearance(&app, vcx);
    let before = strength_slider(&app, vcx);
    for pct in [105., 110.] {
        before.update(vcx, |_, cx| {
            cx.emit(SliderEvent::Release(SliderValue::Single(pct)))
        });
        frames(vcx);
        assert_eq!(QuillApp::load_appearance().fruit.flare_pct, pct as u16);
        // The same slider, so keyboard focus stays on it between steps.
        assert_eq!(strength_slider(&app, vcx).entity_id(), before.entity_id());
    }
}

#[gpui_kit::test]
fn choosing_a_theme_under_fruit_keeps_the_schedule(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-theme-choice");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    // A night schedule around now: the chooser would see a day theme picked
    // at night and turn the schedule off.
    let now = quill::settings::local_minutes_since_midnight();
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |a| {
            a.auto_night = AutoNight::Scheduled;
            a.night_start_minutes = (now + 1440 - 120) % 1440;
            a.night_end_minutes = (now + 120) % 1440;
        });
    });
    set_fruit(&app, vcx, true);
    app.update(vcx, |app, cx| {
        app.choose_app_theme(ThemeId::Builtin(BuiltinTheme::Day), false, cx)
    });
    frames(vcx);
    let stored = QuillApp::load_appearance();
    assert_eq!(stored.auto_night, AutoNight::Scheduled);
    assert_eq!(stored.day_theme, ThemeId::Builtin(BuiltinTheme::Day));
    assert!(is_dark(vcx));
}

/// The palette tiles as assistive technology sees them: label and whether
/// the node can take focus.
fn palette_nodes(vcx: &mut VisualTestContext) -> Vec<(String, bool)> {
    vcx.update(|window, cx| {
        window.set_a11y_forced(true);
        window.render_frame(cx);
        let tree = window.a11y_tree_snapshot().expect("a tree");
        tree.nodes
            .into_iter()
            .filter(|node| node.role == gpui_kit::Role::Button)
            .filter_map(|node| {
                let label = node.label?;
                let selected = quill::lang::tr(quill::lang::keys::Q_MISC_SELECTED);
                let name = label.strip_suffix(selected).unwrap_or(&label);
                let palette =
                    ["Solar", "Aurora", "Ember", "Lagoon", "Mono", "Custom"].contains(&name);
                palette.then(|| (label, format!("{:?}", node.actions).contains("Focus")))
            })
            .collect()
    })
}

#[gpui_kit::test]
fn palette_tiles_take_focus_and_say_which_is_chosen(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-tiles-a11y");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    set_fruit(&app, vcx, true);
    open_appearance(&app, vcx);
    let nodes = palette_nodes(vcx);
    assert_eq!(nodes.len(), 6, "{nodes:?}");
    assert!(nodes.iter().all(|(_, focus)| *focus), "{nodes:?}");
    let selected = quill::lang::tr(quill::lang::keys::Q_MISC_SELECTED);
    let chosen: Vec<&String> = nodes
        .iter()
        .map(|(label, _)| label)
        .filter(|label| label.ends_with(selected))
        .collect();
    assert_eq!(chosen.len(), 1, "{nodes:?}");
    assert!(chosen.iter().all(|label| label.starts_with("Solar")));
}

#[gpui_kit::test]
fn the_title_strip_gets_a_scrim_over_a_pale_sky(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-strip");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    assert!(vcx.debug_bounds("fruit-strip-scrim").is_none());
    set_fruit(&app, vcx, true);
    let scrim = vcx.debug_bounds("fruit-strip-scrim").expect("a scrim");
    let strip = vcx.update(|_, cx| cx.theme().title_bar_height);
    assert_eq!(scrim.origin.y, px(0.));
    assert_eq!(scrim.size.height, strip);
    // Glowing from the bottom, the strip sits on Night: no scrim.
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |a| a.fruit.glow_from = quill::fruit::GlowFrom::Bottom);
    });
    frames(vcx);
    assert!(vcx.debug_bounds("fruit-strip-scrim").is_none());
}

#[gpui_kit::test]
fn bubbles_take_fruits_opacity_and_go_back_when_off(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-bubbles");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    let alpha = || crate::ui::chat_theme::bubble_fill(gpui_kit::rgb(0x2d333b)).a;
    assert_eq!(alpha(), 1.0);
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |a| {
            a.fruit.enabled = true;
            a.fruit.bubble_pct = 40;
            a.fruit.keep_readable = false;
        });
    });
    frames(vcx);
    assert!((alpha() - 0.4).abs() < 1e-6);
    set_fruit(&app, vcx, false);
    assert_eq!(alpha(), 1.0);
}

#[gpui_kit::test]
fn dark_text_on_glass_sets_the_card_ink(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-ink");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    assert_eq!(super::card_ink(), None);
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |a| {
            a.fruit.enabled = true;
            a.fruit.text = quill::fruit::TextOnGlass::Dark;
        });
    });
    frames(vcx);
    assert!(super::card_ink().is_some());
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |a| a.fruit.text = quill::fruit::TextOnGlass::Light);
    });
    frames(vcx);
    assert_eq!(super::card_ink(), None);
    set_fruit(&app, vcx, false);
    assert_eq!(super::card_ink(), None);
}

#[gpui_kit::test]
fn paned_puts_the_conversation_in_its_own_pane(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-paned");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    set_fruit(&app, vcx, true);
    assert!(vcx.debug_bounds("fruit-chat-pane").is_none());
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |a| a.fruit.layout = quill::fruit::FruitLayout::Paned);
    });
    frames(vcx);
    assert!(vcx.debug_bounds("fruit-chat-pane").is_some());
    set_fruit(&app, vcx, false);
    assert!(vcx.debug_bounds("fruit-chat-pane").is_none());
}

#[gpui_kit::test]
fn fruit_titles_the_list_and_rounds_the_bubbles(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-chrome");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    assert!(vcx.debug_bounds("fruit-large-title").is_none());
    assert_eq!(super::bubble_radius(), None);
    set_fruit(&app, vcx, true);
    assert!(vcx.debug_bounds("fruit-large-title").is_some());
    assert!(super::bubble_radius().is_some());
    set_fruit(&app, vcx, false);
    assert!(vcx.debug_bounds("fruit-large-title").is_none());
    assert_eq!(super::bubble_radius(), None);
}

#[gpui_kit::test]
fn every_look_option_has_its_row(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-options");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    set_fruit(&app, vcx, true);
    open_appearance(&app, vcx);
    for row in [
        "fruit-layout",
        "fruit-glass",
        "fruit-text",
        "fruit-keep-readable",
        "fruit-motion",
        "fruit-bubbles",
    ] {
        assert!(vcx.debug_bounds(row).is_some(), "{row}");
    }
    assert!(vcx.debug_bounds("fruit-match-glass").is_none());
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |a| a.fruit.layout = quill::fruit::FruitLayout::Paned);
    });
    frames(vcx);
    assert!(vcx.debug_bounds("fruit-match-glass").is_some());
    click(vcx, "fruit-match-glass");
    assert!(QuillApp::load_appearance().fruit.match_glass);
}

#[gpui_kit::test]
fn the_flare_moves_unless_motion_is_off(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-motion");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |a| {
            a.fruit.enabled = true;
            a.fruit.motion = Some(quill::fruit::FruitMotion::Calm);
        });
    });
    frames(vcx);
    assert!(vcx.debug_bounds("fruit-motion").is_some());
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |a| {
            a.fruit.motion = Some(quill::fruit::FruitMotion::Off)
        });
    });
    frames(vcx);
    assert!(vcx.debug_bounds("fruit-motion").is_none());
}

#[gpui_kit::test]
fn open_fruit_floats_the_header_and_composer_as_capsules(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-capsules");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    let capsules = [
        "fruit-title-capsule",
        "fruit-actions-capsule",
        "fruit-composer-capsule",
        "fruit-send-capsule",
    ];
    for capsule in capsules {
        assert!(vcx.debug_bounds(capsule).is_none(), "{capsule}");
    }
    set_fruit(&app, vcx, true);
    for capsule in capsules {
        assert!(vcx.debug_bounds(capsule).is_some(), "{capsule}");
    }
    // Paned keeps the header and composer inside the pane.
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |a| a.fruit.layout = quill::fruit::FruitLayout::Paned);
    });
    frames(vcx);
    for capsule in capsules {
        assert!(vcx.debug_bounds(capsule).is_none(), "{capsule}");
    }
}

#[gpui_kit::test]
fn clear_glass_inks_or_shades_rows_over_light_flare(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-row-ink");
    // A window as tall as a real one: the rows span the sky and the night.
    let (app, mut vcx) = new_app_sized(cx, 1200., 800.);
    let vcx = &mut vcx;
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |a| {
            a.fruit.enabled = true;
            a.fruit.glass = quill::fruit::FruitGlass::Clear;
            a.fruit.motion = Some(quill::fruit::FruitMotion::Off);
        });
    });
    frames(vcx);
    frames(vcx);
    // Solar's rows sit below the sky: light text, shaded where the flare's
    // brightest moment is too light for it.
    let (dark, shaded) = super::ink::settled();
    assert!(dark + shaded > 0, "{dark} dark, {shaded} shaded");
    app.update(vcx, |app, cx| {
        app.set_appearance(cx, |a| a.fruit.glass = quill::fruit::FruitGlass::Tinted);
    });
    frames(vcx);
    frames(vcx);
    assert_eq!(super::ink::settled(), (0, 0));
}

#[gpui_kit::test]
fn the_frost_slider_is_in_the_section(cx: &mut TestAppContext) {
    let _prefs = own_appearance_prefs("quill-fruit-frost");
    let (app, mut vcx) = new_app(cx, 1200.);
    let vcx = &mut vcx;
    set_fruit(&app, vcx, true);
    open_appearance(&app, vcx);
    assert!(vcx.debug_bounds("fruit-frost").is_some());
}
