use crate::input;
use crate::notices::Notice;
use crate::settings;
use crate::settings::{OverlayPosition, OverlayStyle};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize};

#[cfg(not(target_os = "macos"))]
use log::debug;

#[cfg(not(target_os = "macos"))]
use tauri::WebviewWindowBuilder;

#[cfg(target_os = "macos")]
use tauri::WebviewUrl;

#[cfg(target_os = "macos")]
use tauri_nspanel::{tauri_panel, CollectionBehavior, PanelBuilder, PanelLevel, StyleMask};

#[cfg(target_os = "linux")]
use crate::utils;

#[cfg(target_os = "linux")]
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

#[cfg(target_os = "macos")]
tauri_panel! {
    panel!(RecordingOverlayPanel {
        config: {
            can_become_key_window: false,
            is_floating_panel: true
        }
    })
}

// Native overlay window sizes (logical points). One window is reused for every
// state and resized in `show_overlay_state`; each size need only be at least as
// large as the card it hosts (the `--ov-*` vars in RecordingOverlay.css). The
// card is CSS-anchored flush to the screen edge, so window height doesn't move
// where the card sits — only OVERLAY_TOP_OFFSET / OVERLAY_BOTTOM_OFFSET do. Keep
// these in sync with the CSS card geometry.
//
// On Windows these sizes are additionally multiplied by the accessibility text
// scale (see windows_text_scale_factor), which WebView2 applies as a zoom.
//
// Compact overlay (Minimal / transcribing / processing): the bar is 140 wide
// at most and opens from its centre, so the window is as wide as the longest
// notice title needs.
//
// Both sizes keep room for the shadows (--kp-below and --kp-side in
// RecordingOverlay.css): one that reached the window's edge would be cut off
// square. The bottom offsets are smaller by the same room, so the pill itself
// stays where it was.
const OVERLAY_WIDTH: f64 = 380.0;
const OVERLAY_HEIGHT: f64 = 128.0;

// Live words: a card of up to three lines above the chips and the bar.
const OVERLAY_STREAM_WIDTH: f64 = 420.0;
const OVERLAY_STREAM_HEIGHT: f64 = 220.0;

/// Grown out of the notch, one shape holds everything, under one shadow.
#[cfg(target_os = "macos")]
const NOTCH_SIZE: (f64, f64) = (500.0, 150.0);
#[cfg(target_os = "macos")]
const NOTCH_STREAM_SIZE: (f64, f64) = (500.0, 240.0);
/// On a screen without a notch, a tab about as big as one.
#[cfg(target_os = "macos")]
const DRAWN_NOTCH: (f64, f64) = (184.0, 30.0);

/// Where the pill is for this take. It is worked out as a take starts and held
/// until the next, so the pill never changes shape or screen halfway.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, specta::Type)]
pub struct OverlayPlace {
    pub position: OverlayPosition,
    /// The notch's width and height, for the pill that grows from it.
    pub notch: Option<(f64, f64)>,
    /// The screen has no notch: the tab is drawn, and goes away altogether.
    pub drawn: bool,
}

#[derive(Clone, Copy)]
struct HeldPlace {
    place: OverlayPlace,
    /// The middle of the top edge, while it grows from there.
    top: (f64, f64),
}

static PLACE: Mutex<HeldPlace> = Mutex::new(HeldPlace {
    place: OverlayPlace {
        position: OverlayPosition::Bottom,
        notch: None,
        drawn: false,
    },
    top: (0.0, 0.0),
});

fn held_place() -> MutexGuard<'static, HeldPlace> {
    PLACE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where the pill sits now, for the page that draws it.
#[tauri::command]
#[specta::specta]
pub fn overlay_place() -> OverlayPlace {
    held_place().place
}

/// Work out where the pill goes, from the settings and the screen in use. Main
/// thread only.
fn find_overlay_place(app: &AppHandle) {
    let position = settings::get_settings(app).overlay_position;
    let mut found = HeldPlace {
        place: OverlayPlace {
            position,
            notch: None,
            drawn: false,
        },
        top: (0.0, 0.0),
    };
    if position == OverlayPosition::Notch {
        found.place.position = OverlayPosition::Top;
        #[cfg(target_os = "macos")]
        if let Some(monitor) = get_monitor_with_cursor(app) {
            let scale = monitor.scale_factor();
            let left = monitor.position().x as f64 / scale;
            let top = monitor.position().y as f64 / scale;
            let at =
                crate::reader::window::top_of(left, top).unwrap_or(crate::reader::window::Place {
                    x: left + monitor.size().width as f64 / scale / 2.0,
                    y: top,
                    notch: None,
                });
            if crate::reader::window::hangs_from(app, at.x, at.y) {
                // A script is being read there: out of its way.
                found.place.position = OverlayPosition::Bottom;
            } else {
                found.place.position = OverlayPosition::Notch;
                found.place.notch = Some(at.notch.unwrap_or(DRAWN_NOTCH));
                found.place.drawn = at.notch.is_none();
                found.top = (at.x, at.y);
            }
        }
    }
    *held_place() = found;
}

const NOTICE_STATE: &str = "notice";
const LIVE_NOTICE_STATE: &str = "live_notice";

/// How long a notice holds before the overlay fades it.
const NOTICE_HOLD: Duration = Duration::from_secs(4);

fn is_live_state(state: &str) -> bool {
    state == "streaming" || state == LIVE_NOTICE_STATE
}

/// The notice form that matches the session it replaces, so the window never
/// changes size for one. A notice with no session gets the compact form.
fn notice_state(session_is_live: bool) -> &'static str {
    if session_is_live {
        LIVE_NOTICE_STATE
    } else {
        NOTICE_STATE
    }
}

/// Overlay window size (logical) for a given UI state.
fn overlay_dimensions(state: &str) -> (f64, f64) {
    #[cfg(target_os = "macos")]
    if held_place().place.position == OverlayPosition::Notch {
        return if is_live_state(state) {
            NOTCH_STREAM_SIZE
        } else {
            NOTCH_SIZE
        };
    }
    if is_live_state(state) {
        (OVERLAY_STREAM_WIDTH, OVERLAY_STREAM_HEIGHT)
    } else {
        (OVERLAY_WIDTH, OVERLAY_HEIGHT)
    }
}

/// More height for a bar drawn larger than the sizes above were made for
/// (`largerBy` in RecordingOverlay.tsx).
fn room_for_larger(settings: &settings::AppSettings) -> f64 {
    ((settings.bar_scale() - 1.2).max(0.0) * 70.0).ceil()
}

static LAST_MIC_LEVEL_EMIT: AtomicU64 = AtomicU64::new(0);
/// Onboarding's Practice screen shows the live bar, so it asks for levels
/// too while it is open (see `watch_mic_levels`). Off otherwise, to keep the
/// per-callback webview work to the overlay alone.
static MAIN_WANTS_LEVELS: AtomicBool = AtomicBool::new(false);

/// Send mic levels to the main window as well, while `on`.
#[tauri::command]
#[specta::specta]
pub fn watch_mic_levels(on: bool) {
    MAIN_WANTS_LEVELS.store(on, Ordering::Relaxed);
}
const EMIT_THROTTLE_MS: u64 = 33; // ~30 FPS

