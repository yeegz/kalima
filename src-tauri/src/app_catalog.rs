//! Mac apps for Styles: the app a take starts in, the apps that are open, an
//! app picked in Finder, and app icons as PNG.

use crate::kalima_styles::{category_for_app, StyleCategory};
use serde::Serialize;
use specta::Type;

/// An app the user can give its own style.
#[derive(Serialize, Debug, Clone, PartialEq, Eq, Type)]
pub struct AppChoice {
    pub bundle_id: String,
    pub name: String,
    /// The kind of app it is, which decides its style until it gets its own.
    pub category: StyleCategory,
}

impl AppChoice {
    pub fn new(bundle_id: String, name: String) -> Self {
        let category = category_for_app(&bundle_id, &name);
        Self {
            bundle_id,
            name,
            category,
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::AppChoice;
    use crate::kalima_styles::TakeApp;
    use objc2_app_kit::{NSApplicationActivationPolicy, NSWorkspace};
    use objc2_foundation::{NSBundle, NSFileManager, NSString};
    use std::collections::HashMap;
    use std::sync::Mutex;

    /// Icons by bundle id; each costs a few ms to draw.
    static ICONS: Mutex<Option<HashMap<String, Option<Vec<u8>>>>> = Mutex::new(None);

    pub fn frontmost_app() -> Option<TakeApp> {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        let name = app
            .localizedName()
            .map(|n| n.to_string())
            .unwrap_or_default();
        let bundle_id = app.bundleIdentifier().map(|id| id.to_string())?;
        // In a browser, the website decides: its address, else its title.
        let site = if crate::kalima_styles::is_browser(&bundle_id) {
            let (url, title) = page::url_and_title(app.processIdentifier());
            crate::kalima_styles::site_for(url.as_deref(), title.as_deref())
        } else {
            None
        };
        Some(TakeApp {
            bundle_id,
            name,
            site,
        })
    }

    /// The page in a browser's focused window, through the Accessibility API
    /// Kalima already has permission for (it pastes with it).
    mod page {
        use objc2::rc::Retained;
        use objc2_foundation::{NSString, NSURL};
        use std::ffi::c_void;
        use std::ptr;

        type CFTypeRef = *const c_void;

        /// Browser processes already asked for their page tree: they keep
        /// building it, so later takes don't wait for it.
        static ASKED: std::sync::Mutex<Vec<i32>> = std::sync::Mutex::new(Vec::new());
        /// The last address read, by process and window title: a page that
        /// doesn't answer this time is very likely still the same page.
        static LAST_PAGE: std::sync::Mutex<Option<(i32, String, String)>> =
            std::sync::Mutex::new(None);

        #[link(name = "ApplicationServices", kind = "framework")]
        extern "C" {
            fn AXUIElementCreateApplication(pid: i32) -> CFTypeRef;
            fn AXUIElementCopyAttributeValue(
                element: CFTypeRef,
                attribute: CFTypeRef,
                value: *mut CFTypeRef,
            ) -> i32;
            fn AXUIElementSetMessagingTimeout(element: CFTypeRef, seconds: f32) -> i32;
            fn AXUIElementSetAttributeValue(
                element: CFTypeRef,
                attribute: CFTypeRef,
                value: CFTypeRef,
            ) -> i32;
        }
        #[link(name = "CoreFoundation", kind = "framework")]
        extern "C" {
            static kCFBooleanTrue: CFTypeRef;
            fn CFRelease(cf: CFTypeRef);
            fn CFGetTypeID(cf: CFTypeRef) -> usize;
            fn CFStringGetTypeID() -> usize;
            fn CFURLGetTypeID() -> usize;
        }

        /// Owns one CF reference.
        struct Cf(CFTypeRef);
        impl Drop for Cf {
            fn drop(&mut self) {
                if !self.0.is_null() {
                    unsafe { CFRelease(self.0) }
                }
            }
        }

        fn attr(element: CFTypeRef, name: &str) -> Option<Cf> {
            let key = NSString::from_str(name);
            let mut out: CFTypeRef = ptr::null();
            let err = unsafe {
                AXUIElementCopyAttributeValue(
                    element,
                    Retained::as_ptr(&key) as CFTypeRef,
                    &mut out,
                )
            };
            (err == 0 && !out.is_null()).then(|| Cf(out))
        }

        /// A CFString or CFURL value as text (both bridge to Foundation).
        fn text(value: &Cf) -> Option<String> {
            unsafe {
                let kind = CFGetTypeID(value.0);
                if kind == CFStringGetTypeID() {
                    Some((*(value.0 as *const NSString)).to_string())
                } else if kind == CFURLGetTypeID() {
                    (*(value.0 as *const NSURL))
                        .absoluteString()
                        .map(|s| s.to_string())
                } else {
                    None
                }
            }
        }

        pub fn url_and_title(pid: i32) -> (Option<String>, Option<String>) {
            let app = Cf(unsafe { AXUIElementCreateApplication(pid) });
            if app.0.is_null() {
                return (None, None);
            }
            // A busy browser must not hold up the take.
            unsafe { AXUIElementSetMessagingTimeout(app.0, 0.1) };
            let window = attr(app.0, "AXFocusedWindow");
            let title = window
                .as_ref()
                .and_then(|w| attr(w.0, "AXTitle"))
                .and_then(|v| text(&v));
            // The web area around the focused field knows its address.
            let web_url = || {
                let mut element = attr(app.0, "AXFocusedUIElement")?;
                for _ in 0..40 {
                    let role = attr(element.0, "AXRole").and_then(|v| text(&v));
                    if role.as_deref() == Some("AXWebArea") {
                        return attr(element.0, "AXURL").and_then(|v| text(&v));
                    }
                    element = attr(element.0, "AXParent")?;
                }
                None
            };
            let mut url = web_url();
            let first_ask = {
                let mut asked = ASKED.lock().unwrap_or_else(|e| e.into_inner());
                let first = !asked.contains(&pid);
                if first {
                    asked.push(pid);
                    // Process ids are reused; a long list is mostly gone.
                    if asked.len() > 64 {
                        asked.remove(0);
                    }
                }
                first
            };
            if url.is_none() && first_ask {
                // Chromium browsers and Electron apps build their page tree
                // only for assistive apps that ask: ask once per process, then
                // read again while it builds.
                let key = NSString::from_str("AXManualAccessibility");
                let set = unsafe {
                    AXUIElementSetAttributeValue(
                        app.0,
                        Retained::as_ptr(&key) as CFTypeRef,
                        kCFBooleanTrue,
                    )
                };
                if set == 0 {
                    for _ in 0..3 {
                        std::thread::sleep(std::time::Duration::from_millis(30));
                        url = web_url();
                        if url.is_some() {
                            break;
                        }
                    }
                }
            }
            // Safari also gives the window's document address.
            let url = url.or_else(|| {
                window
                    .as_ref()
                    .and_then(|w| attr(w.0, "AXDocument"))
                    .and_then(|v| text(&v))
            });
            let mut last = LAST_PAGE.lock().unwrap_or_else(|e| e.into_inner());
            let url = match (url, title.as_ref()) {
                (Some(url), Some(title)) => {
                    *last = Some((pid, title.clone(), url.clone()));
                    Some(url)
                }
                (None, Some(title)) => last
                    .as_ref()
                    .filter(|(p, t, _)| *p == pid && t == title)
                    .map(|(_, _, url)| url.clone()),
                (url, None) => url,
            };
            (url, title)
        }
    }

    pub fn running_apps() -> Vec<AppChoice> {
        let own = NSBundle::mainBundle()
            .bundleIdentifier()
            .map(|id| id.to_string());
        let mut apps: Vec<AppChoice> = NSWorkspace::sharedWorkspace()
            .runningApplications()
            .iter()
            .filter(|app| app.activationPolicy() == NSApplicationActivationPolicy::Regular)
            .filter_map(|app| {
                let bundle_id = app.bundleIdentifier()?.to_string();
                let name = app.localizedName()?.to_string();
                Some(AppChoice::new(bundle_id, name))
            })
            .filter(|app| Some(&app.bundle_id) != own.as_ref())
            .collect();
        apps.sort_by_key(|a| a.name.to_lowercase());
        apps.dedup_by(|a, b| a.bundle_id == b.bundle_id);
        apps
    }

    pub fn app_at_path(path: &str) -> Option<AppChoice> {
        let path = NSString::from_str(path);
        let bundle_id = NSBundle::bundleWithPath(&path)?
            .bundleIdentifier()?
            .to_string();
        let name = NSFileManager::defaultManager()
            .displayNameAtPath(&path)
            .to_string();
        let name = name.strip_suffix(".app").unwrap_or(&name).to_string();
        Some(AppChoice::new(bundle_id, name))
    }

    pub fn app_icon_png(bundle_id: &str) -> Option<Vec<u8>> {
        let mut cache = ICONS.lock().ok()?;
        let icons = cache.get_or_insert_with(HashMap::new);
        icons
            .entry(bundle_id.to_string())
            .or_insert_with(|| {
                let workspace = NSWorkspace::sharedWorkspace();
                let url = workspace
                    .URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id))?;
                let path = url.path()?;
                crate::frontmost::png(&workspace.iconForFile(&path))
            })
            .clone()
    }
}

