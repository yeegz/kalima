//! What the system lets Kalima hear, and asking for it.
//!
//! The answer comes back from macOS itself, so nobody waits on a guess: not
//! asked yet, allowed, or refused (which only System Settings can change).

use serde::Serialize;
use specta::Type;

#[derive(Serialize, Type, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Access {
    Allowed,
    /// Refused before: asking again shows nothing.
    Refused,
    NotAsked,
    /// This computer can't do it, or can't say.
    Unknown,
}

/// Longer than this and nobody is at the box.
#[cfg(target_os = "macos")]
const ANSWER: std::time::Duration = std::time::Duration::from_secs(300);

#[cfg(target_os = "macos")]
mod mac {
    use super::{Access, ANSWER};
    use block2::RcBlock;
    use objc2::{class, msg_send, runtime::Bool};
    use objc2_foundation::NSString;
    use std::ffi::{c_char, c_int, c_void};
    use std::sync::{mpsc, OnceLock};

    #[link(name = "AVFoundation", kind = "framework")]
    extern "C" {}

    pub fn microphone() -> Access {
        let audio = NSString::from_str("soun");
        // SAFETY: a class method that takes a media type and returns NSInteger.
        let status: isize =
            unsafe { msg_send![class!(AVCaptureDevice), authorizationStatusForMediaType: &*audio] };
        match status {
            0 => Access::NotAsked,
            3 => Access::Allowed,
            _ => Access::Refused,
        }
    }

    pub fn ask_microphone() -> Access {
        let audio = NSString::from_str("soun");
        let (tx, rx) = mpsc::channel::<()>();
        let answered = RcBlock::new(move |_: Bool| {
            let _ = tx.send(());
        });
        // SAFETY: macOS copies the block and calls it once, on any thread.
        let _: () = unsafe {
            msg_send![
                class!(AVCaptureDevice),
                requestAccessForMediaType: &*audio,
                completionHandler: &*answered
            ]
        };
        let _ = rx.recv_timeout(ANSWER);
        microphone()
    }

    // macOS has no public way to ask about the computer's sound: a recording
    // that isn't allowed is only silent. These two are what its own settings
    // use; where they are missing the answer is `Unknown`, and the recording
    // itself makes macOS ask.
    type Preflight = unsafe extern "C" fn(*const NSString, *const c_void) -> c_int;
    type Request = unsafe extern "C" fn(*const NSString, *const c_void, *const c_void);

    extern "C" {
        fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    fn tcc() -> Option<(Preflight, Request)> {
        static FOUND: OnceLock<Option<(Preflight, Request)>> = OnceLock::new();
        *FOUND.get_or_init(|| {
            const LAZY: c_int = 1;
            // SAFETY: a system library that stays loaded, and both names are
            // only used with the types they have there.
            unsafe {
                let lib = dlopen(
                    c"/System/Library/PrivateFrameworks/TCC.framework/TCC".as_ptr(),
                    LAZY,
                );
                if lib.is_null() {
                    return None;
                }
                let preflight = dlsym(lib, c"TCCAccessPreflight".as_ptr());
                let request = dlsym(lib, c"TCCAccessRequest".as_ptr());
                if preflight.is_null() || request.is_null() {
                    return None;
                }
                Some((
                    std::mem::transmute::<*mut c_void, Preflight>(preflight),
                    std::mem::transmute::<*mut c_void, Request>(request),
                ))
            }
        })
    }

    const COMPUTER_SOUND: &str = "kTCCServiceAudioCapture";

    fn recordable() -> bool {
        let os = crate::system_audio_test::os_version();
        crate::system_audio_test::system_audio_supported(os.as_deref())
    }

    pub fn computer_sound() -> Access {
        let Some((preflight, _)) = tcc().filter(|_| recordable()) else {
            return Access::Unknown;
        };
        let service = NSString::from_str(COMPUTER_SOUND);
        // SAFETY: NSString is a CFString; no options.
        match unsafe { preflight(&*service, std::ptr::null()) } {
            0 => Access::Allowed,
            1 => Access::Refused,
            _ => Access::NotAsked,
        }
    }

    pub fn ask_computer_sound() -> Access {
        let Some((_, request)) = tcc().filter(|_| recordable()) else {
            return Access::Unknown;
        };
        let service = NSString::from_str(COMPUTER_SOUND);
        let (tx, rx) = mpsc::channel::<bool>();
        let answered = RcBlock::new(move |allowed: Bool| {
            let _ = tx.send(allowed.as_bool());
        });
        // SAFETY: as above; the block is copied and called once.
        unsafe {
            request(
                &*service,
                std::ptr::null(),
                RcBlock::as_ptr(&answered).cast(),
            )
        };
        match rx.recv_timeout(ANSWER) {
            Ok(true) => Access::Allowed,
            Ok(false) => Access::Refused,
            Err(_) => computer_sound(),
        }
    }
}

/// Whether Kalima may record the sound the computer plays: the other side of
/// an online meeting. Only macOS has a say in it.
pub fn computer_sound() -> Access {
    #[cfg(target_os = "macos")]
    return mac::computer_sound();
    #[cfg(not(target_os = "macos"))]
    Access::Unknown
}

/// Asks, and waits for the answer. Not on the main thread.
pub fn ask_computer_sound() -> Access {
    #[cfg(target_os = "macos")]
    return mac::ask_computer_sound();
    #[cfg(not(target_os = "macos"))]
    Access::Unknown
}

#[tauri::command]
#[specta::specta]
pub fn microphone_access() -> Access {
    #[cfg(target_os = "macos")]
    return mac::microphone();
    #[cfg(not(target_os = "macos"))]
    Access::Unknown
}

/// Shows macOS's own box and answers with what they chose.
#[tauri::command]
#[specta::specta]
pub async fn ask_microphone_access() -> Access {
    #[cfg(target_os = "macos")]
    return tauri::async_runtime::spawn_blocking(mac::ask_microphone)
        .await
        .unwrap_or(Access::Unknown);
    #[cfg(not(target_os = "macos"))]
    Access::Unknown
}

#[tauri::command]
#[specta::specta]
pub fn computer_sound_access() -> Access {
    computer_sound()
}

#[tauri::command]
#[specta::specta]
pub async fn ask_computer_sound_access() -> Access {
    tauri::async_runtime::spawn_blocking(ask_computer_sound)
        .await
        .unwrap_or(Access::Unknown)
}

/// The page of the system's settings where the computer's sound is allowed.
#[tauri::command]
#[specta::specta]
pub fn open_computer_sound_settings() -> Result<(), String> {
    #[cfg(target_os = "macos")]
    std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture")
        .status()
        .map_err(|e| format!("Failed to open the computer sound settings: {e}"))?;
    Ok(())
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    /// macOS answers at once and never puts up a box for only looking.
    #[test]
    fn looking_never_asks() {
        let since = std::time::Instant::now();
        for _ in 0..5 {
            let _ = microphone_access();
            let _ = computer_sound();
        }
        assert!(since.elapsed() < std::time::Duration::from_secs(5));
        // The answer is one macOS gives, so the private calls are still there.
        let os = crate::system_audio_test::os_version();
        if crate::system_audio_test::system_audio_supported(os.as_deref()) {
            assert_ne!(computer_sound(), Access::Unknown);
        }
    }
}