#[cfg(target_os = "macos")]
const OVERLAY_TOP_OFFSET: f64 = 46.0;
#[cfg(any(target_os = "windows", target_os = "linux"))]
const OVERLAY_TOP_OFFSET: f64 = 4.0;

#[cfg(target_os = "macos")]
const OVERLAY_BOTTOM_OFFSET: f64 = 3.0;

#[cfg(any(target_os = "windows", target_os = "linux"))]
const OVERLAY_BOTTOM_OFFSET: f64 = 28.0;

/// Configures the edge and offset of a GTK layer surface. gtk-layer-shell
/// commits anchor and margin changes itself, including while the surface is
/// mapped, so changing position does not require a manual hide/show cycle.
#[cfg(target_os = "linux")]
fn configure_layer_shell_position(gtk_window: &gtk::ApplicationWindow, position: OverlayPosition) {
    let (edge, opposite_edge, margin) = match position {
        OverlayPosition::Top | OverlayPosition::Notch => {
            (Edge::Top, Edge::Bottom, OVERLAY_TOP_OFFSET)
        }
        OverlayPosition::Bottom | OverlayPosition::NearText => {
            (Edge::Bottom, Edge::Top, OVERLAY_BOTTOM_OFFSET)
        }
    };

    gtk_window.set_anchor(edge, true);
    gtk_window.set_anchor(opposite_edge, false);
    gtk_window.set_layer_shell_margin(edge, margin.round() as i32);
    gtk_window.set_layer_shell_margin(opposite_edge, 0);
}

/// Configures a GTK layer surface before it is shown.
///
/// Tauri's normal `set_size` path calls `gtk_window_resize`, but layer surfaces
/// derive their dimensions from GTK's size request. gtk-layer-shell documents
/// the `set_size_request` + `resize(1, 1)` sequence for forcing a new size.
#[cfg(target_os = "linux")]
fn configure_layer_shell_surface(
    gtk_window: &gtk::ApplicationWindow,
    position: OverlayPosition,
    width: f64,
    height: f64,
) {
    use gtk::prelude::{GtkWindowExt, WidgetExt};

    configure_layer_shell_position(gtk_window, position);

    gtk_window.set_size_request(
        width.round().max(1.0) as i32,
        height.round().max(1.0) as i32,
    );
    gtk_window.resize(1, 1);
}

/// Initializes GTK layer shell for Linux overlay window
/// Returns true if layer shell was successfully initialized, false otherwise
#[cfg(target_os = "linux")]
fn init_gtk_layer_shell(overlay_window: &tauri::webview::WebviewWindow) -> bool {
    if utils::env_flag_enabled("HANDY_NO_GTK_LAYER_SHELL") {
        debug!("Skipping GTK layer shell init (HANDY_NO_GTK_LAYER_SHELL is enabled)");
        return false;
    }

    if !gtk_layer_shell::is_supported() {
        return false;
    }

    // Try to get the GTK window from the Tauri webview
    if let Ok(gtk_window) = overlay_window.gtk_window() {
        gtk_window.init_layer_shell();
        gtk_window.set_layer(Layer::Overlay);
        gtk_window.set_keyboard_mode(KeyboardMode::None);
        gtk_window.set_exclusive_zone(0);

        let overlay_position = settings::get_settings(overlay_window.app_handle()).overlay_position;
        configure_layer_shell_surface(&gtk_window, overlay_position, OVERLAY_WIDTH, OVERLAY_HEIGHT);

        let initialized = gtk_window.is_layer_window();
        LAYER_SHELL_ACTIVE.store(initialized, Ordering::SeqCst);
        return initialized;
    }
    false
}

/// Forces a window to be topmost using Win32 API (Windows only)
/// This is more reliable than Tauri's set_always_on_top which can be overridden
#[cfg(target_os = "windows")]
fn force_overlay_topmost(overlay_window: &tauri::webview::WebviewWindow) {
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
    };

    // Clone because run_on_main_thread takes 'static
    let overlay_clone = overlay_window.clone();

    // Make sure the Win32 call happens on the UI thread
    let _ = overlay_clone.clone().run_on_main_thread(move || {
        if let Ok(hwnd) = overlay_clone.hwnd() {
            unsafe {
                // Force Z-order: make this window topmost without changing size/pos or stealing focus
                let _ = SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }
    });
}

fn get_monitor_with_cursor(app_handle: &AppHandle) -> Option<tauri::Monitor> {
    if let Some(mouse_location) = input::get_cursor_position(app_handle) {
        if let Ok(monitors) = app_handle.available_monitors() {
            for monitor in monitors {
                // On Windows both the cursor (enigo -> GetCursorPos) and the
                // monitor bounds are physical pixels, so compare them directly.
                #[cfg(target_os = "windows")]
                if is_mouse_within_monitor(mouse_location, monitor.position(), monitor.size()) {
                    return Some(monitor);
                }

                // macOS/Linux: enigo returns logical coords, so scale the bounds down.
                #[cfg(not(target_os = "windows"))]
                {
                    let scale = monitor.scale_factor();
                    let pos = PhysicalPosition::new(
                        (monitor.position().x as f64 / scale) as i32,
                        (monitor.position().y as f64 / scale) as i32,
                    );
                    let size = PhysicalSize::new(
                        (monitor.size().width as f64 / scale) as u32,
                        (monitor.size().height as f64 / scale) as u32,
                    );
                    if is_mouse_within_monitor(mouse_location, &pos, &size) {
                        return Some(monitor);
                    }
                }
            }
        }
    }

    app_handle.primary_monitor().ok().flatten()
}

fn is_mouse_within_monitor(
    mouse_pos: (i32, i32),
    monitor_pos: &PhysicalPosition<i32>,
    monitor_size: &PhysicalSize<u32>,
) -> bool {
    let (mouse_x, mouse_y) = mouse_pos;
    let PhysicalPosition {
        x: monitor_x,
        y: monitor_y,
    } = *monitor_pos;
    let PhysicalSize {
        width: monitor_width,
        height: monitor_height,
    } = *monitor_size;

    mouse_x >= monitor_x
        && mouse_x < (monitor_x + monitor_width as i32)
        && mouse_y >= monitor_y
        && mouse_y < (monitor_y + monitor_height as i32)
}