#[cfg(target_os = "macos")]
pub use imp::{app_at_path, app_icon_png, frontmost_app, running_apps};

/// The app in front on Windows: its program file (`slack.exe`) stands in for
/// a bundle id, and a browser's window title names the site.
#[cfg(target_os = "windows")]
pub fn frontmost_app() -> Option<crate::kalima_styles::TakeApp> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, HWND};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId,
    };

    let hwnd: HWND = unsafe { GetForegroundWindow() };
    if hwnd.0.is_null() {
        return None;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid as *mut u32)) };
    if pid == 0 || pid == std::process::id() {
        return None;
    }
    let path = unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(process);
        ok.ok()?;
        String::from_utf16_lossy(&buf[..len as usize])
    };
    let file = std::path::Path::new(&path)
        .file_name()?
        .to_string_lossy()
        .to_lowercase();
    let name = std::path::Path::new(&file)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| file.clone());
    let site = if crate::kalima_styles::is_browser(&file) {
        let mut buf = [0u16; 512];
        let len = unsafe { GetWindowTextW(hwnd, &mut buf) };
        let title = String::from_utf16_lossy(&buf[..len.max(0) as usize]);
        crate::kalima_styles::site_for(None, Some(&title))
    } else {
        None
    };
    Some(crate::kalima_styles::TakeApp {
        bundle_id: file,
        name,
        site,
    })
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn frontmost_app() -> Option<crate::kalima_styles::TakeApp> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn running_apps() -> Vec<AppChoice> {
    Vec::new()
}

#[cfg(not(target_os = "macos"))]
pub fn app_at_path(_path: &str) -> Option<AppChoice> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn app_icon_png(_bundle_id: &str) -> Option<Vec<u8>> {
    None
}
