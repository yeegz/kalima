//! Commands for the Home page and the Privacy rows that belong to it.

use super::stats::WeekStats;
use crate::managers::history::HistoryManager;
use crate::managers::transcription_jobs::TranscriptionJobManager;
use crate::settings;
use std::sync::Arc;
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
