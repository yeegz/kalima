//! Read-only discovery of local OpenAI-compatible AI providers (Ollama,
//! LM Studio, llama.cpp) and hardware-adaptive model recommendations for
//! Windows, Linux, and macOS users who want local AI rewriting without cloud
//! API keys.
//!
//! Safety rules:
//! - Strictly probes loopback (`127.0.0.1`) with short timeouts (1.5 s).
//! - NEVER starts daemons, installs binaries, or downloads models without
//!   explicit user authorization.

use serde::Serialize;
use specta::Type;
use std::time::Duration;

#[derive(Clone, Debug, Serialize, Type)]
pub struct DiscoveredLocalProvider {
    pub id: String,
    pub label: String,
    pub base_url: String,
    pub reachable: bool,
    pub models: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Type)]
pub struct LocalLlmRecommendation {
    pub model_tag: String,
    pub engine: String,
    pub reason: String,
    pub min_ram_gb: u32,
}

#[derive(Clone, Debug, Serialize, Type)]
pub struct LocalLlmDiscoveryReport {
    pub total_ram_gb: Option<u32>,
    pub providers: Vec<DiscoveredLocalProvider>,
    pub recommendations: Vec<LocalLlmRecommendation>,
}

/// Detect total physical memory in GiB using native OS interfaces (no external
/// crates required).
pub fn total_system_ram_gb() -> Option<u32> {
    #[cfg(target_os = "macos")]
    {
        let mut mem: u64 = 0;
        let mut size = std::mem::size_of::<u64>();
        let name = c"hw.memsize";
        let ok = unsafe {
            libc::sysctlbyname(
                name.as_ptr(),
                &mut mem as *mut u64 as *mut libc::c_void,
                &mut size,
                std::ptr::null_mut(),
                0,
            ) == 0
        };
        ok.then(|| ((mem / (1024 * 1024 * 1024)) as u32).max(1))
    }
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/meminfo").ok()?;
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                let kb: u64 = rest.split_whitespace().next()?.parse().ok()?;
                return Some(((kb / (1024 * 1024)) as u32).max(1));
            }
        }
        None
    }
    #[cfg(target_os = "windows")]
    {
        // Conservative fallback without extra Win32 MemoryStatusEx feature flags.
        None
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        None
    }
}

/// Hardware-adaptive local LLM recommendations based on physical RAM.
pub fn recommendations_for_ram(ram_gb: Option<u32>) -> Vec<LocalLlmRecommendation> {
    let ram = ram_gb.unwrap_or(16);
    if ram < 8 {
        vec![LocalLlmRecommendation {
            model_tag: "qwen2.5:1.5b".into(),
            engine: "Ollama".into(),
            reason: "Lightweight multilingual (English + Arabic) rewriter for 4–8 GB RAM laptops"
                .into(),
            min_ram_gb: 4,
        }]
    } else if ram < 16 {
        vec![
            LocalLlmRecommendation {
                model_tag: "qwen2.5:3b".into(),
                engine: "Ollama".into(),
                reason:
                    "Balanced speed and multilingual fidelity (English + Arabic) for 8–15 GB RAM"
                        .into(),
                min_ram_gb: 8,
            },
            LocalLlmRecommendation {
                model_tag: "llama3.2:3b".into(),
                engine: "Ollama".into(),
                reason: "Fast English rewriting and structured formatting on mid-range laptops"
                    .into(),
                min_ram_gb: 8,
            },
        ]
    } else {
        vec![
            LocalLlmRecommendation {
                model_tag: "qwen2.5:7b".into(),
                engine: "Ollama".into(),
                reason:
                    "High-accuracy multilingual (English, Arabic, code-switching) and technical term retention for 16+ GB RAM"
                        .into(),
                min_ram_gb: 16,
            },
            LocalLlmRecommendation {
                model_tag: "gemma3:4b".into(),
                engine: "Ollama".into(),
                reason: "Fast instruction-following rewriter with low latency on 16+ GB systems"
                    .into(),
                min_ram_gb: 8,
            },
        ]
    }
}

/// Ollama passes models with these names on to its own servers, although they
/// are asked for on this computer.
pub fn runs_elsewhere(model: &str) -> bool {
    model
        .trim()
        .to_lowercase()
        .rsplit_once(':')
        .is_some_and(|(_, tag)| tag == "cloud" || tag.ends_with("-cloud"))
}

/// Whether the address is this computer's own.
pub fn is_loopback(url: &str) -> bool {
    crate::llm_client::is_loopback(url)
}

async fn probe_ollama(client: &reqwest::Client) -> DiscoveredLocalProvider {
    let base_url = "http://127.0.0.1:11434/v1".to_string();
    let mut models = Vec::new();
    let reachable = match client.get("http://127.0.0.1:11434/api/tags").send().await {
        Ok(resp) if resp.status().is_success() => {
            if let Ok(json) = resp.json::<serde_json::Value>().await {
                if let Some(arr) = json.get("models").and_then(|v| v.as_array()) {
                    for item in arr {
                        // Ollama also lists models it sends on to its own
                        // servers: those aren't local.
                        let remote = item
                            .get("remote_host")
                            .and_then(|v| v.as_str())
                            .is_some_and(|h| !h.is_empty());
                        if let Some(name) = item
                            .get("name")
                            .and_then(|v| v.as_str())
                            .filter(|name| !remote && !runs_elsewhere(name))
                        {
                            models.push(name.to_string());
                        }
                    }
                }
            }
            true
        }
        _ => false,
    };
    DiscoveredLocalProvider {
        id: "ollama".into(),
        label: "Ollama (Local)".into(),
        base_url,
        reachable,
        models,
    }
}

