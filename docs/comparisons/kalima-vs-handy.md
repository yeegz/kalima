# Kalima vs. Handy

> **Last verified:** December 2026
> **Sources:** [Handy Repository (`cjpais/Handy`)](https://github.com/cjpais/Handy) · [Kalima Repository (`yeegz/kalima`)](https://github.com/yeegz/kalima)
> **Attribution:** Kalima is proudly forked from [Handy](https://github.com/cjpais/Handy) by CJ Pais under the MIT License. We preserve Handy's clean local-first Tauri + Rust architecture and credit its foundation.

## Quick Verdict

- **Choose Kalima** if you are on **macOS or Windows** and want Handy's fast local-first engine **plus** context-aware writing styles (Email, Messages, Notes, AI Prompt for Claude Code / Cursor), per-app & browser-tab style rules, Apple Intelligence prompt-injection & hallucination hardening, first-class Arabic & RTL support, an expanded floating pill with live app/style chips, a local MCP server, and a Raycast extension.
- **Choose Handy** if you run **Linux** (`.AppImage`, `.deb`, `.rpm`, Wayland workflows), want a minimal verbatim dictation utility with zero extra UI surface, or want immediate installation via official `brew install --cask handy` / `winget install cjpais.Handy`.

---

## Side-by-Side Comparison

| Feature                               | Kalima                                                                                                                                                                            | Handy (`cjpais/Handy`)                           |
| :------------------------------------ | :-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | :----------------------------------------------- |
| **License & Core Architecture**       | MIT · Tauri + Rust + isolated `--transcribe-worker`                                                                                                                               | MIT · Tauri + Rust + local inference             |
| **Operating Systems**                 | macOS (Apple Silicon + Intel), Windows (x64 + ARM64)                                                                                                                              | macOS, Windows, **Linux** (AppImage / deb / rpm) |
| **macOS Code Signing & Notarization** | Signed with Apple Developer ID & Apple Notarized (`spctl` verified)                                                                                                               | Signed & notarized releases                      |
| **Contextual Writing Styles**         | 15 built-in styles, per-app & browser-tab rules (Gmail, Claude, Cursor, Slack, etc.), on-device macOS screen context                                                              | Basic user-configured post-processing prompts    |
| **AI Post-Processing Safety**         | Strict `<transcript>` isolation, leak/hallucination/assistant-answer/negation/number/URL guards, 20 s native Apple Intelligence timeout + cancellation, concurrency semaphore     | Standard LLM post-processing                     |
| **Arabic & Multilingual**             | Full Arabic RTL UI (29 languages), Arabic spelling folding (`أ/إ/آ→ا`, `ة→ه`, `ى→ي`) in dictionary & snippets, Cohere Arabic + Whisper + Parakeet                                 | Whisper/Parakeet multilingual support            |
| **Floating Overlay Pill**             | Smoothly animated pill with live destination app icon, style chip, and instant dismiss animation                                                                                  | Minimal recording overlay                        |
| **Developer Integrations**            | Headless CLI (`--status --json`, `--history N --json`, `--dictionary --json`, `--transform-selection`), **MCP server** (Claude Code / Cursor), **Raycast extension** (6 commands) | CLI flags & `handy-cli`                          |
| **Package Managers**                  | Homebrew Cask & WinGet manifests in-repo with verified SHA-256 (registry submission pending)                                                                                      | Live in official Homebrew Cask & WinGet          |

---

## Where Handy Is Currently Ahead

1. **Linux support:** Handy is a first-class Linux dictation app with `.AppImage`, `.deb`, `.rpm`, and Wayland support. Kalima focuses on macOS and Windows today.
2. **Official package manager availability:** `brew install --cask handy` and `winget install cjpais.Handy` are already merged into the upstream registries.
3. **Minimalism:** Users who only want bare verbatim transcription with minimal settings may prefer Handy's simpler interface.

## Where Kalima Builds Beyond Handy

1. **Production-hardened Apple Intelligence:** Kalima solves prompt leakage, assistant-style replies, accidental translation, blocking UI threads, and truncation bugs — verified with 446 automated Rust tests and live Apple Silicon evaluations.
2. **Context-aware dictation out of the box:** Automatic style switching for email, chat, notes, and AI coding prompts (Claude Code / Cursor) without manually writing prompt engineering templates.
3. **First-class Arabic & mixed-language workflow:** Native RTL design, Arabic-aware fuzzy dictionary matching, and curated Arabic-strong local models.
4. **Modern developer ecosystem:** Zero-dependency local MCP server + 6-command Raycast extension + JSON CLI.
