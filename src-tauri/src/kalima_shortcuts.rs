//! Kalima's one-press shortcuts from Settings › Shortcuts: paste the last
//! dictation, swap it to what you said, and switch the dictation language.
//! (Hold to talk, Hands-free and Translate record, so the transcription
//! coordinator owns them.)

use crate::actions::ShortcutAction;
use crate::managers::history::{HistoryEntry, HistoryManager};
use crate::settings;
use log::{debug, warn};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

pub const PASTE_LAST_BINDING: &str = "paste_last";
pub const SWAP_SAID_BINDING: &str = "swap_said";
pub const SWITCH_LANGUAGE_BINDING: &str = "switch_language";
/// Records like Hold to talk, but this one recording comes out in English.
pub const TRANSLATE_BINDING: &str = "translate";
/// Dedicated Voice Editing mode: captures the user's selected text in the active
/// application, records a spoken editing instruction, transforms the text safely,
/// verifies the destination, and preserves the original text for instant undo.
pub const EDIT_SELECTION_BINDING: &str = "edit_selection";

static TRANSLATE_THIS_RECORDING: AtomicBool = AtomicBool::new(false);
static EDIT_SELECTION_TEXT: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Called as every recording starts: remember whether it was the Translate or
/// Voice Edit shortcut. Returns `false` if Voice Edit was invoked with no
/// selected text (or in a password field), so the caller aborts cleanly before
/// opening the microphone.
pub fn begin_recording_for(binding_id: &str) -> bool {
    TRANSLATE_THIS_RECORDING.store(binding_id == TRANSLATE_BINDING, Ordering::SeqCst);
    crate::frontmost::remember_start();
    if let Ok(mut slot) = EDIT_SELECTION_TEXT.lock() {
        *slot = None;
    }
    if binding_id == EDIT_SELECTION_BINDING {
        let selected = crate::frontmost::frontmost_pid()
            .and_then(crate::screen_context::capture_selected_text);
        if let Some(text) = selected {
            if let Ok(mut slot) = EDIT_SELECTION_TEXT.lock() {
                *slot = Some(text);
            }
            return true;
        }
        return false;
    }
    true
}

/// Takes the captured selection for the active Voice Edit recording, if any.
/// Ordinary dictations always return `None`, keeping Voice Edit strictly
/// separated from normal dictation.
pub fn take_edit_selection() -> Option<String> {
    EDIT_SELECTION_TEXT.lock().ok().and_then(|mut s| s.take())
}

/// Whether the recording being transcribed was started with Translate to English.
pub fn translating_this_recording() -> bool {
    TRANSLATE_THIS_RECORDING.load(Ordering::SeqCst)
}

/// Bindings handled by [`OneShotAction`].
pub const ONE_SHOT_BINDINGS: [&str; 3] = [
    PASTE_LAST_BINDING,
    SWAP_SAID_BINDING,
    SWITCH_LANGUAGE_BINDING,
];

/// Runs on key-down; nothing happens on release.
pub struct OneShotAction;

impl ShortcutAction for OneShotAction {
    fn start(&self, app: &AppHandle, binding_id: &str, _shortcut_str: &str) {
        let app = app.clone();
        let id = binding_id.to_string();
        // Paste sleeps between steps, and must not run on the main thread.
        std::thread::spawn(move || match id.as_str() {
            PASTE_LAST_BINDING => paste_last(&app),
            SWAP_SAID_BINDING => swap_to_said(&app),
            SWITCH_LANGUAGE_BINDING => switch_language(&app),
            _ => {}
        });
    }

    fn stop(&self, _app: &AppHandle, _binding_id: &str, _shortcut_str: &str) {}
}

fn latest_entry(app: &AppHandle) -> Option<HistoryEntry> {
    let history = app.try_state::<Arc<HistoryManager>>()?;
    match history.get_latest_completed_entry() {
        Ok(entry) => entry,
        Err(e) => {
            warn!("Couldn't read the last dictation: {e}");
            None
        }
    }
}

/// What Kalima wrote for an entry: the tidied text when there is one.
pub fn written_text(entry: &HistoryEntry) -> &str {
    entry
        .post_processed_text
        .as_deref()
        .filter(|t| !t.trim().is_empty())
        .unwrap_or(&entry.transcription_text)
}

/// The shortcut's own keys are still down when it fires; a paste sent now
/// would carry them (⌃⌘V instead of ⌘V). Wait for them to come up.
fn wait_for_modifiers_up() {
    let deadline = Instant::now() + Duration::from_millis(1200);
    while modifiers_down() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(15));
    }
}

