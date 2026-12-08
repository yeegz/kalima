# Kalima — Competitive Matrix (Evidence-Backed)

> **Verification date:** December 2026
> **Kalima baseline:** `v0.1.6` (published) / `v0.1.7` (in development on `main`)
> **Methodology:** Every competitor claim below is verified against official product documentation, pricing pages, or public repositories. Where Kalima has hardware-verified measurements, those are cited explicitly; where a capability is CI-compiled-only, untested, or missing, it is labeled honestly. We do not claim "fastest", "most accurate", or "best" without reproducible benchmarks.

---

## 1. High-Level Product Comparison

| Dimension                               | Kalima (`v0.1.7` dev)                                                                                                                | Handy (`cjpais/Handy`)                                            | Wispr Flow                          | Spokenly                                        | Superwhisper                                                   | Aqua Voice                       | VoiceInk                                    | MacWhisper                                                    |
| :-------------------------------------- | :----------------------------------------------------------------------------------------------------------------------------------- | :---------------------------------------------------------------- | :---------------------------------- | :---------------------------------------------- | :------------------------------------------------------------- | :------------------------------- | :------------------------------------------ | :------------------------------------------------------------ |
| **License & Source**                    | MIT (Open Source)                                                                                                                    | MIT (Open Source)                                                 | Proprietary                         | Proprietary                                     | Proprietary                                                    | Proprietary                      | GPL v3 (Open Source)                        | Proprietary                                                   |
| **Pricing**                             | **Free** ($0, no cap)                                                                                                                | **Free** ($0, no cap)                                             | Free (~2k words/wk); Pro $12–15/mo  | Free local + BYOK; Local+ $29–39; Pro $12–15/mo | Free local Whisper (2 modes); Pro $8.49/mo or $249.99 lifetime | Free ~2k words; Pro $10–12/mo    | $25–49 one-time (or self-build from source) | Free tier; Pro ~€64–69 one-time                               |
| **100% Offline Dictation**              | **Yes** (Whisper, Parakeet, Cohere, Moonshine, SenseVoice, GigaAM, Canary)                                                           | **Yes** (Whisper, Parakeet)                                       | **No** (cloud-required)             | **Yes** (Whisper, Parakeet)                     | **Yes** (local Whisper free; Parakeet/Cohere on Pro)           | **No** (cloud Avalon model)      | **Yes** (Apple Silicon only)                | **Yes** (Apple Silicon recommended)                           |
| **Platforms**                           | macOS (Apple Silicon + Intel), Windows (x64 + ARM64)                                                                                 | macOS, Windows, **Linux**                                         | macOS, Windows, **iOS**, Android    | macOS, Windows, **Linux, iOS, Android**         | macOS, Windows, **iOS, Android**                               | macOS, Windows, **iOS, Android** | macOS only                                  | macOS only                                                    |
| **On-Device AI Rewriting**              | **Yes** (Apple Intelligence built-in on macOS; Ollama/LM Studio/custom OpenAI-compatible on macOS & Windows)                         | Optional post-processing (Apple Intelligence / OpenAI-compatible) | Cloud-only                          | Cloud Pro or BYOK                               | Cloud Pro or BYOK                                              | Cloud-only                       | BYOK / local LLM                            | BYOK / Ollama / LM Studio (Pro)                               |
| **Context-Aware Styles**                | **Yes** (15 built-in styles, per-app & browser-tab rules, macOS screen context)                                                      | Basic custom prompts                                              | **Yes** (deep app-aware rewriting)  | **Yes** (custom modes)                          | **Yes** (Pro modes + context)                                  | **Yes** (custom instructions)    | **Yes** (contextual modes)                  | Pro per-app prompts                                           |
| **Arabic & Mixed-Language**             | **First-class** (Arabic + English UI, RTL, Arabic spelling folding in dictionary, Cohere Arabic + Whisper + multilingual routing)    | Whisper multilingual (no RTL/Arabic-first UX)                     | Cloud multilingual                  | Multilingual local/cloud                        | Multilingual                                                   | Cloud multilingual               | Multilingual                                | 100 languages                                                 |
| **Voice Editing / Selection Transform** | **Yes (CLI, Raycast, MCP)** — explicit `--transform-selection` separated from dictation                                              | Not built-in                                                      | **Yes** (inline voice command mode) | **Yes** (modes/workflows)                       | **Yes** (Pro modes)                                            | **Yes** (inline Edit Mode)       | Prompt modes                                | Prompt actions                                                |
| **CLI & Automation**                    | **Yes** (`--status --json`, `--history N --json`, `--dictionary --json`, `--transform-selection`, `--toggle-*`, `--transcribe-file`) | **Yes** (`--toggle-*`, `handy-cli`)                               | Limited                             | **Yes**                                         | Limited                                                        | **Yes** (CLI + paid API)         | Limited                                     | CLI/shortcuts                                                 |
| **MCP Server (Claude Code / Cursor)**   | **Yes** (`integrations/mcp/kalima-mcp.ts`, local stdio, 0 deps)                                                                      | No official MCP                                                   | No                                  | **Yes** (built-in MCP)                          | No                                                             | **Yes** (remote MCP)             | No                                          | No                                                            |
| **Raycast Extension**                   | **Yes** (`integrations/raycast/`, 6 commands, local source ready)                                                                    | Community scripts                                                 | No                                  | No                                              | No                                                             | No                               | No                                          | No                                                            |
| **File Transcription**                  | **Yes** (`--transcribe-file` CLI + app)                                                                                              | **Yes**                                                           | Meeting notetaker                   | **Yes** (with speaker labels + SRT/VTT)         | **Yes** (Pro)                                                  | Paid API / Notetaker             | **Yes**                                     | **Best-in-class** (batch, diarization, URLs, watched folders) |
| **Mobile Companion**                    | **No** (planned)                                                                                                                     | **No**                                                            | **Yes** (iOS/Android)               | **Yes** (iOS/Android + remote mic)              | **Yes** (iOS/Android)                                          | **Yes** (iOS/Android)            | **No**                                      | **No**                                                        |
| **Package Managers**                    | Homebrew Cask & WinGet manifests in-repo (verified SHA-256; submission pending)                                                      | Homebrew (`handy`) & WinGet (`cjpais.Handy`) live                 | Direct installer                    | Direct / App Store / MS Store                   | Direct installer                                               | Direct installer                 | Direct / GitHub                             | Direct / App Store                                            |

