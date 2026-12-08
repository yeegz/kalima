# Voice dictation feature matrix: Handy vs the market

Researched 7 Dec 2026. Handy facts come from this fork's code (`src-tauri/src/settings.rs`, `src/components/settings/`, `src/i18n/locales/en/translation.json`, `src-tauri/src/catalog/catalog.json`, `README.md`, `AGENTS.md`). Competitor facts come from official sites, docs, changelogs and pricing pages, read with WebFetch/WebSearch only (nothing installed, no sign-ins). Where an official page was silent, a third-party source is named as such or the cell says `?`.

**Legend:** ✓ has it · ◐ partial / limited / paid add-on / needs setup · ✗ not offered (or not found in official sources) · ? could not confirm either way.

**Apps:** Handy (H) · Wispr Flow (WF) · Spokenly (SP) · Superwhisper (SW) · Aqua Voice (AQ) · Monologue (MO) · VoiceInk (VI) · Willow Voice (WI) · MacWhisper (MW) · Apple Dictation (AP, macOS baseline)

---

## 0. What Handy does today (from the code)

| Area                | What exists                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | Where                                                                           |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------- |
| Shortcuts           | Three bindings: Transcribe, Transcribe with Post-Processing, Cancel (Esc). Activation: Toggle, Push-to-talk, or Hold-or-Toggle hybrid (decided by `hold_threshold_ms`, default 300 ms). Two keyboard backends (HandyKeys, Tauri) or None. Secure Input fallback on macOS.                                                                                                                                                                                                                        | `settings.rs` `ShortcutActivation`, `KeyboardImplementation`; `secure_input.rs` |
| CLI / remote        | `--toggle-transcription`, `--toggle-post-process`, `--cancel`, `--start-hidden`, `--no-tray`, `--debug`; SIGUSR2 on Linux; community Raycast extension                                                                                                                                                                                                                                                                                                                                           | `cli.rs`, README                                                                |
| Models              | 76 catalog entries, all local (transcribe-cpp, GGML/GGUF): Whisper S/M/Turbo/Large, Parakeet v2/v3/Unified/Ultra, Canary, Qwen3-ASR, Voxtral, SenseVoice, Granite, GigaAM, Moonshine (incl. Arabic/JA/KO/ZH/VI/UK), Cohere Transcribe (incl. Arabic), MedASR, Breeze, plus diarization (Sortformer 4-speaker) and multitalker Parakeet. Per-language accuracy and speed rubric in the model table. Custom `.bin`/`.gguf` drop-in, HF cache discovery. GPU (Metal/Vulkan) or CPU, unload timeout. | `catalog.json`, `models/`                                                       |
| Live preview        | Overlay styles None / Minimal (pill) / Live (panel with streaming text) for streaming-capable models (Parakeet Unified, Nemotron, Voxtral Realtime, Moonshine Streaming). Overlay top or bottom.                                                                                                                                                                                                                                                                                                 | `OverlayStyle`, `overlay.rs`                                                    |
| Language            | Language picker, Auto, Preferred Languages, separate language-ID model (VoxLingua107) with "Limit Auto to My Languages", Translate to English (model-dependent), Chinese script conversion (Simplified / Traditional TW / HK).                                                                                                                                                                                                                                                                   | `LanguageDetectionMode`, `ChineseScript`                                        |
| Clean-up            | Rule-based filler-word removal with a custom list. Custom Words: sent to the model as vocabulary when it supports it, otherwise fuzzy-corrected after transcription (threshold setting).                                                                                                                                                                                                                                                                                                         | `audio_toolkit/text.rs`, `transcription.rs`                                     |
| LLM post-processing | Optional. Providers: OpenAI, Anthropic, OpenRouter, Groq, Cerebras, Z.ai, AWS Bedrock, Apple Intelligence (on-device, macOS 26+), Custom (OpenAI- or Anthropic-format base URL, so Ollama/LM Studio work). Named prompt library with `${output}`; one prompt selected at a time; separate hotkey forces it.                                                                                                                                                                                      | `PostProcessProvider`, `LLMPrompt`, `actions.rs`                                |
| Output              | Paste via Ctrl/Cmd+V, Shift+Insert, Ctrl+Shift+V, Direct typing, None, or external script; Linux typing tools (wtype, dotool, ydotool, xdotool, kwtype); clipboard restore or copy; Reliable Paste (beta); paste delays; trailing space; Auto Submit (Enter / Ctrl+Enter / Cmd+Enter). Transcription hook (`hooks/transcription`, stdin to stdout, macOS/Linux).                                                                                                                                 | `PasteMethod`, `transcription_hook.rs`                                          |
| History             | SQLite: entries with raw and post-processed text, prompt used, source, language; Save (star), copy, delete, re-transcribe, open recordings folder; history limit and audio retention (never / limit / 3 days / 2 weeks / 3 months). **No search.**                                                                                                                                                                                                                                               | `managers/history.rs`, `HistorySettings.tsx`                                    |
| File transcription  | Transcribe File button plus drag-and-drop of audio/video into History, with progress. Long-audio chunking.                                                                                                                                                                                                                                                                                                                                                                                       | `history/transcribeFiles.ts`                                                    |
| Audio               | Mic picker, input channel, clamshell mic, output device, AirPods mode, mute while recording, always-on mic, keep mic open between dictations, VAD (Silero or Earshot), extra recording buffer. Audio feedback sounds (Marimba, Pop, Custom) with volume.                                                                                                                                                                                                                                         | `settings.rs`                                                                   |
| App shell           | Onboarding with try-it step, light/dark/system theme, 20+ UI languages, tray, autostart, start hidden, What's New, updater, debug panel, error notices system. Mac, Windows, Linux (X11 and Wayland). Free, MIT, fully offline by default.                                                                                                                                                                                                                                                       | `App.tsx`, `notices.rs`                                                         |

