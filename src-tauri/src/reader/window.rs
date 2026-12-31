//! The reader's window: hung from the top of the screen, around the notch
//! where there is one, or wherever it was dragged. Dropped near the top it
//! goes back to its place.
//!
//! It is held by the middle of its top edge, so it can change size without
//! moving under the eyes.

use super::library;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize, WebviewWindow,
};

pub const LABEL: &str = "script_reader";
const PAGE: &str = "src/reader/index.html";
/// Before the page has measured itself.
const FIRST_SIZE: (f64, f64) = (520.0, 220.0);
/// Dropped this near its place at the top, it goes back there.
const NEAR: (f64, f64) = (90.0, 56.0);
const GLIDE: Duration = Duration::from_millis(280);

/// Linux has no way to leave a window out of a recording.
pub const CAN_HIDE: bool = cfg!(any(target_os = "macos", target_os = "windows"));

/// Where things are is kept in points on macOS, which has one plane of them for
/// all screens. Elsewhere it is kept in pixels: points there depend on the
/// screen, and the window's own scale is that of the screen it is leaving.
const POINTS: bool = cfg!(target_os = "macos");

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    /// The middle of the top edge of the screen.
    pub x: f64,
    pub y: f64,
    /// The notch's width and height.
    pub notch: Option<(f64, f64)>,
}

struct Held {
    place: Place,
    /// Where the window's top edge has its middle now.
    at: (f64, f64),
    size: (f64, f64),
}

static HELD: Mutex<Held> = Mutex::new(Held {
    place: Place {
        x: 0.0,
        y: 0.0,
        notch: None,
    },
    at: (0.0, 0.0),
    size: FIRST_SIZE,
});
/// Moves until then are ours, not a drag.
static OURS_UNTIL: Mutex<Option<Instant>> = Mutex::new(None);
static MOVES: AtomicU64 = AtomicU64::new(0);
/// Moved by hand, until it is let go.
static DRAGGING: AtomicBool = AtomicBool::new(false);
static SETTLING: AtomicBool = AtomicBool::new(false);
static GLIDES: AtomicU64 = AtomicU64::new(0);

fn held() -> std::sync::MutexGuard<'static, Held> {
    HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn place() -> Place {
    held().place
}

fn window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(LABEL)
}

/// The top of every screen, the main one first, each with the screen's own left
/// edge. Main thread only.
#[cfg(target_os = "macos")]
fn tops() -> Vec<(f64, Place)> {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send, sel};
    use objc2_foundation::{NSEdgeInsets, NSRect};

    // SAFETY: plain property reads on NSScreen, on the main thread; the two
    // newer than macOS 12 are asked for first.
    unsafe {
        let screens: *mut AnyObject = msg_send![class!(NSScreen), screens];
        if screens.is_null() {
            return Vec::new();
        }
        let count: usize = msg_send![screens, count];
        let mut first: Option<NSRect> = None;
        let mut tops = Vec::with_capacity(count);
        for i in 0..count {
            let screen: *mut AnyObject = msg_send![screens, objectAtIndex: i];
            let frame: NSRect = msg_send![screen, frame];
            // Cocoa measures up from the bottom of the first screen.
            let main = *first.get_or_insert(frame);
            let top = main.size.height - (frame.origin.y + frame.size.height);
            let mut place = Place {
                x: frame.origin.x + frame.size.width / 2.0,
                y: top,
                notch: None,
            };
            let knows: bool = msg_send![screen, respondsToSelector: sel!(safeAreaInsets)];
            if knows {
                let safe: NSEdgeInsets = msg_send![screen, safeAreaInsets];
                if safe.top > 0.0 {
                    let left: NSRect = msg_send![screen, auxiliaryTopLeftArea];
                    let right: NSRect = msg_send![screen, auxiliaryTopRightArea];
                    let width = frame.size.width - left.size.width - right.size.width;
                    let middle = (left.size.width + frame.size.width - right.size.width) / 2.0;
                    place.x = frame.origin.x + middle;
                    place.notch = Some((width, safe.top));
                }
            }
            tops.push((frame.origin.x, place));
        }
        tops
    }
}

/// The screen with a notch, or else the main one. Main thread only.
#[cfg(target_os = "macos")]
fn find_place(_app: &AppHandle) -> Option<Place> {
    let tops = tops();
    tops.iter()
        .find(|(_, place)| place.notch.is_some())
        .or(tops.first())
        .map(|(_, place)| *place)
}

