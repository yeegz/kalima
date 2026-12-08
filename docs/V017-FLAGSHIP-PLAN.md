# Kalima v0.1.7 — Flagship Competitive Release Plan & Architecture

**Baseline:** `v0.1.6` (`8b1de7d4` + smooth pill dismiss animation)  
**Scope:** Surpass Handy and compete with Wispr Flow, Spokenly, Superwhisper, VoiceInk, Aqua Voice, and MacWhisper on reliability, intelligence, performance, developer integrations, and distribution. _(Distribution website is explicitly out of scope for `v0.1.7`.)_

---

## 1. Handy Parity & Superiority Summary

| Area                      | Handy (Upstream)                                           | Kalima (`v0.1.6`+)                                                                                                                               | `v0.1.7` Target                                                                                                                     |
| ------------------------- | ---------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------- |
| **Core speech engine**    | `transcribe.cpp` + Silero VAD + `ggml`                     | Same engine + startup model preload + lower paste/tail latency                                                                                   | Head-to-head 100-dictation benchmark on identical hardware/models                                                                   |
| **Multilingual & Arabic** | Basic language selector                                    | 101 languages, dialect/accent/script chips, Arabic RTL across 29 locales, per-language model routing                                             | Verified WER/CER benchmarks for English, MSA, Egyptian Arabic, mixed EN-AR                                                          |
| **AI enhancement**        | Generic single prompt                                      | 12 app/site-aware styles, on-device Apple Intelligence + screen context, strict leak/hallucination/negation/URL/number guards, 30-case live eval | Voice-command editing ("make this shorter"), 200+ case eval corpus, Windows local LLM (Foundry Local / Ollama auto-detect)          |
| **Floating bar**          | Simple status pill                                         | Board D 10-bar pill (`54×8` → `128×36`), smooth dismiss fold on no-speech, live destination/style/context chips                                  | Zero-flicker rapid takes, full accessibility                                                                                        |
| **Distribution**          | GitHub Releases, Homebrew Cask, Linux AppImage/deb/rpm/Nix | GitHub Releases (macOS notarized DMG, Windows NSIS/MSI), draft-until-all-4-platforms-pass                                                        | First-party Homebrew tap (`packaging/homebrew/Casks/kalima.rb`) → Homebrew Cask, WinGet manifests, experimental Linux CI validation |
| **Developer ecosystem**   | CLI + Raycast extension + transcription hook               | Inherited CLI (`--list-models`, etc.) + transcription hook                                                                                       | Stable documented CLI subcommands (`start`, `stop`, `toggle`, `cancel`, `status`, `history`, `style`) + official Raycast extension  |

---

## 2. Immediate `v0.1.7` Execution Milestones

1. **Pill & UX polish (started):** Smooth `dismiss` closing animation in `KalimaBar.tsx` + `RecordingOverlay.css` when nothing was detected (folds smoothly from exact live `(w, h)` to handle without snapping to the `work` capsule).
2. **Developer CLI & Raycast Extension:**
   - Expose stable JSON-output CLI commands (`kalima status`, `kalima history --limit N --json`, `kalima toggle`, `kalima cancel`, `kalima style <id>`).
   - Build the Raycast extension backed strictly by the CLI (zero direct SQLite manipulation, zero external telemetry).
3. **Package Manager Distribution:**
   - Publish `yeegz/homebrew-tap` from `packaging/homebrew/Casks/kalima.rb` with automated SHA-256 updates in `release.yml` (targeting `brew install --cask kalima` once Homebrew Cask notability criteria are met).
   - Add WinGet manifest generation (`.yaml` with exact SHA-256 hashes from GitHub Releases) for `winget install yeegz.Kalima`.
4. **Windows Parity & Native Testing:**
   - Complete Windows UI Automation (`IUIAutomation`) for `screen_context.rs` (skipping `IsPassword`), cross-platform favicon decoding, and Foundry Local / Ollama local AI auto-detection.
   - Run physical Windows 11 x64 + ARM64 validation and head-to-head Handy vs. Kalima 100-dictation benchmarks.
