//! Commands for the Home page and the Privacy rows that belong to it.

use super::stats::WeekStats;
use crate::managers::history::HistoryManager;
use crate::managers::transcription_jobs::TranscriptionJobManager;
use crate::notices::{self, Notice, NoticeCode, NoticeSource};
use crate::settings;
use log::{error, warn};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, State};

/// The week line beside Home's title: this week's words, talking time, pace
/// and time saved, per day and against last week. `None` when "Count words
/// for Home" is off.
#[tauri::command]
#[specta::specta]
pub fn get_week_stats(
    history_manager: State<'_, Arc<HistoryManager>>,
) -> Result<Option<WeekStats>, String> {
    history_manager.week_stats().map_err(|e| e.to_string())
}

/// Paste an entry's text into the app you were in before Kalima: Kalima steps
/// aside first. If it can't paste, the text is left on the clipboard and the
/// pill says so.
#[tauri::command]
#[specta::specta]
pub async fn paste_again(
    app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    id: i64,
) -> Result<(), String> {
    let entry = history_manager
        .get_entry_by_id(id)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("History entry {id} not found"))?;
    let text = entry.shown_text().to_string();
    if text.trim().is_empty() {
        return Err("This entry has no text to paste".into());
    }

    std::thread::Builder::new()
        .name("paste-again".into())
        .spawn(move || {
            let result = if step_aside(&app) && wait_until_another_app_is_in_front(&app) {
                crate::utils::paste(text.clone(), app.clone())
            } else {
                Err("Kalima could not return focus to the previous app".to_string())
            };
            let notice = match result {
                Ok(crate::utils::PasteOutcome::Pasted) => None,
                Ok(crate::utils::PasteOutcome::Blocked) => {
                    crate::utils::copy_for_manual_paste(&app, &text);
                    Some(NoticeCode::PasteBlockedElevated)
                }
                Err(e) => {
                    error!("Paste again failed: {e}");
                    crate::utils::copy_for_manual_paste(&app, &text);
                    Some(NoticeCode::PasteFailed)
                }
            };
            if let Some(code) = notice {
                notices::raise(&app, Notice::new(code, NoticeSource::Dictation));
            }
        })
        .map(|_| ())
        .map_err(|e| format!("Couldn't start pasting: {e}"))
}

/// Hide Kalima so the app you were in comes back to the front.
fn step_aside(app: &AppHandle) -> bool {
    #[cfg(target_os = "macos")]
    let result = app.hide();
    #[cfg(not(target_os = "macos"))]
    let result = {
        use tauri::Manager;
        let Some(window) = app.get_webview_window("main") else {
            return false;
        };
        window.minimize()
    };
    if let Err(e) = &result {
        warn!("Couldn't hide Kalima before pasting: {e}");
    }
    result.is_ok()
}

/// Give the app behind Kalima a moment to take the keyboard.
fn wait_until_another_app_is_in_front(app: &AppHandle) -> bool {
    #[cfg(target_os = "macos")]
    {
        let own_id = &app.config().identifier;
        let started = std::time::Instant::now();
        while started.elapsed() < Duration::from_millis(1200) {
            match crate::app_catalog::frontmost_app() {
                Some(front) if &front.bundle_id != own_id => return true,
                _ => std::thread::sleep(Duration::from_millis(25)),
            }
        }
        false
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
        std::thread::sleep(Duration::from_millis(120));
        true
    }
}

/// How many entries "Delete all history" would remove, for its confirm line.
#[tauri::command]
#[specta::specta]
pub fn count_history_entries(
    history_manager: State<'_, Arc<HistoryManager>>,
) -> Result<u32, String> {
    history_manager.count_entries().map_err(|e| e.to_string())
}

/// Privacy › Delete everything: every entry, its recording, and the week's
/// word counts. Returns how many entries went.
#[tauri::command]
#[specta::specta]
pub async fn delete_all_history(
    history_manager: State<'_, Arc<HistoryManager>>,
    jobs: State<'_, Arc<TranscriptionJobManager>>,
) -> Result<u32, String> {
    let entries = history_manager
        .get_history_entries(None, None)
        .await
        .map_err(|e| e.to_string())?;
    for entry in &entries.entries {
        jobs.cancel(entry.id);
    }
    history_manager.delete_all().map_err(|e| e.to_string())
}

/// "Use what I said": show and paste the words as said instead of the tidied
/// text (or back again).
#[tauri::command]
#[specta::specta]
pub async fn set_history_use_said(
    history_manager: State<'_, Arc<HistoryManager>>,
    id: i64,
    use_said: bool,
) -> Result<(), String> {
    history_manager
        .set_use_said(id, use_said)
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Privacy › Count words for Home.
#[tauri::command]
#[specta::specta]
pub fn change_count_words_for_home_setting(app: AppHandle, enabled: bool) -> Result<(), String> {
    let mut s = settings::get_settings(&app);
    s.count_words_for_home = enabled;
    settings::write_settings(&app, s);
    Ok(())
}
