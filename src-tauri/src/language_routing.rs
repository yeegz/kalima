//! Per-language model routing (Kalima): each language the person speaks can
//! have its own speech model. Settings › Languages and the Models page set
//! `language_models`; this module decides which model a recording uses.
//!
//! - **Manual** (`selected_language` is a code): that language's model.
//! - **Automatic** (`selected_language` is `"auto"`): before the audio, the
//!   model already loaded if it serves one of the languages, else the first
//!   language's model. When the languages need different models, the
//!   language is detected once per recording and that language's model runs.
//!
//! A language without a model of its own, or whose model isn't downloaded,
//! uses `selected_model`, the default, so nothing breaks while a download is
//! still under way.
//!
//! Everything here is pure; `TranscriptionManager` does the loading.

use std::collections::{BTreeSet, HashMap};

use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::chinese_script::ChineseVariety;
use crate::settings::{AppSettings, ChineseScript};

/// How someone speaks one language: dialect (a registry code such as `arz`),
/// accent (a region such as `EG`) and script (`Hans`, `Hant`, `Cyrl`…).
/// `None` everywhere is "Any accent".
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq, Type)]
pub struct LanguageVariety {
    #[serde(default)]
    pub dialect: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub script: Option<String>,
}

impl LanguageVariety {
    /// Nothing chosen: stored as no entry at all.
    pub fn is_any(&self) -> bool {
        self.dialect.is_none() && self.region.is_none() && self.script.is_none()
    }
}

/// A settings key for a language, however it was spelled (`en-US` → `en`).
pub fn language_key(language: &str) -> String {
    crate::catalog::language_identity(language)
}

/// The inputs routing reads from settings.
pub struct Routing<'a> {
    /// `"auto"` (Automatic) or a language code (Manual).
    pub selected_language: &'a str,
    pub spoken_languages: &'a [String],
    pub language_models: &'a HashMap<String, String>,
    /// The fallback model.
    pub default_model: &'a str,
}

impl<'a> Routing<'a> {
    pub fn from_settings(settings: &'a AppSettings) -> Self {
        Self {
            selected_language: &settings.selected_language,
            spoken_languages: &settings.spoken_languages,
            language_models: &settings.language_models,
            default_model: &settings.selected_model,
        }
    }

    fn is_automatic(&self) -> bool {
        self.selected_language == "auto"
    }

    /// The model `language` is dictated with: its own if it has one on the
    /// Mac, else the default.
    pub fn model_for(&self, language: &str, is_downloaded: &impl Fn(&str) -> bool) -> String {
        self.language_models
            .get(&language_key(language))
            .filter(|id| !id.is_empty() && is_downloaded(id))
            .cloned()
            .unwrap_or_else(|| self.default_model.to_string())
    }

    /// Every model the spoken languages route to, in language order, one each.
    fn routed_models(&self, is_downloaded: &impl Fn(&str) -> bool) -> Vec<String> {
        let mut models: Vec<String> = Vec::new();
        for language in self.spoken_languages {
            let model = self.model_for(language, is_downloaded);
            if !models.contains(&model) {
                models.push(model);
            }
        }
        models
    }

    /// The model to load before any audio. `loaded` is the model in memory,
    /// kept in Automatic when it serves one of the languages, so speaking the
    /// same language twice never reloads.
    pub fn recording_model(
        &self,
        loaded: Option<&str>,
        is_downloaded: &impl Fn(&str) -> bool,
    ) -> String {
        if !self.is_automatic() {
            return self.model_for(self.selected_language, is_downloaded);
        }
        let routed = self.routed_models(is_downloaded);
        if let Some(loaded) = loaded {
            if routed.iter().any(|m| m == loaded) {
                return loaded.to_string();
            }
        }
        routed
            .into_iter()
            .next()
            .unwrap_or_else(|| self.default_model.to_string())
    }

    /// Whether a recording has to detect its language to pick a model:
    /// Automatic, with languages on different models.
    pub fn needs_detection(&self, is_downloaded: &impl Fn(&str) -> bool) -> bool {
        self.is_automatic() && self.routed_models(is_downloaded).len() > 1
    }

    /// The model for a recording whose language was detected as `detected`
    /// (`None`: detection couldn't decide, so the first language's).
    pub fn model_after_detection(
        &self,
        detected: Option<&str>,
        is_downloaded: &impl Fn(&str) -> bool,
    ) -> String {
        match detected.or(self.spoken_languages.first().map(String::as_str)) {
            Some(language) => self.model_for(language, is_downloaded),
            None => self.default_model.to_string(),
        }
    }

    /// The spoken languages a recording's detection chooses between, one per
    /// language, in preference order.
    pub fn detection_languages(&self) -> Vec<String> {
        let mut seen = BTreeSet::new();
        self.spoken_languages
            .iter()
            .filter(|l| seen.insert(language_key(l)))
            .cloned()
            .collect()
    }
}