---

## 2. Capability Verification Ledger

### Verified on Hardware (Apple M1 Pro, macOS)

- **Notarized Apple Developer ID macOS builds** (`spctl -a -vv`: `accepted, source=Notarized Developer ID`).
- **Idle resource footprint:** `65.0–76.8 MB RSS`, `0.0–0.1% CPU`; `--transcribe-worker` process unloads completely when idle.
- **Rust unit & integration test suite:** `446` passing tests (`cargo test --lib`), covering prompt isolation, structured JSON fallback, leak/hallucination/negation/number/URL preservation, SSRF/private-IP favicon protection, dictionary Arabic folding, and text transformation guards.
- **Live Apple Intelligence rewriting:** Verified across our 100-case evaluation corpus (`src-tauri/tests/fixtures/ai_eval_corpus.json`) on Apple M1 Pro: **98/100 accepted rewrites** (94/94 on legitimate dictations, 2/6 adversarial injections safely caught via fallback), **0 leaks / 0 injection violations**, **99/100 key-fact retention**, **1,204 ms warm median** / **1,613 ms P95** latency. See [docs/V017-BENCHMARKS.md](../V017-BENCHMARKS.md).
- **Headless CLI & MCP Server:** Verified live (`--status --json`, `--history`, `--dictionary --json`, `--transform-selection`, and stdio MCP JSON-RPC 2.0).

### CI-Compiled Only (Not Yet Benchmarked on Physical Windows Hardware)

- **Windows x64 & ARM64 installers (`.exe` / `.msi`)** built via GitHub Actions on every release (`v0.1.5`, `v0.1.6`).
- **Windows Rust test suite (`rust-tests-windows`)** running on `windows-latest` in `.github/workflows/test.yml`.
- **Windows `Paste where I started` (`HWND` tracking)** in `src-tauri/src/frontmost.rs` — implemented and CI-compiled, pending physical Windows desktop verification.

### Honest Remaining Gaps (Where Competitors Are Ahead Today)

1. **Linux desktop builds:** Handy and Spokenly ship Linux packages (`.AppImage`, `.deb`, `.rpm`). Kalima currently ships macOS and Windows only.
2. **Mobile companion apps:** Wispr Flow, Spokenly, Superwhisper, and Aqua Voice offer iOS/Android keyboards or remote mics. Kalima is desktop-only.
3. **Inline voice-command hotkey for selected text in desktop UI:** Wispr Flow and Aqua Voice offer an inline voice-activated edit mode on highlighted text. Kalima's `transform_selected_text` engine is live via CLI, Raycast, and MCP, with a dedicated desktop voice-edit hotkey planned next.
4. **Live public Homebrew/WinGet registry approval:** Handy is already live in `homebrew-cask` and `winget-pkgs`. Kalima's verified manifests are in `packaging/` and ready for submission.
5. **Batch file transcription & speaker diarization:** MacWhisper and Spokenly offer full multi-speaker diarization, SRT/VTT exports, and watched folders. Kalima focuses on fast everyday dictation + single-file transcription.

---

## 3. Detailed Comparison Guides

- [Kalima vs. Wispr Flow](./kalima-vs-wispr-flow.md)
- [Kalima vs. Handy](./kalima-vs-handy.md)
- [Kalima vs. Spokenly](./kalima-vs-spokenly.md)
- [Kalima vs. Superwhisper](./kalima-vs-superwhisper.md)
- [Kalima vs. Aqua Voice](./kalima-vs-aqua-voice.md)
- [Kalima vs. VoiceInk](./kalima-vs-voiceink.md)
