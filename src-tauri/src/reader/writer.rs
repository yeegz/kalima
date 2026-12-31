//! Who writes the suggested answers: always a model on this computer, because
//! what other people say isn't sent anywhere. Apple Intelligence where there is
//! one, otherwise a model in Ollama, LM Studio or llama.cpp.

use super::AnswerTrouble;
use crate::local_llm::{self, DiscoveredLocalProvider};
use crate::settings::PostProcessApiFormat;
use log::warn;
use serde_json::{json, Value};
use std::time::Duration;
use tauri::AppHandle;

/// Someone is waiting. The first answer may have to load the model.
const PATIENCE: Duration = Duration::from_secs(45);

#[derive(Clone, Debug, PartialEq)]
pub enum Writer {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    Apple,
    Server(Server),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Server {
    /// "Ollama", "LM Studio".
    name: String,
    base_url: String,
    key: String,
    model: String,
}

impl Writer {
    /// The one to use now, or none.
    pub async fn find(app: &AppHandle) -> Option<Self> {
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        if crate::apple_intelligence::check_apple_intelligence_availability() {
            return Some(Self::Apple);
        }
        let settings = crate::settings::get_settings(app);
        // What they set up for tidying text comes first.
        let theirs = settings
            .active_post_process_provider()
            .filter(|p| p.api_format == PostProcessApiFormat::OpenAi)
            .and_then(|p| {
                Some(Server {
                    name: p.label.clone(),
                    base_url: p.base_url.trim_end_matches('/').to_string(),
                    key: (settings.post_process_api_keys.get(&p.id).cloned()).unwrap_or_default(),
                    model: (settings.post_process_models.get(&p.id))
                        .filter(|m| !m.trim().is_empty())?
                        .clone(),
                })
            });
        choose(theirs, &local_llm::discover().await.providers).map(Self::Server)
    }

    /// What people know it as.
    pub fn name(&self) -> String {
        match self {
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            Self::Apple => "Apple Intelligence".into(),
            Self::Server(s) => format!("{} ({})", s.name, s.model),
        }
    }

    /// Has it ready before the first question.
    pub async fn warm(&self) {
        match self {
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            Self::Apple => crate::apple_intelligence::prewarm(),
            Self::Server(s) => {
                if let Err(e) = s.ask("Say OK.", "OK?", 1).await {
                    warn!(
                        "Script reader: {} isn't ready ({})",
                        s.name,
                        crate::llm_client::error_for_log(&e)
                    );
                }
            }
        }
    }

    /// Waits for it: not on the runtime's own threads.
    pub fn write(&self, system: &str, request: &str, limit: i32) -> Result<String, AnswerTrouble> {
        match self {
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            Self::Apple => {
                use crate::apple_intelligence as model;
                let _first = model::GoesFirst::now();
                model::answer_question(system, request, limit)
            }
            Self::Server(s) => tauri::async_runtime::block_on(s.ask(system, request, limit)),
        }
        .map_err(|e| {
            warn!(
                "Script reader: no answer ({})",
                crate::llm_client::error_for_log(&e)
            );
            AnswerTrouble::Failed
        })
    }
}

/// Theirs if it runs here, otherwise the first model there is.
fn choose(theirs: Option<Server>, found: &[DiscoveredLocalProvider]) -> Option<Server> {
    let known = |s: &Server| {
        // Ollama's own list says which of its models run elsewhere, whatever
        // they are called: they aren't in `found`.
        let port = |url: &str| reqwest::Url::parse(url).ok()?.port_or_known_default();
        found
            .iter()
            .find(|p| p.reachable && port(&p.base_url) == port(&s.base_url))
            .is_none_or(|p| {
                let full = format!("{}:latest", s.model);
                p.models.iter().any(|m| *m == s.model || *m == full)
            })
    };
    let here = |s: &Server| {
        local_llm::is_loopback(&s.base_url) && !local_llm::runs_elsewhere(&s.model) && known(s)
    };
    theirs.filter(here).or_else(|| {
        found.iter().filter(|p| p.reachable).find_map(|p| {
            Some(Server {
                name: p.label.trim_end_matches(" (Local)").to_string(),
                base_url: p.base_url.clone(),
                key: String::new(),
                model: p.models.iter().find(|m| talks(m))?.clone(),
            })
        })
    })
}

/// Whether it can hold a conversation, as far as its name tells.
fn talks(model: &str) -> bool {
    const OTHER: [&str; 9] = [
        "embed", "bge-", "minilm", "rerank", "whisper", "-ocr", "guard", "clip", "tts",
    ];
    let name = model.to_lowercase();
    !local_llm::runs_elsewhere(model) && !OTHER.iter().any(|o| name.contains(o))
}

impl Server {
    async fn ask(&self, system: &str, request: &str, limit: i32) -> Result<String, String> {
        // Straight to this computer: no proxy, and no being sent on.
        let client = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(2))
            .timeout(PATIENCE)
            .build()
            .map_err(|e| e.to_string())?;
        let mut body = json!({
            "model": self.model,
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": request },
            ],
            "stream": false,
            "temperature": 0,
            "max_tokens": limit,
            "reasoning_effort": "none",
        });
        // Not every server knows how to be told not to think first, and some
        // models can't stop: those get room for it.
        for room in [limit, limit, limit + 1500] {
            body["max_tokens"] = json!(room);
            let mut ask = client.post(format!("{}/chat/completions", self.base_url));
            if !self.key.trim().is_empty() {
                ask = ask.bearer_auth(self.key.trim());
            }
            let reply = ask.json(&body).send().await.map_err(|e| e.to_string())?;
            let status = reply.status();
            if matches!(status.as_u16(), 400 | 422) && body.get("reasoning_effort").is_some() {
                body.as_object_mut().map(|b| b.remove("reasoning_effort"));
                continue;
            }
            if !status.is_success() {
                return Err(format!("it said {status}"));
            }
            let reply: Value = reply.json().await.map_err(|e| e.to_string())?;
            let said = without_thinking(
                reply["choices"][0]["message"]["content"]
                    .as_str()
                    .unwrap_or_default(),
            );
            if !said.is_empty() || limit <= 1 {
                return Ok(said.to_string());
            }
        }
        Err("it wrote nothing".into())
    }
}

