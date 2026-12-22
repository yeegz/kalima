//! Settings › Languages and the Models page (Kalima): which model each
//! language uses, how each language is spoken, Learn from my fixes, and the
//! keyboards' languages. Language detection (Automatic / Manual) and the
//! dictation language are `selected_language` (`change_selected_language_setting`).

use std::sync::Arc;

use tauri::{AppHandle, Emitter, State};

use crate::dictionary::{merge_import, DictionaryImportKind};
use crate::language_routing::{language_key, languages_for_all, LanguageVariety};
use crate::managers::model::{supported_code, ModelManager};
use crate::settings::{get_settings, write_settings, AppSettings};

fn changed(app: &AppHandle, setting: &str) {
    let _ = app.emit(
        "settings-changed",
        serde_json::json!({ "setting": setting }),
    );
}

/// Gives `language` its own model, or (`None`) returns it to the default.
#[tauri::command]
#[specta::specta]
pub fn set_language_model(
    app: AppHandle,
    model_manager: State<'_, Arc<ModelManager>>,
    language: String,
    model_id: Option<String>,
) -> Result<(), String> {
    let key = language_key(&language);
    if key.is_empty() {
        return Err("No language given".to_string());
    }
    let mut settings = get_settings(&app);
    match model_id {
        Some(id) => {
            let model = model_manager
                .get_model_info(&id)
                .ok_or_else(|| format!("Model not found: {id}"))?;
            if !model.supported_languages.is_empty()
                && supported_code(&key, &model.supported_languages).is_none()
            {
                return Err(format!("Model {id} does not support {key}"));
            }
            settings.language_models.insert(key.clone(), id.clone());
            // Keep selected_model in sync when assigning a downloaded model to
            // the primary language so old unused models don't stay orphaned.
            if model.is_downloaded
                && settings
                    .spoken_languages
                    .first()
                    .is_some_and(|first| language_key(first) == key)
            {
                settings.selected_model = id;
            }
        }
        None => {
            settings.language_models.remove(&key);
        }
    }
    write_settings(&app, settings);
    crate::tray::update_tray_menu(&app);
    changed(&app, "language_models");
    Ok(())
}

/// "Use for all my languages": the model becomes every spoken language's
/// model that it can hear. Returns the languages it can't, left as they were.
#[tauri::command]
#[specta::specta]
pub fn set_model_for_all_languages(
    app: AppHandle,
    model_manager: State<'_, Arc<ModelManager>>,
    model_id: String,
) -> Result<Vec<String>, String> {
    let model = model_manager
        .get_model_info(&model_id)
        .ok_or_else(|| format!("Model not found: {model_id}"))?;
    let mut settings = get_settings(&app);
    // A model that lists no languages hears any of them.
    let (languages, skipped) = languages_for_all(&settings.spoken_languages, |language| {
        model.supported_languages.is_empty()
            || supported_code(language, &model.supported_languages).is_some()
    });
    for language in &languages {
        settings
            .language_models
            .insert(language.clone(), model_id.clone());
    }
    if model.is_downloaded && !languages.is_empty() {
        settings.selected_model = model_id;
    }
    write_settings(&app, settings);
    crate::tray::update_tray_menu(&app);
    changed(&app, "language_models");
    Ok(skipped)
}

/// How `language` is spoken; `None` (or nothing chosen) is "Any accent".
/// A Chinese variety also sets the Chinese script it means.
#[tauri::command]
#[specta::specta]
pub fn set_language_variety(
    app: AppHandle,
    language: String,
    variety: Option<LanguageVariety>,
) -> Result<(), String> {
    let key = language_key(&language);
    if key.is_empty() {
        return Err("No language given".to_string());
    }
    let mut settings = get_settings(&app);
    match variety.filter(|v| !v.is_any()) {
        Some(variety) => {
            settings.language_varieties.insert(key, variety);
        }
        None => {
            settings.language_varieties.remove(&key);
        }
    }
    write_settings(&app, settings);
    changed(&app, "language_varieties");
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn change_learn_from_fixes_setting(app: AppHandle, enabled: bool) -> Result<(), String> {
    let mut settings = get_settings(&app);
    settings.learn_from_fixes = enabled;
    write_settings(&app, settings);
    changed(&app, "learn_from_fixes");
    Ok(())
}

/// The languages of the keyboards turned on in macOS (app codes, menu
/// order); elsewhere, the OS's preferred languages.
#[tauri::command]
#[specta::specta]
pub async fn get_keyboard_languages(app: AppHandle) -> Result<Vec<String>, String> {
    // Text Input Sources must be read on the main thread.
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = tx.send(crate::keyboard_languages::keyboard_languages());
    })
    .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || rx.recv())
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

/// Learns only the pair explicitly submitted in a Kalima transcript. Returns
/// `false` when the dictionary already has it.
#[tauri::command]
#[specta::specta]
pub fn learn_dictation_correction(
    app: AppHandle,
    heard: String,
    written: String,
) -> Result<bool, String> {
    let mut settings = get_settings(&app);
    let learned = learn_correction(&mut settings, heard, written)?;
    if learned {
        write_settings(&app, settings);
        changed(&app, "dictionary_words");
    }
    Ok(learned)
}

fn learn_correction(
    settings: &mut AppSettings,
    heard: String,
    written: String,
) -> Result<bool, String> {
    if !heard.chars().any(char::is_alphanumeric) || !written.chars().any(char::is_alphanumeric) {
        return Err("A correction needs both the word heard and the corrected spelling".into());
    }
    let next = merge_import(
        settings,
        DictionaryImportKind::Words,
        vec![(heard, written)],
    );
    Ok(next != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corrected_word_is_used_by_the_dictionary() {
        let mut settings = crate::settings::get_default_settings();
        assert!(learn_correction(&mut settings, "cal eema".into(), "Kalima".into()).unwrap());
        assert_eq!(settings.custom_words, ["Kalima"]);
        assert_eq!(
            crate::dictionary::apply(&settings, "Open cal eema."),
            "Open Kalima."
        );
    }

    #[test]
    fn a_word_already_in_the_dictionary_is_not_learned_twice() {
        // The old "Learn from my fixes" switch no longer decides anything.
        let mut settings = AppSettings {
            learn_from_fixes: false,
            ..crate::settings::get_default_settings()
        };
        assert!(learn_correction(&mut settings, "cal eema".into(), "Kalima".into()).unwrap());
        assert!(!learn_correction(&mut settings, "cal eema".into(), "Kalima".into()).unwrap());
        // The same word written another way is a new fix.
        assert!(learn_correction(&mut settings, "cal eema".into(), "KALIMA".into()).unwrap());
    }
}