/// Returns overlay position in logical coordinates (points on macOS).
///
/// The Bottom anchor uses the macOS work area (visibleFrame) so the overlay
/// tracks the Dock — above it when shown, at the screen edge when hidden.
/// This relies on tauri 2.11's work_area.position.y fix (#14655), the same
/// bug that led PR #969 to abandon work_area for full monitor bounds. Top and
/// the other platforms keep full monitor bounds plus the fixed offsets
/// (work_area is unreliable on Wayland; Windows' offset clears the taskbar).
///
/// We must use LogicalPosition (not PhysicalPosition) because Tauri/tao
/// converts PhysicalPosition using the scale factor of the monitor the window
/// is *currently* on, which is wrong when moving cross-monitor. Windows uses
/// `place_windows_overlay` instead (no single logical space across mixed DPI).
fn calculate_overlay_position(
    app_handle: &AppHandle,
    width: f64,
    height: f64,
) -> Option<(f64, f64)> {
    let position = {
        let held = held_place();
        if held.place.position == OverlayPosition::Notch {
            return Some((held.top.0 - width / 2.0, held.top.1));
        }
        held.place.position
    };
    let monitor = get_monitor_with_cursor(app_handle)?;
    let scale = monitor.scale_factor();
    let monitor_x = monitor.position().x as f64 / scale;
    let monitor_y = monitor.position().y as f64 / scale;
    let monitor_width = monitor.size().width as f64 / scale;

    // Near the text: under the caret of the app you're dictating into.
    if position == OverlayPosition::NearText {
        if let Some(caret) = crate::caret::caret_rect() {
            let screen = (
                monitor_x,
                monitor_y,
                monitor_width,
                monitor.size().height as f64 / scale,
            );
            return Some(crate::caret::place_near(caret, screen, width, height, 6.0));
        }
    }

    let x = monitor_x + (monitor_width - width) / 2.0;
    let y = match position {
        OverlayPosition::Top | OverlayPosition::Notch => monitor_y + OVERLAY_TOP_OFFSET,
        OverlayPosition::Bottom | OverlayPosition::NearText => {
            // work_area.position shares monitor.position's global coordinate
            // space, so no monitor offset is added.
            #[cfg(target_os = "macos")]
            let bottom = {
                let wa = monitor.work_area();
                (wa.position.y as f64 + wa.size.height as f64) / scale
            };
            #[cfg(not(target_os = "macos"))]
            let bottom = monitor_y + monitor.size().height as f64 / scale;

            bottom - height - OVERLAY_BOTTOM_OFFSET
        }
    };

    Some((x, y))
}

/// Current overlay window size in logical units (points), for repositioning
/// without assuming a fixed size (compact vs. streaming).
#[cfg(not(target_os = "windows"))]
fn current_overlay_logical_size(window: &tauri::webview::WebviewWindow) -> Option<(f64, f64)> {
    let size = window.inner_size().ok()?;
    let scale = window.scale_factor().ok()?;
    Some((size.width as f64 / scale, size.height as f64 / scale))
}

#[cfg(target_os = "windows")]
static WINDOWS_OVERLAY_IS_STREAMING: AtomicBool = AtomicBool::new(false);

/// Windows accessibility text size (Settings > Accessibility > Text size), a
/// separate axis from display scaling that WebView2 applies as a document zoom.
#[cfg(target_os = "windows")]
pub(crate) fn windows_text_scale_factor() -> f64 {
    // Absent until the user moves the slider off 100%; stored as a percentage.
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Accessibility")
        .and_then(|key| key.get_value::<u32, _>("TextScaleFactor"))
        .map(|percent| (percent as f64 / 100.0).clamp(1.0, 2.25))
        .unwrap_or(1.0)
}

/// Overlay rectangle in the destination monitor's physical pixels, so nothing
/// is converted through the window's previous-monitor DPI.
#[cfg(target_os = "windows")]
fn windows_overlay_bounds(
    monitor_position: PhysicalPosition<i32>,
    monitor_size: PhysicalSize<u32>,
    scale: f64,
    text_scale: f64,
    logical_width: f64,
    logical_height: f64,
    overlay_position: OverlayPosition,
) -> (i32, i32, i32, i32) {
    // Grow the window with the text scale; offsets stay DPI-only since the
    // card sits flush against the window's screen-edge side.
    let content_scale = scale * text_scale;
    let width = (logical_width * content_scale).round().max(1.0) as i32;
    let height = (logical_height * content_scale).round().max(1.0) as i32;
    let x = (monitor_position.x as f64 + (monitor_size.width as f64 - width as f64) / 2.0).round()
        as i32;
    let y = match overlay_position {
        OverlayPosition::Top | OverlayPosition::Notch => {
            (monitor_position.y as f64 + OVERLAY_TOP_OFFSET * scale).round() as i32
        }
        OverlayPosition::Bottom | OverlayPosition::NearText => (monitor_position.y as f64
            + monitor_size.height as f64
            - height as f64
            - OVERLAY_BOTTOM_OFFSET * scale)
            .round() as i32,
    };

    (x, y, width, height)
}

/// Moves and sizes the overlay in one native SetWindowPos, bypassing tao's
/// current-DPI logical conversion that mislands cross-monitor moves.
#[cfg(target_os = "windows")]
fn place_windows_overlay(
    app_handle: &AppHandle,
    overlay_window: &tauri::webview::WebviewWindow,
    logical_width: f64,
    logical_height: f64,
) -> Result<(), String> {
    use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER};

    let monitor = get_monitor_with_cursor(app_handle)
        .ok_or_else(|| "failed to determine the monitor containing the cursor".to_string())?;
    let text_scale = windows_text_scale_factor();
    // The work area, not the whole screen: the pill sits above the taskbar
    // wherever it is and however tall.
    let work = monitor.work_area();
    let (x, y, width, height) = windows_overlay_bounds(
        work.position,
        work.size,
        monitor.scale_factor(),
        text_scale,
        logical_width,
        logical_height,
        settings::get_settings(app_handle).overlay_position,
    );
    let hwnd = overlay_window
        .hwnd()
        .map_err(|error| format!("failed to get overlay window handle: {error}"))?;

    unsafe {
        SetWindowPos(
            hwnd,
            None,
            x,
            y,
            width,
            height,
            SWP_NOACTIVATE | SWP_NOZORDER,
        )
        .map_err(|error| format!("failed to set overlay bounds: {error}"))?;
    }

    log::debug!(
        "windows overlay bounds: x={} y={} width={} height={} scale={} text_scale={}",
        x,
        y,
        width,
        height,
        monitor.scale_factor(),
        text_scale
    );
    Ok(())
}

/// Creates the recording overlay window and keeps it hidden by default
#[cfg(not(target_os = "macos"))]
pub fn create_recording_overlay(app_handle: &AppHandle) {
    // On Linux (Wayland), monitor detection often fails, but we don't need exact coordinates
    // for Layer Shell as we use anchors. On other platforms, we require a monitor.
    #[cfg(not(target_os = "linux"))]
    {
        let position = calculate_overlay_position(app_handle, OVERLAY_WIDTH, OVERLAY_HEIGHT);
        if position.is_none() {
            debug!("Failed to determine overlay position, not creating overlay window");
            return;
        }
    }

    // On X11 the overlay must stay resizable. tao turns resizing off on the
    // first map, and GTK then sizes a non-resizable window to its content's
    // natural size, which WebKitWebView reports as 200px tall. The window
    // grew past the 50px its position was computed for, and the card, anchored
    // to the window's bottom edge, was drawn below the screen (#1950). The
    // window has no decorations, so this offers the user nothing new.
    #[cfg(target_os = "linux")]
    let resizable = !utils::is_wayland();
    #[cfg(not(target_os = "linux"))]
    let resizable = false;

    // Position starts unset — update_overlay_position() sets the correct
    // LogicalPosition before the overlay is shown.
    let mut builder = WebviewWindowBuilder::new(
        app_handle,
        "recording_overlay",
        tauri::WebviewUrl::App("src/overlay/index.html".into()),
    )
    .title("Recording")
    .content_protected(crate::reader::hide_from_capture(app_handle))
    .resizable(resizable)
    .inner_size(OVERLAY_WIDTH, OVERLAY_HEIGHT)
    .shadow(false)
    .maximizable(false)
    .minimizable(false)
    .closable(false)
    .accept_first_mouse(true)
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .transparent(true)
    .focusable(false)
    .focused(false)
    .visible(false);

    if let Some(data_dir) = crate::portable::data_dir() {
        builder = builder.data_directory(data_dir.join("webview"));
    }

    #[allow(unused_variables)]
    match builder.build() {
        Ok(window) => {
            #[cfg(target_os = "linux")]
            {
                // Try to initialize GTK layer shell, ignore errors if compositor doesn't support it
                if init_gtk_layer_shell(&window) {
                    debug!("GTK layer shell initialized for overlay window");
                } else {
                    debug!("GTK layer shell not available, falling back to regular window");
                    // X11 fallback: otherwise the WM activates the overlay on map and steals focus (#2316)
                    if let Ok(gtk_window) = window.gtk_window() {
                        use gtk::prelude::GtkWindowExt;
                        gtk_window.set_focus_on_map(false);
                    }
                }
            }

            debug!("Recording overlay window created successfully (hidden)");
        }
        Err(e) => {
            debug!("Failed to create recording overlay window: {}", e);
        }
    }
}

