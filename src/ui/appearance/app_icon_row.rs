//! Appearance › App icon: a row of icon tiles, like Telegram for macOS's
//! alternative icons, plus a Custom tile for a picture the person chooses.
//! The selection is `AppearancePrefs::app_icon` (and `app_icon_custom` for
//! the picture); a click writes it through `set_appearance`, which shows
//! the new icon (`quill::app_icon::apply`).

use super::*;
use crate::ui::status_note::StatusNote;
use quill::app_icon::{AppIcon, Artwork, custom};
use std::path::PathBuf;

/// The icon's side in its tile.
const ICON_SIDE: Pixels = px(56.);

/// A tile's padding around the radio, the icon and the name.
const TILE_PAD: Pixels = px(8.);

/// The tiles, in order: the shipped icons, then Custom.
const TILES: [AppIcon; 6] = [
    AppIcon::Classic,
    AppIcon::Midnight,
    AppIcon::Sunset,
    AppIcon::Mint,
    AppIcon::Violet,
    AppIcon::Custom,
];

fn icon_name(icon: AppIcon) -> &'static str {
    tr(match icon {
        AppIcon::Classic => keys::Q_PREFS_APP_ICON_CLASSIC,
        AppIcon::Midnight => keys::Q_PREFS_APP_ICON_MIDNIGHT,
        AppIcon::Sunset => keys::Q_PREFS_APP_ICON_SUNSET,
        AppIcon::Mint => keys::Q_PREFS_APP_ICON_MINT,
        AppIcon::Violet => keys::Q_PREFS_APP_ICON_VIOLET,
        AppIcon::Custom => keys::Q_PREFS_APP_ICON_CUSTOM,
    })
}

/// Which icon a row of tiles chooses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::ui) enum IconSlot {
    /// The app's icon: taskbar, Dock, window frame.
    App,
    /// The tray's full-color icon (Windows and Linux).
    Tray,
}

impl IconSlot {
    fn chosen(self, prefs: &AppearancePrefs) -> AppIcon {
        match self {
            IconSlot::App => prefs.app_icon,
            IconSlot::Tray => prefs.tray_icon,
        }
    }

    /// Choose `icon` here. A color tray icon needs the full-color tray, so
    /// choosing one turns "Use monochrome icon" off.
    fn choose(self, prefs: &mut AppearancePrefs, icon: AppIcon) {
        match self {
            IconSlot::App => prefs.app_icon = icon,
            IconSlot::Tray => {
                prefs.tray_icon = icon;
                if icon != AppIcon::Classic {
                    prefs.tray_icon_monochrome = false;
                }
            }
        }
    }

    fn group_id(self) -> &'static str {
        match self {
            IconSlot::App => "appearance-app-icon",
            IconSlot::Tray => "appearance-tray-icon",
        }
    }

    fn choose_id(self) -> &'static str {
        match self {
            IconSlot::App => "app-icon-choose",
            IconSlot::Tray => "tray-icon-choose",
        }
    }

    fn texts(self) -> (Key, Key, &'static [&'static str]) {
        match self {
            IconSlot::App => (
                keys::Q_PREFS_APP_ICON,
                keys::Q_PREFS_APP_ICON_ABOUT,
                &["appearance.app_icon"],
            ),
            IconSlot::Tray => (
                keys::Q_PREFS_TRAY_ICON,
                keys::Q_PREFS_TRAY_ICON_ABOUT,
                &["appearance.tray_icon"],
            ),
        }
    }
}

