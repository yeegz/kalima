//! The app the words will land in: the frontmost app when a take starts, shown
//! as the pill's destination chip (name and a small icon).

use serde::Serialize;
use specta::Type;

#[derive(Clone, Debug, Serialize, Type)]
pub struct Destination {
    pub name: String,
    /// A 64 px PNG of the app's icon, when one could be drawn.
    pub icon_png: Option<Vec<u8>>,
}

#[cfg(target_os = "macos")]
mod imp {
    use super::Destination;
    use objc2::AllocAnyThread;
    use objc2_app_kit::{
        NSBitmapImageFileType, NSBitmapImageRep, NSCompositingOperation, NSDeviceRGBColorSpace,
        NSGraphicsContext, NSImage, NSWorkspace,
    };
    use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize};
    use std::collections::HashMap;
    use std::sync::Mutex;

    const ICON_PX: isize = 64;

    /// Icons by bundle id: drawing one costs a few ms, and the same few apps
    /// come up again and again.
    static ICONS: Mutex<Option<HashMap<String, Option<Vec<u8>>>>> = Mutex::new(None);

    pub(crate) fn png(image: &NSImage) -> Option<Vec<u8>> {
        // SAFETY: a fresh RGBA bitmap with no external planes (null), drawn into
        // through its own graphics context, which is saved and restored around
        // the draw so no other drawing sees it.
        unsafe {
            let rep = NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                ICON_PX,
                ICON_PX,
                8,
                4,
                true,
                false,
                NSDeviceRGBColorSpace,
                0,
                0,
            )?;
            let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
            NSGraphicsContext::saveGraphicsState_class();
            NSGraphicsContext::setCurrentContext(Some(&context));
            let side = ICON_PX as f64;
            image.drawInRect_fromRect_operation_fraction(
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(side, side)),
                NSRect::ZERO,
                NSCompositingOperation::SourceOver,
                1.0,
            );
            context.flushGraphics();
            NSGraphicsContext::restoreGraphicsState_class();
            let data = rep.representationUsingType_properties(
                NSBitmapImageFileType::PNG,
                &NSDictionary::new(),
            )?;
            Some(data.to_vec())
        }
    }

    pub fn frontmost() -> Option<Destination> {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        let name = app.localizedName()?.to_string();
        let key = app
            .bundleIdentifier()
            .map(|id| id.to_string())
            .unwrap_or_else(|| name.clone());
        let mut cache = ICONS.lock().ok()?;
        let icons = cache.get_or_insert_with(HashMap::new);
        let icon_png = icons
            .entry(key)
            .or_insert_with(|| app.icon().and_then(|image| png(&image)))
            .clone();
        Some(Destination { name, icon_png })
    }
}

#[cfg(target_os = "macos")]
pub use imp::frontmost;
#[cfg(target_os = "macos")]
pub(crate) use imp::png;

#[cfg(target_os = "windows")]
pub fn frontmost() -> Option<Destination> {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW,
    };
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.0.is_null() {
        return None;
    }
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 || len > 512 {
        return None;
    }
    let mut buf = vec![0u16; (len as usize) + 1];
    let written = unsafe { GetWindowTextW(hwnd, &mut buf) };
    if written <= 0 {
        return None;
    }
    let full = String::from_utf16_lossy(&buf[..written as usize]);
    let name = full
        .rsplit(" - ")
        .next()
        .unwrap_or(&full)
        .trim()
        .to_string();
    (!name.is_empty()).then_some(Destination {
        name,
        icon_png: None,
    })
}

