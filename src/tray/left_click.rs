//! The tray icon's left clicks on Windows: a click's menu waits the
//! double-click time, a double click opens Quill.

/// Where the tray icon's left clicks stand (Windows). A click's menu waits
/// the double-click time; a double click opens Quill instead. Every press
/// starts over, so a lost button-up never eats the next click.
#[cfg(feature = "ui")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LeftClick {
    Idle,
    /// The left button is down.
    Pressed,
    /// The second press of a double click is down; its button-up is not a
    /// click.
    DoublePressed,
    /// A click asked for the menu; it opens then.
    MenuAt(std::time::Instant),
}

/// A tray icon press, in the order Windows sends them: down, up, double,
/// up.
#[cfg(feature = "ui")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum IconPress {
    LeftDown,
    LeftUp,
    LeftDouble,
    /// Any other button down: its own menu (or nothing) replaces a
    /// pending one.
    OtherDown,
}

/// The next stage for `press`, and whether it opens Quill.
#[cfg(feature = "ui")]
#[cfg_attr(not(windows), allow(dead_code))]
pub(super) fn left_click_step(
    state: LeftClick,
    press: IconPress,
    now: std::time::Instant,
    double_click: std::time::Duration,
) -> (LeftClick, bool) {
    match (press, state) {
        (IconPress::LeftDown, _) => (LeftClick::Pressed, false),
        (IconPress::LeftDouble, _) => (LeftClick::DoublePressed, true),
        (IconPress::LeftUp, LeftClick::Pressed) => (LeftClick::MenuAt(now + double_click), false),
        (IconPress::LeftUp, _) | (IconPress::OtherDown, _) => (LeftClick::Idle, false),
    }
}

/// How long until a pending menu opens; zero once it is due.
#[cfg(feature = "ui")]
#[cfg_attr(not(windows), allow(dead_code))]
pub(super) fn left_click_menu_wait(
    state: LeftClick,
    now: std::time::Instant,
) -> Option<std::time::Duration> {
    match state {
        LeftClick::MenuAt(at) => Some(at.saturating_duration_since(now)),
        LeftClick::Idle | LeftClick::Pressed | LeftClick::DoublePressed => None,
    }
}

#[cfg(all(feature = "ui", windows))]
static LEFT_CLICK: std::sync::Mutex<LeftClick> = std::sync::Mutex::new(LeftClick::Idle);

/// Windows: the tray icon's clicks, through `left_click_step`.
#[cfg(all(feature = "ui", windows))]
pub(super) fn left_clicks(event: tray_icon::TrayIconEvent) {
    use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};
    let press = match event {
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Down,
            ..
        } => IconPress::LeftDown,
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } => IconPress::LeftUp,
        TrayIconEvent::DoubleClick {
            button: MouseButton::Left,
            ..
        } => IconPress::LeftDouble,
        TrayIconEvent::Click {
            button_state: MouseButtonState::Down,
            ..
        } => IconPress::OtherDown,
        _ => return,
    };
    // SAFETY: GetDoubleClickTime takes no arguments and only reads a
    // system setting.
    let wait = unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime() };
    let double_click = std::time::Duration::from_millis(u64::from(wait));
    let opens = {
        let mut state = crate::locks::lock_or_recover(&LEFT_CLICK);
        let (next, opens) = left_click_step(*state, press, std::time::Instant::now(), double_click);
        *state = next;
        opens
    };
    if opens {
        crate::locks::lock_or_recover(&super::MENU_CLICKS).push("quill-tray-open".to_owned());
    }
    crate::wake::CHROME.poke();
}

/// Opens the tray menu a left click asked for once its double-click time
/// is up (Windows), else says how long until then. Runs on the UI thread
/// and blocks there while the menu is open.
#[cfg(feature = "ui")]
pub fn open_due_tray_menu() -> Option<std::time::Duration> {
    #[cfg(windows)]
    {
        {
            let mut state = crate::locks::lock_or_recover(&LEFT_CLICK);
            let wait = left_click_menu_wait(*state, std::time::Instant::now())?;
            if !wait.is_zero() {
                return Some(wait);
            }
            *state = LeftClick::Idle;
        }
        // A clone, so no borrow of `TRAY` is held while the menu's loop runs.
        let icon = super::TRAY.with(|cell| {
            cell.try_borrow()
                .ok()
                .and_then(|slot| slot.as_ref().map(|tray| tray.icon.clone()))
        });
        if let Some(icon) = icon {
            icon.show_menu();
        }
        None
    }
    #[cfg(not(windows))]
    {
        None
    }
}
