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
    Number(u8),
    Text(String),
}

impl From<KalimaSettingValue> for serde_json::Value {
    fn from(v: KalimaSettingValue) -> Self {
        match v {
            KalimaSettingValue::Bool(b) => serde_json::Value::Bool(b),
            KalimaSettingValue::Number(n) => n.into(),
            KalimaSettingValue::Text(t) => serde_json::Value::String(t),
        }
    }
}

/// Settings this command may change.
const KEYS: [&str; 18] = [
    "overlay_keep_on_screen",
    "overlay_show_chips",
    "bar_shows",
    "bar_color",
    "bar_size",
    "bar_mark",
    "bar_weight",
    "bar_glow",
    "bar_solid",
    "bar_motion",
    "bar_text",
    "bar_scale",
    "bar_side",
    "bar_line",
    "accent_color",
    "paste_where_started",
    "text_size",
    "app_language_follows_main",
];

/// A colour as the pages read it: `#rrggbb`.
fn is_hex_colour(text: &str) -> bool {
    text.strip_prefix('#')
        .is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// The colours are free text in the store, so they are checked here.
fn is_allowed(key: &str, value: &serde_json::Value) -> bool {
    let text = value.as_str().unwrap_or_default();
    match key {
        "accent_color" => is_hex_colour(text),
        "bar_color" => matches!(text, "black" | "white" | "app") || is_hex_colour(text),
        "bar_mark" => matches!(text, "auto" | "app") || is_hex_colour(text),
        // See-through, never gone.
        "bar_solid" => value.as_u64().is_some_and(|n| (40..=100).contains(&n)),
        "bar_scale" => value
            .as_u64()
            .is_some_and(|n| n == 0 || (70..=140).contains(&n)),
        "bar_side" => value.as_u64().is_some_and(|n| (40..=120).contains(&n)),
        _ => true,
    }
}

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
    if !is_allowed(key, &value) {
        return Err(format!("Invalid value for '{key}'"));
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
    use crate::settings::{
        get_default_settings, BarGlow, BarLine, BarMotion, BarShows, BarSize, BarWeight, TextSize,
    };
    use serde_json::json;

    #[test]
    fn applies_known_keys_with_their_types() {
        let s = get_default_settings();
        let s = apply(&s, "text_size", json!("larger")).unwrap();
        assert_eq!(s.text_size, TextSize::Larger);
        let s = apply(&s, "overlay_keep_on_screen", json!(true)).unwrap();
        assert!(s.overlay_keep_on_screen);
        let s = apply(&s, "bar_size", json!("large")).unwrap();
        assert_eq!(s.bar_size, BarSize::Large);
        let s = apply(&s, "bar_shows", json!("style")).unwrap();
        assert_eq!(s.bar_shows, BarShows::Style);
    }

    #[test]
    fn takes_only_real_colours() {
        let s = get_default_settings();
        for good in ["#17a65b", "#FFFFFF"] {
            assert!(apply(&s, "accent_color", json!(good)).is_ok());
            assert!(apply(&s, "bar_color", json!(good)).is_ok());
        }
        for word in ["black", "white", "app"] {
            assert!(apply(&s, "bar_color", json!(word)).is_ok());
            assert!(apply(&s, "accent_color", json!(word)).is_err());
        }
        for bad in ["", "#fff", "red", "#17a65g", "#17a65b;}"] {
            assert!(apply(&s, "accent_color", json!(bad)).is_err(), "{bad}");
            assert!(apply(&s, "bar_color", json!(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_store_from_before_the_colours_keeps_kalimas_own() {
        let mut old = serde_json::to_value(get_default_settings()).unwrap();
        for key in [
            "accent_color",
            "bar_color",
            "bar_size",
            "bar_shows",
            "bar_mark",
            "bar_weight",
            "bar_glow",
            "bar_solid",
            "bar_motion",
            "bar_text",
            "bar_scale",
            "bar_side",
            "bar_line",
        ] {
            old.as_object_mut().unwrap().remove(key);
        }
        let s: crate::settings::AppSettings = serde_json::from_value(old).unwrap();
        assert_eq!(s.accent_color, "#ff6a1a");
        assert_eq!(s.bar_color, "black");
        assert_eq!(s.bar_size, BarSize::Regular);
        assert_eq!(s.bar_shows, BarShows::Both);
        assert_eq!(s.bar_mark, "auto");
        assert_eq!(s.bar_weight, BarWeight::Regular);
        assert_eq!(s.bar_glow, BarGlow::Soft);
        assert_eq!(s.bar_solid, 100);
        assert_eq!(s.bar_motion, BarMotion::Lively);
        assert_eq!(s.bar_text, BarSize::Regular);
        assert_eq!(s.bar_side, 48);
        assert_eq!(s.bar_line, BarLine::Needed);
        assert_eq!(s.bar_scale(), 1.0);
    }

    #[test]
    fn the_size_picked_before_the_slider_stays() {
        let s = apply(&get_default_settings(), "bar_size", json!("large")).unwrap();
        assert_eq!(s.bar_scale(), 1.2);
        let s = apply(&s, "bar_scale", json!(90)).unwrap();
        assert_eq!(s.bar_scale(), 0.9);
        let s = apply(&s, "bar_scale", json!(0)).unwrap();
        assert_eq!(s.bar_scale(), 1.2);
        for bad in [json!(69), json!(141), json!("90")] {
            assert!(apply(&s, "bar_scale", bad).is_err());
        }
        assert!(apply(&s, "bar_side", json!(39)).is_err());
        assert!(apply(&s, "bar_side", json!(121)).is_err());
    }

    #[test]
    fn styles_the_bar_within_bounds() {
        let s = get_default_settings();
        let s = apply(&s, "bar_solid", json!(60)).unwrap();
        assert_eq!(s.bar_solid, 60);
        for bad in [json!(0), json!(39), json!(101), json!("60"), json!(true)] {
            assert!(apply(&s, "bar_solid", bad).is_err());
        }
        for good in ["auto", "app", "#17a65b"] {
            assert!(apply(&s, "bar_mark", json!(good)).is_ok());
        }
        for bad in ["", "black", "#17a65b;}"] {
            assert!(apply(&s, "bar_mark", json!(bad)).is_err(), "{bad}");
        }
        assert!(apply(&s, "bar_glow", json!("blinding")).is_err());
        let s = apply(&s, "bar_motion", json!("calm")).unwrap();
        assert_eq!(s.bar_motion, BarMotion::Calm);
    }

    #[test]
    fn rejects_unknown_keys_and_wrong_types() {
        let s = get_default_settings();
        assert!(apply(&s, "selected_model", json!("x")).is_err());
        assert!(apply(&s, "paste_where_started", json!("yes")).is_err());
    }
}
