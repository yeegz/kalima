use enigo::{Enigo, Key, Keyboard, Mouse, Settings};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

#[cfg(target_os = "macos")]
mod macos {
    use super::Key;
    use log::{debug, warn};
    use std::ffi::c_void;

    type TisInputSourceRef = *const c_void;
    type CfDataRef = *const c_void;
    type CfStringRef = *const c_void;

    // kVK_ANSI_V. This is the behavior Handy used before layout-aware
    // resolution and remains the safest fallback if macOS cannot expose the
    // active layout.
    const ANSI_V_KEYCODE: u16 = 9;
    const KEYCODE_COUNT: u16 = 128;
    const UC_KEY_ACTION_DISPLAY: u16 = 3;
    const UC_KEY_TRANSLATE_NO_DEAD_KEYS_MASK: u32 = 1;
    // Carbon's cmdKey is bit 8. UCKeyTranslate expects Carbon modifiers shifted
    // right by 8, so Command is represented by bit 0 here.
    const COMMAND_MODIFIER_STATE: u32 = 1;

    #[link(name = "Carbon", kind = "framework")]
    unsafe extern "C" {
        fn TISCopyCurrentKeyboardLayoutInputSource() -> TisInputSourceRef;
        fn TISGetInputSourceProperty(
            input_source: TisInputSourceRef,
            property_key: CfStringRef,
        ) -> CfDataRef;
        static kTISPropertyUnicodeKeyLayoutData: CfStringRef;
        fn UCKeyTranslate(
            key_layout: *const u8,
            virtual_key_code: u16,
            key_action: u16,
            modifier_key_state: u32,
            keyboard_type: u32,
            key_translate_options: u32,
            dead_key_state: *mut u32,
            max_string_length: usize,
            actual_string_length: *mut usize,
            unicode_string: *mut u16,
        ) -> i32;
        fn LMGetKbdType() -> u8;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFDataGetBytePtr(data: CfDataRef) -> *const u8;
        fn CFRelease(value: *const c_void);
    }

    struct InputSource(TisInputSourceRef);

    impl Drop for InputSource {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: TISCopyCurrentKeyboardLayoutInputSource returned this
                // retained reference, so this balances that ownership.
                unsafe { CFRelease(self.0) };
            }
        }
    }

    fn find_keycode(mut matches: impl FnMut(u16) -> bool) -> Option<u16> {
        (0..KEYCODE_COUNT).find(|&keycode| matches(keycode))
    }

    /// Resolves the physical key that macOS interprets as `v` while Command is
    /// held. Including Command is important: non-Latin layouts commonly map
    /// Cmd shortcuts to their ANSI equivalents, while standard Dvorak does not.
    ///
    /// TIS APIs must run on the main thread; paste reaches this via
    /// `clipboard::with_enigo`, which hops there.
    fn resolve_command_v_keycode() -> Result<u16, String> {
        // SAFETY: This function is called on the macOS main thread. The returned
        // source follows the Create Rule and is released by InputSource::drop.
        let source = InputSource(unsafe { TISCopyCurrentKeyboardLayoutInputSource() });
        if source.0.is_null() {
            return Err("macOS returned no current keyboard layout input source".into());
        }

        // SAFETY: The source remains retained for the duration of the scan and
        // the property constant is provided by Carbon.
        let layout_data =
            unsafe { TISGetInputSourceProperty(source.0, kTISPropertyUnicodeKeyLayoutData) };
        if layout_data.is_null() {
            return Err("current macOS keyboard layout has no Unicode layout data".into());
        }

        // SAFETY: layout_data is a CFData owned by the retained input source and
        // remains valid until source is dropped after the scan.
        let layout = unsafe { CFDataGetBytePtr(layout_data) };
        if layout.is_null() {
            return Err("current macOS keyboard layout data is empty".into());
        }

        // SAFETY: LMGetKbdType has no arguments and returns the current physical
        // keyboard type used by UCKeyTranslate.
        let keyboard_type = unsafe { LMGetKbdType() } as u32;
        let keycode = find_keycode(|keycode| {
            let mut dead_key_state = 0;
            let mut chars = [0_u16; 4];
            let mut length = 0_usize;

            // SAFETY: layout points to valid UCKeyboardLayout bytes while source
            // is retained. All output pointers reference initialized local
            // storage of the declared sizes.
            let status = unsafe {
                UCKeyTranslate(
                    layout,
                    keycode,
                    UC_KEY_ACTION_DISPLAY,
                    COMMAND_MODIFIER_STATE,
                    keyboard_type,
                    UC_KEY_TRANSLATE_NO_DEAD_KEYS_MASK,
                    &mut dead_key_state,
                    chars.len(),
                    &mut length,
                    chars.as_mut_ptr(),
                )
            };

            status == 0 && length == 1 && chars[0] == u16::from(b'v')
        })
        .ok_or_else(|| "could not map Cmd+V in the current macOS keyboard layout".to_string())?;

        Ok(keycode)
    }

    pub(super) fn command_v_key() -> Key {
        Key::Other(u32::from(command_v_keycode()))
    }

    pub(super) fn command_v_keycode() -> u16 {
        match resolve_command_v_keycode() {
            Ok(keycode) => {
                debug!("Resolved Cmd+V for the active macOS layout to keycode {keycode}");
                keycode
            }
            Err(error) => {
                warn!(
                    "Could not resolve Cmd+V for the active macOS layout ({error}); using ANSI V keycode {ANSI_V_KEYCODE}"
                );
                ANSI_V_KEYCODE
            }
        }
    }
}

