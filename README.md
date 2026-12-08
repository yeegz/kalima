<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/brand/lockup-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/brand/lockup-light.png">
    <img src="docs/assets/brand/lockup-light.png" alt="Kalima — كلمة" width="300">
  </picture>
</p>

<h3 align="center">Kalima — كلمة</h3>
<p align="center"><b>Your voice. Your words. Your rules.</b><br>Free, open-source, offline AI dictation for macOS and Windows — without mandatory subscriptions or cloud dependence.</p>
<p align="center">
  <a href="https://github.com/yeegz/kalima/releases/latest">Download Latest Release</a> ·
  <a href="docs/comparisons/COMPETITIVE-MATRIX.md">Compare Alternatives</a> ·
  <a href="integrations/mcp/README.md">MCP Server</a> ·
  <a href="integrations/raycast/README.md">Raycast</a> ·
  <a href="README.ar.md">العربية</a>
</p>

<p align="center">
  <img src="docs/assets/gifs/kalima-demo.gif" width="680" alt="Kalima dictation preview: the 10-bar floating pill wakes up, listens, and writes clean English, Arabic, and mixed English-Arabic text into Notes, Messages, and Notion">
</p>

## Why Kalima?

Most voice-to-text apps force an unnecessary trade-off: polished commercial dictation tools (like Wispr Flow or Aqua Voice) require an internet connection and a monthly subscription, while simpler open-source tools leave out contextual writing styles, Arabic/multilingual craft, and developer integrations.

Kalima is a free, MIT-licensed, local-first alternative to **Wispr Flow**, **Spokenly**, **Superwhisper**, **Aqua Voice**, **VoiceInk**, and **Handy** — built on six principles:

- **Private by design:** Local-first speech recognition (`transcribe.cpp` + Whisper, NVIDIA Parakeet, Cohere, Moonshine, Silero VAD) and optional on-device AI rewriting (Apple Intelligence on Apple Silicon, or your own local Ollama/LM Studio server). No Kalima cloud servers, no account, and no telemetry.
- **Multilingual by design:** Built from day one for **Arabic**, **English**, **mixed Arabic–English code-switching**, and 100+ languages across 29 full UI locales (including complete RTL Arabic), with Arabic spelling-variant folding in your personal dictionary and snippets.
- **Intelligent by design:** 15 built-in context-aware writing styles (Email, Messages, Notes, **AI Prompt** for Claude Code & Cursor), per-app and browser-tab style rules (Gmail, Claude, Slack, Notion, etc.), on-device macOS screen context, and explicit selection transformation (`--transform-selection`).
- **Built for speed & low resource use:** Isolated `--transcribe-worker` process that unloads cleanly when idle. Measured on an Apple M1 Pro at **65–77 MB RSS** idle and `0.0–0.1%` CPU.
- **Built for developers:** Headless JSON CLI (`--status --json`, `--history N --json`, `--dictionary --json`, `--transform-selection`), zero-dependency local **MCP server** for Claude Code, Cursor, Windsurf, and Zed, plus a 6-command **Raycast extension**.
- **Open to everyone:** 100% free, MIT-licensed open-source software for macOS and Windows — no weekly word limits and no paywalled local models.

---

## Install

