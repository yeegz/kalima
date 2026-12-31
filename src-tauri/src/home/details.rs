//! What Home shows about each take besides its words: how long you talked,
//! the app the words went to, the model that heard them, how long Kalima
//! took, the style, and whether anything left the Mac.

use crate::kalima_styles::TakeApp;
use crate::managers::model::ModelManager;
use crate::managers::transcription::TranscriptionManager;
use crate::settings::{AppSettings, PostProcessProvider, APPLE_INTELLIGENCE_PROVIDER_ID};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager};

/// Who tidied a take: the style it was written in and the provider that ran
/// it. `cloud` means the text (never the audio) left this Mac.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tidy {
    pub style_name: Option<String>,
    pub provider: String,
    pub cloud: bool,
}

impl Tidy {
    /// The tidy-up `settings` just ran: its selected style and provider.
    pub fn from_settings(settings: &AppSettings) -> Option<Self> {
        let provider = settings.active_post_process_provider()?;
        let style_name = settings
            .post_process_selected_prompt_id
            .as_ref()
            .and_then(|id| settings.post_process_prompts.iter().find(|p| &p.id == id))
            .map(|p| p.name.clone());
        // A server here that passes the words on to Ollama's.
        let passed_on = settings
            .post_process_models
            .get(&provider.id)
            .is_some_and(|model| crate::local_llm::runs_elsewhere(model));
        Some(Self {
            style_name,
            provider: if passed_on && !is_cloud_provider(provider) {
                "Ollama".to_string()
            } else {
                provider.label.clone()
            },
            cloud: passed_on || is_cloud_provider(provider),
        })
    }
}

/// The facts saved with a history entry. Every field is optional: entries
/// from before Kalima recorded them have none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TakeDetails {
    pub duration_ms: Option<i64>,
    pub app: Option<TakeApp>,
    pub model_id: Option<String>,
    pub model_name: Option<String>,
    pub processing_ms: Option<i64>,
    pub style_name: Option<String>,
    pub tidied_by: Option<String>,
    /// Some(false): recorded, and nothing left the Mac.
    pub sent_to_cloud: Option<bool>,
    pub raw_transcription_text: Option<String>,
}

impl TakeDetails {
    /// A dictation: `samples` of 16 kHz audio, typed into `app`, done
    /// `processing` after the key was released.
    pub fn for_take(
        model: (Option<String>, Option<String>),
        samples: usize,
        target: Option<TakeApp>,
        processing: Duration,
        tidy: Option<Tidy>,
    ) -> Self {
        Self {
            duration_ms: Some(samples_to_ms(samples)),
            app: target,
            ..Self::for_retry(model, processing, tidy)
        }
    }

    /// A take written again from its recording: the model and tidy-up change,
    /// the talking time and app stay as they were.
    pub fn for_retry(
        (model_id, model_name): (Option<String>, Option<String>),
        processing: Duration,
        tidy: Option<Tidy>,
    ) -> Self {
        Self {
            duration_ms: None,
            app: None,
            model_id,
            model_name,
            processing_ms: Some(processing.as_millis().min(i64::MAX as u128) as i64),
            style_name: tidy.as_ref().and_then(|t| t.style_name.clone()),
            tidied_by: tidy.as_ref().map(|t| t.provider.clone()),
            sent_to_cloud: Some(tidy.as_ref().is_some_and(|t| t.cloud)),
            raw_transcription_text: None,
        }
    }
}

/// Milliseconds of 16 kHz audio.
pub fn samples_to_ms(samples: usize) -> i64 {
    let rate = crate::audio_toolkit::constants::WHISPER_SAMPLE_RATE as u64;
    (samples as u64 * 1000 / rate) as i64
}

/// The loaded model (what actually heard it), else the selected one.
pub fn current_model(app: &AppHandle) -> (Option<String>, Option<String>) {
    let id = app
        .try_state::<Arc<TranscriptionManager>>()
        .and_then(|tm| tm.get_current_model())
        .or_else(|| {
            let selected = crate::settings::get_settings(app).selected_model;
            (!selected.is_empty()).then_some(selected)
        });
    let name = id.as_ref().and_then(|id| {
        app.try_state::<Arc<ModelManager>>()
            .and_then(|mm| mm.get_model_info(id))
            .map(|m| m.name)
    });
    (id, name)
}

