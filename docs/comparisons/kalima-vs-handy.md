# Kalima vs. Handy

> **Last verified:** December 2026
> **Sources:** [Handy Repository (`cjpais/Handy`)](https://github.com/cjpais/Handy) · [Kalima Repository (`yeegz/kalima`)](https://github.com/yeegz/kalima)
> **Attribution:** Kalima is proudly forked from [Handy](https://github.com/cjpais/Handy) by CJ Pais under the MIT License. We preserve Handy's clean local-first Tauri + Rust architecture and credit its foundation.

## Quick Verdict

- **Choose Kalima** if you want Handy's fast local-first engine **plus** 15 context-aware writing styles (Email, Messages, Notes, Clear prompt for Claude Code / Cursor), per-app & browser-tab style rules, native Voice Editing (`⌃⌥E` / `Ctrl+Alt+E`), backend-driven AI enhancement indicators, Apple Intelligence prompt-injection & hallucination hardening, first-class Arabic & RTL support, a hardened local MCP server, and a Raycast extension.
- **Choose Handy** if you want a minimal verbatim dictation utility with zero extra UI surface, mature community-tested Linux Wayland/X11 workflows, or immediate installation via official `brew install --cask handy` / `winget install cjpais.Handy`.

---

## Side-by-Side Comparison

| Feature                               | Kalima                                                                                                                                                                                    | Handy (`cjpais/Handy`)                           |
| :------------------------------------ | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | :----------------------------------------------- |
| **License & Core Architecture**       | MIT · Tauri + Rust + isolated `--transcribe-worker`                                                                                                                                       | MIT · Tauri + Rust + local inference             |
| **Operating Systems**                 | macOS (Apple Silicon + Intel), Windows (x64 + ARM64), Linux (x86_64 + ARM64: AppImage / `.deb` / `.rpm` / Nix)                                                                            | macOS, Windows, **Linux** (AppImage / deb / rpm) |
| **macOS Code Signing & Notarization** | Signed with Apple Developer ID & Apple Notarized (`spctl` verified)                                                                                                                       | Signed & notarized releases                      |
| **Contextual Writing Styles**         | 15 built-in styles, per-app & browser-tab rules (Gmail, Claude, Cursor, Slack, etc.), backend-driven pill & history enhancement indicators                                                | Basic user-configured post-processing prompts    |
| **Voice Editing**                     | Native desktop Voice Edit hotkey (`⌃⌥E` / `Ctrl+Alt+E`) + secure stdin CLI / Raycast / MCP (strictly separated from dictation)                                                            | Not built-in                                     |
| **AI Post-Processing Safety**         | Strict `<transcript>` isolation, leak/hallucination/assistant-answer/negation/number/URL/math-answer guards, 20 s native Apple Intelligence timeout + cancellation, concurrency semaphore | Standard LLM post-processing                     |
| **Arabic & Multilingual**             | Full Arabic RTL UI (29 languages), Arabic spelling folding (`أ/إ/آ→ا`, `ة→ه`, `ى→ي`) in dictionary & snippets, Cohere Arabic + Whisper + Parakeet                                         | Whisper/Parakeet multilingual support            |
| **Floating Overlay Pill**             | Smoothly animated pill with live destination app icon, style chip, backend-driven AI enhancement status, and instant dismiss animation                                                    | Minimal recording overlay                        |
| **Developer Integrations**            | Headless CLI (`--status`, `--history`, `--dictionary`, `--discover-local-llm`, `--transform-stdin`), **hardened opt-in MCP server**, **Raycast extension** (6 commands)                   | CLI flags & `handy-cli`                          |
| **Package Managers**                  | Homebrew Cask & WinGet manifests in-repo with verified SHA-256 (upstream registry submission pending)                                                                                     | Live in official Homebrew Cask & WinGet          |

---

## Where Handy Is Currently Ahead

1. **Community battle-tested Linux desktop installs:** While Kalima ships `.AppImage`, `.deb`, `.rpm`, and Nix builds in `v0.1.7` (with Ubuntu CI & container verification), Handy has a longer track record of community-tested physical Linux Wayland/X11 installs.
2. **Official package manager availability:** `brew install --cask handy` and `winget install cjpais.Handy` are already merged into the upstream registries.
3. **Minimalism:** Users who only want bare verbatim transcription with minimal settings may prefer Handy's simpler interface.

## Where Kalima Builds Beyond Handy

1. **Production-hardened Apple Intelligence & transparent feedback:** Kalima solves prompt leakage, assistant-style replies, accidental translation, blocking UI threads, and truncation bugs — verified with 449 automated Rust tests, a 200-case multilingual evaluation, and backend-driven enhancement indicators.
2. **Context-aware dictation & native Voice Editing out of the box:** Automatic style switching for email, chat, notes, and AI coding prompts (Claude Code / Cursor) plus dedicated selected-text voice editing (`⌃⌥E` / `Ctrl+Alt+E`).
3. **First-class Arabic & mixed-language workflow:** Native RTL design, Arabic-aware fuzzy dictionary matching, and curated Arabic-strong local models.
4. **Modern developer ecosystem:** Hardened opt-in local MCP server + 6-command Raycast extension + JSON CLI with local LLM discovery.
5. **A script by the camera (`v0.4.0`):** Kalima shows a script at the top of the screen or floating, and moves it with your voice or at a steady pace. Handy's README lists nothing like it (checked December 2026). Kalima also leaves its own windows out of screen recordings on macOS and Windows, by default. Suggested answers from your own notes are written on your computer, by Apple Intelligence or by a model you run in Ollama or LM Studio. They stay visible to others in a shared screen, and the window says so.