#[cfg(target_os = "macos")]
fn on_every_space() -> CollectionBehavior {
    CollectionBehavior::new()
        .can_join_all_spaces()
        .full_screen_auxiliary()
}

/// Creates the recording overlay panel and keeps it hidden by default (macOS)
#[cfg(target_os = "macos")]
pub fn create_recording_overlay(app_handle: &AppHandle) {
    if let Some((x, y)) = calculate_overlay_position(app_handle, OVERLAY_WIDTH, OVERLAY_HEIGHT) {
        // PanelBuilder creates a Tauri window then converts it to NSPanel.
        // The window remains registered, so get_webview_window() still works.
        let private = crate::reader::hide_from_capture(app_handle);
        match PanelBuilder::<_, RecordingOverlayPanel>::new(app_handle, "recording_overlay")
            .url(WebviewUrl::App("src/overlay/index.html".into()))
            .title("Recording")
            .position(tauri::Position::Logical(tauri::LogicalPosition { x, y }))
            .level(PanelLevel::Status)
            .size(tauri::Size::Logical(tauri::LogicalSize {
                width: OVERLAY_WIDTH,
                height: OVERLAY_HEIGHT,
            }))
            .has_shadow(false)
            .transparent(true)
            .no_activate(true)
            .corner_radius(0.0)
            .style_mask(StyleMask::empty().borderless().nonactivating_panel())
            .with_window(move |w| {
                w.decorations(false)
                    .transparent(true)
                    .focusable(false)
                    .content_protected(private)
            })
            .collection_behavior(on_every_space())
            .build()
        {
            Ok(panel) => {
                panel.hide();
            }
            Err(e) => {
                log::error!("Failed to create recording overlay panel: {}", e);
            }
        }
    }
}

fn show_overlay_state(app_handle: &AppHandle, state: &str, style: Option<String>) {
    // Whether the overlay shows at all is governed by overlay_style; position
    // only chooses Top vs Bottom placement. Checked here (off the main thread)
    // so the common overlay-disabled case never pays for a main-thread hop.
    let settings = settings::get_settings(app_handle);
    if settings.overlay_style == OverlayStyle::None {
        return;
    }
    OVERLAY_SESSION_SHOWING.store(true, Ordering::SeqCst);
    OVERLAY_SESSION_LIVE.store(is_live_state(state), Ordering::SeqCst);

    // The rest queries monitors and the cursor and mutates window geometry. On
    // Linux the monitor/cursor lookups hit GDK/Xlib on the process's shared X11
    // connection, which is only safe from the GTK main thread — running them on
    // a background thread corrupts the connection and hard-crashes the app
    // (issue #227). Hop to the main thread on every platform to keep the
    // geometry path uniform (a no-op cost on Windows, and it also keeps macOS's
    // NSScreen access main-thread-correct). run_on_main_thread runs the closure
    // inline when already on the main thread, so this never deadlocks.
    let handle = app_handle.clone();
    let state = state.to_string();
    let _ = app_handle.run_on_main_thread(move || {
        if state == "recording" || state == "streaming" {
            let settings = settings::get_settings(&handle);
            let take = crate::kalima_styles::current_take();
            let _ = handle.emit_to(
                "recording_overlay",
                "overlay-styles",
                crate::kalima_styles::pill_styles(&settings, take.as_ref()),
            );
            let _ = handle.emit_to("recording_overlay", "overlay-style", style);
        }
        show_overlay_state_on_main(&handle, &state);
    });
}

/// The states that follow a recording rather than start one.
fn continues_a_take(state: &str) -> bool {
    matches!(state, "transcribing" | "processing")
}

fn show_overlay_state_on_main(app_handle: &AppHandle, state: &str) {
    if !continues_a_take(state) {
        find_overlay_place(app_handle);
    }
    // Size the overlay for this state (compact vs. streaming), then position it.
    let (width, height) = overlay_dimensions(state);
    let height = height + room_for_larger(&settings::get_settings(app_handle));
    if let Some(overlay_window) = app_handle.get_webview_window("recording_overlay") {
        // Invalidate any delayed hide still in flight from a previous session
        // (see `hide_recording_overlay`).
        OVERLAY_SHOW_GENERATION.fetch_add(1, Ordering::SeqCst);

        #[cfg(target_os = "linux")]
        let shown_with_layer_shell = if LAYER_SHELL_ACTIVE.load(Ordering::SeqCst) {
            let position = settings::get_settings(app_handle).overlay_position;
            match overlay_window.gtk_window() {
                Ok(gtk_window) => {
                    configure_layer_shell_surface(&gtk_window, position, width, height)
                }
                Err(error) => log::error!("Failed to access GTK overlay window: {error}"),
            }
            let _ = overlay_window.show();
            true
        } else {
            false
        };
        #[cfg(not(target_os = "linux"))]
        let shown_with_layer_shell = false;

        // Within a take, the pill makes the window smaller itself
        // (`resize_recording_overlay`) once the menu or the live words have
        // left; doing it here would cut them off on their way out.
        let keeps_its_size = cfg!(target_os = "macos")
            && continues_a_take(state)
            && overlay_window.is_visible().unwrap_or(false);

        if keeps_its_size {
            log::debug!("overlay '{state}': the window keeps its size");
        } else if !shown_with_layer_shell {
            let size_started = std::time::Instant::now();
            #[cfg(not(target_os = "windows"))]
            let _ =
                overlay_window.set_size(tauri::Size::Logical(tauri::LogicalSize { width, height }));
            #[cfg(target_os = "windows")]
            WINDOWS_OVERLAY_IS_STREAMING.store(is_live_state(state), Ordering::Relaxed);
            let size_elapsed = size_started.elapsed();

            let pos_started = std::time::Instant::now();
            #[cfg(not(target_os = "windows"))]
            let set_pos_elapsed =
                if let Some((x, y)) = calculate_overlay_position(app_handle, width, height) {
                    let set_pos_started = std::time::Instant::now();
                    let _ = overlay_window
                        .set_position(tauri::Position::Logical(tauri::LogicalPosition { x, y }));
                    set_pos_started.elapsed()
                } else {
                    std::time::Duration::ZERO
                };
            #[cfg(target_os = "windows")]
            let set_pos_elapsed = {
                let set_pos_started = std::time::Instant::now();
                if let Err(error) =
                    place_windows_overlay(app_handle, &overlay_window, width, height)
                {
                    log::error!("Failed to place recording overlay: {error}");
                }
                set_pos_started.elapsed()
            };
            let pos_calc_elapsed = pos_started.elapsed() - set_pos_elapsed;

            stand_in_front(app_handle);
            let show_started = std::time::Instant::now();
            let _ = overlay_window.show();
            let show_elapsed = show_started.elapsed();
            hold_to_the_edge(app_handle, &overlay_window, (width, height));

            // On Windows, aggressively re-assert "topmost" in the native Z-order after showing
            #[cfg(target_os = "windows")]
            force_overlay_topmost(&overlay_window);

            // Re-assert bounds after show(): the pre-show move crosses the DPI
            // boundary, and tao's WM_DPICHANGED reflow clobbers the first placement.
            #[cfg(target_os = "windows")]
            if let Err(error) = place_windows_overlay(app_handle, &overlay_window, width, height) {
                log::error!("Failed to re-assert recording overlay position: {error}");
            }

            log::debug!(
                "overlay '{}': set_size={:?} pos_calc={:?} set_pos={:?} show={:?}",
                state,
                size_elapsed,
                pos_calc_elapsed,
                set_pos_elapsed,
                show_elapsed
            );
        }

        // A take starting: say where its words will land (the destination chip).
        if state == "recording" || state == "streaming" {
            let _ = overlay_window.emit(
                "overlay-destination",
                crate::frontmost::destination(overlay_window.app_handle()),
            );
            crate::screen_context::emit_chip(overlay_window.app_handle());
        }
        if state == "rest" {
            let _ = overlay_window.emit("overlay-rest", ());
        } else {
            let _ = overlay_window.emit("show-overlay", state);
        }
    }
}