/// The test selector of an icon's tile in a row.
pub(in crate::ui) fn tile_selector(slot: IconSlot, icon: AppIcon) -> &'static str {
    match (slot, icon) {
        (IconSlot::App, AppIcon::Classic) => "app-icon-classic",
        (IconSlot::App, AppIcon::Midnight) => "app-icon-midnight",
        (IconSlot::App, AppIcon::Sunset) => "app-icon-sunset",
        (IconSlot::App, AppIcon::Mint) => "app-icon-mint",
        (IconSlot::App, AppIcon::Violet) => "app-icon-violet",
        (IconSlot::App, AppIcon::Custom) => "app-icon-custom",
        (IconSlot::Tray, AppIcon::Classic) => "tray-icon-classic",
        (IconSlot::Tray, AppIcon::Midnight) => "tray-icon-midnight",
        (IconSlot::Tray, AppIcon::Sunset) => "tray-icon-sunset",
        (IconSlot::Tray, AppIcon::Mint) => "tray-icon-mint",
        (IconSlot::Tray, AppIcon::Violet) => "tray-icon-violet",
        (IconSlot::Tray, AppIcon::Custom) => "tray-icon-custom",
    }
}

/// The folder of custom icon pictures.
pub(in crate::ui) fn custom_folder() -> PathBuf {
    custom::folder(&QuillApp::appearance_paths().root)
}

/// The custom picture's file, when one was chosen.
fn custom_file(prefs: &AppearancePrefs) -> Option<PathBuf> {
    custom::path(&QuillApp::appearance_paths().root, &prefs.app_icon_custom)
}

/// What the app icon shows for these prefs.
pub(in crate::ui) fn app_icon_artwork(prefs: &AppearancePrefs) -> Artwork {
    Artwork::of(prefs.app_icon, custom_file(prefs).as_deref())
}

/// What the tray's full-color icon shows for these prefs.
pub(in crate::ui) fn tray_icon_artwork(prefs: &AppearancePrefs) -> Artwork {
    Artwork::of(prefs.tray_icon, custom_file(prefs).as_deref())
}

/// Show the icons `prefs` choose: the app icon and the tray's.
pub(in crate::ui) fn apply_icons(prefs: &AppearancePrefs) {
    quill::app_icon::apply(app_icon_artwork(prefs));
    quill::app_icon::apply_tray(&tray_icon_artwork(prefs));
}

fn import_note(err: &custom::ImportError) -> &'static str {
    tr(match err {
        custom::ImportError::Read => keys::Q_PREFS_APP_ICON_CANT_READ,
        custom::ImportError::TooLarge => keys::Q_PREFS_APP_ICON_TOO_LARGE,
        custom::ImportError::NotAPicture => keys::Q_PREFS_APP_ICON_NOT_A_PICTURE,
        custom::ImportError::Write => keys::Q_PREFS_APP_ICON_CANT_SAVE,
    })
}

impl QuillApp {
    /// The App icon row.
    pub(in crate::ui) fn appearance_app_icon_section(&self, cx: &mut Context<Self>) -> AnyElement {
        self.icon_row(IconSlot::App, cx)
    }

    /// The Tray icon row; none on macOS, whose menu bar draws a one-color
    /// template icon.
    pub(in crate::ui) fn appearance_tray_icon_section(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        (!cfg!(target_os = "macos")).then(|| self.icon_row(IconSlot::Tray, cx))
    }

