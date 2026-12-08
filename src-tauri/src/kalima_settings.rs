//! Setter for the settings Kalima's Settings page added (Bar, Pasting, App).
//! One command for all of them: each is a plain value with no side effects
//! beyond what the code reading it does.

use crate::settings::{self, AppSettings};
use serde::Deserialize;
use specta::Type;
use tauri::{AppHandle, Emitter};

/// A switch or a choice.
#[derive(Deserialize, Type, Clone, Debug)]
#[serde(untagged)]
pub enum KalimaSettingValue {
    Bool(bool),
    Text(String),
}

impl From<KalimaSettingValue> for serde_json::Value {
    fn from(v: KalimaSettingValue) -> Self {
        match v {
            KalimaSettingValue::Bool(b) => serde_json::Value::Bool(b),
            KalimaSettingValue::Text(t) => serde_json::Value::String(t),
        }
    }
}

/// Settings this command may change.
const KEYS: [&str; 5] = [
    "overlay_keep_on_screen",
    "overlay_show_chips",
    "paste_where_started",
    "text_size",
    "app_language_follows_main",
];

/// Write `value` into `key` of `settings`, through serde so the field keeps
/// its type. Fails for an unknown key or a value of the wrong type.
pub fn apply(
    settings: &AppSettings,
    key: &str,
    value: serde_json::Value,
) -> Result<AppSettings, String> {
    if !KEYS.contains(&key) {
        return Err(format!("Unknown setting '{key}'"));
    }
    let mut json = serde_json::to_value(settings).map_err(|e| e.to_string())?;
    json[key] = value;
    serde_json::from_value(json).map_err(|e| format!("Invalid value for '{key}': {e}"))
}

#[tauri::command]
#[specta::specta]
pub fn change_kalima_setting(
    app: AppHandle,
    key: String,
    value: KalimaSettingValue,
) -> Result<(), String> {
    let value: serde_json::Value = value.into();
    let updated = apply(&settings::get_settings(&app), &key, value.clone())?;
    settings::write_settings(&app, updated);
    if key == "overlay_keep_on_screen" || key == "overlay_show_chips" {
        crate::overlay::apply_rest_setting(&app);
    }
    let _ = app.emit(
        "settings-changed",
        serde_json::json!({ "setting": key, "value": value }),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::apply;
    use crate::settings::{get_default_settings, TextSize};
    use serde_json::json;

    #[test]
    fn applies_known_keys_with_their_types() {
        let s = get_default_settings();
        let s = apply(&s, "text_size", json!("larger")).unwrap();
        assert_eq!(s.text_size, TextSize::Larger);
        let s = apply(&s, "overlay_keep_on_screen", json!(true)).unwrap();
        assert!(s.overlay_keep_on_screen);
    }

    #[test]
    fn rejects_unknown_keys_and_wrong_types() {
        let s = get_default_settings();
        assert!(apply(&s, "selected_model", json!("x")).is_err());
        assert!(apply(&s, "paste_where_started", json!("yes")).is_err());
    }
}