/// "Use for all my languages": every spoken language `supports` says the
/// model hears, in order. Languages it can't hear keep what they had.
pub fn languages_for_all(
    spoken_languages: &[String],
    supports: impl Fn(&str) -> bool,
) -> Vec<String> {
    spoken_languages
        .iter()
        .filter(|l| supports(l))
        .map(|l| language_key(l))
        .collect()
}

// ───────────────────────── varieties ─────────────────────────

#[derive(Deserialize)]
struct VarietyFile {
    #[serde(default)]
    dialects: Vec<Dialect>,
    #[serde(default)]
    regions: Vec<String>,
}

#[derive(Deserialize)]
struct Dialect {
    code: String,
    #[serde(default)]
    en: String,
    #[serde(default)]
    native: String,
}

/// Dialects, accents and scripts for 101 languages; shared with the
/// frontend (generated by scripts/build-kalima-language-data.py).
static VARIETIES: Lazy<HashMap<String, VarietyFile>> = Lazy::new(|| {
    serde_json::from_str(include_str!("../../src/lib/languages/varieties.json")).unwrap_or_default()
});

/// Context for a model that takes prompts: a known dialect in its own
/// language, and an accent as a standard language-region tag.
pub fn variety_prompt(language: &str, variety: &LanguageVariety) -> Option<String> {
    let language = language_key(language);
    let choices = VARIETIES.get(&language)?;
    let dialect = variety
        .dialect
        .as_deref()
        .and_then(|code| choices.dialects.iter().find(|d| d.code == code))
        .map(|d| {
            if d.native.is_empty() {
                d.en.as_str()
            } else {
                &d.native
            }
        })
        .filter(|name| !name.is_empty());
    let accent = variety
        .region
        .as_ref()
        .filter(|code| choices.regions.contains(code))
        .map(|region| format!("{language}-{region}"));
    match (dialect, accent) {
        (Some(name), Some(accent)) => Some(format!("{name} ({accent})")),
        (Some(name), None) => Some(name.to_string()),
        (None, accent) => accent,
    }
}

/// The Chinese script a Chinese variety means, when it says: Simplified,
/// Traditional in Hong Kong's forms, or Traditional in Taiwan's.
pub fn chinese_script_for(variety: &LanguageVariety) -> Option<ChineseScript> {
    let region = variety.region.as_deref();
    match variety.script.as_deref() {
        Some("Hans") => Some(ChineseScript::Simplified),
        Some("Hant") if region == Some("HK") => Some(ChineseScript::TraditionalHk),
        Some("Hant") => Some(ChineseScript::TraditionalTw),
        // "Usual": how the region writes it.
        _ => match region {
            Some("CN") => Some(ChineseScript::Simplified),
            Some("HK") => Some(ChineseScript::TraditionalHk),
            Some("TW") => Some(ChineseScript::TraditionalTw),
            _ => None,
        },
    }
}

/// Keep the legacy script when the user hasn't made a per-language choice.
pub fn chinese_output_script(settings: &AppSettings, language: ChineseVariety) -> ChineseScript {
    let code = match language {
        ChineseVariety::Mandarin => "zh",
        ChineseVariety::Cantonese => "yue",
    };
    settings
        .language_varieties
        .get(code)
        .map_or(settings.chinese_script, |choice| {
            chinese_script_for(choice).unwrap_or(ChineseScript::AsTranscribed)
        })
}