/// Other apps that live in the notch keep a window over it all the time, and
/// would cover the pill: there it stands where pop-up menus do. One opened
/// after it still comes in front.
fn stand_in_front(app_handle: &AppHandle) {
    #[cfg(target_os = "macos")]
    {
        use tauri_nspanel::ManagerExt;
        if let Ok(panel) = app_handle.get_webview_panel("recording_overlay") {
            static ABOVE: AtomicBool = AtomicBool::new(false);
            let window = panel.as_panel().windowNumber();
            let in_the_notch = held_place().place.position == OverlayPosition::Notch;
            if in_the_notch && !SCREEN_LOCKED.load(Ordering::SeqCst) {
                panel.set_level(PanelLevel::PopUpMenu.value());
                crate::notch_space::enter(window);
                ABOVE.store(true, Ordering::Relaxed);
            } else if ABOVE.swap(false, Ordering::Relaxed) {
                crate::notch_space::leave(window);
                panel.set_level(PanelLevel::Status.value());
                // Said again, or it would be in no space at all.
                panel.set_collection_behavior(CollectionBehavior::new().value());
                panel.set_collection_behavior(on_every_space().value());
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = app_handle;
}

/// Showing a window can push it out from under the menu bar, which the notch is
/// part of: put it back. By the size it was just given, for the window may not
/// have it yet, and would be centred by its old one.
fn hold_to_the_edge(app_handle: &AppHandle, window: &tauri::WebviewWindow, size: (f64, f64)) {
    if held_place().place.position != OverlayPosition::Notch {
        return;
    }
    // Again, now that it is on the screen: ordering it in can move it.
    stand_in_front(app_handle);
    #[cfg(not(target_os = "windows"))]
    if let Some((x, y)) = calculate_overlay_position(app_handle, size.0, size.1) {
        let _ = window.set_position(tauri::Position::Logical(tauri::LogicalPosition { x, y }));
    }
    #[cfg(target_os = "windows")]
    let _ = (window, size);
}

/// The page has laid the pill out anew by then, out of sight.
#[cfg(target_os = "macos")]
const RELAID_MS: u64 = 120;

/// The script reader came to the notch, or left it. Only one of the two is
/// ever there: a pill in its way goes to the bottom, and stays there for the
/// rest of its take; the one kept on screen comes back. Main thread only.
#[cfg(target_os = "macos")]
pub fn share_the_notch(app_handle: &AppHandle) {
    let Some(window) = app_handle.get_webview_window("recording_overlay") else {
        return;
    };
    // Hidden, there is nothing to move: every take looks for its place as it
    // starts, and one hidden for a move looks again before it shows.
    if window.is_visible().unwrap_or(false) && change_sides(app_handle) {
        // Out of sight while it changes shape, or it would be the notch for a
        // moment at the bottom of the screen.
        let _ = window.hide();
        show_moved(app_handle, OVERLAY_SHOW_GENERATION.load(Ordering::SeqCst));
    }
}

/// Whether the pill's place had to change for the script, and now has. Asked
/// of the notch the pill is in, which may not be on the pointer's screen.
#[cfg(target_os = "macos")]
fn change_sides(app_handle: &AppHandle) -> bool {
    if settings::get_settings(app_handle).overlay_position != OverlayPosition::Notch {
        return false;
    }
    let before = *held_place();
    if before.place.position == OverlayPosition::Notch {
        if !crate::reader::window::hangs_from(app_handle, before.top.0, before.top.1) {
            return false;
        }
        held_place().place = OverlayPlace {
            position: OverlayPosition::Bottom,
            notch: None,
            drawn: false,
        };
        return true;
    }
    // Only the resting handle comes back: a take, or a notice being read,
    // ends where it is.
    if OVERLAY_SESSION_SHOWING.load(Ordering::SeqCst) || notice_showing() || !keeps_rest(app_handle)
    {
        return false;
    }
    find_overlay_place(app_handle);
    held_place().place.position == OverlayPosition::Notch
}

#[cfg(target_os = "macos")]
fn notice_showing() -> bool {
    let shown = OVERLAY_SHOW_GENERATION.load(Ordering::SeqCst);
    shown != 0 && OVERLAY_NOTICE_GENERATION.load(Ordering::SeqCst) == shown
}

/// Shows the pill in the place it was moved to, once the page has drawn it.
#[cfg(target_os = "macos")]
fn show_moved(app_handle: &AppHandle, generation: u64) {
    stand_in_front(app_handle);
    let _ = app_handle.emit_to("recording_overlay", "overlay-place", ());
    let handle = app_handle.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(RELAID_MS));
        let app = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            let wanted = OVERLAY_SESSION_SHOWING.load(Ordering::SeqCst)
                || notice_showing()
                || keeps_rest(&app);
            // Shown or put away again since: that has the last word.
            if !wanted || OVERLAY_SHOW_GENERATION.load(Ordering::SeqCst) != generation {
                return;
            }
            // The script came or went again meanwhile.
            if change_sides(&app) {
                show_moved(&app, generation);
                return;
            }
            if let Some(window) = app.get_webview_window("recording_overlay") {
                let live = OVERLAY_SESSION_LIVE.load(Ordering::SeqCst);
                let (width, height) =
                    overlay_dimensions(if live { "streaming" } else { "recording" });
                let height = height + room_for_larger(&settings::get_settings(&app));
                let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize { width, height }));
                if let Some((x, y)) = calculate_overlay_position(&app, width, height) {
                    let _ = window
                        .set_position(tauri::Position::Logical(tauri::LogicalPosition { x, y }));
                }
                let _ = window.show();
                hold_to_the_edge(&app, &window, (width, height));
            }
        });
    });
}