/// The reply without what a model wrote while thinking.
fn without_thinking(reply: &str) -> &str {
    let after = match reply.rsplit_once("</think>") {
        Some((_, after)) => after,
        // Cut off while still thinking.
        None if reply.trim_start().starts_with("<think>") => "",
        None => reply,
    };
    after.trim()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write as _};
    use std::net::TcpListener;

    fn found(port: u16, models: &[&str]) -> DiscoveredLocalProvider {
        DiscoveredLocalProvider {
            id: "ollama".into(),
            label: "Ollama (Local)".into(),
            base_url: format!("http://127.0.0.1:{port}/v1"),
            reachable: true,
            models: models.iter().map(|m| m.to_string()).collect(),
        }
    }

    fn theirs(base_url: &str, model: &str) -> Option<Server> {
        Some(Server {
            name: "Custom".into(),
            base_url: base_url.into(),
            key: String::new(),
            model: model.into(),
        })
    }

    #[test]
    fn only_a_model_on_this_computer_is_asked() {
        let ollama = [found(11434, &["nomic-embed-text:latest", "qwen2.5:3b"])];
        let local = "http://localhost:11434/v1";
        let model = |t, f: &[_]| choose(t, f).map(|s| s.model);
        assert_eq!(
            model(theirs(local, "qwen2.5:3b"), &ollama).unwrap(),
            "qwen2.5:3b"
        );
        // Somewhere else, or sent on to somewhere else: what is here, or none.
        for (url, name) in [
            ("https://api.openai.com/v1", "gpt"),
            ("http://localhost.example.com/v1", "llama3"),
            (local, "kimi-k2.5:cloud"),
            (local, "gpt-oss:120b-cloud"),
            // A cloud model under another name is not in Ollama's local list.
            (local, "mine"),
        ] {
            assert_eq!(model(theirs(url, name), &ollama).unwrap(), "qwen2.5:3b");
            assert_eq!(model(theirs(url, name), &[found(11434, &[])]), None);
        }
        // A server of their own that isn't one of the three.
        let own = theirs("http://127.0.0.1:9000/v1", "mistral");
        assert_eq!(model(own, &ollama).unwrap(), "mistral");
        assert_eq!(model(None, &[found(1, &["bge-m3", "x:cloud"])]), None);
    }

    /// Answers each request in turn, and gives back what was asked.
    fn server(replies: Vec<(u16, String)>) -> (Server, std::thread::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let asked = std::thread::spawn(move || {
            replies
                .into_iter()
                .map(|(status, body)| {
                    let (mut stream, _) = listener.accept().unwrap();
                    let mut got = Vec::new();
                    let mut buffer = [0u8; 4096];
                    loop {
                        let n = stream.read(&mut buffer).unwrap();
                        got.extend_from_slice(&buffer[..n]);
                        let text = String::from_utf8_lossy(&got).to_string();
                        let Some((head, rest)) = text.split_once("\r\n\r\n") else {
                            continue;
                        };
                        let length: usize = head
                            .lines()
                            .find_map(|l| {
                                l.to_lowercase()
                                    .strip_prefix("content-length: ")
                                    .map(|v| v.parse().unwrap())
                            })
                            .unwrap();
                        if rest.len() >= length {
                            break;
                        }
                    }
                    write!(
                        stream,
                        "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    )
                    .unwrap();
                    String::from_utf8_lossy(&got).to_string()
                })
                .collect()
        });
        let server = theirs(&format!("http://127.0.0.1:{port}/v1"), "m").unwrap();
        (server, asked)
    }

    fn says(text: &str) -> (u16, String) {
        let body = json!({ "choices": [{ "message": { "content": text } }] });
        (200, body.to_string())
    }

    #[tokio::test]
    async fn a_server_that_thinks_or_refuses_still_answers() {
        let (one, asked) = server(vec![says("2")]);
        assert_eq!(one.ask("s", "r", 24).await.unwrap(), "2");
        let asked = asked.join().unwrap();
        assert!(asked[0].contains("\"max_tokens\":24"));
        assert!(asked[0].contains("\"reasoning_effort\":\"none\""));

        let (strict, asked) = server(vec![(400, "{}".into()), says("yes")]);
        assert_eq!(strict.ask("s", "r", 4).await.unwrap(), "yes");
        assert!(!asked.join().unwrap()[1].contains("reasoning_effort"));

        let (thinks, asked) = server(vec![
            says("<think>Let me"),
            says(""),
            says("<think>Let me see.</think>\n\nyes"),
        ]);
        assert_eq!(thinks.ask("s", "r", 4).await.unwrap(), "yes");
        assert!(asked.join().unwrap()[2].contains("\"max_tokens\":1504"));

        let (broken, _) = server(vec![(500, "{}".into())]);
        assert!(broken.ask("s", "r", 4).await.is_err());
    }
}
