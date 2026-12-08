//! Commands for the Styles and Dictionary pages.

use crate::app_catalog::{self, AppChoice};
use crate::dictionary::{self, DictionaryImportKind, DictionarySnippet, DictionaryWord};
use crate::kalima_styles::{AppStyle, CategoryStyles, StyleCategory};
use crate::settings::{get_settings, write_settings};
use tauri::AppHandle;

/// The style picked for each kind of app.
#[tauri::command]
#[specta::specta]
pub fn set_category_styles(app: AppHandle, styles: CategoryStyles) -> Result<(), String> {
    for category in StyleCategory::ALL {
        let style = styles.get(category);
        if !category.styles().contains(&style) {
            return Err(format!("{style:?} is not a style for {category:?}"));
        }
    }
    let mut settings = get_settings(&app);
    settings.category_styles = styles;
    write_settings(&app, settings);
    Ok(())
}

/// The apps with their own style ("For each app"), in the order shown.
#[tauri::command]
#[specta::specta]
pub fn set_app_styles(app: AppHandle, apps: Vec<AppStyle>) -> Result<(), String> {
    let mut clean: Vec<AppStyle> = Vec::new();
    for entry in apps {
        let bundle_id = entry.bundle_id.trim().to_string();
        if bundle_id.is_empty() {
            continue;
        }
        clean.retain(|a| !a.bundle_id.eq_ignore_ascii_case(&bundle_id));
        clean.push(AppStyle {
            bundle_id,
            name: entry.name.trim().to_string(),
            style: entry.style,
        });
    }
    let mut settings = get_settings(&app);
    settings.app_styles = clean;
    write_settings(&app, settings);
    Ok(())
}

/// The apps open now, for "Add an app".
#[tauri::command]
#[specta::specta]
pub fn list_running_apps() -> Vec<AppChoice> {
    app_catalog::running_apps()
}

/// The app at a path picked in the file dialog (an `.app` bundle).
#[tauri::command]
#[specta::specta]
pub fn app_from_path(path: String) -> Result<AppChoice, String> {
    app_catalog::app_at_path(&path).ok_or_else(|| format!("No app at {path}"))
}

/// The kind of app this is (Mail is Email, Slack is Work messages…).
#[tauri::command]
#[specta::specta]
pub fn get_app_category(bundle_id: String, name: String) -> StyleCategory {
    crate::kalima_styles::category_for_app(&bundle_id, &name)
}

/// A 64 px PNG of an app's icon, when the app is on this Mac.
#[tauri::command]
#[specta::specta]
pub fn get_app_icon_png(app: AppHandle, bundle_id: String) -> Option<Vec<u8>> {
    // A website (`site:mail.google.com`): its own icon, once Kalima has it.
    if let Some(host) = bundle_id.strip_prefix("site:") {
        let icon = crate::favicon::cached(&app, host);
        if icon.is_none() {
            crate::favicon::fetch(&app, host, |_| {});
        }
        return icon;
    }
    app_catalog::app_icon_png(&bundle_id)
}

/// Replaces the word list ("Kalima hears → It writes").
#[tauri::command]
#[specta::specta]
pub fn set_dictionary_words(app: AppHandle, words: Vec<DictionaryWord>) -> Result<(), String> {
    let mut settings = get_settings(&app);
    dictionary::set_words(&mut settings, words);
    write_settings(&app, settings);
    Ok(())
}

/// Replaces the snippet list ("When I say → It writes").
#[tauri::command]
#[specta::specta]
pub fn set_dictionary_snippets(
    app: AppHandle,
    snippets: Vec<DictionarySnippet>,
) -> Result<(), String> {
    let mut settings = get_settings(&app);
    settings.dictionary_snippets = dictionary::clean_snippets(snippets);
    write_settings(&app, settings);
    Ok(())
}

/// Adds the words or snippets in a .txt or .csv file; returns how many were
/// new or changed.
#[tauri::command]
#[specta::specta]
pub fn import_dictionary_file(
    app: AppHandle,
    path: String,
    kind: DictionaryImportKind,
) -> Result<u32, String> {
    let bytes = std::fs::read(&path).map_err(|e| format!("Couldn't read {path}: {e}"))?;
    let content = String::from_utf8_lossy(&bytes);
    let entries = dictionary::parse_import(&content, kind);
    let mut settings = get_settings(&app);
    let changed = dictionary::merge_import(&mut settings, kind, entries);
    write_settings(&app, settings);
    Ok(changed as u32)
}

/// The filler words removed when "Remove filler words" is on.
#[tauri::command]
#[specta::specta]
pub fn change_custom_filler_words_setting(
    app: AppHandle,
    words: Option<Vec<String>>,
) -> Result<(), String> {
    let mut settings = get_settings(&app);
    settings.custom_filler_words = words.map(dictionary::clean_filler_words);
    write_settings(&app, settings);
    Ok(())
}