**Not in Handy:** context awareness (app, selection, screen), per-app modes, command/edit mode, replacements and snippets, auto-learning, spoken punctuation commands, history search, stats, meetings, notes, sync, mobile, teams.

---

## 1. Feature matrix

### 1a. Capture and output

| Feature                          | H                                    | WF                            | SP                        | SW           | AQ                     | MO                    | VI                                               | WI              | MW             | AP                                   |
| -------------------------------- | ------------------------------------ | ----------------------------- | ------------------------- | ------------ | ---------------------- | --------------------- | ------------------------------------------------ | --------------- | -------------- | ------------------------------------ |
| Global hotkey, push-to-talk      | ✓                                    | ✓                             | ✓ hold-to-talk            | ✓ [^sw-docs] | ✓ Fn default           | ✓                     | ✓                                                | ✓ hold-to-speak | ✓ Pro "Global" | ◐ toggle only                        |
| Toggle / hybrid tap-or-hold      | ✓ hybrid default                     | ✓ double-tap PTT = hands-free | ◐ MacBook taps            | ?            | ?                      | ✓ [^mo-short]         | ✓ toggle, PTT, hybrid, double-tap, mouse buttons | ?               | ?              | ✓                                    |
| Hands-free long dictation        | ✓ toggle, no cap                     | ✓ 20 min cap, warns at 19     | ◐                         | ?            | ?                      | ?                     | ✓                                                | ?               | ?              | ✓ no limit, stops after 30 s silence |
| Cancel / undo insert             | ✓ Esc, `--cancel`                    | ✓ Esc + Undo toast            | ?                         | ?            | ?                      | ✓                     | ✓ Esc×2                                          | ?               | ?              | ✓                                    |
| Paste last / retry last shortcut | ◐ via History                        | ◐ retry on iOS                | ?                         | ◐ reprocess  | ?                      | ?                     | ✓ paste last, retry, Quick History               | ?               | ?              | ✗                                    |
| Live text while speaking         | ✓ Live overlay (streaming models)    | ✗ not documented              | ✓ some models             | ◐ meetings   | ✓ Realtime Mode (Max)  | ?                     | ?                                                | ? claims 200 ms | ?              | ✓ inline                             |
| Auto-send (press Enter)          | ✓ Auto Submit                        | ?                             | ✓ Paste and Send, trigger | ?            | ✓ "send it" (Realtime) | ✓ Auto enter per mode | ✓ Auto Send                                      | ?               | ?              | ✗                                    |
| Choose any mic, incl. virtual    | ✓ + channel, clamshell, AirPods mode | ✓ (Aug 2026)                  | ✓ + phone/Watch as mic    | ?            | ?                      | ?                     | ?                                                | ?               | ✓              | ✓                                    |
| Start/stop sounds, mute media    | ✓ themes, volume, mute               | ✓                             | ?                         | ✓            | ?                      | ?                     | ?                                                | ?               | ?              | ✓                                    |

### 1b. Recognition

| Feature                                   | H                                             | WF                                      | SP                    | SW                                | AQ                  | MO                        | VI                  | WI                    | MW                            | AP                        |
| ----------------------------------------- | --------------------------------------------- | --------------------------------------- | --------------------- | --------------------------------- | ------------------- | ------------------------- | ------------------- | --------------------- | ----------------------------- | ------------------------- |
| Local / offline STT                       | ✓ 76 models                                   | ✗ cloud (Canto)                         | ✓ Whisper, Parakeet   | ✓                                 | ◐ "varies"          | ◐ raw only, Apple silicon | ✓                   | ◐ claims offline mode | ✓                             | ✓                         |
| Cloud STT / bring your own key            | ✗                                             | ✓ hosted                                | ✓ hosted + BYO        | ✓ Pro + BYO                       | ✓ Avalon 1.5        | ✓ hosted                  | ✓ cloud providers   | ✓ hosted              | ✓ BYO (Deepgram, ElevenLabs…) | ✗                         |
| 100+ languages                            | ✓ model-dependent                             | ✓                                       | ✓                     | ✓                                 | ◐ (list in guide)   | ✓                         | ?                   | ✓                     | ✓ ~100                        | ◐ region-dependent        |
| Auto-detect language                      | ✓ + separate LID model, limit to my languages | ✓ (not Android), suggests languages     | ✓                     | ?                                 | ✓ Instant mode only | ✓ or pick up to 3         | ◐ per mode          | ✓                     | ?                             | ◐ manual switch via Globe |
| Code-switching in one dictation           | ◐ model-dependent                             | ✗ one language per dictation [^wf-lang] | ?                     | ?                                 | ?                   | ✓ pick all used languages | ?                   | ✓ claims mid-session  | ?                             | ✓                         |
| Whisper / quiet speech mode               | ✗                                             | ✓                                       | ◐ use phone mic       | ✗                                 | ✗                   | ✗                         | ✗                   | ✓ "Whisper mode"      | ✗                             | ✗                         |
| Translate while dictating                 | ◐ to English (some models)                    | ✗ (meeting summaries only)              | ◐ via AI instructions | ✓ to English; any via custom mode | ✗                   | ✗                         | ◐ via prompt        | ◐ Edit can translate  | ✓ transcripts + subtitles     | ✗                         |
| Model picker with accuracy/speed guidance | ✓ per-language rubric                         | ✗                                       | ✓ comparison doc      | ✓ library                         | ◐ selector          | ◐ local/remote            | ✓ + speed analytics | ✗                     | ✓                             | ✗                         |