/// The top of the screen whose top left corner is there. Main thread only.
#[cfg(target_os = "macos")]
pub fn top_of(left: f64, top: f64) -> Option<Place> {
    tops()
        .into_iter()
        .find(|(x, place)| (x - left).abs() < 2.0 && (place.y - top).abs() < 2.0)
        .map(|(_, place)| place)
}

/// Whether the script hangs from this place now, so nothing else can.
#[cfg(target_os = "macos")]
pub fn hangs_from(app: &AppHandle, x: f64, y: f64) -> bool {
    let (at_x, at_y) = held().at;
    (at_x - x).abs() < NEAR.0 * 3.0
        && (at_y - y).abs() < NEAR.1
        && window(app).is_some_and(|w| w.is_visible().unwrap_or(false))
}

#[cfg(not(target_os = "macos"))]
fn find_place(app: &AppHandle) -> Option<Place> {
    let monitor = app.primary_monitor().ok().flatten()?;
    Some(Place {
        x: monitor.position().x as f64 + monitor.size().width as f64 / 2.0,
        y: monitor.position().y as f64,
        notch: None,
    })
}

#[cfg(target_os = "macos")]
mod panel {
    use tauri::Manager;
    use tauri_nspanel::{tauri_panel, CollectionBehavior, PanelBuilder, PanelLevel, StyleMask};
    tauri_panel! {
        panel!(ScriptReaderPanel {
            config: {
                can_become_key_window: false,
                is_floating_panel: true
            }
        })
    }

    pub fn build(app: &tauri::AppHandle, (width, height): (f64, f64)) -> Result<(), String> {
        PanelBuilder::<_, ScriptReaderPanel>::new(app, super::LABEL)
            .url(tauri::WebviewUrl::App(super::PAGE.into()))
            .title("")
            // Over the menu bar, which the notch is part of, and over other
            // apps that live in the notch.
            .level(PanelLevel::PopUpMenu)
            .size(tauri::Size::Logical(tauri::LogicalSize { width, height }))
            .has_shadow(false)
            .transparent(true)
            .no_activate(true)
            .corner_radius(0.0)
            .style_mask(StyleMask::empty().borderless().nonactivating_panel())
            .with_window(|w| {
                w.decorations(false)
                    .transparent(true)
                    .focusable(false)
                    .accept_first_mouse(true)
                    // From the first frame, before any setting is read.
                    .content_protected(true)
            })
            .collection_behavior(
                CollectionBehavior::new()
                    .can_join_all_spaces()
                    .full_screen_auxiliary()
                    .stationary(),
            )
            .build()
            .map(|panel| panel.hide())
            .map_err(|e| e.to_string())
    }
}

#[cfg(not(target_os = "macos"))]
mod panel {
    pub fn build(app: &tauri::AppHandle, (width, height): (f64, f64)) -> Result<(), String> {
        let mut builder = tauri::WebviewWindowBuilder::new(
            app,
            super::LABEL,
            tauri::WebviewUrl::App(super::PAGE.into()),
        )
        .title("")
        .inner_size(width, height)
        // GTK ignores the size it is given for a window that can't be
        // resized; without decorations nobody else can (see overlay.rs).
        .resizable(cfg!(target_os = "linux"))
        .shadow(false)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .transparent(true)
        .focusable(false)
        .focused(false)
        .accept_first_mouse(true)
        .content_protected(super::CAN_HIDE)
        .visible(false);
        if let Some(dir) = crate::portable::data_dir() {
            builder = builder.data_directory(dir.join("webview"));
        }
        let window = builder.build().map_err(|e| e.to_string())?;
        // Opening it must not take the focus from what is being shown (#2316).
        #[cfg(target_os = "linux")]
        if let Ok(window) = window.gtk_window() {
            use gtk::prelude::GtkWindowExt;
            window.set_focus_on_map(false);
        }
        drop(window);
        Ok(())
    }
}

/// The scale of the screen this place is on, or nothing off every screen.
fn scale_at(app: &AppHandle, (x, y): (f64, f64)) -> Option<f64> {
    app.available_monitors().ok()?.iter().find_map(|m| {
        let scale = m.scale_factor();
        let unit = if POINTS { scale } else { 1.0 };
        let left = m.position().x as f64 / unit;
        let top = m.position().y as f64 / unit;
        let across = (left..left + m.size().width as f64 / unit).contains(&x);
        // Enough of the screen below it to take hold of it.
        let down = (top - 1.0..top + m.size().height as f64 / unit - 60.0).contains(&y);
        (across && down).then_some(scale)
    })
}