/// Whether text sent to `provider` leaves this Mac. Apple Intelligence and
/// a server on this machine keep it here.
pub fn is_cloud_provider(provider: &PostProcessProvider) -> bool {
    if provider.id == APPLE_INTELLIGENCE_PROVIDER_ID {
        return false;
    }
    let Ok(url) = reqwest::Url::parse(&provider.base_url) else {
        return true;
    };
    let Some(host) = url.host_str() else {
        return true;
    };
    let address = host.trim_matches(['[', ']']).parse::<std::net::IpAddr>();
    !(host == "localhost"
        || host.ends_with(".localhost")
        || address.is_ok_and(|ip| ip.is_loopback() || ip.is_unspecified()))
}

/// Words in `text`, for the week line. Spaces separate words; Chinese and
/// Japanese characters count one each, as typing them would. Lone
/// punctuation is not a word.
pub fn count_words(text: &str) -> u32 {
    let mut words = 0u32;
    for token in text.split_whitespace() {
        let mut in_run = false;
        for c in token.chars() {
            if is_cjk(c) && c.is_alphabetic() {
                words += 1;
                in_run = false;
            } else if c.is_alphanumeric() {
                if !in_run {
                    words += 1;
                    in_run = true;
                }
            }
        }
    }
    words
}

fn is_cjk(c: char) -> bool {
    matches!(c as u32,
        0x3040..=0x30FF   // Hiragana, Katakana
        | 0x3400..=0x4DBF // CJK Extension A
        | 0x4E00..=0x9FFF // CJK Unified Ideographs
        | 0xF900..=0xFAFF // CJK Compatibility Ideographs
        | 0x20000..=0x2FA1F)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn provider(id: &str, base_url: &str) -> PostProcessProvider {
        PostProcessProvider {
            id: id.into(),
            label: id.into(),
            base_url: base_url.into(),
            allow_base_url_edit: false,
            models_endpoint: None,
            supports_structured_output: false,
            api_format: Default::default(),
        }
    }

    #[test]
    fn counts_words_in_spaced_and_unspaced_scripts() {
        assert_eq!(count_words(""), 0);
        assert_eq!(count_words("  \n "), 0);
        assert_eq!(count_words("Hi Sara, I looked at the draft."), 7);
        assert_eq!(count_words("For tomorrow:\n- Call the bank"), 5);
        assert_eq!(count_words("بكرة الاجتماع الساعة عشرة، صح؟"), 5);
        assert_eq!(count_words("Send me the PR link، وبعدين نتكلم."), 7);
        assert_eq!(count_words("don't stop — it's 3pm"), 4);
        assert_eq!(count_words("我们明天见"), 5);
        assert_eq!(count_words("今日はOKです"), 6);
    }

    #[test]
    fn only_remote_providers_count_as_cloud() {
        assert!(!is_cloud_provider(&provider(
            APPLE_INTELLIGENCE_PROVIDER_ID,
            "apple-intelligence://local"
        )));
        assert!(!is_cloud_provider(&provider(
            "custom",
            "http://localhost:11434/v1"
        )));
        assert!(!is_cloud_provider(&provider(
            "custom",
            "http://127.0.0.1:8080"
        )));
        assert!(!is_cloud_provider(&provider(
            "custom",
            "http://[::1]:8080/v1"
        )));
        assert!(is_cloud_provider(&provider(
            "custom",
            "http://studio.local/v1"
        )));
        assert!(is_cloud_provider(&provider(
            "groq",
            "https://api.groq.com/openai/v1"
        )));
        assert!(is_cloud_provider(&provider(
            "custom",
            "https://user@localhost.example.com/v1"
        )));
    }

    #[test]
    fn talking_time_comes_from_the_sample_count() {
        assert_eq!(samples_to_ms(0), 0);
        assert_eq!(samples_to_ms(16_000), 1000);
        assert_eq!(samples_to_ms(8_000 + 16_000 * 41), 41_500);
    }
}