### 1c. Clean-up and formatting

| Feature                                          | H                                              | WF                                              | SP                     | SW              | AQ                       | MO  | VI                                 | WI  | MW              | AP                                  |
| ------------------------------------------------ | ---------------------------------------------- | ----------------------------------------------- | ---------------------- | --------------- | ------------------------ | --- | ---------------------------------- | --- | --------------- | ----------------------------------- |
| Filler-word removal                              | ✓ rule-based, custom list                      | ✓                                               | ✓ local cleanup        | ✓               | ✓                        | ✓   | ✓                                  | ✓   | ✓               | ✗                                   |
| AI clean-up on by default                        | ✗ opt-in, needs key or Apple Intelligence      | ✓                                               | ✓                      | ✓ modes         | ✓                        | ✓   | ◐ optional                         | ✓   | ◐ own key       | ◐ macOS 27 on-device model, EN, M3+ |
| Backtracking ("2… actually 3")                   | ◐ only if your prompt asks                     | ✓                                               | ◐ via AI               | ◐ via AI        | ✓ fixes structure        | ✓   | ◐ via AI                           | ✓   | ◐               | ✗                                   |
| Spoken punctuation ("comma", "new line")         | ✗                                              | ✓                                               | ✓ Punctuation Commands | ?               | ◐ via instructions       | ?   | ?                                  | ?   | ?               | ✓ + emoji names                     |
| Lists, paragraphs, structure                     | ◐ via prompt                                   | ✓ numbered lists                                | ✓ Smart Paragraphs     | ✓ modes         | ✓                        | ✓   | ◐                                  | ✓   | ◐               | ◐ "new paragraph"                   |
| Match spacing/caps at cursor                     | ◐ trailing space only                          | ✓ reads text near cursor (local)                | ✓ Smart Spacing        | ?               | ?                        | ?   | ?                                  | ?   | ✗               | ✓                                   |
| Code-aware (camelCase, CLI, file tagging in IDE) | ✗                                              | ✓ file tagging in Cursor/Windsurf, syntax-aware | ◐ voice for agents     | ◐ coding agents | ✓ IDE and terminal focus | ◐   | ◐ coding prompt per app            | ◐   | ✗               | ✗                                   |
| Script hook on output                            | ✓ `hooks/transcription`, external-script paste | ✗                                               | ✓ Bash Scripts (Mac)   | ✗               | ✗                        | ✗   | ✓ Local CLI cleanup (Claude/Codex) | ✗   | ✓ webhooks, CLI | ✗                                   |

### 1d. Context and personalisation

| Feature                              | H                              | WF                                      | SP                                  | SW                          | AQ                                    | MO                    | VI                                          | WI                        | MW                     | AP  |
| ------------------------------------ | ------------------------------ | --------------------------------------- | ----------------------------------- | --------------------------- | ------------------------------------- | --------------------- | ------------------------------------------- | ------------------------- | ---------------------- | --- |
| Knows the active app / site          | ✗ (only a user-written hook)   | ✓ app category + site                   | ✓                                   | ✓ Application context (Pro) | ✓ Deep Context                        | ◐ only to pick a mode | ✓                                           | ✓                         | ◐ app prompts          | ✗   |
| Reads selected text / clipboard      | ✗                              | ✓ text-box contents + selection         | ✓ clipboard, app, selection         | ✓ selected + copied (Pro)   | ?                                     | ✗                     | ✓ selection, clipboard                      | ✓                         | ✗                      | ✗   |
| Reads the screen                     | ✗                              | ◐ opt-in screenshot, off by default     | ✗                                   | ✓ Super mode                | ✓ screenshot → words, image discarded | ✗                     | ✓ local OCR, only text sent                 | ✓ Respond reads screen    | ✗                      | ✗   |
| Per-app styles / modes (auto-switch) | ✗ one selected prompt          | ✓ styles per app category (EN, desktop) | ✓ app, site, trigger word, shortcut | ✓ apps + sites              | ✗                                     | ✓ apps + sites        | ✓ apps, sites, trigger                      | ◐ learns tone per context | ✓ app-specific prompts | ✗   |
| Several prompts, quick switch        | ◐ library + 2nd hotkey         | ◐                                       | ✓ per-mode shortcut, picker         | ✓                           | ◐ one instruction set                 | ✓ right-Shift picker  | ✓ Option+1–9                                | ◐                         | ✓                      | ✗   |
| Personal dictionary                  | ✓ biases model, else fuzzy fix | ✓                                       | ✓ + Whisper prompting               | ✓ vocabulary + CSV import   | ✓ synced                              | ✓                     | ✓ + import/export                           | ✓                         | ✓                      | ✗   |
| Replacements (X → Y)                 | ✗                              | ◐ via dictionary                        | ✓ Word Replacements                 | ✓                           | ✓                                     | ?                     | ✓                                           | ?                         | ✓ find and replace     | ✗   |
| Auto-learn from your edits           | ✗                              | ✓ adds corrected spellings              | ✗                                   | ✗ (3rd-party trainer)       | ✗                                     | ✗                     | ✓ asks "Learn this correction?", local mode | ✓                         | ✗                      | ✗   |
| Snippets / voice text expansion      | ✗                              | ✓ rich-text snippets                    | ◐ via replacements                  | ◐ via replacements          | ?                                     | ✗                     | ◐ Smart Replace                             | ✓ "Shortcuts"             | ✗                      | ✗   |
| Learns your writing style            | ✗                              | ✓ personalized styles                   | ✗                                   | ◐ tone slider               | ✗                                     | ◐ instructions        | ✗                                           | ✓                         | ✗                      | ✗   |