/// Where it belongs: where it was put, if that is still on a screen.
fn home(app: &AppHandle, place: Place) -> (f64, f64) {
    library::options(app)
        .floating
        .filter(|at| scale_at(app, *at).is_some())
        .unwrap_or((place.x, place.y))
}

fn measure(app: &AppHandle) {
    let place = find_place(app).unwrap_or_default();
    let at = home(app, place);
    let mut held = held();
    held.place = place;
    held.at = at;
}

fn ours_for(time: Duration) {
    *OURS_UNTIL.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now() + time);
}

/// Puts the window where `HELD` says. Main thread only.
fn apply(window: &WebviewWindow) {
    ours_for(Duration::from_millis(150));
    let (at, (width, height)) = {
        let held = held();
        (held.at, held.size)
    };
    if POINTS {
        let _ = window.set_size(LogicalSize { width, height });
        let _ = window.set_position(LogicalPosition {
            x: at.0 - width / 2.0,
            y: at.1,
        });
    } else {
        let scale = scale_at(window.app_handle(), at).unwrap_or(1.0);
        let (width, height) = (width * scale, height * scale);
        let _ = window.set_position(PhysicalPosition {
            x: at.0 - width / 2.0,
            y: at.1,
        });
        // After it is on that screen: moving to it can change the size.
        let _ = window.set_size(PhysicalSize { width, height });
    }
}

pub fn show(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        measure(&handle);
        if window(&handle).is_none() {
            if let Err(e) = panel::build(&handle, FIRST_SIZE) {
                log::error!("Failed to create the script reader window: {e}");
                return;
            }
        }
        if let Some(window) = window(&handle) {
            apply(&window);
            let _ = window.show();
            // Showing a window can push it out from under the menu bar.
            apply(&window);
            crate::overlay::share_the_notch(&handle);
        }
        // The page asked before the screen was measured.
        super::tell(&handle);
    });
}

pub fn hide(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = window(&handle) {
            let _ = window.hide();
            crate::overlay::share_the_notch(&handle);
        }
    });
}

/// Called on the main thread before emitting state. Fail closed if the
/// platform cannot restore protection when leaving a public answer.
pub fn update_private(app: &AppHandle, private: bool) -> bool {
    if CAN_HIDE {
        if let Some(window) = window(app) {
            if let Err(e) = window.set_content_protected(private) {
                log::error!("Script reader: could not set recording protection ({e})");
                if private {
                    let _ = window.hide();
                    return false;
                }
            }
        }
    }
    true
}

static REDUCED: AtomicBool = AtomicBool::new(false);

pub fn set_reduced(reduced: bool) {
    REDUCED.store(reduced, Ordering::Relaxed);
}

pub fn fit(app: &AppHandle, width: f64, height: f64) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let size = (width.clamp(160.0, 800.0), height.clamp(24.0, 640.0));
        held().size = size;
        let Some(window) = window(&handle) else {
            return;
        };
        if DRAGGING.load(Ordering::SeqCst) {
            // The hand has it: only its size is ours.
            let _ = window.set_size(LogicalSize::new(size.0, size.1));
        } else {
            apply(&window);
        }
    });
}

/// Moves there smoothly, easing out.
fn glide(app: &AppHandle, to: (f64, f64)) {
    let this = GLIDES.fetch_add(1, Ordering::SeqCst) + 1;
    if REDUCED.load(Ordering::Relaxed)
        || library::options(app).look.motion == library::ReaderMotion::Off
    {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            held().at = to;
            if let Some(window) = window(&handle) {
                apply(&window);
            }
            crate::overlay::share_the_notch(&handle);
        });
        return;
    }
    let from = held().at;
    ours_for(GLIDE + Duration::from_millis(250));
    let app = app.clone();
    std::thread::spawn(move || {
        let began = Instant::now();
        loop {
            let t = (began.elapsed().as_secs_f64() / GLIDE.as_secs_f64()).min(1.0);
            if GLIDES.load(Ordering::SeqCst) != this {
                return;
            }
            let eased = 1.0 - (1.0 - t).powi(4);
            let at = (
                from.0 + (to.0 - from.0) * eased,
                from.1 + (to.1 - from.1) * eased,
            );
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                held().at = at;
                if let Some(window) = window(&handle) {
                    apply(&window);
                }
                if t >= 1.0 {
                    crate::overlay::share_the_notch(&handle);
                }
            });
            if t >= 1.0 {
                return;
            }
            std::thread::sleep(Duration::from_millis(8));
        }
    });
}

