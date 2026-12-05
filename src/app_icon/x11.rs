//! Linux on X11: the main window's `_NET_WM_ICON`
//! (freedesktop wm-spec, the same property GPUI sets at window creation).
//! Wayland has no client-side icon change; nothing happens there.
#![deny(clippy::indexing_slicing)]

use super::Artwork;
use std::sync::atomic::{AtomicU32, Ordering};

/// The size the property carries: big enough for docks and switchers,
/// which scale it down.
const ICON_SIDE: u32 = 128;

/// The main window's X11 id; 0 on Wayland or before the window exists.
static WINDOW: AtomicU32 = AtomicU32::new(0);

pub(super) fn set_window(window: &impl raw_window_handle::HasWindowHandle) {
    use raw_window_handle::RawWindowHandle;
    let id = match window.window_handle().map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Xlib(handle)) => u32::try_from(handle.window).unwrap_or(0),
        Ok(RawWindowHandle::Xcb(handle)) => handle.window.get(),
        _ => 0,
    };
    WINDOW.store(id, Ordering::Relaxed);
}

/// `_NET_WM_ICON`'s value: width, height, then one ARGB word per pixel.
pub(super) fn property(image: &image::RgbaImage) -> Vec<u32> {
    let mut data = Vec::with_capacity(2 + image.pixels().len());
    data.push(image.width());
    data.push(image.height());
    data.extend(image.pixels().map(|px| {
        let [r, g, b, a] = px.0;
        u32::from_le_bytes([b, g, r, a])
    }));
    data
}

/// Hand the icon to a worker that sets the property on its own X
/// connection, so the UI thread never waits on the X server. False on
/// Wayland (no X11 window) or when the worker could not start.
pub(super) fn apply(artwork: Artwork) -> bool {
    let window = WINDOW.load(Ordering::Relaxed);
    if window == 0 {
        return false;
    }
    crate::thread_guard::spawn_guarded("quill-app-icon", move || set_icon(window, &artwork)).is_ok()
}

fn set_icon(window: u32, artwork: &Artwork) -> Option<()> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, PropMode};
    use x11rb::wrapper::ConnectionExt as _;
    let image = artwork.rgba(ICON_SIDE)?;
    let (conn, _) = x11rb::connect(None).ok()?;
    let atom = conn
        .intern_atom(false, b"_NET_WM_ICON")
        .ok()?
        .reply()
        .ok()?
        .atom;
    conn.change_property32(
        PropMode::REPLACE,
        window,
        atom,
        AtomEnum::CARDINAL,
        &property(&image),
    )
    .ok()?;
    conn.flush().ok()?;
    super::trace(&format!(
        "app-icon: x11 window {window} set to {}",
        artwork.name()
    ));
    Some(())
}