/// Keys posted to the session instead of the HID level enigo uses: from macOS
/// 27.3 only these reach an app when the user allowed Kalima for some apps
/// (`input_access`). macOS drops them silently for any other app.
#[cfg(target_os = "macos")]
pub mod session {
    use crate::settings::{AutoSubmitKey, PasteMethod};
    use std::ffi::c_void;
    use std::time::Duration;

    type EventRef = *mut c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Point {
        x: f64,
        y: f64,
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSourceCreate(state: i32) -> *mut c_void;
        fn CGEventCreate(source: *const c_void) -> *const c_void;
        fn CGEventGetLocation(event: *const c_void) -> Point;
        fn CGEventCreateKeyboardEvent(source: *mut c_void, key: u16, down: bool) -> EventRef;
        fn CGEventSetFlags(event: EventRef, flags: u64);
        fn CGEventPost(tap: u32, event: EventRef);
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFRelease(value: *const c_void);
    }

    /// kCGEventSourceStateCombinedSessionState and kCGSessionEventTap.
    const COMBINED_SESSION: i32 = 0;
    const SESSION_TAP: u32 = 1;

    const RETURN: u16 = 36;
    /// (key code, flag)
    const COMMAND: (u16, u64) = (55, 0x100000);
    const SHIFT: (u16, u64) = (56, 0x20000);
    const CONTROL: (u16, u64) = (59, 0x40000);

    /// Each key of a chord in order: code, down, the modifiers held then.
    pub(super) fn chord(modifiers: &[(u16, u64)], key: u16) -> Vec<(u16, bool, u64)> {
        let mut events = Vec::new();
        let mut held = 0;
        for (code, flag) in modifiers {
            held |= flag;
            events.push((*code, true, held));
        }
        events.push((key, true, held));
        events.push((key, false, held));
        for (code, flag) in modifiers.iter().rev() {
            held &= !flag;
            events.push((*code, false, held));
        }
        events
    }

    fn send(modifiers: &[(u16, u64)], key: u16, hold: Duration) -> Result<(), String> {
        let events = chord(modifiers, key);
        // Hold the modifiers a moment once the key is up, like the enigo chords.
        let key_up = modifiers.len() + 1;
        // SAFETY: every event and the source are created here and released once.
        unsafe {
            let source = CGEventSourceCreate(COMBINED_SESSION);
            let mut made = Vec::with_capacity(events.len());
            for (code, down, flags) in events {
                let event = CGEventCreateKeyboardEvent(source, code, down);
                if event.is_null() {
                    break;
                }
                CGEventSetFlags(event, flags);
                made.push(event);
            }
            // All of it or nothing: a modifier must never stay down.
            let complete = made.len() == modifiers.len() * 2 + 2;
            for (i, event) in made.into_iter().enumerate() {
                if complete {
                    CGEventPost(SESSION_TAP, event);
                    if i == key_up && !modifiers.is_empty() {
                        std::thread::sleep(hold);
                    }
                }
                CFRelease(event);
            }
            if !source.is_null() {
                CFRelease(source);
            }
            if complete {
                Ok(())
            } else {
                Err("macOS made no key event".to_string())
            }
        }
    }