/// The prompt hint for a recording in `language`, from the variety chosen
/// for it.
pub fn prompt_for(settings: &AppSettings, language: Option<&str>) -> Option<String> {
    let language = language?;
    let variety = settings.language_varieties.get(&language_key(language))?;
    variety_prompt(language, variety)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(list: &[&str]) -> Vec<String> {
        list.iter().map(|c| c.to_string()).collect()
    }

    fn assigned(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(l, m)| (l.to_string(), m.to_string()))
            .collect()
    }

    fn on_mac(ids: &'static [&'static str]) -> impl Fn(&str) -> bool {
        move |id| ids.contains(&id)
    }

    #[test]
    fn manual_uses_the_chosen_languages_model() {
        let spoken = codes(&["en", "ar"]);
        let models = assigned(&[("en", "parakeet"), ("ar", "cohere-ar")]);
        let routing = Routing {
            selected_language: "ar",
            spoken_languages: &spoken,
            language_models: &models,
            default_model: "whisper",
        };
        let all = on_mac(&["parakeet", "cohere-ar", "whisper"]);
        assert_eq!(routing.recording_model(Some("parakeet"), &all), "cohere-ar");
        assert!(!routing.needs_detection(&all));
    }

    #[test]
    fn a_model_not_on_the_mac_falls_back_to_the_default() {
        let spoken = codes(&["en", "de"]);
        let models = assigned(&[("de", "parakeet-ultra")]);
        let routing = Routing {
            selected_language: "de",
            spoken_languages: &spoken,
            language_models: &models,
            default_model: "whisper",
        };
        let without = on_mac(&["whisper"]);
        assert_eq!(routing.recording_model(None, &without), "whisper");
        let with = on_mac(&["whisper", "parakeet-ultra"]);
        assert_eq!(routing.recording_model(None, &with), "parakeet-ultra");
    }

    #[test]
    fn automatic_detects_only_when_languages_use_different_models() {
        let spoken = codes(&["en", "ar"]);
        let same = assigned(&[("en", "cohere-ar"), ("ar", "cohere-ar")]);
        let all = on_mac(&["parakeet", "cohere-ar", "whisper"]);
        let routing = Routing {
            selected_language: "auto",
            spoken_languages: &spoken,
            language_models: &same,
            default_model: "whisper",
        };
        assert!(!routing.needs_detection(&all));
        assert_eq!(routing.recording_model(None, &all), "cohere-ar");

        let split = assigned(&[("en", "parakeet"), ("ar", "cohere-ar")]);
        let routing = Routing {
            language_models: &split,
            ..routing
        };
        assert!(routing.needs_detection(&all));
        // Neither downloaded yet: both fall back to the default.
        assert!(!routing.needs_detection(&on_mac(&["whisper"])));
        // One downloaded: English on its own, Arabic on the default.
        assert!(routing.needs_detection(&on_mac(&["parakeet", "whisper"])));
    }

    #[test]
    fn automatic_keeps_a_loaded_model_that_serves_a_language() {
        let spoken = codes(&["en", "ar"]);
        let models = assigned(&[("en", "parakeet"), ("ar", "cohere-ar")]);
        let routing = Routing {
            selected_language: "auto",
            spoken_languages: &spoken,
            language_models: &models,
            default_model: "whisper",
        };
        let all = on_mac(&["parakeet", "cohere-ar", "whisper"]);
        assert_eq!(
            routing.recording_model(Some("cohere-ar"), &all),
            "cohere-ar"
        );
        // The loaded model serves none of them: the first language's.
        assert_eq!(routing.recording_model(Some("whisper"), &all), "parakeet");
        assert_eq!(routing.recording_model(None, &all), "parakeet");
    }

    #[test]
    fn detection_picks_the_detected_languages_model() {
        let spoken = codes(&["en", "ar"]);
        let models = assigned(&[("en", "parakeet"), ("ar", "cohere-ar")]);
        let routing = Routing {
            selected_language: "auto",
            spoken_languages: &spoken,
            language_models: &models,
            default_model: "whisper",
        };
        let all = on_mac(&["parakeet", "cohere-ar", "whisper"]);
        assert_eq!(routing.model_after_detection(Some("ar"), &all), "cohere-ar");
        assert_eq!(
            routing.model_after_detection(Some("en-US"), &all),
            "parakeet"
        );
        // Undecided: the first language's model.
        assert_eq!(routing.model_after_detection(None, &all), "parakeet");
        // A language without a model of its own: the default.
        assert_eq!(routing.model_after_detection(Some("fr"), &all), "whisper");
    }

    #[test]
    fn no_languages_means_the_default() {
        let models = HashMap::new();
        let routing = Routing {
            selected_language: "auto",
            spoken_languages: &[],
            language_models: &models,
            default_model: "whisper",
        };
        let all = on_mac(&["whisper"]);
        assert_eq!(routing.recording_model(None, &all), "whisper");
        assert!(!routing.needs_detection(&all));
    }

    #[test]
    fn use_for_all_skips_languages_the_model_cant_hear() {
        let spoken = codes(&["en", "ar", "de"]);
        assert_eq!(
            languages_for_all(&spoken, |l| l != "de"),
            codes(&["en", "ar"])
        );
    }

    #[test]
    fn a_dialect_becomes_a_prompt_in_its_own_language() {
        let egyptian = LanguageVariety {
            dialect: Some("arz".into()),
            region: Some("EG".into()),
            script: None,
        };
        assert_eq!(
            variety_prompt("ar", &egyptian).as_deref(),
            Some("المصرية (ar-EG)")
        );
        let accent_only = LanguageVariety {
            region: Some("GB".into()),
            ..Default::default()
        };
        assert_eq!(variety_prompt("en", &accent_only).as_deref(), Some("en-GB"));
        let unknown = LanguageVariety {
            dialect: Some("xxx".into()),
            ..Default::default()
        };
        assert_eq!(variety_prompt("ar", &unknown), None);
    }

    #[test]
    fn chinese_varieties_pick_the_script() {
        let hk = LanguageVariety {
            region: Some("HK".into()),
            script: Some("Hant".into()),
            ..Default::default()
        };
        assert_eq!(chinese_script_for(&hk), Some(ChineseScript::TraditionalHk));
        let tw = LanguageVariety {
            script: Some("Hant".into()),
            ..Default::default()
        };
        assert_eq!(chinese_script_for(&tw), Some(ChineseScript::TraditionalTw));
        let cn = LanguageVariety {
            region: Some("CN".into()),
            ..Default::default()
        };
        assert_eq!(chinese_script_for(&cn), Some(ChineseScript::Simplified));
        assert_eq!(chinese_script_for(&LanguageVariety::default()), None);
    }
}