/// The Mac was locked or unlocked. The notch's space also shows over the lock
/// screen, where nobody should read what was being dictated.
#[cfg(target_os = "macos")]
pub fn screen_locked(app_handle: &AppHandle, locked: bool) {
    SCREEN_LOCKED.store(locked, Ordering::SeqCst);
    let handle = app_handle.clone();
    let _ = app_handle.run_on_main_thread(move || stand_in_front(&handle));
}

#[cfg(target_os = "macos")]
static SCREEN_LOCKED: AtomicBool = AtomicBool::new(false);

#[cfg(not(target_os = "macos"))]
pub fn share_the_notch(_app_handle: &AppHandle) {}

/// "Keep the bar on screen": whether the pill stays docked as its handle
/// between takes instead of hiding.
fn keeps_rest(app_handle: &AppHandle) -> bool {
    let s = settings::get_settings(app_handle);
    s.overlay_keep_on_screen && s.overlay_style != OverlayStyle::None
}

/// Show or hide the resting handle to match "Keep the bar on screen", unless
/// a take is on screen (it docks or hides by itself when it ends).
pub fn apply_rest_setting(app_handle: &AppHandle) {
    if OVERLAY_SESSION_SHOWING.load(Ordering::SeqCst) {
        return;
    }
    if keeps_rest(app_handle) {
        let handle = app_handle.clone();
        let _ = app_handle.run_on_main_thread(move || show_overlay_state_on_main(&handle, "rest"));
    } else {
        hide_recording_overlay(app_handle);
    }
}

/// Clicking the resting handle starts a hands-free take; clicking the bar
/// while a take runs on its own ends it.
#[tauri::command]
#[specta::specta]
pub fn toggle_dictation_from_bar(app: AppHandle) {
    if let Some(coordinator) = app.try_state::<crate::TranscriptionCoordinator>() {
        coordinator.notify_bar_click();
    }
}

/// The pill grows its window for the style menu and back: the overlay asks for
/// its own size, kept on the same edge of the screen. Bounded so a bad request
/// can't cover the screen.
#[tauri::command]
#[specta::specta]
pub fn resize_recording_overlay(app: AppHandle, width: f64, height: f64) {
    let width = width.clamp(OVERLAY_WIDTH, 520.0);
    let height = height.clamp(OVERLAY_HEIGHT, 500.0);
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(window) = handle.get_webview_window("recording_overlay") else {
            return;
        };
        #[cfg(target_os = "linux")]
        if LAYER_SHELL_ACTIVE.load(Ordering::SeqCst) {
            if let Ok(gtk_window) = window.gtk_window() {
                let position = settings::get_settings(&handle).overlay_position;
                configure_layer_shell_surface(&gtk_window, position, width, height);
            }
            return;
        }
        #[cfg(target_os = "windows")]
        {
            if let Err(error) = place_windows_overlay(&handle, &window, width, height) {
                log::error!("Failed to resize recording overlay: {error}");
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize { width, height }));
            if let Some((x, y)) = calculate_overlay_position(&handle, width, height) {
                let _ =
                    window.set_position(tauri::Position::Logical(tauri::LogicalPosition { x, y }));
            }
        }
    });
}

/// Notify the visible recording overlay that the input stream has delivered its
/// first sample chunk. Audio feedback uses the same backend readiness signal,
/// but this targeted event is skipped when overlays are disabled.
pub fn emit_recording_ready(app_handle: &AppHandle) {
    if !OVERLAY_ENABLED.load(Ordering::Relaxed) {
        return;
    }

    // Showing the overlay is also queued onto the main thread. Queue readiness
    // there as well so a very fast always-on stream cannot overtake show-overlay
    // and then get reset back to the arming state by the frontend.
    let handle = app_handle.clone();
    let _ = app_handle.run_on_main_thread(move || {
        let _ = handle.emit_to("recording_overlay", "recording-ready", ());
    });
}

/// Shows the recording overlay window with fade-in animation
pub fn show_recording_overlay(app_handle: &AppHandle, style: Option<String>) {
    show_overlay_state(app_handle, "recording", style);
}

/// Shows the larger streaming overlay that displays live transcription text
pub fn show_streaming_overlay(app_handle: &AppHandle, style: Option<String>) {
    show_overlay_state(app_handle, "streaming", style);
}

/// Shows the transcribing overlay window
pub fn show_transcribing_overlay(app_handle: &AppHandle) {
    show_overlay_state(app_handle, "transcribing", None);
}

/// Shows the processing overlay window
pub fn show_processing_overlay(app_handle: &AppHandle) {
    show_overlay_state(app_handle, "processing", None);
}

/// Shows `notice` in place of the session's overlay and fades it after
/// [`NOTICE_HOLD`] unless something newer has shown. With the overlay off, it
/// still hides the session's overlay in case the setting changed mid-session.
pub fn show_overlay_notice(app_handle: &AppHandle, notice: &Notice) {
    if !OVERLAY_ENABLED.load(Ordering::Relaxed) {
        hide_recording_overlay(app_handle);
        return;
    }
    OVERLAY_SESSION_SHOWING.store(false, Ordering::SeqCst);

    let state = notice_state(OVERLAY_SESSION_LIVE.load(Ordering::SeqCst));
    let handle = app_handle.clone();
    let notice = notice.clone();
    // On the main thread for the same reason as show_overlay_state.
    let _ = app_handle.run_on_main_thread(move || {
        let _ = handle.emit_to("recording_overlay", "overlay-notice", notice);
        show_overlay_state_on_main(&handle, state);

        let generation = OVERLAY_SHOW_GENERATION.load(Ordering::SeqCst);
        OVERLAY_NOTICE_GENERATION.store(generation, Ordering::SeqCst);
        std::thread::spawn(move || {
            std::thread::sleep(NOTICE_HOLD);
            if OVERLAY_SHOW_GENERATION.load(Ordering::SeqCst) == generation {
                hide_recording_overlay(&handle);
            }
        });
    });
}

/// Shows a brief language-switch badge on the pill (1.6 s when idle, or live
/// in place during a recording session).
pub fn show_language_switch_overlay(app_handle: &AppHandle, language: &str) {
    let handle = app_handle.clone();
    let lang = language.to_string();
    let in_session = OVERLAY_SESSION_SHOWING.load(Ordering::SeqCst);
    let _ = app_handle.run_on_main_thread(move || {
        let idle = !in_session && OVERLAY_ENABLED.load(Ordering::Relaxed);
        if idle {
            find_overlay_place(&handle);
        }
        let _ = handle.emit_to("recording_overlay", "overlay-language", lang);
        if !idle {
            return;
        }
        if let Some(overlay_window) = handle.get_webview_window("recording_overlay") {
            let generation = OVERLAY_SHOW_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
            let (width, height) = overlay_dimensions("recording");
            let size = (
                width,
                height + room_for_larger(&settings::get_settings(&handle)),
            );
            // The other places keep the size they had; the notch needs its own.
            if held_place().place.position == OverlayPosition::Notch {
                let _ = overlay_window.set_size(tauri::Size::Logical(tauri::LogicalSize {
                    width: size.0,
                    height: size.1,
                }));
            }
            update_overlay_position_on_main(&handle);
            let _ = overlay_window.show();
            hold_to_the_edge(&handle, &overlay_window, size);
            #[cfg(target_os = "macos")]
            {
                use tauri_nspanel::ManagerExt;
                if let Ok(panel) = handle.get_webview_panel("recording_overlay") {
                    panel.order_front_regardless();
                }
            }
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(1650));
                if OVERLAY_SHOW_GENERATION.load(Ordering::SeqCst) == generation
                    && !OVERLAY_SESSION_SHOWING.load(Ordering::SeqCst)
                {
                    hide_recording_overlay(&handle);
                }
            });
        }
    });
}

