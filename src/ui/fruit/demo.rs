//! Screenshot demo for Fruit design: `ready-fruit` opens the README
//! showcase conversation with Fruit design on (the Solar palette), so the
//! still flare stands behind Floating's glass cards in the dark theme.
//! `ready-fruit-clear` shows Clear glass with its rows inked from the flare,
//! `ready-fruit-paned` the Paned layout. `QUILL_FRUIT=off` draws the same
//! scene without Fruit, for a side-by-side.
#![deny(clippy::indexing_slicing)]

use crate::ui::app::QuillApp;
use crate::ui::screenshot_demo::{DemoSpec, register_demos};
use crate::ui::showcase_demo as sc;
use gpui_kit::{Context, Window};
use std::sync::atomic::Ordering;

register_demos![
    DemoSpec::chats(
        "ready-fruit",
        "screenshot demo — Fruit design over the showcase chat"
    )
    .setup(QuillApp::demo_ready_fruit)
    .timing(2500, 3500),
    DemoSpec::chats(
        "ready-fruit-clear",
        "screenshot demo — Fruit design with Clear glass, rows inked by the flare"
    )
    .setup(|app, window, cx| {
        app.demo_ready_fruit(window, cx);
        app.set_appearance(cx, |a| a.fruit.glass = quill::fruit::FruitGlass::Clear);
    })
    .timing(2500, 3500),
    DemoSpec::chats(
        "ready-fruit-paned",
        "screenshot demo — Fruit design, the conversation in its own pane"
    )
    .setup(|app, window, cx| {
        app.demo_ready_fruit(window, cx);
        app.set_appearance(cx, |a| a.fruit.layout = quill::fruit::FruitLayout::Paned);
    })
    .timing(2500, 3500)
];

impl QuillApp {
    fn demo_ready_fruit(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if let Some(session) = self.demo_session.as_mut() {
            self.demo_ui.seq.store(session.last_seq, Ordering::SeqCst);
            sc::apply_ready_showcase(
                session,
                &self.demo_ui.sink,
                &self.demo_ui.seq,
                sc::Scene::Hikers,
            );
        }
        self.set_appearance(cx, |a| {
            a.fruit = quill::fruit::FruitPrefs {
                enabled: true,
                ..quill::fruit::FruitPrefs::default()
            };
        });
    }
}