### 1e. Commands and agents

| Feature                              | H                      | WF                                | SP                      | SW                     | AQ                     | MO                      | VI                  | WI                 | MW                           | AP                         |
| ------------------------------------ | ---------------------- | --------------------------------- | ----------------------- | ---------------------- | ---------------------- | ----------------------- | ------------------- | ------------------ | ---------------------------- | -------------------------- |
| Edit selected text by voice          | ✗                      | ✓ Command Mode / Transforms (Pro) | ◐ selection as context  | ◐ selection as context | ✓ Edit Mode (also iOS) | ✗                       | ✓ rewrite selection | ✓ Edit             | ✗                            | ✗                          |
| Draft from intent ("reply to John…") | ◐ via prompt           | ◐                                 | ◐                       | ✓ Write for me         | ◐                      | ◐                       | ◐                   | ✓ Scribe / Respond | ◐                            | ✗                          |
| Ask a question / act on the Mac      | ✗                      | ◐ ask Wispr (notes)               | ✓ Agentic Actions (Mac) | ✗                      | ◐ Voice Commands (Max) | ✗                       | ✓ Assistant mode    | ✗                  | ◐ Chat with transcript       | ◐ Voice Control (separate) |
| MCP / CLI / API for agents           | ◐ CLI toggles, Raycast | ✓ MCP connectors                  | ✓ MCP, CLI, deeplinks   | ✓ coding agents, CLI   | ✓ MCP, CLI, API        | ✓ MCP, CLI, API (notes) | ✗                   | ✗                  | ✓ CLI, Zapier, n8n, webhooks | ✗                          |

### 1f. Beyond dictation

| Feature                                 | H                                         | WF                                    | SP                                           | SW                                              | AQ                                      | MO                                  | VI                                                  | WI                                       | MW                                      | AP         |
| --------------------------------------- | ----------------------------------------- | ------------------------------------- | -------------------------------------------- | ----------------------------------------------- | --------------------------------------- | ----------------------------------- | --------------------------------------------------- | ---------------------------------------- | --------------------------------------- | ---------- |
| File transcription                      | ✓ button + drag-drop, progress            | ✗                                     | ✓ speakers, SRT/VTT/MD/JSON                  | ✓ Pro                                           | ✗                                       | ✗                                   | ✓ queue with a mode                                 | ✗                                        | ✓ batch, watched folders, YouTube, URLs | ✗          |
| Meetings (bot-free)                     | ✗ (diarization models already in catalog) | ✓ Notetaker Mac/Win/iOS               | ✓ mic + system audio                         | ✓ speaker labels, summary                       | ✓ Notetaker all platforms               | ✓                                   | ✗                                                   | ✗                                        | ✓ auto start/stop detection             | ✗          |
| Voice notes / scratchpad                | ✗                                         | ✓ Scratchpad, synced                  | ✗                                            | ✓ Note mode                                     | ✗                                       | ✓ Voice Notes, auto-tags, summaries | ◐ Markdown journal                                  | ✗                                        | ◐                                       | ✗          |
| History                                 | ✓ star, re-transcribe, raw + AI text      | ✓ + 14-day audio playback             | ✓ local, retention                           | ✓                                               | ✓ local                                 | ?                                   | ✓                                                   | ?                                        | ✓ editor                                | ✗          |
| History search, filter, export          | ✗                                         | ?                                     | ✓ search, replay, export                     | ✓ full-text search, reprocess with another mode | ?                                       | ✓ notes search                      | ✓ search, filter by mode, replay, diff, re-run, CSV | ?                                        | ✓ search, many exports                  | ✗          |
| Stats (WPM, words, time saved, streaks) | ✗                                         | ✓ WPM, words, fixes, heatmap, streaks | ◐ words, duration                            | ✓ WPM, words, apps, time saved                  | ✓ "Stats and Sharing"                   | ✗                                   | ✓ time saved, streak, model speed                   | ◐ leaderboard page                       | ✗                                       | ✗          |
| Sharing / referral                      | ✗                                         | ✓ referral credit, team leaderboard   | ✗                                            | ✗                                               | ✓ referrals, stat sharing               | ✗                                   | ✗                                                   | ✓ referral (3rd-party), switch programme | ✗                                       | ✗          |
| Sync across devices                     | ✗                                         | ✓ settings, dictionary, Scratchpad    | ✓ settings (Local+)                          | ?                                               | ✓ dictionary                            | ✓ notes (web app)                   | ✗                                                   | ?                                        | ✗                                       | ✓ iCloud   |
| Mobile (iOS keyboard / Android)         | ✗                                         | ✓ iOS keyboard, Android bubble        | ✓ iOS keyboard, Android, Watch, phone-as-mic | ✓ iOS, Android                                  | ✓ iOS keyboard with Voice Edit, Android | ✓ iPhone, iPad, Watch keyboard      | ◐ separate paid iOS app                             | ✓ iOS, Android                           | ◐ iOS app (no detail)                   | ✓ built in |
| Desktop platforms                       | Mac, Win, Linux (X11 + Wayland)           | Mac, Win                              | Mac, Win, Linux, Chrome ext.                 | Mac, Win, Linux                                 | Mac, Win                                | Mac                                 | Mac                                                 | Mac, Win                                 | Mac                                     | Mac        |