/// Hides the notice early, unless a new session has replaced it.
pub fn dismiss_overlay_notice(app_handle: &AppHandle) {
    let shown = OVERLAY_SHOW_GENERATION.load(Ordering::SeqCst);
    if OVERLAY_NOTICE_GENERATION.load(Ordering::SeqCst) == shown {
        hide_recording_overlay(app_handle);
    }
}

pub fn is_session_showing() -> bool {
    OVERLAY_SESSION_SHOWING.load(Ordering::SeqCst)
}

/// Updates the overlay window position based on current settings
pub fn update_overlay_position(app_handle: &AppHandle) {
    // Positioning queries monitors/cursor (GDK/Xlib on Linux) and moves the
    // window, so it must run on the main thread — see show_overlay_state.
    let handle = app_handle.clone();
    let _ = app_handle.run_on_main_thread(move || update_overlay_position_on_main(&handle));
}

fn update_overlay_position_on_main(app_handle: &AppHandle) {
    if !OVERLAY_SESSION_SHOWING.load(Ordering::SeqCst) {
        find_overlay_place(app_handle);
    }
    stand_in_front(app_handle);
    if let Some(overlay_window) = app_handle.get_webview_window("recording_overlay") {
        #[cfg(target_os = "linux")]
        if LAYER_SHELL_ACTIVE.load(Ordering::SeqCst) {
            let position = settings::get_settings(app_handle).overlay_position;
            match overlay_window.gtk_window() {
                Ok(gtk_window) => configure_layer_shell_position(&gtk_window, position),
                Err(error) => log::error!("Failed to access GTK overlay window: {error}"),
            }
            return;
        }

        #[cfg(target_os = "windows")]
        {
            let state = if WINDOWS_OVERLAY_IS_STREAMING.load(Ordering::Relaxed) {
                "streaming"
            } else {
                "recording"
            };
            let (width, height) = overlay_dimensions(state);
            if let Err(error) = place_windows_overlay(app_handle, &overlay_window, width, height) {
                log::error!("Failed to update recording overlay position: {error}");
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            // Use the window's current size so centering stays correct whether the
            // overlay is in compact or streaming layout.
            let (width, height) = current_overlay_logical_size(&overlay_window)
                .unwrap_or((OVERLAY_WIDTH, OVERLAY_HEIGHT));
            if let Some((x, y)) = calculate_overlay_position(app_handle, width, height) {
                let _ = overlay_window
                    .set_position(tauri::Position::Logical(tauri::LogicalPosition { x, y }));
            }
        }
    }
}

/// Generation counter bumped every time the overlay is shown. The delayed
/// `hide()` below only unmaps the window if no show happened after it was
/// scheduled, so a hide left over from a finished transcription can never
/// take down the overlay of a session that started in the meantime — e.g. a
/// press the coordinator remembered while the pipeline was busy and started
/// the instant it drained, well inside the 300 ms hide delay.
static OVERLAY_SHOW_GENERATION: AtomicU64 = AtomicU64::new(0);

/// The show generation of the latest notice; it's on screen while this matches
/// `OVERLAY_SHOW_GENERATION`.
static OVERLAY_NOTICE_GENERATION: AtomicU64 = AtomicU64::new(u64::MAX);

/// Set while the overlay shows a recording or transcribing session.
static OVERLAY_SESSION_SHOWING: AtomicBool = AtomicBool::new(false);

/// Whether the overlay's current session uses the Live window. The style alone
/// can't say: a model that doesn't stream gets the compact pill under Live too.
static OVERLAY_SESSION_LIVE: AtomicBool = AtomicBool::new(false);

/// Whether this take's overlay was shown as the Live window. Stop follows
/// this, so it never sends live-only updates to a compact pill.
pub fn session_is_live() -> bool {
    OVERLAY_SESSION_LIVE.load(Ordering::SeqCst)
}

/// Hides the recording overlay window with fade-out animation
pub fn hide_recording_overlay(app_handle: &AppHandle) {
    hide_overlay_after(app_handle, "hide-overlay", OVERLAY_FADE_MS);
}

/// How long the pill takes after a paste: it draws its check (700 ms,
/// `BAR_DONE_MS` in KalimaBar.tsx), then folds away (180 ms); "Pasted as
/// said" may be read for 1.1 s after it.
const OVERLAY_SETTLE_MS: u64 = 1300;
/// "Kept for Slack" stays to be read (`KEPT_MS`, 2.4 s).
const OVERLAY_KEPT_MS: u64 = 2400 + 180;
static KEPT_SHOWING: AtomicBool = AtomicBool::new(false);

/// The pill says a style was kept for a place; the window waits for it.
pub fn show_kept(app_handle: &AppHandle, place: String) {
    KEPT_SHOWING.store(true, Ordering::SeqCst);
    let _ = app_handle.emit_to("recording_overlay", "overlay-kept", place);
}
const OVERLAY_FADE_MS: u64 = 300;

/// The take landed: the pill folds away, and the window hides once it has.
pub fn settle_recording_overlay(app_handle: &AppHandle) {
    let hold = if KEPT_SHOWING.swap(false, Ordering::SeqCst) {
        OVERLAY_KEPT_MS
    } else {
        OVERLAY_SETTLE_MS
    };
    hide_overlay_after(app_handle, "overlay-pasted", hold);
}

fn hide_overlay_after(app_handle: &AppHandle, event: &str, delay_ms: u64) {
    OVERLAY_SESSION_SHOWING.store(false, Ordering::SeqCst);
    OVERLAY_SESSION_LIVE.store(false, Ordering::SeqCst);
    // Kept on screen: the pill docks as its handle instead of hiding (after a
    // take it folds in first; otherwise straight back to rest).
    if keeps_rest(app_handle) {
        if let Some(overlay_window) = app_handle.get_webview_window("recording_overlay") {
            let generation = OVERLAY_SHOW_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
            if event == "overlay-pasted" {
                let _ = overlay_window.emit(event, ());
                // Once it has folded in it is the resting handle, which can be
                // pointed at and clicked.
                let handle = app_handle.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(delay_ms));
                    let app = handle.clone();
                    let _ = handle.run_on_main_thread(move || {
                        if OVERLAY_SHOW_GENERATION.load(Ordering::SeqCst) == generation
                            && keeps_rest(&app)
                        {
                            show_overlay_state_on_main(&app, "rest");
                        }
                    });
                });
            } else {
                let handle = app_handle.clone();
                let _ = app_handle
                    .run_on_main_thread(move || show_overlay_state_on_main(&handle, "rest"));
            }
        }
        return;
    }
    // Always hide the overlay regardless of settings - if setting was changed while recording,
    // we still want to hide it properly
    if let Some(overlay_window) = app_handle.get_webview_window("recording_overlay") {
        // Snapshot before doing anything observable, so any show that lands
        // after this point invalidates the delayed hide below.
        let scheduled_at = OVERLAY_SHOW_GENERATION.load(Ordering::SeqCst);
        // Emit event to trigger fade-out animation
        let _ = overlay_window.emit(event, ());
        // Hide the window after a short delay to allow animation to complete,
        // unless a newer session has shown the overlay again by then.
        let window_clone = overlay_window.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(delay_ms));
            if OVERLAY_SHOW_GENERATION.load(Ordering::SeqCst) != scheduled_at {
                log::debug!("Skipping stale overlay hide: a newer session is showing the overlay");
                return;
            }
            let _ = window_clone.hide();
        });
    }
}

