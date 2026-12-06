//! Screenshot demo for Fruit design: `ready-fruit` opens the README
//! showcase conversation with Fruit design on (the Solar palette), so the
//! still flare stands behind Floating's glass cards in the dark theme.
//! `ready-fruit-clear` shows Clear glass with its rows inked from the flare,
//! `ready-fruit-paned` the Paned layout. `QUILL_FRUIT=off` draws the same
//! scene without Fruit, for a side-by-side. `ready-fruit-goo` replies to a
//! message with a draft typed, so the reply bar and the AI drop come out of
//! their capsules as goo, over a white flare in the light theme; with
//! `QUILL_DEMO_GOO=black` and `QUILL_DRIP_AT=<0..1>` it holds one frame of
//! the goo, black on white. `ready-fruit-selection` selects two messages,
//! so the header's capsules hold the selection's actions, on the same
//! white flare. `QUILL_DEMO_GOO=flare` keeps Fruit's default dark flare.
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
    .timing(2500, 3500),
    DemoSpec::chats(
        "ready-fruit-goo",
        "screenshot demo — Fruit design, the reply bar and the AI drop pulled out as goo"
    )
    .setup(QuillApp::demo_ready_fruit_goo)
    .timing(2500, 3500),
    DemoSpec::chats(
        "ready-fruit-selection",
        "screenshot demo — Fruit design, two messages selected: the header's capsules hold the actions"
    )
    .setup(QuillApp::demo_ready_fruit_selection)
    .timing(2500, 3500)
];

impl QuillApp {
    fn demo_ready_fruit_goo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use quill::composer::ComposerReplyTo;
        use quill::ids::{ChatId, MessageId};
        self.demo_ready_fruit(window, cx);
        self.demo_white_flare(cx);
        if let Some(session) = self.demo_session.as_mut() {
            crate::ui::ai_compose::demo::seed_ai_compose(
                session,
                &self.demo_ui.seq,
                &self.demo_ui.sink,
            );
        }
        self.chat_ui.set_reply(Some(ComposerReplyTo::new(
            ChatId(sc::HIKERS),
            MessageId(sc::HIKERS_FIRST_MESSAGE),
        )));
        self.set_composer_markup("Still on for the ridge loop on Saturday?", window, cx);
    }

    fn demo_ready_fruit_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use quill::ids::{ChatId, MessageId, TopicId};
        self.demo_ready_fruit(window, cx);
        self.demo_white_flare(cx);
        let chat = ChatId(sc::HIKERS);
        if let Some(mut draft) = quill::composer::ForwardDraft::from_message(
            chat,
            TopicId::None,
            MessageId(sc::HIKERS_FIRST_MESSAGE),
            false,
        ) {
            draft.toggle(
                chat,
                TopicId::None,
                MessageId(sc::HIKERS_PHOTO_MESSAGE),
                false,
            );
            self.share.forward = crate::ui::forward_stage::ForwardStage::Selecting(draft);
        }
    }

    /// A white flare in the light theme: the glass at its best contrast
    /// (`QUILL_DEMO_GOO=flare` keeps Fruit's own look instead).
    fn demo_white_flare(&mut self, cx: &mut Context<Self>) {
        if std::env::var("QUILL_DEMO_GOO").as_deref() != Ok("flare") {
            self.set_appearance(cx, |a| {
                a.theme = quill::settings::ThemeChoice::Light;
                a.auto_night = quill::settings::AutoNight::Off;
                a.fruit.palette = quill::fruit::FruitPalette::Custom;
                a.fruit.custom = [0xffffff; 5];
            });
        }
    }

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
