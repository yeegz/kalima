//! Whether macOS lets Kalima act in other apps: hear its shortcut there and
//! paste there.
//!
//! Until macOS 27.2 this is one yes or no. From 27.3 it sits under System &
//! App Protection Override, where the user allows every app or only the ones
//! they choose. With chosen apps:
//! - `AXIsProcessTrusted()` still says yes, so it can't be trusted alone;
//! - an event tap hears no keys, so handy-keys shortcuts (fn) are dead, while
//!   the system's own hotkeys work (`shortcut::basic`);
//! - keys posted at the HID level (enigo) are dropped without a word, while
//!   keys posted to the session reach the chosen apps (`input::session`).
//!
//! Everything that behaves differently because of this asks here, and only
//! where [`can_choose_apps`] is true: earlier macOS, Windows and Linux work as
//! they always did.

use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::HashMap;
use tauri::AppHandle;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum InputAccess {
    /// Every app. Always so on Windows and Linux.
    Full,
    /// Only the apps the user chose (macOS 27.3 and later).
    Chosen,
    None,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct InputAccessState {
    pub access: InputAccess,
    /// macOS 27.3 and later: no box asks for it, the user adds Kalima in
    /// System Settings and may allow only some apps.
    pub can_choose_apps: bool,
    /// Shortcuts whose own keys (fn, a lone modifier) can't work with this
    /// access, and the keys that do their job until they can.
    pub stand_ins: HashMap<String, String>,
}

/// What the system says, as it said it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Answers {
    can_choose_apps: bool,
    /// `AXIsProcessTrusted`: from 27.3 also yes with only some apps.
    trusted: bool,
    /// Whether every app is allowed. `None` when this Mac can't be asked.
    all_apps: Option<bool>,
    /// `CGPreflightPostEventAccess`: no with only some apps.
    can_post: bool,
}

fn classify(a: Answers) -> InputAccess {
    if !a.trusted {
        return InputAccess::None;
    }
    // One yes or no before 27.3; after it, only a clear yes for every app is
    // full access. Without that answer, posting keys is the next best witness.
    if !a.can_choose_apps || a.all_apps.unwrap_or(a.can_post) {
        InputAccess::Full
    } else {
        InputAccess::Chosen
    }
}

/// How words get into the app in front.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteWay {
    /// The usual keystrokes.
    Keys,
    /// Keys to the session, which reach the apps the user chose. macOS doesn't
    /// say when it drops them, so what arrived has to be checked.
    ChosenApp,
    /// Nothing sent would arrive: leave the words on the clipboard.
    Copy,
}

fn way(can_choose_apps: bool, access: InputAccess, front: impl FnOnce() -> bool) -> PasteWay {
    match access {
        _ if !can_choose_apps => PasteWay::Keys,
        InputAccess::Full => PasteWay::Keys,
        InputAccess::Chosen if front() => PasteWay::ChosenApp,
        InputAccess::Chosen | InputAccess::None => PasteWay::Copy,
    }
}

/// macOS 27.3 and later, where access can be for some apps only.
pub fn can_choose_apps() -> bool {
    imp::can_choose_apps()
}

/// Asked anew each time: it can change at any moment.
pub fn current() -> InputAccess {
    classify(imp::answers())
}

/// Whether an event tap hears nothing, so only the system's hotkeys work.
#[cfg(target_os = "macos")]
pub fn limits_shortcuts() -> bool {
    can_choose_apps() && current() != InputAccess::Full
}

pub fn way_to_paste() -> PasteWay {
    if !can_choose_apps() {
        return PasteWay::Keys;
    }
    way(true, current(), imp::front_app_allowed)
}

/// Whether other keys stand in for fn: without every app, and for as long as
/// handy-keys hasn't taken over after it was allowed.
fn needs_stand_ins(can_choose_apps: bool, access: InputAccess, basic: bool) -> bool {
    can_choose_apps && (access != InputAccess::Full || basic)
}

fn basic_shortcuts() -> bool {
    #[cfg(target_os = "macos")]
    return crate::shortcut::in_basic_mode();
    #[cfg(not(target_os = "macos"))]
    false
}

fn state(app: &AppHandle) -> InputAccessState {
    let can_choose_apps = can_choose_apps();
    let access = current();
    let stand_ins = if needs_stand_ins(can_choose_apps, access, basic_shortcuts()) {
        crate::shortcut::stand_ins(app)
    } else {
        HashMap::new()
    };
    InputAccessState {
        access,
        can_choose_apps,
        stand_ins,
    }
}

#[tauri::command]
#[specta::specta]
pub fn get_input_access(app: AppHandle) -> InputAccessState {
    state(&app)
}

/// Puts Kalima on the list the user picks from in System Settings. macOS 27.3
/// shows no box for this; before it, the box has its own way.
#[cfg(target_os = "macos")]
pub fn ask_to_be_listed() {
    if can_choose_apps() && current() == InputAccess::None {
        imp::ask_to_be_listed();
    }
}