/// From the notch to where it floats, and back.
pub fn toggle_dock(app: &AppHandle) {
    let place = place();
    let floating = library::options(app).floating.is_some();
    let to = if floating {
        (place.x, place.y)
    } else {
        // Just clear of the menu bar: dragged from there to anywhere.
        let down = place.notch.map_or(32.0, |n| n.1) + 72.0;
        let scale = scale_at(app, (place.x, place.y)).filter(|_| !POINTS);
        (place.x, place.y + down * scale.unwrap_or(1.0))
    };
    library::change_options(app, |o| o.floating = (!floating).then_some(to));
    glide(app, to);
}

#[cfg(target_os = "macos")]
fn mouse_down() -> bool {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceButtonState(state_id: i32, button: u32) -> bool;
    }
    // SAFETY: reads the state of the left button.
    unsafe { CGEventSourceButtonState(0, 0) }
}

/// Where the pointer is in the window, or nothing outside it.
#[cfg(target_os = "macos")]
pub fn pointer() -> Option<(f64, f64)> {
    use std::ffi::c_void;
    #[repr(C)]
    struct Point {
        x: f64,
        y: f64,
    }
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventCreate(source: *const c_void) -> *const c_void;
        fn CGEventGetLocation(event: *const c_void) -> Point;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(object: *const c_void);
    }
    // SAFETY: a new event holds where the pointer is, and is released once.
    let at = unsafe {
        let event = CGEventCreate(std::ptr::null());
        if event.is_null() {
            return None;
        }
        let at = CGEventGetLocation(event);
        CFRelease(event);
        at
    };
    let held = held();
    let (x, y) = (at.x - held.at.0 + held.size.0 / 2.0, at.y - held.at.1);
    ((0.0..held.size.0).contains(&x) && (0.0..held.size.1).contains(&y)).then_some((x, y))
}

#[cfg(windows)]
fn mouse_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    // SAFETY: reads the state of the left button.
    unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON.0)) as u16 & 0x8000 != 0 }
}

/// Whether `mouse_down` can tell. Where it can't, any move is taken for a drag.
const SEES_BUTTON: bool = cfg!(any(target_os = "macos", windows));

#[cfg(not(any(target_os = "macos", windows)))]
fn mouse_down() -> bool {
    false
}

/// The window moved: by hand, or because the screens changed. Dropped, it stays
/// there or, near its place at the top, goes back to it.
pub fn moved(app: &AppHandle, label: &str) {
    if label != LABEL {
        return;
    }
    let ours = OURS_UNTIL
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .is_some_and(|until| Instant::now() < until);
    if ours {
        return;
    }
    MOVES.fetch_add(1, Ordering::SeqCst);
    if DRAGGING.load(Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    if SEES_BUTTON && !mouse_down() {
        if !SETTLING.swap(true, Ordering::SeqCst) {
            std::thread::spawn(move || settle(&app));
        }
        return;
    }
    DRAGGING.store(true, Ordering::SeqCst);
    // A glide under way would pull it out of the hand.
    GLIDES.fetch_add(1, Ordering::SeqCst);
    std::thread::spawn(move || {
        loop {
            let before = MOVES.load(Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(120));
            if before == MOVES.load(Ordering::SeqCst) && !mouse_down() {
                break;
            }
        }
        dropped(&app);
        DRAGGING.store(false, Ordering::SeqCst);
    });
}

/// A screen came, went or changed: back to its place, once that is over.
fn settle(app: &AppHandle) {
    std::thread::sleep(Duration::from_millis(500));
    SETTLING.store(false, Ordering::SeqCst);
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if DRAGGING.load(Ordering::SeqCst) {
            return;
        }
        measure(&handle);
        if let Some(window) = window(&handle) {
            apply(&window);
        }
        crate::overlay::share_the_notch(&handle);
        super::tell(&handle);
    });
}

fn dropped(app: &AppHandle) {
    let Some(window) = window(app) else { return };
    let (Ok(at), Ok(size), Ok(scale)) = (
        window.outer_position(),
        window.outer_size(),
        window.scale_factor(),
    ) else {
        return;
    };
    let unit = if POINTS { scale } else { 1.0 };
    let at = (
        (at.x as f64 + size.width as f64 / 2.0) / unit,
        at.y as f64 / unit,
    );
    let place = place();
    let near = if POINTS { 1.0 } else { scale };
    let back = (at.0 - place.x).abs() < NEAR.0 * near && (at.1 - place.y).abs() < NEAR.1 * near;
    held().at = at;
    library::change_options(app, |o| o.floating = (!back).then_some(at));
    if back {
        glide(app, (place.x, place.y));
    } else {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || crate::overlay::share_the_notch(&handle));
    }
    super::tell(app);
}