### 1g. Privacy, teams, price

| Feature                                       | H                | WF                                                                             | SP                                         | SW                                                                          | AQ                                                                   | MO                                                                | VI                                          | WI                                                | MW                 | AP               |
| --------------------------------------------- | ---------------- | ------------------------------------------------------------------------------ | ------------------------------------------ | --------------------------------------------------------------------------- | -------------------------------------------------------------------- | ----------------------------------------------------------------- | ------------------------------------------- | ------------------------------------------------- | ------------------ | ---------------- |
| Audio never leaves device (default)           | ✓                | ✗                                                                              | ◐ cloud is default; Local Only Mode        | ◐ local models free                                                         | ✗                                                                    | ✗ remote default                                                  | ✓                                           | ◐ offline mode                                    | ✓                  | ✓                |
| Zero retention / no training                  | ✓ (nothing sent) | ◐ Privacy Mode, training opt-out; locked off on Enterprise                     | ✓ local-only                               | ◐ SOC 2 (Enterprise)                                                        | ◐ Privacy Mode off by default for individuals; ZDR on Business       | ✓ "zero LLM data retention" (App Store)                           | ✓                                           | ✓ claims ZDR, E2E                                 | ✓ local            | ✓ opt-in sharing |
| HIPAA / BAA                                   | ✗                | ✓ Growth+                                                                      | ✗                                          | ✗                                                                           | ✓ Max/Business                                                       | ✗                                                                 | ✗                                           | ✓ claims                                          | ✗                  | ✗                |
| Team features (shared dictionary, SSO, usage) | ✗                | ✓ shared dict/snippets, SSO, SCIM, dashboards                                  | ✗                                          | ✓ Enterprise                                                                | ✓ Business: SSO, SCIM, shared dict                                   | ✓ Team plan                                                       | ◐ 10-Mac licence                            | ✓ shared profiles/templates                       | ✗                  | ✗                |
| Open source                                   | ✓ MIT            | ✗                                                                              | ✗                                          | ✗                                                                           | ✗                                                                    | ✗                                                                 | ✓ GPL-3.0                                   | ✗                                                 | ✗                  | ✗                |
| Pricing                                       | Free             | Free (weekly cap); Pro $15/mo or $12/mo yearly; Growth $18–33/seat; Enterprise | Free local; Local+ $39 once; Pro $12–15/mo | Free; Pro monthly/yearly/lifetime (price shown garbled on site); Enterprise | Free 2,000 words; Pro $10/mo; Max $19/mo; Business $19/seat (yearly) | Free 1,000 words lifetime; Pro $15/mo or $144/yr; in Every bundle | One-time $25 / $39 / $49 / $159 (1–10 Macs) | 2,000 free words; ~$15/mo, $12 yearly (3rd-party) | Free; Pro €64 once | Free             |

[^sw-docs]: Superwhisper's docs index lists shortcuts and a recording window; exact push-to-talk vs toggle behaviour was not confirmed in this pass.

[^mo-short]: Monologue docs have a "Shortcuts" page covering start, stop, cancel and paste; exact toggle behaviour not read.

[^wf-lang]: Wispr's own blog says Flow identifies one language per dictation.

---

## 2. Who does each feature best, and why