/// Follows access while Kalima runs (macOS 27.3 and later), so allowing it, or
/// taking it back, needs no restart. Safe to call again.
pub fn follow(app: &AppHandle) {
    imp::follow(app)
}

/// Whether handy-keys can hear keys, for the thread that owns its listener.
#[cfg(target_os = "macos")]
pub fn tap_allowed() -> bool {
    if can_choose_apps() {
        current() == InputAccess::Full
    } else {
        handy_keys::check_accessibility()
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::{classify, Answers, InputAccess};
    use log::info;
    use objc2::rc::Retained;
    use objc2_app_kit::NSWorkspace;
    use objc2_foundation::{NSOperatingSystemVersion, NSProcessInfo, NSString};
    use std::ffi::{c_char, c_void, CStr};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Mutex, OnceLock, PoisonError};
    use std::time::Duration;
    use tauri::{AppHandle, Emitter};

    type CfRef = *const c_void;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> u8;
        fn AXIsProcessTrustedWithOptions(options: CfRef) -> u8;
        static kAXTrustedCheckOptionPrompt: CfRef;
        fn CGPreflightPostEventAccess() -> bool;
        fn CGRequestPostEventAccess() -> bool;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFDictionaryCreate(
            allocator: CfRef,
            keys: *const CfRef,
            values: *const CfRef,
            count: isize,
            key_callbacks: CfRef,
            value_callbacks: CfRef,
        ) -> CfRef;
        fn CFRelease(value: CfRef);
        static kCFTypeDictionaryKeyCallBacks: c_void;
        static kCFTypeDictionaryValueCallBacks: c_void;
        static kCFBooleanTrue: CfRef;
    }

    extern "C" {
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    }
    /// Every image this process has loaded.
    const RTLD_DEFAULT: *mut c_void = -2isize as *mut c_void;

    const LOOK_EVERY: Duration = Duration::from_secs(2);

    fn trusted_with(key: CfRef, value: CfRef) -> bool {
        // SAFETY: both are live CF objects for the call; the dictionary is
        // released once, after its only use.
        unsafe {
            let options = CFDictionaryCreate(
                std::ptr::null(),
                &key,
                &value,
                1,
                std::ptr::addr_of!(kCFTypeDictionaryKeyCallBacks),
                std::ptr::addr_of!(kCFTypeDictionaryValueCallBacks),
            );
            if options.is_null() {
                return false;
            }
            let trusted = AXIsProcessTrustedWithOptions(options) != 0;
            CFRelease(options);
            trusted
        }
    }

    /// `kAXTrustedCheckOptionTargetBundleIdentifier` and
    /// `kAXTrustedCheckTargetAllApplications`, both new in 27.3 (AXUIElement.h).
    /// Looked up, so Kalima still starts on a Mac without them.
    fn target_option() -> Option<(CfRef, CfRef)> {
        fn constant(name: &CStr) -> Option<usize> {
            // SAFETY: the symbol, where there is one, is a global CFStringRef.
            unsafe {
                let symbol = dlsym(RTLD_DEFAULT, name.as_ptr()) as *const CfRef;
                (!symbol.is_null())
                    .then(|| *symbol as usize)
                    .filter(|value| *value != 0)
            }
        }
        static OPTION: OnceLock<Option<(usize, usize)>> = OnceLock::new();
        OPTION
            .get_or_init(|| {
                Some((
                    constant(c"kAXTrustedCheckOptionTargetBundleIdentifier")?,
                    constant(c"kAXTrustedCheckTargetAllApplications")?,
                ))
            })
            .map(|(key, all)| (key as CfRef, all as CfRef))
    }

    pub fn can_choose_apps() -> bool {
        static NEW: OnceLock<bool> = OnceLock::new();
        *NEW.get_or_init(|| {
            NSProcessInfo::processInfo().isOperatingSystemAtLeastVersion(NSOperatingSystemVersion {
                majorVersion: 27,
                minorVersion: 3,
                patchVersion: 0,
            })
        })
    }

    pub fn answers() -> Answers {
        // SAFETY: takes nothing and only reads this process's own access.
        let trusted = unsafe { AXIsProcessTrusted() } != 0;
        let ask_more = trusted && can_choose_apps();
        Answers {
            can_choose_apps: can_choose_apps(),
            trusted,
            all_apps: ask_more
                .then(target_option)
                .flatten()
                .map(|(key, all)| trusted_with(key, all)),
            // SAFETY: as above.
            can_post: ask_more && unsafe { CGPreflightPostEventAccess() },
        }
    }

    /// Whether the user allowed the app in front. No when it can't be told.
    pub fn front_app_allowed() -> bool {
        let Some((key, _)) = target_option() else {
            return false;
        };
        let Some(id) = NSWorkspace::sharedWorkspace()
            .frontmostApplication()
            .and_then(|app| app.bundleIdentifier())
        else {
            return false;
        };
        // An NSString is a CFString.
        trusted_with(key, Retained::as_ptr(&id) as *const NSString as CfRef)
    }

    pub fn ask_to_be_listed() {
        // What puts an app under Recently Requested in the list's + menu.
        // SAFETY: framework constants; the request takes nothing.
        unsafe {
            trusted_with(kAXTrustedCheckOptionPrompt, kCFBooleanTrue);
            CGRequestPostEventAccess();
        }
        info!("Asked to be listed under System & App Protection Override");
    }

    /// Brings shortcuts and typing in line with what is allowed now. Never on
    /// the main thread: registering a hotkey waits for it.
    fn catch_up(app: &AppHandle) {
        /// The access, and whether other keys stand in: each can change alone.
        static LAST: Mutex<Option<(InputAccess, bool)>> = Mutex::new(None);
        let said = answers();
        let access = classify(said);
        let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
        crate::shortcut::follow_access(app, access == InputAccess::Full);
        let now = (access, super::basic_shortcuts());
        if *last == Some(now) {
            return;
        }
        *last = Some(now);
        info!("Control of other apps: {access:?} ({said:?})");
        if access != InputAccess::None {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                let _ = crate::commands::initialize_enigo(handle);
            });
        }
        if let Err(e) = app.emit("input-access-changed", super::state(app)) {
            log::warn!("Failed to emit input-access-changed: {e}");
        }
    }

    pub fn follow(app: &AppHandle) {
        if !can_choose_apps() {
            return;
        }
        static STARTED: AtomicBool = AtomicBool::new(false);
        let first = !STARTED.swap(true, Ordering::SeqCst);
        let app = app.clone();
        std::thread::spawn(move || loop {
            catch_up(&app);
            if !first {
                break;
            }
            std::thread::sleep(LOOK_EVERY);
        });
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::Answers;
    use tauri::AppHandle;

    pub fn can_choose_apps() -> bool {
        false
    }
    pub fn answers() -> Answers {
        Answers {
            can_choose_apps: false,
            trusted: true,
            all_apps: None,
            can_post: true,
        }
    }
    pub fn front_app_allowed() -> bool {
        true
    }
    pub fn follow(_app: &AppHandle) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    /// macOS 27.3 answering for an app the user added.
    fn new_mac(trusted: bool, all_apps: Option<bool>, can_post: bool) -> InputAccess {
        classify(Answers {
            can_choose_apps: true,
            trusted,
            all_apps,
            can_post,
        })
    }

    #[test]
    fn a_yes_with_chosen_apps_is_not_full_access() {
        assert_eq!(new_mac(true, Some(false), false), InputAccess::Chosen);
        assert_eq!(new_mac(true, Some(true), true), InputAccess::Full);
        assert_eq!(new_mac(false, Some(false), false), InputAccess::None);
    }

    #[test]
    fn without_an_answer_for_every_app_posting_keys_decides() {
        assert_eq!(new_mac(true, None, false), InputAccess::Chosen);
        assert_eq!(new_mac(true, None, true), InputAccess::Full);
    }

    #[test]
    fn before_27_3_the_old_yes_or_no_stands() {
        for (trusted, access) in [(true, InputAccess::Full), (false, InputAccess::None)] {
            let old = Answers {
                can_choose_apps: false,
                trusted,
                all_apps: None,
                can_post: false,
            };
            assert_eq!(classify(old), access);
            // And a paste is sent the way it always was.
            let never = || -> bool { panic!("nothing to ask on this macOS") };
            assert_eq!(way(false, access, never), PasteWay::Keys);
        }
    }

    #[test]
    fn keys_are_only_sent_where_they_can_arrive() {
        let never = || -> bool { panic!("no need to ask about the app in front") };
        assert_eq!(way(true, InputAccess::Full, never), PasteWay::Keys);
        assert_eq!(way(true, InputAccess::None, never), PasteWay::Copy);
        assert_eq!(way(true, InputAccess::Chosen, || true), PasteWay::ChosenApp);
        assert_eq!(way(true, InputAccess::Chosen, || false), PasteWay::Copy);
    }

    #[test]
    fn other_keys_are_shown_for_as_long_as_they_are_the_ones_that_work() {
        assert!(needs_stand_ins(true, InputAccess::None, true));
        assert!(needs_stand_ins(true, InputAccess::Chosen, true));
        // Allowed, but handy-keys hasn't started: fn does nothing yet.
        assert!(needs_stand_ins(true, InputAccess::Full, true));
        assert!(!needs_stand_ins(true, InputAccess::Full, false));
        assert!(!needs_stand_ins(false, InputAccess::None, false));
    }

    /// The real calls, whatever this machine answers: they must not crash
    /// where the 27.3 constants are missing.
    #[test]
    fn the_system_can_be_asked_on_any_version() {
        let access = current();
        if !can_choose_apps() {
            assert_ne!(access, InputAccess::Chosen);
            assert_eq!(way_to_paste(), PasteWay::Keys);
            #[cfg(target_os = "macos")]
            assert!(!limits_shortcuts());
        }
        let _ = imp::front_app_allowed();
    }
}