    /// On the main thread: finding V asks the keyboard layout.
    pub fn send_paste(method: PasteMethod) -> Result<(), String> {
        let with_shift: &[(u16, u64)] = &[COMMAND, SHIFT];
        let modifiers = match method {
            PasteMethod::CtrlShiftV => with_shift,
            _ => &with_shift[..1],
        };
        send(
            modifiers,
            super::macos::command_v_keycode(),
            Duration::from_millis(100),
        )
    }

    /// kVK_ANSI_Z: where ⌘Z is on nearly every layout.
    pub fn send_undo() -> Result<(), String> {
        send(&[COMMAND], 6, Duration::from_millis(30))
    }

    pub fn send_return(key: AutoSubmitKey) -> Result<(), String> {
        let modifiers: &[(u16, u64)] = match key {
            AutoSubmitKey::Enter => &[],
            AutoSubmitKey::CtrlEnter => &[CONTROL],
            AutoSubmitKey::CmdEnter => &[COMMAND],
        };
        send(modifiers, RETURN, Duration::ZERO)
    }

    /// Where the pointer is; needs no permission.
    pub fn cursor_position() -> Option<(i32, i32)> {
        // SAFETY: the event is created here and released once.
        unsafe {
            let event = CGEventCreate(std::ptr::null());
            if event.is_null() {
                return None;
            }
            let at = CGEventGetLocation(event);
            CFRelease(event);
            Some((at.x as i32, at.y as i32))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_chord_lets_go_of_everything_it_holds() {
            let events = chord(&[COMMAND, SHIFT], 9);
            let (cmd, shift) = (COMMAND.1, SHIFT.1);
            assert_eq!(
                events,
                [
                    (55, true, cmd),
                    (56, true, cmd | shift),
                    (9, true, cmd | shift),
                    (9, false, cmd | shift),
                    (56, false, cmd),
                    (55, false, 0),
                ]
            );
            assert_eq!(chord(&[], RETURN), [(36, true, 0), (36, false, 0)]);
        }

        #[test]
        fn the_pointer_needs_no_enigo() {
            assert!(cursor_position().is_some());
        }
    }
}

/// Wrapper for Enigo to store in Tauri's managed state.
/// Enigo is wrapped in a Mutex since it requires mutable access.
pub struct EnigoState(pub Mutex<Enigo>);

impl EnigoState {
    pub fn new() -> Result<Self, String> {
        let enigo = Enigo::new(&Settings::default())
            .map_err(|e| format!("Failed to initialize Enigo: {}", e))?;
        Ok(Self(Mutex::new(enigo)))
    }
}

/// Get the current mouse cursor position using the managed Enigo instance.
/// Returns None if the state is not available or if getting the location fails.
/// On macOS it is known without Enigo too, which needs to control other apps.
pub fn get_cursor_position(app_handle: &AppHandle) -> Option<(i32, i32)> {
    #[cfg(target_os = "macos")]
    if app_handle.try_state::<EnigoState>().is_none() {
        return session::cursor_position();
    }
    let enigo_state = app_handle.try_state::<EnigoState>()?;
    let enigo = enigo_state.0.lock().ok()?;
    enigo.location().ok()
}

/// Sends a Ctrl+V or Cmd+V paste command using platform-specific virtual key codes.
/// This ensures the paste works regardless of keyboard layout (e.g., Russian, AZERTY, DVORAK).
/// Note: On Wayland, this may not work - callers should check for Wayland and use alternative methods.
///
/// `hold_ms` is how long the modifier stays held after the V click before being
/// released. Most applications read the modifier from the V event's flags and
/// need no hold at all, but applications that poll global keyboard state when
/// handling the key need the modifier to still be down — the hold insures
/// against those. Callers that can detect a failed chord (e.g. the
/// receipt-sequenced paste path) may use a much shorter hold.
pub fn send_paste_ctrl_v(enigo: &mut Enigo, hold_ms: u64) -> Result<(), String> {
    // Platform-specific key definitions
    #[cfg(target_os = "macos")]
    let (modifier_key, v_key_code) = (Key::Meta, macos::command_v_key());
    #[cfg(target_os = "windows")]
    let (modifier_key, v_key_code) = (Key::Control, Key::Other(0x56)); // VK_V
    #[cfg(target_os = "linux")]
    let (modifier_key, v_key_code) = (Key::Control, Key::Unicode('v'));

    // Press modifier + V
    enigo
        .key(modifier_key, enigo::Direction::Press)
        .map_err(|e| format!("Failed to press modifier key: {}", e))?;
    enigo
        .key(v_key_code, enigo::Direction::Click)
        .map_err(|e| format!("Failed to click V key: {}", e))?;

    std::thread::sleep(std::time::Duration::from_millis(hold_ms));

    enigo
        .key(modifier_key, enigo::Direction::Release)
        .map_err(|e| format!("Failed to release modifier key: {}", e))?;

    Ok(())
}

/// Sends ⌘Z (Ctrl+Z elsewhere): undoes the paste Kalima just made, for
/// "Swap to what I said".
pub fn send_undo(enigo: &mut Enigo) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let modifier_key = Key::Meta;
    #[cfg(not(target_os = "macos"))]
    let modifier_key = Key::Control;
    enigo
        .key(modifier_key, enigo::Direction::Press)
        .map_err(|e| format!("Failed to press modifier key: {}", e))?;
    let clicked = enigo
        .key(Key::Unicode('z'), enigo::Direction::Click)
        .map_err(|e| format!("Failed to click Z key: {}", e));
    std::thread::sleep(std::time::Duration::from_millis(30));
    enigo
        .key(modifier_key, enigo::Direction::Release)
        .map_err(|e| format!("Failed to release modifier key: {}", e))?;
    clicked
}

