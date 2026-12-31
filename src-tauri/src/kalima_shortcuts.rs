//! Kalima's one-press shortcuts from Settings › Shortcuts: paste the last
//! dictation, swap it to what you said, and switch the dictation language.
//! (Hold to talk, Hands-free and Translate record, so the transcription
//! coordinator owns them.)

use crate::actions::ShortcutAction;
use crate::managers::history::{HistoryEntry, HistoryManager};
use crate::notices::{self, Notice, NoticeCode, NoticeSource};
use crate::settings::{self, PasteMethod};
use log::{debug, warn};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

pub const PASTE_LAST_BINDING: &str = "paste_last";
pub const SWAP_SAID_BINDING: &str = "swap_said";
pub const SWITCH_LANGUAGE_BINDING: &str = "switch_language";
/// Starts a meeting, lecture or voice note, or stops the one running.
pub const RECORD_SESSION_BINDING: &str = "record_session";
/// Records like Hold to talk, but this one recording comes out in English.
pub const TRANSLATE_BINDING: &str = "translate";
/// Dedicated Voice Editing mode: captures the user's selected text in the active
/// application, records a spoken editing instruction, transforms the text safely,
/// verifies the destination, and preserves the original text for instant undo.
pub const EDIT_SELECTION_BINDING: &str = "edit_selection";

static TRANSLATE_THIS_RECORDING: AtomicBool = AtomicBool::new(false);
static EDIT_SELECTION_TEXT: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// How long after a paste "Swap to what I said" may still undo it.
const UNDO_WINDOW: Duration = Duration::from_secs(120);
/// How long a passing notice (words copied, one language) stays.
const TOLD_FOR: Duration = Duration::from_secs(6);

/// The last paste that landed, and can be taken back with one undo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LastPaste {
    entry_id: i64,
    /// The app it went into.
    pid: i32,
    at: Instant,
    /// The words as said went in, not the tidied text.
    said: bool,
}

impl LastPaste {
    /// Whether an undo now takes back this paste of `entry_id`, not something
    /// else the person did.
    fn can_undo(&self, entry_id: i64, front: Option<i32>, now: Instant) -> bool {
        self.entry_id == entry_id
            && front == Some(self.pid)
            && now.saturating_duration_since(self.at) <= UNDO_WINDOW
    }
}

static LAST_PASTE: Mutex<Option<LastPaste>> = Mutex::new(None);
/// The entry of the take that is about to be pasted; 0 for none.
static SAVED_ENTRY: AtomicI64 = AtomicI64::new(0);

fn last_paste() -> MutexGuard<'static, Option<LastPaste>> {
    LAST_PASTE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A take was saved to history; its paste comes next.
pub fn note_saved(entry_id: i64) {
    SAVED_ENTRY.store(entry_id, Ordering::SeqCst);
}

/// A dictation's paste landed. Call it right after the paste: the app in
/// front is taken as the one the words went into.
pub fn note_dictation_pasted(app: &AppHandle) {
    let entry_id = SAVED_ENTRY.swap(0, Ordering::SeqCst);
    remember_paste(app, (entry_id != 0).then_some(entry_id), false);
}

fn remember_paste(app: &AppHandle, entry_id: Option<i64>, said: bool) {
    let settings = settings::get_settings(app);
    // After Return the message is sent, and an undo would hit something else.
    let undoable = pastes_with_keys(settings.paste_method) && !settings.auto_submit;
    *last_paste() = entry_id
        .filter(|_| undoable)
        .zip(crate::frontmost::frontmost_pid())
        .map(|(entry_id, pid)| LastPaste {
            entry_id,
            pid,
            at: Instant::now(),
            said,
        });
}

/// Whether the text is put into the app in front. "Copy only" pastes nothing,
/// and what a script did with the text isn't known.
fn pastes_with_keys(method: PasteMethod) -> bool {
    !matches!(method, PasteMethod::None | PasteMethod::ExternalScript)
}