| Feature                       | Best                 | Why (one line)                                                                                                                 |
| ----------------------------- | -------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| Shortcut behaviours           | VoiceInk             | Toggle, PTT, hybrid, double-tap and mouse buttons, plus paste-last, retry-last and per-mode shortcuts.                         |
| Hands-free                    | Wispr Flow           | Double-tap PTT to lock, clear Done button, warnings before the time cap, transcribes instead of discarding.                    |
| Live text while speaking      | Aqua Voice           | Realtime panel plus "send it" voice command to paste and press Enter. Handy's Live overlay is a close second and fully local.  |
| Local models                  | **Handy**            | 76 local models across many languages, with a per-language accuracy/speed rubric; nobody else offers this range offline.       |
| Cloud accuracy on names/terms | Aqua Voice           | Avalon tuned for key terms (97.4% on their AISpeak-10 test, self-reported).                                                    |
| Auto-detect / multilingual    | Monologue            | Pick up to three languages you mix, auto-detect otherwise; simple and honest about limits.                                     |
| Whisper / quiet speech        | Wispr Flow           | Marketed and tuned for whispering in shared spaces; the only one besides Willow that names it.                                 |
| Translation                   | MacWhisper           | Translates transcripts and subtitles; for live dictation, Superwhisper's custom-mode translation is best.                      |
| AI clean-up and backtracking  | Wispr Flow           | On by default, handles "actually, I meant…" and lists without any prompt writing.                                              |
| Spoken punctuation            | Apple Dictation      | Full punctuation and emoji command set, works offline, zero setup.                                                             |
| Code-aware dictation          | Wispr Flow           | Tags files by spoken name in Cursor/Windsurf and keeps camelCase/snake_case/CLI exact.                                         |
| Context awareness             | VoiceInk             | Selection, clipboard and screen per mode, with screen read by local OCR so only text is sent. Wispr is deeper but cloud-first. |
| Per-app modes                 | Spokenly             | App, website, trigger word, shortcut and picker, with a clear priority order and per-mode output action.                       |
| Dictionary                    | Superwhisper         | Vocabulary (biasing) and replacements (deterministic) in one list, CSV import, CLI.                                            |
| Auto-learning                 | VoiceInk             | Notices your fix within a minute, asks before saving, local mode needs N repeats. Transparent and reversible.                  |
| Snippets                      | Wispr Flow           | Voice cues that insert rich-text blocks, shared across a team.                                                                 |
| Edit by voice                 | Wispr Flow           | Command Mode/Transforms on selected text, no wake word. Aqua's Edit Mode also works on iPhone.                                 |
| Draft from intent             | Willow Voice         | Scribe and Respond read the conversation and write in your style.                                                              |
| Agents / MCP                  | Spokenly             | MCP voice input for Claude Code/Codex/Cursor, CLI and deeplinks, all on device.                                                |
| File transcription            | MacWhisper           | Batch, watched folders, YouTube/URLs, speakers, every export format, automations.                                              |
| Meetings                      | Superwhisper         | Bot-free, speaker-labelled live transcript and summary with decisions and actions.                                             |
| Notes                         | Monologue            | Voice Notes with auto-tagging, summaries, web editor and API access.                                                           |
| History                       | VoiceInk             | Search, filter by mode, replay, see each pipeline step with diff, re-run with another mode, CSV export.                        |
| Stats                         | Wispr Flow           | WPM, fixes made, category split and a streak heatmap.                                                                          |
| Sharing / growth              | Wispr Flow           | Referral credit tied to real use (2,000 words), team leaderboard.                                                              |
| Sync                          | Wispr Flow           | Settings, dictionary and Scratchpad, with Cloud Sync separate from Privacy Mode.                                               |
| Mobile                        | Spokenly             | iOS keyboard, Android, Apple Watch, and the phone works as a mic for the desktop.                                              |
| Linux                         | **Handy**            | Wayland and X11 with five typing tools, Shift+Insert to primary selection, signals and CLI for compositor binds.               |
| Privacy                       | **Handy**            | Nothing leaves the machine unless you add an LLM key; Apple Intelligence keeps even post-processing on device.                 |
| Teams                         | Wispr Flow           | Shared dictionary/snippets, SSO/SCIM, usage reporting, HIPAA BAA, org-wide policies.                                           |
| Price                         | **Handy** / VoiceInk | Free and open; VoiceInk's one-time licence is the best paid deal.                                                              |

---

## 3. What our app should add on top of Handy

Effort: **S** = days, contained in one layer; **M** = 1–3 weeks, Rust + React + settings migration; **L** = a month or more, new platform APIs or a new surface. Estimates assume Handy's layout: settings in `AppSettings` (`settings.rs`), the pipeline in `actions.rs`, text passes in `audio_toolkit/text.rs`, history in SQLite (`managers/history.rs`), bindings in `shortcut/`, output in `clipboard.rs`/`paste_tx`, overlay in `overlay.rs`.

### Must-have (closes the gap users notice in week one)

| #   | Add                                                                                                                                                                                                                          | Reason                                                                                                                                                                                   | Effort                                                     |
| --- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------- |
| 1   | **Great clean-up by default**: ship a tuned default prompt (backtracking, lists, punctuation, no rewording) and one-click local LLM (Apple Intelligence on Mac, Ollama/LM Studio via the existing Custom provider elsewhere) | Every paid app's core promise is "polished text without asking"; Handy hides it behind a key and a prompt editor.                                                                        | S (prompt + onboarding step) → M (bundled small local LLM) |
| 2   | **Replacements and snippets**: turn Custom Words into rows of `spoken → written`, with an optional "snippet" flag for long/multi-line text                                                                                   | Cheap, deterministic, works offline; Superwhisper, Spokenly, VoiceInk and Wispr all have it. Slots in next to `apply_custom_words`.                                                      | S                                                          |
| 3   | **Per-app modes**: a Mode = prompt + model + language + output action (paste, paste+Enter, copy only), auto-picked by frontmost app/site, with a manual picker and a hotkey per mode                                         | Standard across Spokenly, Superwhisper, VoiceInk, Monologue, Wispr. Needs frontmost-app lookup (Windows helper already exists in `utils.rs`; add NSWorkspace on Mac; X11 only on Linux). | M                                                          |
| 4   | **Command mode: edit selected text by voice** (new `command` binding: copy selection, send instruction + selection to the LLM, paste over it, one-key undo)                                                                  | The single most-cited "AI dictation" feature (Wispr, Aqua, Willow, VoiceInk). Reuses the clipboard save/restore and LLM client already in place.                                         | M                                                          |
| 5   | **Context variables in prompts**: `${app}`, `${selection}`, `${clipboard}`, `${before_cursor}`, each with a per-mode toggle                                                                                                  | Improves names and tone without screenshots; the prompt template already supports `${output}`. Accessibility read on Mac, UIA on Windows.                                                | M                                                          |
| 6   | **History search, filter and quick actions**: full-text search (SQLite FTS5), filter by mode/app/saved, "paste last" and "retry last with current mode" shortcuts                                                            | Handy already stores raw and AI text; without search the history stops being useful after a week.                                                                                        | S                                                          |
| 7   | **Local stats home**: words, WPM, time saved vs 40 WPM typing, streak, top apps                                                                                                                                              | Every leader uses it to show value; all data is local. Needs a `duration_ms` (and `app`) column via a new migration.                                                                     | S                                                          |