Download the latest signed release from [GitHub Releases](https://github.com/yeegz/kalima/releases/latest):

- **macOS (Apple Silicon & Intel):** Download the `.dmg` (`aarch64` for M1/M2/M3/M4, `x64` for Intel) and drag **Kalima** to Applications. Signed with an Apple Developer ID and notarized by Apple. Requires macOS 10.15+.
- **Windows (x64 & ARM64):** Download the NSIS `-setup.exe` (standard or portable mode) or `.msi` installer. Requires Windows 10 or 11.

> **Package managers:** Verified Homebrew Cask (`packaging/homebrew/Casks/kalima.rb`) and WinGet 1.6 (`packaging/winget/`) manifests with SHA-256 checksums are maintained in this repository and prepared for public registry submission.

Kalima checks for signed updates automatically in the background (or on demand from Settings › App & About). See [docs/troubleshooting.md](docs/troubleshooting.md) for Windows SmartScreen and macOS `fn` key tips.

---

## Tour & Screenshots

<p align="center">
  <img src="docs/assets/gifs/kalima-tour.gif" width="760" alt="Tour of Kalima: Home with weekly stats and history, Styles per app, Dictionary with snippets and filler rules, Models with four-step quality meters, and Settings">
</p>

| Light mode                                                                                                                                          | Dark mode                                                                                              |
| :-------------------------------------------------------------------------------------------------------------------------------------------------- | :----------------------------------------------------------------------------------------------------- |
| <img src="docs/assets/screens/home-light.png" alt="Kalima Home in light mode with weekly word stats and day-grouped English and Arabic dictations"> | <img src="docs/assets/screens/home-dark.png" alt="Kalima Home in dark mode on deep near-black ground"> |

| Models & four-step ratings                                                                                                                | Full right-to-left Arabic                                                                                                                      |
| :---------------------------------------------------------------------------------------------------------------------------------------- | :--------------------------------------------------------------------------------------------------------------------------------------------- |
| <img src="docs/assets/screens/models-dark.png" alt="Kalima Models page in dark mode with four-step quality meters and on-Mac speed bars"> | <img src="docs/assets/screens/onboarding-arabic.png" alt="Kalima onboarding in right-to-left Arabic with mixed English-Arabic Notion preview"> |

---

## Developer Integrations (CLI, MCP & Raycast)

### Headless CLI

```bash
# Inspect active speech model, languages, and AI tidy-up provider
kalima --status --json

# Export recent local dictations
kalima --history 10 --json

# Export personal dictionary words and text expansion snippets
kalima --dictionary --json

# Transform selected text using local AI (strictly separated from ordinary dictation)
kalima --transform-selection "make shorter and more direct" \
  --selection "I just wanted to reach out and see if you might have time next week." --json

# Control dictation from scripts or window managers
kalima --toggle-transcription
kalima --toggle-post-process
kalima --cancel
```

### MCP Server (Claude Code, Cursor, Windsurf, Zed)

Connect Kalima's local dictation state, history, dictionary, and text transformation to any MCP client with zero external dependencies ([docs](integrations/mcp/README.md)):

```bash
claude mcp add kalima -- bun /path/to/kalima/integrations/mcp/kalima-mcp.ts
```

### Raycast Extension

A 6-command Raycast extension lives in [`integrations/raycast/`](integrations/raycast/README.md): **Toggle Dictation**, **Toggle Dictation (Tidy Up)**, **Cancel Dictation**, **Search Dictation History**, **Kalima Status**, and **Transform Selected Text**.

---

## How Kalima Compares

We maintain dated, honest, evidence-backed comparisons (including where competitors are currently ahead):

- [Full Competitive Matrix (Evidence-Backed)](docs/comparisons/COMPETITIVE-MATRIX.md)
- [Kalima vs. Wispr Flow](docs/comparisons/kalima-vs-wispr-flow.md)
- [Kalima vs. Handy](docs/comparisons/kalima-vs-handy.md)
- [Kalima vs. Spokenly](docs/comparisons/kalima-vs-spokenly.md)
- [Kalima vs. Superwhisper](docs/comparisons/kalima-vs-superwhisper.md)
- [Kalima vs. Aqua Voice](docs/comparisons/kalima-vs-aqua-voice.md)
- [Kalima vs. VoiceInk](docs/comparisons/kalima-vs-voiceink.md)

---

## Privacy

Audio is transcribed locally on your device and never uploaded to Kalima — there are no Kalima servers and no telemetry. Network requests happen only when you choose them:

1. Model downloads from Hugging Face.
2. Optional signed update checks against GitHub Releases (toggleable in Settings › App).
3. Optional one-time, cookie-free website icon fetch when dictating in a browser tab (toggleable in Settings › Privacy › **Website icons**; private/local IPs blocked, redirects disabled).
4. Optional external LLM provider if you explicitly configure your own API key.

On macOS, on-device screen context (window title and text before the cursor) skips password fields, is never saved to history, and is only passed to on-device models (Apple Intelligence or `localhost`). See [docs/privacy.md](docs/privacy.md).

---

## Models & Benchmarks

Every curated speech model is rated per language (**Excellent**, **Very good**, **Good**, **Fair**, **Poor**) using published FLEURS scores and our own M1 Pro benchmarks across 102 languages (329 accuracy runs, 163 speed runs). See [docs/models.md](docs/models.md), [docs/study/08-local-model-benchmarks.md](docs/study/08-local-model-benchmarks.md), and [docs/V016-AUDIT-AND-HANDOFF.md](docs/V016-AUDIT-AND-HANDOFF.md).

---

## Frequently Asked Questions

**Does Kalima work completely offline?**
Yes. Once a speech model is downloaded, dictation works 100% offline. On Apple Silicon Macs, Apple Intelligence rewriting also runs completely on-device.

**Does Kalima support Arabic and mixed Arabic–English dictation?**
Yes. Kalima includes a full RTL Arabic interface, curated Arabic-capable local models (Cohere Transcribe Arabic, Whisper Large/Turbo), Arabic spelling-variant matching in your personal dictionary, and language-aware filler removal.

**How does Kalima prevent AI rewriting from hallucinating or answering my dictation?**
Kalima isolates transcripts inside `<transcript>` boundaries, enforces strict output validation (prompt-leak detection, assistant-reply rejection, accidental-translation rejection, negation/number/URL preservation), and falls back cleanly to your raw transcript if a model misbehaves.

**Is there a Linux or mobile version?**
Not yet. Kalima currently targets macOS (Apple Silicon & Intel) and Windows (x64 & ARM64). If you need Linux today, check out upstream [Handy](https://github.com/cjpais/Handy).

---

## Building from Source

```bash
bun install
mkdir -p src-tauri/resources/models
curl -L -o src-tauri/resources/models/silero-vad-v6.2-F32.gguf \
  https://huggingface.co/handy-computer/silero-vad-v6.2-gguf/resolve/main/silero-vad-v6.2-gguf/silero-vad-v6.2-F32.gguf
bun run tauri dev
```

See [BUILD.md](BUILD.md) for macOS and Windows toolchain details.

## Contributing

Bug reports go to [Issues](https://github.com/yeegz/kalima/issues); ideas and questions go to [Discussions](https://github.com/yeegz/kalima/discussions). Translations across all 28 locales are welcome (`bun run check:translations`). See [CONTRIBUTING.md](CONTRIBUTING.md).

## Credits & License

> Kalima began as a fork of [Handy](https://github.com/cjpais/Handy) by CJ Pais, released under the MIT license. Thank you to CJ and the Handy contributors. Kalima is an independent project and is not affiliated with or endorsed by Handy.

Built with [Tauri](https://tauri.app), [transcribe.cpp](https://github.com/handy-computer/transcribe-cpp), [ggml](https://github.com/ggml-org/ggml), [Whisper](https://github.com/openai/whisper), [Parakeet](https://huggingface.co/nvidia), and [Silero VAD](https://github.com/snakers4/silero-vad).

Licensed under the **MIT License**. See [LICENSE](LICENSE).