/// Sends a Ctrl+Shift+V paste command.
/// This is commonly used in terminal applications on Linux to paste without formatting.
/// Note: On Wayland, this may not work - callers should check for Wayland and use alternative methods.
pub fn send_paste_ctrl_shift_v(enigo: &mut Enigo, hold_ms: u64) -> Result<(), String> {
    // Platform-specific key definitions
    #[cfg(target_os = "macos")]
    let (modifier_key, v_key_code) = (Key::Meta, macos::command_v_key());
    #[cfg(target_os = "windows")]
    let (modifier_key, v_key_code) = (Key::Control, Key::Other(0x56)); // VK_V
    #[cfg(target_os = "linux")]
    let (modifier_key, v_key_code) = (Key::Control, Key::Unicode('v'));

    // Press Ctrl/Cmd + Shift + V
    enigo
        .key(modifier_key, enigo::Direction::Press)
        .map_err(|e| format!("Failed to press modifier key: {}", e))?;
    enigo
        .key(Key::Shift, enigo::Direction::Press)
        .map_err(|e| format!("Failed to press Shift key: {}", e))?;
    enigo
        .key(v_key_code, enigo::Direction::Click)
        .map_err(|e| format!("Failed to click V key: {}", e))?;

    std::thread::sleep(std::time::Duration::from_millis(hold_ms));

    enigo
        .key(Key::Shift, enigo::Direction::Release)
        .map_err(|e| format!("Failed to release Shift key: {}", e))?;
    enigo
        .key(modifier_key, enigo::Direction::Release)
        .map_err(|e| format!("Failed to release modifier key: {}", e))?;

    Ok(())
}

/// Sends a Shift+Insert paste command (Windows and Linux only).
/// This is more universal for terminal applications and legacy software.
/// Note: On Wayland, this may not work - callers should check for Wayland and use alternative methods.
pub fn send_paste_shift_insert(enigo: &mut Enigo, hold_ms: u64) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let insert_key_code = Key::Other(0x2D); // VK_INSERT
                                            // On Linux `Key::Other` is a keysym, and 0x76 is XK_v: that pressed Shift+V
                                            // and typed "V" instead of pasting. `Key::Insert` maps to XK_Insert.
    #[cfg(target_os = "linux")]
    let insert_key_code = Key::Insert;
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    let insert_key_code = Key::Other(0x76); // Shift+Insert isn't offered here

    // Press Shift + Insert
    enigo
        .key(Key::Shift, enigo::Direction::Press)
        .map_err(|e| format!("Failed to press Shift key: {}", e))?;
    enigo
        .key(insert_key_code, enigo::Direction::Click)
        .map_err(|e| format!("Failed to click Insert key: {}", e))?;

    std::thread::sleep(std::time::Duration::from_millis(hold_ms));

    enigo
        .key(Key::Shift, enigo::Direction::Release)
        .map_err(|e| format!("Failed to release Shift key: {}", e))?;

    Ok(())
}

/// Pastes text directly using the enigo text method.
/// This tries to use system input methods if possible, otherwise simulates keystrokes one by one.
pub fn paste_text_direct(enigo: &mut Enigo, text: &str) -> Result<(), String> {
    enigo
        .text(text)
        .map_err(|e| format!("Failed to send text directly: {}", e))?;

    Ok(())
}
