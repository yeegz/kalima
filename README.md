<p align="center">
  <img src="docs/assets/brand/icon.png" alt="Kalima" width="96">
</p>

<h1 align="center">Kalima — كلمة</h1>
<p align="center"><b>Your voice. Your words. Your rules.</b><br>Free, open-source, offline AI dictation and local meeting &amp; lecture notes for macOS, Windows, and Linux — without subscriptions or cloud dependence.</p>
<p align="center">
  <a href="https://yousofselim.com/kalima-site/">Website</a> ·
  <a href="https://github.com/yeegz/kalima/releases/latest">Download Latest Release</a> ·
  <a href="docs/comparisons/COMPETITIVE-MATRIX.md">Compare Alternatives</a> ·
  <a href="docs/RELEASE-READINESS-MATRIX.md">Platform Matrix</a> ·
  <a href="integrations/mcp/README.md">MCP Server</a> ·
  <a href="integrations/raycast/README.md">Raycast</a> ·
  <a href="README.ar.md">العربية</a>
</p>

<p align="center">
  <img src="docs/assets/gifs/kalima-demo.gif" width="680" alt="Kalima dictation preview: the 10-bar floating pill wakes up, listens, and writes clean English, Arabic, and mixed English-Arabic text into Notes, Messages, and Notion">
</p>

## Why Kalima?

Most voice-to-text apps force an unnecessary trade-off: polished commercial dictation tools (like Wispr Flow or Aqua Voice) require an internet connection and a monthly subscription, while simpler open-source tools leave out contextual writing styles, real multilingual support, voice editing, and developer integrations.

Kalima is a free, MIT-licensed, local-first alternative to **Wispr Flow**, **Spokenly**, **Superwhisper**, **Aqua Voice**, **VoiceInk**, and **Handy** — built on seven principles:

- **Private by design:** Local-first speech recognition (`transcribe.cpp` + Whisper, NVIDIA Parakeet, Cohere, Moonshine, Silero VAD) and optional on-device AI rewriting (Apple Intelligence on Apple Silicon, or local Ollama / LM Studio / llama.cpp via read-only loopback discovery). No Kalima cloud servers, no account, and no telemetry.
- **Meetings, lectures, and voice notes on your machine:** Record a call, lecture, or thought — or import an existing audio file — from the sidebar, the menu bar, or a global shortcut. Get clean Notion-style note pages with foldable headings, tickable tasks, timestamps, speaker separation, interactive study/revision cards, Q&A with inline citations, folders, cards/list views, and optional **Keep the sound** playback from any transcript line.
- **Multilingual by design:** 100+ spoken languages, **switching between them mid-dictation**, and **29 fully localized UI languages**, right-to-left ones included.
- **Intelligent & transparent by design:** 15 built-in context-aware writing styles (Email, Messages, Notes, **Clear prompt** for Claude Code / Cursor / ChatGPT), per-app & browser-tab style rules, **Dictionary › Me** (hand over your email, phone, address, or links by voice while keeping them strictly on-device), **Native Voice Editing** (`⌃⌥E` / `Ctrl+Alt+E`, strictly separated from ordinary dictation with destination verification and instant undo), and a **backend-driven AI enhancement indicator** on the floating pill and History rows so you always know whether text was enhanced, kept verbatim, or safely fell back to your original words.
- **Resource-conscious architecture:** Isolated `--transcribe-worker` process that unloads cleanly on idle. Measured on an Apple M1 Pro via macOS `footprint` (complete process tree, zero shared-memory double counting): **47 MB** main process / **~203 MB** complete idle UI tree (including WebKit helpers) at `0.0%` CPU, and **497 MB** total when Cohere Q8 is loaded warm in Metal.
- **Built for developers:** Headless JSON CLI (`--status`, `--history`, `--dictionary`, `--discover-local-llm`, secure stdin-based `--transform-stdin`), hardened **MCP server** (opt-in permissions, disabled by default for history/dictionary/mic, protocol `2025-03-26` / `2024-11-05`), and a 6-command **Raycast extension**.
- **Open to everyone:** 100% free, MIT-licensed open-source software for **macOS, Windows, and Linux** — no weekly word limits and no paywalled local models.

---

## Install