// Cached "overlay is enabled" flag, kept in sync with overlay_style. Avoids
// reading the Tauri store on every audio callback (~24 Hz during recording).
// Defaults to false so the audio path doesn't emit until lib.rs::setup
// populates the cache from initial settings.
static OVERLAY_ENABLED: AtomicBool = AtomicBool::new(false);

/// Tracks whether gtk-layer-shell was successfully initialized (Linux only).
/// Used to skip layer-shell calls when the window is a regular fallback.
#[cfg(target_os = "linux")]
static LAYER_SHELL_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Update the cached overlay-enabled flag. Called from `lib.rs` at
/// startup after settings load, and from `change_overlay_style_setting`
/// whenever the user changes whether the overlay is shown.
pub fn update_overlay_enabled_cache(enabled: bool) {
    OVERLAY_ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn emit_levels(app_handle: &AppHandle, levels: &[f32]) {
    // Skip emission when the overlay is disabled. The recording_overlay
    // window is created at boot regardless of overlay_style, so without this
    // guard a hidden overlay's WebKit subprocess still
    // processes every event. Each event drives some kind of WebKit
    // C++ allocation that accumulates without bound (mechanism not
    // directly characterized; see issue #1279 for the investigation).
    // For users with `overlay_style: none` (the Linux default) this skip
    // eliminates the upstream driver of that accumulation.
    if !OVERLAY_ENABLED.load(Ordering::Relaxed) {
        return;
    }

    // Throttle to ~30 FPS. Even with the overlay enabled, the raw audio
    // callback fires far faster than the UI needs; capping emission rate
    // cuts the per-frame `eval_script`/IPC volume that drives the wry
    // memory growth in issue #1279 (upstream tauri-apps/wry#1489).
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let last = LAST_MIC_LEVEL_EMIT.load(Ordering::Relaxed);
    if now.saturating_sub(last) < EMIT_THROTTLE_MS {
        return;
    }
    LAST_MIC_LEVEL_EMIT.store(now, Ordering::Relaxed);

    // Target only the overlay window. In Tauri 2 both `AppHandle::emit`
    // and `WebviewWindow::emit` broadcast to all webviews; Tauri's
    // listener filter then skips webviews with no registered listener
    // for the event, so the settings webview never received `mic-level`.
    // But the previous dual-call pattern still produced two `eval_script`
    // calls to the overlay per audio callback (one from each .emit()).
    // `emit_to` with the overlay's window label produces a single
    // eval_script call per callback, cutting the per-callback WebKit
    // dispatch work in half.
    let _ = app_handle.emit_to("recording_overlay", "mic-level", levels);
    if MAIN_WANTS_LEVELS.load(Ordering::Relaxed) {
        let _ = app_handle.emit_to("main", "mic-level", levels);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notice_keeps_the_size_of_its_session() {
        for (session, live) in [("streaming", true), ("recording", false)] {
            assert_eq!(
                overlay_dimensions(notice_state(is_live_state(session))),
                overlay_dimensions(session)
            );
            assert_eq!(is_live_state(session), live);
        }
    }

    #[test]
    fn monitor_hit_test_uses_half_open_physical_bounds() {
        let position = PhysicalPosition::new(-2560, -200);
        let size = PhysicalSize::new(2560, 1440);

        assert!(is_mouse_within_monitor((-2560, -200), &position, &size));
        assert!(is_mouse_within_monitor((-1, 1239), &position, &size));
        assert!(!is_mouse_within_monitor((0, 0), &position, &size));
        assert!(!is_mouse_within_monitor((-1, 1240), &position, &size));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_cursor_hit_test_does_not_scale_physical_monitor_bounds() {
        let position = PhysicalPosition::new(1920, 0);
        let size = PhysicalSize::new(3840, 2160);
        let cursor = (5000, 1000);

        assert!(is_mouse_within_monitor(cursor, &position, &size));

        // This is the old mixed-coordinate comparison. It excludes a cursor
        // that is visibly inside a secondary display running at 150%.
        let scale = 1.5;
        let logical_position = PhysicalPosition::new(
            (position.x as f64 / scale) as i32,
            (position.y as f64 / scale) as i32,
        );
        let logical_size = PhysicalSize::new(
            (size.width as f64 / scale) as u32,
            (size.height as f64 / scale) as u32,
        );
        assert!(!is_mouse_within_monitor(
            cursor,
            &logical_position,
            &logical_size
        ));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_overlay_bounds_use_destination_monitor_scale() {
        let monitor_position = PhysicalPosition::new(1920, 0);
        let monitor_size = PhysicalSize::new(3840, 2160);

        assert_eq!(
            windows_overlay_bounds(
                monitor_position,
                monitor_size,
                1.5,
                1.0,
                OVERLAY_WIDTH,
                OVERLAY_HEIGHT,
                OverlayPosition::Bottom,
            ),
            (3555, 1926, 570, 192)
        );
        assert_eq!(
            windows_overlay_bounds(
                monitor_position,
                monitor_size,
                1.5,
                1.0,
                OVERLAY_WIDTH,
                OVERLAY_HEIGHT,
                OverlayPosition::Top,
            ),
            (3555, 6, 570, 192)
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_overlay_bounds_support_negative_monitor_origins() {
        assert_eq!(
            windows_overlay_bounds(
                PhysicalPosition::new(-2560, -200),
                PhysicalSize::new(2560, 1440),
                1.25,
                1.0,
                OVERLAY_STREAM_WIDTH,
                OVERLAY_STREAM_HEIGHT,
                OverlayPosition::Bottom,
            ),
            (-1543, 930, 525, 275)
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_overlay_bounds_grow_with_text_scale_without_moving_the_anchored_edge() {
        let monitor_position = PhysicalPosition::new(-2560, -200);
        let monitor_size = PhysicalSize::new(2560, 1440);

        let (x, y, width, height) = windows_overlay_bounds(
            monitor_position,
            monitor_size,
            1.25,
            1.1,
            OVERLAY_STREAM_WIDTH,
            OVERLAY_STREAM_HEIGHT,
            OverlayPosition::Bottom,
        );
        // 420x220 logical at 1.25 DPI x 1.1 text, still centered horizontally.
        assert_eq!((x, y, width, height), (-1569, 902, 578, 303));
        // Bottom edge unchanged from the 1.0 case above (930 + 275).
        assert_eq!(y + height, 1205);

        let (_, top_y, _, _) = windows_overlay_bounds(
            monitor_position,
            monitor_size,
            1.25,
            1.1,
            OVERLAY_STREAM_WIDTH,
            OVERLAY_STREAM_HEIGHT,
            OverlayPosition::Top,
        );
        // Top offset rides the DPI scale alone, so the top edge doesn't move.
        assert_eq!(top_y, -195);
    }
}