async fn probe_openai_compat(
    client: &reqwest::Client,
    id: &str,
    label: &str,
    base_url: &str,
) -> DiscoveredLocalProvider {
    let mut models = Vec::new();
    let probe_url = format!("{base_url}/models");
    let reachable = match client.get(&probe_url).send().await {
        Ok(resp) if resp.status().is_success() => {
            if let Ok(json) = resp.json::<serde_json::Value>().await {
                if let Some(arr) = json.get("data").and_then(|v| v.as_array()) {
                    for item in arr {
                        if let Some(mid) = item.get("id").and_then(|v| v.as_str()) {
                            models.push(mid.to_string());
                        }
                    }
                }
            }
            true
        }
        _ => false,
    };
    DiscoveredLocalProvider {
        id: id.into(),
        label: label.into(),
        base_url: base_url.into(),
        reachable,
        models,
    }
}

/// Probes standard loopback local LLM endpoints in parallel without starting
/// any external service or modifying configuration.
pub async fn discover() -> LocalLlmDiscoveryReport {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_millis(1500))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap_or_default();

    let (ollama, lm_studio, llama_cpp) = tokio::join!(
        probe_ollama(&client),
        probe_openai_compat(
            &client,
            "lm_studio",
            "LM Studio (Local)",
            "http://127.0.0.1:1234/v1"
        ),
        probe_openai_compat(
            &client,
            "llama_cpp",
            "llama.cpp Server (Local)",
            "http://127.0.0.1:8080/v1"
        ),
    );

    let total_ram_gb = total_system_ram_gb();
    LocalLlmDiscoveryReport {
        total_ram_gb,
        providers: vec![ollama, lm_studio, llama_cpp],
        recommendations: recommendations_for_ram(total_ram_gb),
    }
}

/// Detects whether Kalima should self-update in-app (`"self_update"`) or defer
/// to the system package manager (`"package_manager"`), preventing Kalima from
/// attempting to overwrite Flatpak, Snap, Nix or distro packages. Kalima's own
/// `.deb` and `.rpm` are installed over by the updater, with `dpkg` or `rpm`.
#[allow(dead_code)]
#[derive(Clone, Debug, Serialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UpdateInstallMode {
    SelfUpdate,
    PackageManager { manager: String },
}

/// `can_update` is the rule for whether to look for updates at all. A .deb or
/// .rpm is in /usr like a distro's own package, and does update itself.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn install_mode_at(exe: &str, can_update: bool) -> UpdateInstallMode {
    let manager = if exe.starts_with("/nix/store/") {
        "Nix"
    } else if exe.starts_with("/usr/") && !can_update {
        "system package manager (apt/dnf/pacman)"
    } else {
        return UpdateInstallMode::SelfUpdate;
    };
    UpdateInstallMode::PackageManager {
        manager: manager.into(),
    }
}

pub fn detect_update_install_mode() -> UpdateInstallMode {
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("APPIMAGE").is_some() {
            return UpdateInstallMode::SelfUpdate;
        }
        if std::path::Path::new("/.flatpak-info").exists() {
            return UpdateInstallMode::PackageManager {
                manager: "Flatpak".into(),
            };
        }
        if std::env::var_os("SNAP").is_some() {
            return UpdateInstallMode::PackageManager {
                manager: "Snap".into(),
            };
        }
        match std::env::current_exe() {
            Ok(exe) => install_mode_at(
                &exe.to_string_lossy(),
                !crate::settings::update_checks_forced_disabled(),
            ),
            Err(_) => UpdateInstallMode::SelfUpdate,
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        UpdateInstallMode::SelfUpdate
    }
}

#[tauri::command]
#[specta::specta]
pub async fn discover_local_llm_providers() -> LocalLlmDiscoveryReport {
    discover().await
}

#[tauri::command]
#[specta::specta]
pub fn get_update_install_mode() -> UpdateInstallMode {
    detect_update_install_mode()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cloud_model_is_not_a_local_one() {
        for name in ["kimi-k2.5:cloud", "gpt-oss:120b-cloud", " Qwen3:Cloud "] {
            assert!(runs_elsewhere(name), "{name}");
        }
        for name in ["qwen2.5:3b", "cloud-thing:latest", "llama3.2", "x-cloud"] {
            assert!(!runs_elsewhere(name), "{name}");
        }
    }

    #[test]
    fn a_deb_or_rpm_that_looks_for_updates_can_install_them() {
        let managed = |exe, can| {
            matches!(
                install_mode_at(exe, can),
                UpdateInstallMode::PackageManager { .. }
            )
        };
        assert!(!managed("/usr/bin/kalima", true), "the .deb and .rpm");
        assert!(managed("/usr/bin/kalima", false), "a distro's package");
        assert!(managed("/nix/store/abc-kalima/bin/kalima", true));
        assert!(!managed("/home/sam/kalima", true));
    }

    #[test]
    fn recommendations_scale_with_ram() {
        let low = recommendations_for_ram(Some(4));
        assert_eq!(low[0].model_tag, "qwen2.5:1.5b");

        let mid = recommendations_for_ram(Some(8));
        assert_eq!(mid[0].model_tag, "qwen2.5:3b");

        let high = recommendations_for_ram(Some(32));
        assert_eq!(high[0].model_tag, "qwen2.5:7b");
    }

    #[test]
    fn update_install_mode_is_valid() {
        let mode = detect_update_install_mode();
        #[cfg(not(target_os = "linux"))]
        assert_eq!(mode, UpdateInstallMode::SelfUpdate);
        #[cfg(target_os = "linux")]
        let _ = mode;
    }
}