Download the latest signed release from [GitHub Releases](https://github.com/yeegz/kalima/releases/latest):

- **macOS (Apple Silicon & Intel):** Download the `.dmg` (`aarch64` for M1–M4, `x64` for Intel) and drag **Kalima** to Applications. Signed with an Apple Developer ID and notarized by Apple (`spctl` verified). Requires macOS 10.15+.
- **Windows (x64 & ARM64):** Download the NSIS `-setup.exe` (standard or portable mode) or `.msi` installer. Vulkan GPU on x64, portable CPU on ARM64. Requires Windows 10 or 11.
- **Linux (x86_64 & ARM64 — starting in `v0.1.7`):** Download `.AppImage` (supports in-app signed updates), `.deb` (Ubuntu 22.04+ / Debian 12+ / Pop!\_OS / Mint), or `.rpm` (Fedora / RHEL), plus Nix flake support. Externally managed packages (`.deb`, `.rpm`, Flatpak, Nix, Snap) defer cleanly to your package manager instead of self-overwriting.

> **Package managers:** Verified Homebrew Cask (`packaging/homebrew/Casks/kalima.rb`), WinGet 1.6 (`packaging/winget/`), and `SHA256SUMS.txt` automation live in this repository; public upstream registry submissions are tracked separately in [docs/LAUNCH-KIT.md](docs/LAUNCH-KIT.md).

See [docs/RELEASE-READINESS-MATRIX.md](docs/RELEASE-READINESS-MATRIX.md) for honest per-platform verification status (distinguishing hardware-verified, CI-tested, and CI-compiled capabilities) and [docs/troubleshooting.md](docs/troubleshooting.md) for Windows SmartScreen, Wayland/X11, and macOS `fn` key tips.

---

## Tour & Screenshots

<p align="center">
  <img src="docs/assets/gifs/kalima-tour.gif" width="760" alt="Tour of Kalima: Home with weekly stats and history, Styles per app, Dictionary with snippets and filler rules, Models with four-step quality meters, and Settings">
</p>

| Light mode                                                                                                                                          | Dark mode                                                                                              |
| :-------------------------------------------------------------------------------------------------------------------------------------------------- | :----------------------------------------------------------------------------------------------------- |
| <img src="docs/assets/screens/home-light.png" alt="Kalima Home in light mode with weekly word stats and day-grouped English and Arabic dictations"> | <img src="docs/assets/screens/home-dark.png" alt="Kalima Home in dark mode on deep near-black ground"> |

| Meetings & folders                                                                                                                          | Lecture notes & revision cards                                                                                                                |
| :------------------------------------------------------------------------------------------------------------------------------------------ | :-------------------------------------------------------------------------------------------------------------------------------------------- |
| <img src="docs/assets/screens/meetings-dark.png" alt="Kalima Meetings page in dark mode with recording cards, folders, and search/ask bar"> | <img src="docs/assets/screens/lecture-light.png" alt="Kalima Lecture notes page in light mode with properties, foldable headings, and tasks"> |

| Models & four-step ratings                                                                                                                | Full right-to-left Arabic                                                                                                                      |
| :---------------------------------------------------------------------------------------------------------------------------------------- | :--------------------------------------------------------------------------------------------------------------------------------------------- |
| <img src="docs/assets/screens/models-dark.png" alt="Kalima Models page in dark mode with four-step quality meters and on-Mac speed bars"> | <img src="docs/assets/screens/onboarding-arabic.png" alt="Kalima onboarding in right-to-left Arabic with mixed English-Arabic Notion preview"> |

---

## Developer Integrations (CLI, MCP & Raycast)

### Headless CLI

```bash
# Inspect active speech model, languages, and AI tidy-up provider
kalima --status --json

# Probe local Ollama / LM Studio / llama.cpp endpoints (read-only loopback) & RAM-based model picks
kalima --discover-local-llm --json

# Export recent local dictations or personal dictionary
kalima --history 10 --json
kalima --dictionary --json

# Transform text securely via stdin (sensitive text never appears in process args)
echo '{"instruction":"make shorter","selection":"I just wanted to check if you have time next week."}' \
  | kalima --transform-stdin --json

# Control dictation from scripts, window managers, or GNOME/KDE shortcuts
kalima --toggle-transcription
kalima --toggle-post-process
kalima --cancel
```

### Hardened MCP Server (Claude Code, Cursor, Windsurf, Zed)

Zero external dependencies over local stdio ([setup & security model](integrations/mcp/README.md)):

```bash
claude mcp add kalima -- bun /path/to/kalima/integrations/mcp/kalima-mcp.ts
```

> **Privacy boundary:** Although Kalima's MCP server uses local stdio with no listening port, connected cloud AI clients may transmit tool responses to their cloud models. **History, dictionary, and microphone controls are disabled by default** (`KALIMA_MCP_ALLOW_HISTORY=1`, `KALIMA_MCP_ALLOW_DICTIONARY=1`, `KALIMA_MCP_ALLOW_MIC=1` + explicit `confirm_microphone: true` required).

### Raycast Extension

A 6-command Raycast extension lives in [`integrations/raycast/`](integrations/raycast/README.md): **Toggle Dictation**, **Toggle Dictation (Tidy Up)**, **Cancel Dictation**, **Search Dictation History**, **Kalima Status**, and **Transform Selected Text** (using secure `--transform-stdin`).

---

## How Kalima Compares

We maintain dated, honest, evidence-backed comparisons (explicitly acknowledging where competitors are ahead):

- [Full Competitive Matrix (Evidence-Backed)](docs/comparisons/COMPETITIVE-MATRIX.md)
- [Cross-Platform Release-Readiness Matrix](docs/RELEASE-READINESS-MATRIX.md)
- [Kalima vs. Wispr Flow](docs/comparisons/kalima-vs-wispr-flow.md) · [Handy](docs/comparisons/kalima-vs-handy.md) · [Spokenly](docs/comparisons/kalima-vs-spokenly.md) · [Superwhisper](docs/comparisons/kalima-vs-superwhisper.md) · [Aqua Voice](docs/comparisons/kalima-vs-aqua-voice.md) · [VoiceInk](docs/comparisons/kalima-vs-voiceink.md)

---

## Privacy

Audio is transcribed locally on your device and never uploaded to Kalima — there are no Kalima servers and no telemetry. Network requests occur only for:

1. Model downloads from Hugging Face.
2. Optional signed update checks against GitHub Releases (toggleable in Settings › App).
3. Optional one-time, cookie-free website icon fetch in browser tabs (toggleable in Settings › Privacy › **Website icons**; private/local IPs blocked, redirects disabled).
4. Optional external LLM provider if you explicitly configure your own API key.

Screen context skips password fields (`AXSecureTextField` on macOS, `ES_PASSWORD` on Windows, password-manager window blocklist on Windows/Linux), is never saved to history, and is only passed to on-device models. See [docs/privacy.md](docs/privacy.md).

---

## Models & Benchmarks

Every curated speech model is rated per language using published FLEURS scores and our M1 Pro benchmarks across 102 languages. Live Apple Intelligence evaluation results (200-case multilingual & all-style corpus, 20-case voice-editing corpus, and complete process-tree `footprint` measurements) are documented in [docs/V017-BENCHMARKS.md](docs/V017-BENCHMARKS.md) and [docs/models.md](docs/models.md).

---

## Building from Source

```bash
bun install
mkdir -p src-tauri/resources/models
curl -L -o src-tauri/resources/models/silero-vad-v6.2-F32.gguf \
  https://huggingface.co/handy-computer/silero-vad-v6.2-gguf/resolve/main/silero-vad-v6.2-gguf/silero-vad-v6.2-F32.gguf
bun run tauri dev
```

See [BUILD.md](BUILD.md) for macOS, Windows, and Linux toolchain details.

## Credits & License

> Kalima began as a fork of [Handy](https://github.com/cjpais/Handy) by CJ Pais, released under the MIT license. Thank you to CJ and the Handy contributors. Kalima is an independent project and is not affiliated with or endorsed by Handy.

Built with [Tauri](https://tauri.app), [transcribe.cpp](https://github.com/handy-computer/transcribe-cpp), [ggml](https://github.com/ggml-org/ggml), [Whisper](https://github.com/openai/whisper), [Parakeet](https://huggingface.co/nvidia), and [Silero VAD](https://github.com/snakers4/silero-vad). Licensed under the **MIT License** ([LICENSE](LICENSE)).