/// Called as every recording starts: remember whether it was the Translate or
/// Voice Edit shortcut. Returns `false` if Voice Edit was invoked with no
/// selected text (or in a password field), so the caller aborts cleanly before
/// opening the microphone.
pub fn begin_recording_for(binding_id: &str) -> bool {
    TRANSLATE_THIS_RECORDING.store(binding_id == TRANSLATE_BINDING, Ordering::SeqCst);
    crate::frontmost::remember_start();
    // A take that was saved but never pasted must not lend its entry to this one.
    note_saved(0);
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
pub const ONE_SHOT_BINDINGS: [&str; 6] = [
    PASTE_LAST_BINDING,
    SWAP_SAID_BINDING,
    SWITCH_LANGUAGE_BINDING,
    RECORD_SESSION_BINDING,
    crate::reader::READ_BINDING,
    crate::reader::ANSWER_BINDING,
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
            RECORD_SESSION_BINDING => crate::sessions::ask_to_record(&app, None),
            crate::reader::READ_BINDING | crate::reader::ANSWER_BINDING => {
                crate::reader::on_shortcut(&app, &id);
            }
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
fn written_text(entry: &HistoryEntry) -> &str {
    entry
        .post_processed_text
        .as_deref()
        .filter(|t| !t.trim().is_empty())
        .unwrap_or(&entry.transcription_text)
}

/// What "Swap to what I said" puts back. For a voice edit that is the text it
/// changed: what was said there is an instruction.
fn swapped_text(entry: &HistoryEntry) -> &str {
    if entry.is_voice_edit() {
        &entry.transcription_text
    } else {
        entry.said_text()
    }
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

/// Raises a notice without taking the pill from a dictation under way.
fn raise(app: &AppHandle, code: NoticeCode) {
    let notice = Notice::new(code, NoticeSource::Dictation);
    if crate::overlay::is_session_showing() {
        notices::raise_without_overlay(app, notice);
    } else {
        notices::raise(app, notice);
    }
}

/// Says something that is no failure, so it leaves again by itself. Blocks
/// until then: call it last, off the main thread.
fn tell(app: &AppHandle, code: NoticeCode) {
    raise(app, code);
    forget(app, code);
}

fn forget(app: &AppHandle, code: NoticeCode) {
    std::thread::sleep(TOLD_FOR);
    notices::clear_matching(app, NoticeSource::Dictation, Some(code));
}

/// Leaves `text` on the clipboard and says so.
fn copy_and_tell(app: &AppHandle, text: &str) {
    crate::utils::copy_for_manual_paste(app, text);
    tell(app, NoticeCode::LastCopied);
}

/// A dictation was copied where macOS lets nothing be pasted, and the notice
/// says so. That is no failure, so it leaves by itself. Blocks like [`tell`].
pub fn forget_copied(app: &AppHandle) {
    forget(app, NoticeCode::LastCopied);
}

fn paste_entry(app: &AppHandle, entry: &HistoryEntry, text: &str, said: bool) {
    // Whatever happens now, the paste before this one is no longer the last.
    *last_paste() = None;
    let failed = match crate::utils::paste(text.to_string(), app.clone()) {
        Ok(crate::clipboard::PasteOutcome::Pasted) => {
            remember_paste(app, Some(entry.id), said);
            for code in [NoticeCode::PasteFailed, NoticeCode::PasteBlockedElevated] {
                notices::clear_matching(app, NoticeSource::Dictation, Some(code));
            }
            return;
        }
        Ok(crate::clipboard::PasteOutcome::Copied) => return tell(app, NoticeCode::LastCopied),
        Ok(crate::clipboard::PasteOutcome::Blocked) => NoticeCode::PasteBlockedElevated,
        Err(e) => {
            warn!("Couldn't paste the last dictation: {e}");
            NoticeCode::PasteFailed
        }
    };
    crate::utils::copy_for_manual_paste(app, text);
    raise(app, failed);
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
    let text = entry.shown_text();
    let kalima_in_front =
        crate::frontmost::frontmost_pid() == i32::try_from(std::process::id()).ok();
    let copy_only = settings::get_settings(app).paste_method == PasteMethod::None;
    if kalima_in_front || copy_only {
        copy_and_tell(app, text);
        return;
    }
    paste_entry(app, &entry, text, entry.use_said);
}

/// "Swap to what I said" (⌃⌥Z): undo the tidied text that was just pasted
/// and paste the exact words instead. Only that paste is ever undone; when it
/// can't be, the words are copied. Does nothing when nothing was tidied.
fn swap_to_said(app: &AppHandle) {
    let Some(entry) = latest_entry(app) else {
        return;
    };
    let said = swapped_text(&entry).trim();
    if said.is_empty() || written_text(&entry).trim() == said {
        debug!("Swap to what I said: the last dictation wasn't changed");
        return;
    }
    wait_for_modifiers_up();
    let front = crate::frontmost::frontmost_pid();
    let undoable = last_paste().filter(|p| p.can_undo(entry.id, front, Instant::now()));
    let Some(pasted) = undoable else {
        debug!("Swap to what I said: no recent paste here to undo; copying instead");
        copy_and_tell(app, said);
        return;
    };
    if pasted.said {
        debug!("Swap to what I said: those words are already in");
        return;
    }
    if let Err(e) = crate::clipboard::send_undo(app) {
        warn!("Swap to what I said: undo failed ({e}); copying instead");
        copy_and_tell(app, said);
        return;
    }
    std::thread::sleep(Duration::from_millis(60));
    paste_entry(app, &entry, said, true);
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
        tell(app, NoticeCode::OneLanguage);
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
    use super::*;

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
    fn only_a_recent_paste_in_the_same_app_is_undone() {
        let at = Instant::now();
        let paste = LastPaste {
            entry_id: 7,
            pid: 42,
            at,
            said: false,
        };
        assert!(paste.can_undo(7, Some(42), at + Duration::from_secs(5)));
        assert!(!paste.can_undo(8, Some(42), at + Duration::from_secs(5)));
        assert!(!paste.can_undo(7, Some(43), at + Duration::from_secs(5)));
        assert!(!paste.can_undo(7, None, at + Duration::from_secs(5)));
        assert!(!paste.can_undo(7, Some(42), at + UNDO_WINDOW + Duration::from_secs(1)));
    }

    #[test]
    fn copy_only_and_scripts_leave_nothing_to_undo() {
        assert!(pastes_with_keys(PasteMethod::CtrlV));
        assert!(pastes_with_keys(PasteMethod::Direct));
        assert!(!pastes_with_keys(PasteMethod::None));
        assert!(!pastes_with_keys(PasteMethod::ExternalScript));
    }

    #[test]
    fn swapping_a_voice_edit_brings_back_the_text_it_changed() {
        let mut entry = HistoryEntry {
            transcription_text: "See you on Tuesday.".into(),
            raw_transcription_text: Some("make it Thursday".into()),
            post_processed_text: Some("See you on Thursday.".into()),
            post_process_prompt: Some("Voice edit: make it Thursday".into()),
            ..Default::default()
        };
        assert_eq!(swapped_text(&entry), "See you on Tuesday.");
        entry.post_process_prompt = None;
        assert_eq!(swapped_text(&entry), "make it Thursday");
    }

    #[test]
    fn switch_language_needs_two_languages() {
        assert_eq!(next_language(&langs(&["en"]), "en"), None);
        assert_eq!(next_language(&[], "auto"), None);
    }
}