    /// A row of icon tiles for `slot`: one radio tile per icon, the chosen
    /// one ringed in the accent colour, and a button to choose the custom
    /// picture (one picture, shared by both rows). Tab reaches the group and
    /// the arrows move the choice.
    fn icon_row(&self, slot: IconSlot, cx: &mut Context<Self>) -> AnyElement {
        let chosen = slot.chosen(&self.appearance);
        let custom = custom_file(&self.appearance);
        let theme = cx.theme().clone();
        let radios = TILES.map(|icon| {
            let name = icon_name(icon);
            let ring = if icon == chosen {
                theme.primary
            } else {
                theme.border
            };
            let picture = match (icon.asset_path(), &custom) {
                (Some(asset), _) => img(asset).size(ICON_SIDE).into_any_element(),
                (None, Some(file)) => img(file.clone())
                    .size(ICON_SIDE)
                    .rounded(theme.radius_lg)
                    .into_any_element(),
                // No picture yet: the tile asks for one.
                (None, None) => div()
                    .size(ICON_SIDE)
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius_lg)
                    .border_1()
                    .border_dashed()
                    .border_color(theme.border)
                    .text_color(theme.muted_foreground)
                    .child(Icon::new(IconName::Plus))
                    .into_any_element(),
            };
            Radio::new(tile_selector(slot, icon))
                .accessibility_label(name)
                .p(TILE_PAD)
                .rounded(theme.radius_lg)
                .border_2()
                .border_color(ring)
                .child(
                    div()
                        .debug_selector(move || tile_selector(slot, icon).into())
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_1()
                        .child(picture)
                        .child(div().text_xs().font_medium().child(name)),
                )
        });
        let selected = TILES.iter().position(|icon| *icon == chosen);
        let picker = RadioGroup::horizontal(slot.group_id())
            .w_full()
            .selected_index(selected)
            .children(radios)
            .on_click(cx.listener(move |this, &ix, _, cx| {
                let Some(icon) = TILES.get(ix).copied() else {
                    return;
                };
                // Custom without a picture yet: choose one first.
                if icon == AppIcon::Custom && custom_file(&this.appearance).is_none() {
                    this.import_app_icon(slot, cx);
                    return;
                }
                this.set_appearance(cx, |appearance| slot.choose(appearance, icon));
            }));
        let choose = Button::new(slot.choose_id())
            .outline()
            .small()
            .label(tr(keys::Q_PREFS_APP_ICON_CHOOSE))
            .on_click(cx.listener(move |this, _, _, cx| this.import_app_icon(slot, cx)));
        let (title, about, spot) = slot.texts();
        let section = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(div().font_semibold().text_sm().child(tr(title)))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(tr(about)),
                    ),
            )
            .child(picker)
            .child(div().flex().child(choose));
        self.setting_spot(spot, section, cx)
    }

    /// "Choose a picture…": the picked file is squared, scaled and copied
    /// into the custom icon folder off the UI thread, then becomes `slot`'s
    /// icon. Earlier custom pictures are deleted once the new one is saved.
    fn import_app_icon(&mut self, slot: IconSlot, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(tr(keys::Q_PREFS_APP_ICON_CHOOSE).into()),
        });
        // screen-scope: the app icon is an app-wide setting, not any account's.
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let Some(source) = paths.into_iter().next() else {
                return;
            };
            let folder = custom_folder();
            let imported = cx
                .background_spawn({
                    let folder = folder.clone();
                    async move { custom::import(&folder, &source) }
                })
                .await;
            let _ = this.update(cx, |this, cx| match imported {
                Ok(name) => {
                    this.set_appearance(cx, |appearance| {
                        slot.choose(appearance, AppIcon::Custom);
                        appearance.app_icon_custom = name.clone();
                    });
                    cx.background_spawn(async move { custom::remove_others(&folder, &name) })
                        .detach();
                }
                Err(err) => {
                    this.set_note(StatusNote::error(import_note(&err).to_string()));
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

/// Screenshot demos: a made-up picture (a warm disc on a dark tile)
/// imported as the custom icon and chosen.
#[cfg(feature = "demo-capture")]
pub(in crate::ui) fn demo_custom_icon(app: &mut QuillApp, cx: &mut Context<QuillApp>) {
    const SIDE: u32 = 256;
    let picture = image::RgbaImage::from_fn(SIDE, SIDE, |x, y| {
        let centre = SIDE as f32 / 2.;
        let distance = (x as f32 - centre).hypot(y as f32 - centre);
        if distance < SIDE as f32 * 0.3 {
            image::Rgba([255, 176, 46, 255])
        } else {
            image::Rgba([28, 32, 48, 255])
        }
    });
    let folder = custom_folder();
    let source = folder.join("demo-source.png");
    let _ = std::fs::create_dir_all(&folder);
    if picture
        .save_with_format(&source, image::ImageFormat::Png)
        .is_err()
    {
        return;
    }
    let imported = custom::import(&folder, &source);
    let _ = std::fs::remove_file(&source);
    if let Ok(name) = imported {
        app.set_appearance(cx, |a| {
            a.app_icon = AppIcon::Custom;
            a.app_icon_custom = name;
        });
    }
}

#[cfg(test)]
#[cfg(feature = "demo-capture")]
#[path = "app_icon_tests.rs"]
mod tests;
