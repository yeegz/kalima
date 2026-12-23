//! Brings a window to the front on Linux.
//!
//! Tauri's own `set_focus` does nothing here for a window that was hidden or
//! minimised a moment ago: it still counts as not visible. And a desktop may
//! refuse an app that raises itself while another is in use.

use gtk::prelude::*;
use std::time::Duration;

/// Shows `window` wherever it is, in front of the others and with the
/// keyboard. Only from GTK's thread.
pub fn raise(window: &gtk::Window) {
    window.deiconify();
    window.show_all();
    present(window);

    let window = window.clone();
    gtk::glib::timeout_add_local_once(Duration::from_millis(250), move || {
        // Closed again already, or it worked.
        if !window.is_visible() || window.is_active() {
            return;
        }
        if on_x11(&window) {
            window.set_keep_above(true);
            present(&window);
            window.set_keep_above(false);
        } else {
            // On Wayland no app can bring its window forward, but one that is
            // opened comes up in front.
            window.hide();
            window.show_all();
            window.present();
        }
    });
}

fn on_x11(window: &gtk::Window) -> bool {
    window.window().is_some_and(|w| w.is::<gdkx11::X11Window>())
}

/// With the time it is for the X server: without one, a desktop that guards
/// the window in use leaves this one behind it.
fn present(window: &gtk::Window) {
    match window
        .window()
        .and_then(|w| w.downcast::<gdkx11::X11Window>().ok())
    {
        Some(x11) => window.present_with_time(gdkx11::functions::x11_get_server_time(&x11)),
        None => window.present(),
    }
}