### Should-have (makes it feel complete and ours)

| #   | Add                                                                                                                                                    | Reason                                                                                                                                                            | Effort                                           |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------ |
| 8   | **Auto-learn corrections**: watch the field for ~60 s after paste, offer "Learn this?" as a replacement, never silent                                  | Wispr, Willow and VoiceInk all have it; VoiceInk's ask-first pattern fits a privacy brand.                                                                        | L (AX on Mac, UIA on Windows; Linux best-effort) |
| 9   | **Offline spoken commands**: "comma", "new paragraph", "bullet", "scratch that", "all caps" handled by rules before any LLM                            | Apple-level basics with zero network; makes local-only users happy.                                                                                               | S–M                                              |
| 10  | **Hands-free polish**: double-tap PTT to lock, Done/Cancel on the overlay, silence auto-stop, long-session warning                                     | Handy's toggle works but gives no feedback for long sessions; Wispr's flow is the bar.                                                                            | S                                                |
| 11  | **Quiet/whisper mode**: input gain/AGC and a softer VAD threshold preset                                                                               | Only Wispr and Willow claim it; a cheap differentiator for open offices.                                                                                          | S–M                                              |
| 12  | **Developer mode**: camelCase/snake_case/kebab commands, exact CLI text, file-name tagging from the active IDE window title or a chosen project folder | Developers are the core early audience (Cursor, Claude Code users); Wispr owns this today.                                                                        | M–L                                              |
| 13  | **Meetings and system audio**: record mic + system audio, diarize with the Sortformer model already in the catalog, summarise with the configured LLM  | The catalog already ships diarization and multitalker models; capture is the missing piece (ScreenCaptureKit/Core Audio taps, WASAPI loopback, PipeWire monitor). | L                                                |
| 14  | **File transcription exports**: SRT/VTT/Markdown/TXT, batch queue, speaker labels                                                                      | Timestamps exist for many catalog models; MacWhisper shows people pay for this.                                                                                   | M                                                |
| 15  | **Local agent bridge**: MCP server and a `handy transcribe <file>` CLI bound to 127.0.0.1                                                              | Spokenly, Aqua and Superwhisper court Claude Code/Codex users; Handy already has a CLI surface to extend.                                                         | M                                                |
| 16  | **Any-language translation as a mode** (LLM step with target language)                                                                                 | Handy only translates to English and only with some models.                                                                                                       | S                                                |

### Later

| #   | Add                                                                                                                     | Reason                                                                                                    | Effort |
| --- | ----------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------- | ------ |
| 17  | Voice notes / scratchpad window with tags and Markdown export                                                           | Monologue and Wispr turn dictation into a daily habit this way.                                           | M      |
| 18  | Screen context via local OCR (Vision on Mac, Windows.Media.Ocr), text only, opt-in per mode                             | Helps names on screen; VoiceInk shows it can stay private.                                                | M–L    |
| 19  | Sync of settings, modes and dictionary through a user-chosen folder (iCloud Drive, Dropbox, git) instead of our servers | Keeps the no-server promise while covering two-Mac users.                                                 | M      |
| 20  | iOS keyboard / phone-as-mic companion                                                                                   | Every paid leader has mobile; Tauri can't build a keyboard extension, so this is a separate Swift target. | L      |
| 21  | Team pack: shared dictionary/modes file, MDM-friendly config, usage export                                              | Entry point for paid team use without a backend.                                                          | M      |
| 22  | Shareable stats card and referral link                                                                                  | Growth loop the leaders use; only after stats exist.                                                      | S      |
| 23  | Personal style learning from your own sent text (local)                                                                 | Wispr and Willow sell it; hard to do well and privately.                                                  | L      |

---

## 4. Where no app does it well yet: chances to stand out

1. **Proof of privacy, per dictation.** Everyone says "private"; none show it. Show a small receipt on each history entry and in the overlay: "Audio: this Mac. Text: this Mac" or "Text sent to Anthropic, 214 chars, context: app name only". Handy is the only one whose default answer is always "nothing left".
2. **See and undo the AI's edit at paste time.** VoiceInk shows a diff only inside history. Nobody lets you press one key right after insertion to swap the polished text for the raw transcript (or back). Handy already stores both.
3. **Fully local, Flow-grade pipeline.** Monologue's local path drops cleanup; Spokenly's local cleanup is basic; Wispr and Aqua are cloud-only. A local ASR + small local LLM tuned for backtracking and lists, with a "works on a plane" badge, has no real competitor.
4. **Context with a per-app privacy policy you can read.** Wispr skips banking apps and password fields; others are all-or-nothing per mode. Offer per-app rules ("never read context in Mail", "app name only in Slack") and show what was read.
5. **Mixed-language dictation, done properly.** Wispr picks one language per dictation; most others need manual selection. Handy already has Arabic-specific models (Cohere Arabic, Moonshine Arabic), a language-ID model and preferred languages. Mixed Arabic/English (or Hindi/English, Spanish/English) with correct RTL paste would be a real niche win.
6. **Benchmark models on your own voice.** Handy rates models per language from public data; nobody lets you read five sentences and get your own accuracy and speed ranking on your hardware. It turns 76 models from confusing into a selling point.
7. **Fix the last dictation by voice without selecting.** "Scratch that", "change Tuesday to Wednesday", "make that a list" applied to the text you just inserted. Command modes all need a manual selection first.
8. **Linux and Wayland as first-class.** Among the commercial apps only Spokenly and Superwhisper list Linux, and Wayland support is rarely mentioned. Handy already handles typing tools, primary selection and compositor bindings: polish it and own that audience.
9. **Scriptable pipeline with a GUI.** Handy's transcription hook is unique but shell-only. A visual list of steps (replace, prompt, script, translate, send) per mode turns it into a power-user tool with no equal.