#[cfg(target_os = "linux")]
pub fn frontmost() -> Option<Destination> {
    let title = imp_pid::active_window_name()?;
    let name = title
        .rsplit(" - ")
        .next()
        .unwrap_or(&title)
        .trim()
        .to_string();
    (!name.is_empty()).then_some(Destination {
        name,
        icon_png: None,
    })
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub fn frontmost() -> Option<Destination> {
    None
}

/// Where this take's words go: the website when it's in a browser tab (its
/// everyday name and its own icon), else the app in front. A site's icon
/// that isn't kept yet is fetched, and the chip updates when it lands.
pub fn destination(app: &tauri::AppHandle) -> Option<Destination> {
    let base = frontmost();
    let Some(host) = crate::kalima_styles::current_take()
        .and_then(|take| take.app)
        .and_then(|a| a.site)
    else {
        return base;
    };
    let name = crate::kalima_styles::site_label(&host);
    let icon = crate::favicon::cached(app, &host);
    if icon.is_none() {
        let handle = app.clone();
        let (for_host, for_name) = (host.clone(), name.clone());
        crate::favicon::fetch(app, &host, move |png| {
            use tauri::Emitter;
            let still_here = crate::kalima_styles::current_take()
                .and_then(|take| take.app)
                .and_then(|a| a.site)
                .is_some_and(|site| site == for_host);
            if still_here {
                let _ = handle.emit_to(
                    "recording_overlay",
                    "overlay-destination",
                    Some(Destination {
                        name: for_name,
                        icon_png: Some(png),
                    }),
                );
            }
        });
    }
    Some(Destination {
        name,
        icon_png: icon.or_else(|| base.and_then(|b| b.icon_png)),
    })
}

/// The app that was in front when the take started, for "Paste where I
/// started": if the user switched apps while Kalima worked, that app comes
/// back to the front before the paste.
static START_PID: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

pub(crate) use imp_pid::frontmost_pid;

/// Notes the frontmost app as the one this take started in.
pub fn remember_start() {
    #[cfg(target_os = "windows")]
    imp_pid::remember_window();
    START_PID.store(
        imp_pid::frontmost_pid().unwrap_or(0),
        std::sync::atomic::Ordering::SeqCst,
    );
}

/// Brings the app the take started in back to the front, if another app has
/// taken its place. Returns whether it switched apps.
pub fn return_to_start() -> bool {
    let pid = START_PID.load(std::sync::atomic::Ordering::SeqCst);
    if pid <= 0 || imp_pid::frontmost_pid() == Some(pid) {
        return false;
    }
    imp_pid::activate(pid)
}

/// Returns true only when the current foreground application can be verified
/// to match the application where the take started. Used by Voice Edit so
/// transformed text is never silently pasted into an unrelated window.
pub fn matches_start() -> bool {
    let pid = START_PID.load(std::sync::atomic::Ordering::SeqCst);
    pid > 0 && imp_pid::frontmost_pid() == Some(pid)
}

#[cfg(target_os = "macos")]
mod imp_pid {
    use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication, NSWorkspace};
    use std::ffi::c_void;

    pub fn frontmost_pid() -> Option<i32> {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        Some(app.processIdentifier())
    }

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXUIElementCreateApplication(pid: i32) -> *const c_void;
        fn AXUIElementSetAttributeValue(
            element: *const c_void,
            attribute: *const c_void,
            value: *const c_void,
        ) -> i32;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        static kCFBooleanTrue: *const c_void;
        fn CFStringCreateWithCString(
            alloc: *const c_void,
            c_str: *const std::os::raw::c_char,
            encoding: u32,
        ) -> *const c_void;
        fn CFRelease(cf: *const c_void);
    }

    pub fn activate(pid: i32) -> bool {
        // Through Accessibility first: Kalima has that permission (it pastes
        // with it), and since macOS 14 a background app's plain activation
        // request can be turned down.
        let ax_ok = unsafe {
            let element = AXUIElementCreateApplication(pid);
            if element.is_null() {
                false
            } else {
                let name = CFStringCreateWithCString(
                    std::ptr::null(),
                    c"AXFrontmost".as_ptr(),
                    0x0800_0100,
                );
                let err = AXUIElementSetAttributeValue(element, name, kCFBooleanTrue);
                CFRelease(name);
                CFRelease(element);
                err == 0
            }
        };
        if !ax_ok {
            let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid)
            else {
                return false;
            };
            #[allow(deprecated)]
            if !app.activateWithOptions(NSApplicationActivationOptions::empty()) {
                return false;
            }
        }
        // Give the app a moment to take keyboard focus before the paste.
        std::thread::sleep(std::time::Duration::from_millis(150));
        true
    }
}

#[cfg(target_os = "windows")]
mod imp_pid {
    use std::sync::atomic::{AtomicIsize, Ordering};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId, IsWindow, SetForegroundWindow,
    };

    /// The window the take started in. Only set as a take starts: asking which
    /// app is in front must not change where "Paste where I started" goes.
    static START_HWND: AtomicIsize = AtomicIsize::new(0);

    pub fn remember_window() {
        let hwnd = unsafe { GetForegroundWindow() };
        START_HWND.store(hwnd.0 as isize, Ordering::SeqCst);
    }

    pub fn frontmost_pid() -> Option<i32> {
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid as *mut u32)) };
        if pid == 0 {
            return None;
        }
        Some(pid as i32)
    }

    pub fn activate(_pid: i32) -> bool {
        let raw = START_HWND.load(Ordering::SeqCst);
        if raw == 0 {
            return false;
        }
        let hwnd = HWND(raw as *mut std::ffi::c_void);
        if unsafe { !IsWindow(Some(hwnd)).as_bool() } {
            return false;
        }
        let ok = unsafe { SetForegroundWindow(hwnd).as_bool() };
        if ok {
            std::thread::sleep(std::time::Duration::from_millis(120));
        }
        ok
    }
}

#[cfg(target_os = "linux")]
mod imp_pid {
    use std::process::Command;

    fn active_window_id() -> Option<String> {
        if std::env::var_os("DISPLAY").is_none() {
            return None;
        }
        let out = Command::new("xprop")
            .args(["-root", "_NET_ACTIVE_WINDOW"])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let line = String::from_utf8_lossy(&out.stdout);
        let wid = line.split_whitespace().last()?.trim();
        (wid.starts_with("0x") && wid != "0x0").then(|| wid.to_string())
    }

    pub fn active_window_name() -> Option<String> {
        let wid = active_window_id()?;
        let out = Command::new("xprop")
            .args(["-id", &wid, "_NET_WM_NAME"])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let line = String::from_utf8_lossy(&out.stdout);
        let name = line
            .split_once('=')?
            .1
            .trim()
            .trim_matches('"')
            .trim()
            .to_string();
        (!name.is_empty()).then_some(name)
    }

    pub fn frontmost_pid() -> Option<i32> {
        let wid = active_window_id()?;
        let out = Command::new("xprop")
            .args(["-id", &wid, "_NET_WM_PID"])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let line = String::from_utf8_lossy(&out.stdout);
        line.split_once('=')?.1.trim().parse::<i32>().ok()
    }

    pub fn activate(_pid: i32) -> bool {
        // Respect Linux compositor focus-stealing prevention; never force-raise
        // unrelated windows without compositor authorization.
        false
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
mod imp_pid {
    pub fn frontmost_pid() -> Option<i32> {
        None
    }
    pub fn activate(_pid: i32) -> bool {
        false
    }
}