#[cfg(target_os = "macos")]
fn modifiers_down() -> bool {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceFlagsState(state_id: i32) -> u64;
    }
    // kCGEventSourceStateHIDSystemState; shift, control, option, command.
    const MASK: u64 = 0x20000 | 0x40000 | 0x80000 | 0x100000;
    unsafe { CGEventSourceFlagsState(1) & MASK != 0 }
}

#[cfg(windows)]
fn modifiers_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };
    // The high bit is set while the key is down. Without this wait, Paste the
    // last dictation would send Ctrl+Alt+V (Paste Special in Office).
    [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
        .iter()
        .any(|vk| {
            let state = unsafe { GetAsyncKeyState(vk.0 as i32) };
            (state as u16) & 0x8000 != 0
        })
}

#[cfg(not(any(target_os = "macos", windows)))]
fn modifiers_down() -> bool {
    false
}

fn paste_text(app: &AppHandle, text: &str) {
    match crate::utils::paste(text.to_string(), app.clone()) {
        Ok(crate::clipboard::PasteOutcome::Pasted) => {}
        Ok(_) | Err(_) => crate::utils::copy_for_manual_paste(app, text),
    }
}

/// "Paste the last dictation" from the menu bar menu: waits for the menu to
/// close so the paste lands in the app that was in front.
pub fn paste_last_from_menu(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(120));
        paste_last(&app);
    });
}

/// "Paste the last dictation" (⌃⌘V): for when the text landed in the wrong place.
fn paste_last(app: &AppHandle) {
    let Some(entry) = latest_entry(app) else {
        debug!("Paste the last dictation: nothing dictated yet");
        return;
    };
    wait_for_modifiers_up();
    paste_text(app, written_text(&entry));
}

/// "Swap to what I said" (⌃⌥Z): undo the tidied text that was just pasted
/// and paste the exact words instead. Does nothing when nothing was tidied.
fn swap_to_said(app: &AppHandle) {
    let Some(entry) = latest_entry(app) else {
        return;
    };
    let said = entry.transcription_text.trim();
    if said.is_empty() || written_text(&entry).trim() == said {
        debug!("Swap to what I said: the last dictation wasn't changed");
        return;
    }
    wait_for_modifiers_up();
    if let Err(e) = crate::clipboard::send_undo(app) {
        warn!("Swap to what I said: undo failed ({e}); copying instead");
        crate::utils::copy_for_manual_paste(app, said);
        return;
    }
    std::thread::sleep(Duration::from_millis(60));
    paste_text(app, said);
}

/// The next dictation language in the cycle:
/// `auto` → `spoken[0]` → `spoken[1]` → … → `spoken[last]` → `auto`.
/// Cycling back through `"auto"` guarantees the user can return to Automatic
/// language detection without opening Settings.
pub fn next_language(spoken: &[String], current: &str) -> Option<String> {
    if spoken.len() < 2 {
        return None;
    }
    let next = match spoken.iter().position(|l| l == current) {
        Some(i) if i + 1 < spoken.len() => spoken[i + 1].clone(),
        Some(_) => "auto".to_string(),
        None => spoken[0].clone(),
    };
    Some(next)
}

/// "Switch language" (⌃⌥L): cycle the dictation language through Automatic and
/// the languages you speak, pre-warm the target model, and show a brief pill
/// indicator.
fn switch_language(app: &AppHandle) {
    let mut s = settings::get_settings(app);
    let Some(next) = next_language(&s.spoken_languages, &s.selected_language) else {
        return;
    };
    s.selected_language = next.clone();
    settings::write_settings(app, s);
    crate::tray::update_tray_menu(app);
    let _ = app.emit(
        "settings-changed",
        serde_json::json!({ "setting": "selected_language", "value": next }),
    );
    crate::overlay::show_language_switch_overlay(app, &next);
    // Pre-warm the newly selected language's model in the background if a
    // different model is needed so the next take starts without delay.
    if let Some(tm) =
        app.try_state::<std::sync::Arc<crate::managers::transcription::TranscriptionManager>>()
    {
        let target = tm.recording_model();
        if !target.is_empty() && tm.get_current_model().as_deref() != Some(target.as_str()) {
            tm.initiate_model_load(target, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::next_language;

    fn langs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn switch_language_cycles_through_auto_and_wraps() {
        let spoken = langs(&["en", "ar", "fr"]);
        assert_eq!(next_language(&spoken, "auto").as_deref(), Some("en"));
        assert_eq!(next_language(&spoken, "en").as_deref(), Some("ar"));
        assert_eq!(next_language(&spoken, "ar").as_deref(), Some("fr"));
        assert_eq!(next_language(&spoken, "fr").as_deref(), Some("auto"));
    }

    #[test]
    fn switch_language_needs_two_languages() {
        assert_eq!(next_language(&langs(&["en"]), "en"), None);
        assert_eq!(next_language(&[], "auto"), None);
    }
}