---

## Sources

**Handy (this fork):** `README.md`, `AGENTS.md`, `src-tauri/src/settings.rs`, `src-tauri/src/catalog/catalog.json`, `src-tauri/src/managers/history.rs`, `src-tauri/src/managers/transcription.rs`, `src-tauri/src/audio_toolkit/text.rs`, `src-tauri/src/utils.rs`, `src/components/settings/`, `src/i18n/locales/en/translation.json`.

**Wispr Flow**

- Features: https://wisprflow.ai/features
- Pricing: https://wisprflow.ai/pricing
- Changelog (What's New): https://wisprflow.ai/whats-new
- Context Awareness: https://docs.wisprflow.ai/articles/4678293671-Context-Awareness
- Command Mode: https://docs.wisprflow.ai/articles/4816967992-how-to-use-command-mode
- Hands-free: https://docs.wisprflow.ai/articles/6391241694-Use-Flow-hands-free
- Usage/stats tab: https://docs.wisprflow.ai/articles/8760230576-your-usage-tab-track-your-dictation-stats-in-wispr-flow
- Styles: https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles
- Multiple languages: https://docs.wisprflow.ai/articles/3191899797-use-flow-with-multiple-languages
- Languages blog: https://wisprflow.ai/post/supporting-languages
- Data controls / security: https://wisprflow.ai/data-controls, https://docs.wisprflow.ai/articles/3147443438-Security-Overview
- Referral: https://docs.wisprflow.ai/articles/6496688316-how-to-find-your-referral-link

**Spokenly**

- Home: https://spokenly.app
- Docs index and full text: https://spokenly.app/docs, https://spokenly.app/llms-full.txt
- Modes: https://spokenly.app/docs/modes
- History: https://spokenly.app/docs/history
- Model comparison: https://spokenly.app/docs/model-comparison
- Local-only mode: https://spokenly.app/docs/local-only-mode

**Superwhisper**

- Home: https://superwhisper.com
- Pricing: https://superwhisper.com/pricing
- Docs: https://superwhisper.com/docs, https://superwhisper.com/docs/modes/modes.md
- History: https://superwhisper.com/docs/get-started/interface-history
- Vocabulary and replacements: https://superwhisper.com/docs/get-started/interface-vocabulary, https://superwhisper.com/docs/get-started/interface-replacements
- Changelog: https://superwhisper.com/changelog

**Aqua Voice**

- Home and pricing: https://aquavoice.com
- FAQ: https://aquavoice.com/faq
- Languages guide: https://aquavoice.com/guide/languages
- Deep Context details (third-party review): https://usevoicy.com/blog/aqua-voice-review/

**Monologue**

- Home: https://www.monologue.to
- Pricing: https://www.monologue.to/pricing
- Docs index: https://www.monologue.to/docs/llms.txt
- Modes: https://www.monologue.to/docs/personalize/modes-and-instructions
- Languages and models: https://www.monologue.to/docs/dictation/languages-and-models
- Plans: https://www.monologue.to/docs/account-and-privacy/account-and-billing
- iPhone app (privacy claims): https://apps.apple.com/app/id6755956193

**VoiceInk**

- Home and pricing: https://tryvoiceink.com
- Docs index: https://tryvoiceink.com/llms.txt
- Context awareness: https://tryvoiceink.com/docs/context-awareness
- Power Mode / Modes: https://tryvoiceink.com/docs/power-mode, https://tryvoiceink.com/docs/modes
- Auto-learn: https://tryvoiceink.com/docs/auto-learn-dictionary.md
- History: https://tryvoiceink.com/docs/transcription-history.md
- Dashboard: https://tryvoiceink.com/docs/dashboard.md
- Shortcuts: https://tryvoiceink.com/docs/shortcuts.md

**Willow Voice**

- Home: https://willowvoice.com
- Scribe / Edit / Respond: https://willowvoice.com/features/scribe
- Pricing: https://willowvoice.com/pricing (not retrievable; figures from https://www.getvoibe.com/resources/willow-voice-pricing/ and https://lumevoice.com/blog/willow-voice-pricing/, third-party)
- Switch programme: https://willowvoice.com/switch

**MacWhisper**

- Home and pricing: https://www.macwhisper.com
- Dictation: https://docs.macwhisper.com/article/14-how-to-use-the-dictation-feature
- Global: https://macwhisper.helpscoutdocs.com/article/16-global
- Free vs Pro split (third-party): https://usevoicy.com/blog/macwhisper-pricing/

**Apple Dictation**

- https://support.apple.com/guide/mac-help/use-dictation-mh40584/mac

### Caveats

- Prices and plan contents change often; Superwhisper's Pro price rendered as "$849" on its page and Willow's pricing page could not be fetched.
- `?` means the official pages read in this pass did not say. It is not proof the feature is missing.
- Vendor accuracy and latency numbers (Aqua 97.4%, 365 ms; Willow 200 ms) are self-reported.
