# Open-source dictation apps: what each does best, and what Kalima should combine

Researched 7 Dec 2026. Product study only: features, UX ideas and engineering choices.
Already covered elsewhere, so not repeated here:

- READMEs and websites: `readme-and-site-study.md`
- Feature-by-feature market grid and the first "add on top of Handy" list: `feature-matrix.md`
- Kalima's screen inventory: `02-inventory.md`
- Recorder look and feel of VoiceInk, Spokenly, Superwhisper: `spokenly-and-peers.md`

**Method.** GitHub API through `gh` (stars, licences, releases, most-reacted issues, file trees), READMEs and a few source headers read on GitHub, Hacker News threads, Hugging Face model cards. Nothing was installed, run, starred, forked or posted. GPL and AGPL source was read only to learn _what_ it does, never copied.

**Labels.** OBSERVED = seen at the linked URL or in the named file. INFERRED = my reading, not stated by the source.

**Licence rule for Kalima (MIT).** MIT, Apache-2.0: code may be reused with the notice. GPL-3.0, AGPL-3.0, "other": **ideas only**, no code, no copied strings, no copied assets.

---

## 0. At a glance

Stars and releases from the GitHub API on 7 Dec 2026 (OBSERVED).

| Project                                                                                          | Stack                       | Licence                                | Stars  | Last release                                                           | Reuse                            |
| ------------------------------------------------------------------------------------------------ | --------------------------- | -------------------------------------- | ------ | ---------------------------------------------------------------------- | -------------------------------- |
| [Handy](https://github.com/cjpais/Handy)                                                         | Tauri 2, Rust, React        | MIT                                    | 41,679 | v0.10.2, 24 Nov 2026                                                   | our base                         |
| [FluidVoice](https://github.com/altic-dev/FluidVoice)                                            | Swift                       | GPL-3.0                                | 13,475 | v1.6.13, 13 Nov 2026                                                   | ideas only                       |
| [OpenWhispr](https://github.com/OpenWhispr/openwhispr)                                           | Electron, JS                | MIT                                    | 12,738 | v1.12.2, 25 Nov 2026                                                   | code OK                          |
| [anarlog](https://github.com/fastrepl/anarlog) (ex-Hyprnote; `fastrepl/hyprnote` redirects here) | Rust                        | MIT (community app)                    | 10,091 | desktop_v2.0.9, 6 Dec 2026                                             | code OK                          |
| [Hex](https://github.com/anomalyco/hex) (Rust rewrite, by Anomaly / OpenCode team)               | Rust, own winit UI          | MIT                                    | 9,865  | active daily; repo created 17 Jul 2026                                 | code OK                          |
| [Vibe](https://github.com/thewh1teagle/vibe)                                                     | Tauri 2, Rust               | MIT                                    | 8,342  | v3.4.0, 1 Dec 2026                                                     | code OK                          |
| [VoiceInk](https://github.com/Beingpax/VoiceInk)                                                 | Swift                       | GPL-3.0 (README; API says NOASSERTION) | 7,297  | v2.27, 11 Nov 2026                                                     | ideas only                       |
| [Whispering / Epicenter](https://github.com/EpicenterHQ/epicenter)                               | Tauri, Rust, Svelte         | AGPL-3.0                               | 4,855  | v7.11.0, 27 Dec 2025 (main since rewritten; CLI pre-releases Nov 2026) | ideas only                       |
| [OpenSuperWhisper](https://github.com/Starmel/OpenSuperWhisper)                                  | Swift                       | MIT                                    | 3,191  | 0.1.0, 3 Mar 2026                                                      | code OK                          |
| [Hex legacy](https://github.com/kitlangton/Hex)                                                  | Swift                       | MIT                                    | 2,887  | v0.8.5, 27 Aug 2026; "no longer maintained"                            | code OK                          |
| [Buzz](https://github.com/chidiwilliams/buzz)                                                    | Python, Qt                  | MIT                                    | 23,349 | v1.4.5, 23 Aug 2026                                                    | code OK                          |
| [TypeWhisper](https://github.com/TypeWhisper/typewhisper-mac)                                    | Swift                       | GPL-3.0                                | 1,960  | plugin release 7 Dec 2026                                              | ideas only                       |
| [nerd-dictation](https://github.com/ideasman42/nerd-dictation)                                   | one Python file, VOSK       | GPL-3.0                                | 1,951  | no releases; last commit 10 Oct 2025                                   | ideas only                       |
| [Muesli](https://github.com/Muesli-HQ/muesli)                                                    | Swift                       | MIT                                    | 1,704  | v0.8.6, 8 Nov 2026                                                     | code OK                          |
| [Amical](https://github.com/amicalhq/amical)                                                     | Electron + Swift/C# helpers | MIT                                    | 1,675  | v1.13.4, 21 Nov 2026                                                   | code OK                          |
| [Parrot](https://github.com/humanitas-labs/parrot)                                               | Swift, CLI-first            | MIT                                    | 1,386  | v0.2.4, 11 Oct 2026                                                    | code OK                          |
| [hyprwhspr](https://github.com/goodroot/hyprwhspr)                                               | Python, Linux               | MIT                                    | 1,292  | v1.58.2, 1 Dec 2026                                                    | code OK                          |
| [whisper-writer](https://github.com/savbell/whisper-writer)                                      | Python, PyQt5               | GPL-3.0                                | 1,105  | v1.0.1, Jan 2024; last push Aug 2024 (dormant)                         | ideas only                       |
| [Vocalinux](https://github.com/VocaHQ/vocalinux)                                                 | Python, Linux               | AGPL-3.0                               | 1,069  | v0.19.0, 3 Dec 2026                                                    | ideas only                       |
| [Voquill](https://github.com/voquill/voquill)                                                    | Tauri, TS                   | "other" (NOASSERTION)                  | 1,039  | enterprise dev build 7 Dec 2026                                        | ideas only until licence is read |
| [VoxtMini](https://github.com/hehehai/VoxtMini)                                                  | Go, MLX                     | Apache-2.0                             | 931    | v0.1.0-beta.12, 30 Nov 2026                                            | code OK                          |
| Numen (Linux voice control, [sr.ht/~geb/numen](https://git.sr.ht/~geb/numen))                    | Go, VOSK                    | AGPL-3.0                               | n/a    | n/a                                                                    | ideas only                       |
| Talon (voice control)                                                                            | closed, Python user scripts | proprietary                            | n/a    | n/a                                                                    | ideas only                       |

**Biggest single finding (OBSERVED).** Handy's engine, transcribe.cpp, is now the shared base of the open field:

- VoiceInk credits "TranscribeCpp for Swift … distribution of transcribe.cpp" ([README](https://github.com/Beingpax/VoiceInk#acknowledgments)).
- Hex pins a fork of it in `Cargo.toml` ([anomalyco/hex](https://github.com/anomalyco/hex/blob/dev/Cargo.toml)).
- Whispering's README: "The engine is transcribe.cpp" ([apps/whispering](https://github.com/EpicenterHQ/epicenter/tree/main/apps/whispering)).
- INFERRED: model breadth is no longer a moat. Kalima has to win on the flow around the model: reliability, clean-up, honesty, Arabic/English.

---

## 1. Project by project

### 1.1 Handy (our base): what it does best

**Standouts**

- Free, MIT, offline by default, on Mac, Windows and Linux. HN users call it "a core piece of how I use computers" (apitman, [HN 50009019](https://news.ycombinator.com/item?id=50009019)). OBSERVED.
- Widest local model catalogue with a per-language rubric (see `feature-matrix.md` §0). OBSERVED.
- Linux and Wayland breadth: five typing tools, Shift+Insert, SIGUSR2 (`clipboard.rs`). OBSERVED.
- Scriptable: `hooks/transcription` stdin→stdout (`transcription_hook.rs`), CLI flags (`cli.rs`). OBSERVED.

**Engineering worth keeping (all OBSERVED in this repo)**

- **Crash-isolated engine.** transcribe.cpp runs in a child worker; a GPU fault kills only the worker, with automatic CPU-only retry; unloading the model ends the process and returns all memory (`engine_supervisor/mod.rs`).
- **Reliable paste with read receipts.** Clipboard published as a promise; restore only after the target app actually read it and only if the user has not copied since; marked Transient/Concealed so clipboard managers skip it (`paste_tx/mod.rs`, `paste_tx/macos.rs`). Fixes the 94-comment bug [#502](https://github.com/cjpais/Handy/issues/502) ("Pastes clipboard instead of spoken text"). Still debug-gated.
- **Memory care.** Model unload timeout; glibc mmap-threshold pinning on Linux cut ~15 MB retained per 2-minute dictation to ~0.5 MB (`memory.rs`, issue #1792).
- **VAD:** Silero or Earshot, with smoothing (`audio_toolkit/vad/`).
- **Signed updates** via `tauri-plugin-updater` (`Cargo.toml`).

**Weak spots (OBSERVED)**

- Mic start delay cuts the first words: [#1283](https://github.com/cjpais/Handy/issues/1283); Bluetooth "1-2sec delay", maintainer agrees Bluetooth "does not work super well" ([HN 46628397](https://news.ycombinator.com/item?id=46628397)).
- macOS 26 Accessibility permission does not list Handy: [#2546](https://github.com/cjpais/Handy/issues/2546); freeze when Accessibility is revoked: [#1281](https://github.com/cjpais/Handy/issues/1281).
- Default Ctrl+Space types control characters in Emacs ([HN 46628397](https://news.ycombinator.com/item?id=46628397)).
- Wayland: first character lost [#429](https://github.com/cjpais/Handy/issues/429); shortcuts on Ubuntu [#102](https://github.com/cjpais/Handy/issues/102).
- Most-wanted ideas in Discussions: file upload (62 upvotes, [#299](https://github.com/cjpais/Handy/discussions/299), now shipped), post-processing ([#168](https://github.com/cjpais/Handy/discussions/168)), "Paste most recent transcript" hotkey ([#1379](https://github.com/cjpais/Handy/discussions/1379), 12), double-tap ([#1180](https://github.com/cjpais/Handy/discussions/1180), 10), meeting mode ([#1923](https://github.com/cjpais/Handy/discussions/1923), 10), left/right modifiers ([#717](https://github.com/cjpais/Handy/discussions/717), 8), a local clean-up model ([#1980](https://github.com/cjpais/Handy/discussions/1980), 15).

### 1.2 VoiceInk (GPL-3.0, ideas only)

**Standouts (OBSERVED, [README](https://github.com/Beingpax/VoiceInk), source tree)**

- **Modes** auto-picked by app or URL, with trigger words (`Features/Modes/Models/ModeTriggerWordDetectionService.swift`).
- **Auto-learn dictionary**: watches the field after paste via Accessibility, proposes a correction, asks before saving (`Features/Dictionary/AutoLearn/*`, incl. `CorrectionDiffEngine.swift`).
- **VoiceInk Refine**: its own local clean-up model, run with MLX inside a separate XPC service (`VoiceInkRefineXPC/`). Refine Mini is a Qwen3.5-0.8B fine-tune, **Apache-2.0 weights** ([HF card](https://huggingface.co/beingpax/VoiceInk-Refine-Mini)). V1 is "other" licence.
- **Smart punctuation at the cursor**: reads text around the caret over AX and adjusts only the insertion ("surrounding text and the saved transcript stay intact", `SmartPunctuation.swift`, `PasteTextContextReader.swift`).
- Also: Quick History panel, paste-last, Apple Shortcuts intents (`App/AppIntents/`), CSV export, phonetic vocabulary matching (`PhoneticVocabularyMatcher.swift`).

**Engineering (OBSERVED from file names and header comments only)**

- Runtimes: whisper.cpp, FluidAudio (Parakeet on Core ML), transcribe.cpp, Apple Speech, plus 12 cloud providers.
- Streaming: `WordAgreementEngine.swift` confirms a word only once it is stable across passes, with a confidence floor, and treats punctuation separately "so punctuation churn cannot … invalidate stable words".
- Paste: `PasteReadWatcher.swift` uses the same promise-and-receipt idea as Handy, and adds a verdict: _read_, _app responsive but never read_, _app frozen_. Marks clipboard writes Transient + AutoGenerated.
- Screen context: ScreenCaptureKit + Vision OCR of the focused window (`ScreenCaptureService.swift`); browser URL via `osascript` (`BrowserURLService.swift`).
- Updates: Sparkle. Licensing: Polar licence keys (`PolarService.swift`).

**Weak spots**

- "not accepting pull requests" (README). OBSERVED.
- ~1 s audio delay after the start sound loses speech: [#572](https://github.com/Beingpax/VoiceInk/issues/572). Shortcut broken on macOS 26: [#735](https://github.com/Beingpax/VoiceInk/issues/735) (23 comments). OBSERVED.
- Top open request is a CLI for file transcription "scriptable, agent-callable": [#801](https://github.com/Beingpax/VoiceInk/issues/801). Beta/stable channels asked for: [#417](https://github.com/Beingpax/VoiceInk/issues/417). OBSERVED.
- "AI enhancements and power modes overlap", takes "getting used to" (already in `spokenly-and-peers.md` §3.6).
- Context relies on screenshot OCR, UI less polished, single developer ([usevoicy review](https://usevoicy.com/blog/voiceink-review/); [getvoibe review](https://www.getvoibe.com/resources/voiceink-review/), a competitor). OBSERVED, biased sources.
- Ships a "GitHub star prompt" card that can star via the `gh` CLI (`GitHubStarPromptCard.swift`, `GitHubCLIStarService.swift`). OBSERVED file names; behaviour INFERRED.

### 1.3 OpenSuperWhisper (MIT)

**Standouts (OBSERVED, [README](https://github.com/Starmel/OpenSuperWhisper))**

- **Mouse button trigger** (middle or thumb button), hold or toggle.
- **Single modifier key** as the hotkey (Left ⌘, Right ⌥, Fn).
- Mic switcher in the menu bar, including iPhone Continuity mic.
- CJK autocorrect pass (`huacnlee/autocorrect`) for spacing between CJK and Latin text.

**Engineering:** whisper.cpp + FluidAudio Parakeet; Apple Silicon only (OBSERVED).

**Weak spots (OBSERVED)**

- Silent failure, "no error shown": [#117](https://github.com/Starmel/OpenSuperWhisper/issues/117).
- Copied text pasted instead of transcript: [#153](https://github.com/Starmel/OpenSuperWhisper/issues/153).
- No start-hidden, no indicator position: [#125](https://github.com/Starmel/OpenSuperWhisper/issues/125). No auto-pause of media: [#131](https://github.com/Starmel/OpenSuperWhisper/issues/131).
- Maintenance in doubt: "Reviving OpenSuperWhisper" [#151](https://github.com/Starmel/OpenSuperWhisper/issues/151); HN user: developer "seems to have stopped" ([HN 47006248](https://news.ycombinator.com/item?id=47006248)).

### 1.4 Whispering / Epicenter (AGPL-3.0, ideas only)

The `main` README describes a deep rewrite after v7.11.0. Everything below is from [apps/whispering/README.md](https://github.com/EpicenterHQ/epicenter/tree/main/apps/whispering) (OBSERVED). Its "Refused:" notes are the best product-design writing in this field.

**Standouts**

- **"What it stores"**: a list of every file the app writes. Each dictation is `recordings/<id>.md` with front matter (`status`, `problem`, `original`, `durationMs`) and the text as the body.
- **Honest outcome per dictation**: `pasted`, `copied` (with `NotPasted` reason), `kept` (audio kept, e.g. `NoSpeech`), `failed`. Mic problems named: `MicrophoneDisconnected`, `DiskFull`.
- **Terminal control over a private socket**: `whispering toggle-recording`, `transcribe-file`. Socket in the app data folder. Refused: HTTP on localhost, "which websites can reach"; refused an MCP server, since an agent can use the command.
- **Safe clean-up**:
  - Skipped under four words, after a timeout (up to 15 s), or when the answer is empty, padded, chatty or echoes the app's instructions.
  - Text saved _before_ clean-up starts.
  - Dictionary replacements applied again _after_ the model "so the model cannot undo them".
  - "Use original" after the fact instead of a second raw-text shortcut.
- **One prompt file, switches derived from it.** Each checkbox owns one sentence of `cleanup.md`; editing the text and clicking switches never fight.
- **Dictionary is `dictionary.txt`**: words as hints plus `heard -> written` lines.

**Product decisions it reversed (OBSERVED)**

- Removed "transformations and recipes" (chains of prompts) because they "fused fixing a transcript with turning it into something else".
- Refused per-app styles: "much dictation into a terminal or editor is prose to an agent".

**Weak spots**

- Show HN (591 points, [HN 44942731](https://news.ycombinator.com/item?id=44942731)): "local" wording clashed with cloud options; Windows Defender flagged it (`enigo`); FFmpeg detection; Linux model download failures; no tray recording indicator; fillers and pauses not cleaned. OBSERVED.
- Lost "close to tray": [#848](https://github.com/EpicenterHQ/epicenter/issues/848) (15 👍), [#714](https://github.com/EpicenterHQ/epicenter/issues/714). OBSERVED.
- INFERRED: heavy churn (v7 → rewrite), and no stable release in almost a year.

### 1.5 Buzz (MIT)

**Standouts (OBSERVED, [README](https://github.com/chidiwilliams/buzz))**

- Files and YouTube links, **watch folder**, batch.
- **Speech separation before transcription** for noisy audio; speaker identification.
- Live **presentation window** (large captions for events).
- Transcript viewer with search, playback and speed control; TXT/SRT/VTT; CLI; plugin system.

**Engineering:** whisper.cpp (Vulkan, Metal), faster-whisper (CUDA), Hugging Face transformers. Python + Qt; DMG from SourceForge; Windows build unsigned ("Run anyway"). OBSERVED.

**Weak spots (OBSERVED)**

- Windows unsigned; GPU set-up questions are the most common issues ([#504](https://github.com/chidiwilliams/buzz/issues/504), [#1252](https://github.com/chidiwilliams/buzz/issues/1252)).
- No Windows ARM: [#1680](https://github.com/chidiwilliams/buzz/issues/1680).
- Asks for hallucination flags: [#1570](https://github.com/chidiwilliams/buzz/issues/1570).
- Not a dictation app (no paste at cursor). INFERRED.

### 1.6 whisper-writer (GPL-3.0, ideas only; dormant)

**Standouts (OBSERVED, [README](https://github.com/savbell/whisper-writer))**

- Four modes, two unusual:
  - `continuous`: stops on a pause, transcribes, starts listening again until the hotkey is pressed.
  - `voice_activity_detection`: one utterance, auto-stop on silence.
- Whisper `initial_prompt` exposed for vocabulary.
- OpenAI-compatible `base_url` for a local server.

**Weak spots:** Python 3.11 + CUDA/cuDNN set-up; no commits since Aug 2024. OBSERVED.

### 1.7 nerd-dictation (GPL-3.0, ideas only)

**Standouts (OBSERVED, [README](https://github.com/ideasman42/nerd-dictation))**

- **Recording starts before the model loads**, so no words are lost on a cold start.
- **Numbers as digits**: "Three million five hundred and sixty second" → "3,000,562nd"; digit runs ("two four six eight" → "2,468").
- **User config is a Python function** `nerd_dictation_process(text)`.
- **Suspend/resume**: keeps the model in memory with the process stopped.
- Zero background process; `--output=STDOUT` for scripts.

**Weak spots:** VOSK output is all lower case; cold-start delay; Linux only (OBSERVED, README "limitations").

### 1.8 Vibe (MIT)

**Standouts (OBSERVED, [README](https://github.com/thewh1teagle/vibe))**

- **Record from your phone**: scan a QR code once; the computer transcribes and sends text back; no app-store install.
- Exports SRT, VTT, TXT, HTML, PDF, JSON, DOCX; print; caption length for reels.
- "Stable timestamps mode" (VAD-backed) for subtitles.
- Model install by deep link: `vibe://download/?url=…`.
- HTTP API with Swagger docs; CLI; diarization; Ollama summaries.

**Engineering:** Tauri 2 with `tauri-plugin-updater`, `meeting-detect` crate (OBSERVED, `desktop/src-tauri/Cargo.toml`). Separate `server/` folder; INFERRED to be the transcription sidecar.

**Weak spots (OBSERVED)**

- Diarization capped at four speakers: [#1030](https://github.com/thewh1teagle/vibe/issues/1030).
- DOCX export breaks right-to-left text: [#515](https://github.com/thewh1teagle/vibe/issues/515). Relevant for Arabic.
- Users asked for voice typing at the cursor ([#303](https://github.com/thewh1teagle/vibe/issues/303), [#601](https://github.com/thewh1teagle/vibe/issues/601)). File-first, not a dictation tool.

### 1.9 Hex (anomalyco, MIT): the closest peer to Kalima

**Standouts (OBSERVED, [README](https://github.com/anomalyco/hex))**

- **Text ready on release**: default English model streams while you talk.
- **Option-Shift-V pastes the last dictation again.**
- **Output = steps you choose, per app or website**: word replacements, built-in clean-ups, your own scripts, optional OpenCode rewrite.
- **One vocabulary list** fed to every model that can read it.
- **CLI works without the app running**: `hex transcribe meeting.m4a`; `hex status`, `hex dictation`.
- **Read-only local MCP over stdio**: `hex mcp` serves recorded meetings, "sends no audio or text anywhere".
- History searchable, **kept 7 days by default**.
- Stable and Dev update channels.

**Engineering (OBSERVED)**

- Own native Rust UI on a winit fork, not a webview (`Cargo.toml`).
- **Clean-up tagger, not a chat model** ([docs/cleanup-v3-runtime.md](https://github.com/anomalyco/hex/blob/dev/docs/cleanup-v3-runtime.md)):
  - A small token-tagging model (Core ML on Mac, INT8 ONNX elsewhere) predicts actions per token: drop, punctuation, case, number spans.
  - It cannot invent words. It "keeps the entire raw transcript if any line fails".
- **Perf tests in CI**: idle and launch benchmarks compare two builds in a fresh home ([docs/perf.md](https://github.com/anomalyco/hex/blob/dev/docs/perf.md)).

**Weak spots (OBSERVED)**

- "We don't take pull requests … our agents usually turn it around fast" (README).
- Users want a quick language or preset switcher [#883](https://github.com/anomalyco/hex/issues/883), auto-detect limited to chosen languages [#1330](https://github.com/anomalyco/hex/issues/1330), an OpenAI-compatible endpoint [#603](https://github.com/anomalyco/hex/issues/603).
- Legacy Swift Hex crashed on launch with a key-monitor deadlock: [kitlangton/Hex#258](https://github.com/kitlangton/Hex/issues/258) (22 👍); settings and history do not carry over to the rewrite ([notes](https://notes.nicolasdeville.com/apps/hex/)).

### 1.10 OpenWhispr (MIT, open-core)

**Standouts (OBSERVED, [README](https://github.com/OpenWhispr/openwhispr))**

- **Dictation translation hotkey**: speak one language, paste another.
- **Voice Assistant hotkey**: sends speech as a command with no clean-up; edits highlighted text in place.
- Meetings: auto-detects Zoom, Teams and FaceTime; local diarization with **voice fingerprints across meetings**.
- Model registry as a separate folder with its own CONTRIBUTING.

**Engineering:** Electron + whisper.cpp; ONNX Runtime for diarization (dropped on Intel Macs) (OBSERVED). Changelog claims it now "uses far less memory when idle" ([changelog](https://openwhispr.com/ja/changelog)); no independent number found.

**Weak spots (OBSERVED)**

- No way to cancel in hold mode: [#1400](https://github.com/OpenWhispr/openwhispr/issues/1400).
- Wayland D-Bus crash broke hotkeys and tray: [#1100](https://github.com/OpenWhispr/openwhispr/issues/1100).
- Asked for dual-language hotkey profiles: [#233](https://github.com/OpenWhispr/openwhispr/issues/233).
- Cloud tier "capped at 2,000 words a week", accounts, team spaces, SSO ([getvoibe listing](https://www.getvoibe.com/resources/reviews/), competitor; README free-vs-paid table).

### 1.11 FluidVoice (GPL-3.0, ideas only)

**Standouts (OBSERVED, [README](https://github.com/altic-dev/FluidVoice))**

- **Hold Space to mute** mid-dictation while you think; quick taps still type spaces.
- Own local models: Fluid Speech Pro/Mini/Pico (ASR) and Fluid Intelligence Ripple/Splash (clean-up); about 1.25 GB for Mini + Ripple.
- Separate local **Edit model** for rewrite-in-place.
- Left/right modifier shortcuts; notch-aware overlay; **global search** over dictations, dictionary, styles and settings.
- "Everything is optional": works with zero set-up beyond permissions.

**Weak spots (OBSERVED)**

- Crashes after updates and during streaming: [#159](https://github.com/altic-dev/FluidVoice/issues/159), [#157](https://github.com/altic-dev/FluidVoice/issues/157), [#62](https://github.com/altic-dev/FluidVoice/issues/62).
- AI enhancement cut parts of text: [#457](https://github.com/altic-dev/FluidVoice/issues/457).
- UI "too complicated" (jimmydoe, [HN 46628397](https://news.ycombinator.com/item?id=46628397)).
- Users want config in `~/.config`: [#331](https://github.com/altic-dev/FluidVoice/issues/331).

### 1.12 TypeWhisper (GPL-3.0, ideas only)

**Standouts (OBSERVED, [README](https://github.com/TypeWhisper/typewhisper-mac))**

- **Undo Last Dictation** and **Restore Raw Transcript**, "without touching the clipboard".
- **Dictation Recovery**: keeps failed recordings and the last three good ones for 24 h to retry.
- **Correct Last Dictation** shortcut.
- Cancel options: double Esc, single Esc, immediate, or off.
- Shortcut editor draws the keyboard of the active input source and shows conflicts.
- Managed settings via MDM profiles; plugin system for engines; local API and CLI need a token by default.

**Weak spots (OBSERVED)**

- High idle CPU: [#231](https://github.com/TypeWhisper/typewhisper-mac/issues/231).
- Plugin broke on macOS 26.4 model download: [#229](https://github.com/TypeWhisper/typewhisper-mac/issues/229).
- Speaker detection and iPhone pairing are Premium.

### 1.13 Muesli (MIT)

**Standouts (OBSERVED, [README](https://github.com/Muesli-HQ/muesli))**

- **Microphone capture health**: warns after 3 s if capture has not started; Core Audio reports real failures.
- **Failed dictation recovery**: keeps audio and partial text to replay and retry.
- Dictionary JSON import/export shared by app and CLI; Shortcuts and Siri actions; iCloud text sync (audio stays local).
- Also: meetings with video, screen history "Time Turner", computer-use voice commands, AutoType typeahead.

**Weak spot:** INFERRED: very wide scope (meetings, video, screen memory, agents, typeahead) for a v0.8 app.

### 1.14 anarlog (ex-Hyprnote, MIT community app)

**Standouts (OBSERVED, [README](https://github.com/fastrepl/anarlog))**

- **"What runs where" table**: capture, transcription, storage, AI, sync, each with its location.
- Transcription model and summary model are separate settings.
- Local SQLite plus plain files; Markdown export; no meeting bot.

**Relevance:** meetings, not dictation. Its honesty table is the idea to take. INFERRED.

### 1.15 Smaller and Linux tools, one line each (OBSERVED from READMEs)

| Tool                                                         | One idea worth noting                                                                                                                                 |
| ------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Parrot](https://github.com/humanitas-labs/parrot) (MIT)     | `parrot doctor` checks permissions and the Fn-key setting; `--inject-mode type-unicode` leaves the clipboard alone                                    |
| [VoxtMini](https://github.com/hehehai/VoxtMini) (Apache-2.0) | **End word** ("over", 完毕) stops recording hands-free; each feature can pick local, Apple or remote separately                                       |
| [hyprwhspr](https://github.com/goodroot/hyprwhspr) (MIT)     | Audio ducking; long-form mode with pause and save; Waybar status module; per-app paste rules                                                          |
| [Vocalinux](https://github.com/VocaHQ/vocalinux) (AGPL)      | Text injection through **IBus** on Linux, plus xdotool/wtype/ydotool fallback                                                                         |
| [Voquill](https://github.com/voquill/voquill) (other)        | Writing styles named Polished, Verbatim, Chat; home page with streak and WPM                                                                          |
| [Amical](https://github.com/amicalhq/amical) (MIT)           | Electron with small Swift and C# native helpers for OS work                                                                                           |
| Numen (AGPL)                                                 | Voice _control_ on Linux: spoken key names and phrases mapped to actions                                                                              |
| Talon (closed)                                               | Voice control with Python scripts; mentioned on HN with Cursorless for coding by voice ([HN 44942731](https://news.ycombinator.com/item?id=44942731)) |

---

## 2. Engineering choices side by side

| Choice            | Best open example                                                                                           | Handy today                               | Take for Kalima                                                                                            |
| ----------------- | ----------------------------------------------------------------------------------------------------------- | ----------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| Model runtime     | transcribe.cpp everywhere (Handy, Hex, VoiceInk, Whispering)                                                | transcribe.cpp in a crash-isolated worker | Keep. It is the strongest version in the field (OBSERVED)                                                  |
| Streaming         | VoiceInk word agreement; Hex "ready when you let go"                                                        | Streams on capable models; Live overlay   | Show only confirmed words in the bar; finalise from the stream to cut release-to-text time (INFERRED gain) |
| VAD               | Silero (Handy, VoiceInk); whisper-writer auto-stop modes                                                    | Silero or Earshot                         | Add an optional "stop after silence" for hands-free                                                        |
| Insertion         | Promise + read receipt (Handy, VoiceInk); unicode typing (Parrot); AX insert (FluidVoice); IBus (Vocalinux) | Receipt paste exists but debug-gated      | Make reliable paste the default on Mac; add a "type, don't touch clipboard" fallback                       |
| Clipboard hygiene | Transient + Concealed markers (Handy, VoiceInk)                                                             | Done                                      | Keep; say it in the Privacy page                                                                           |
| Cursor context    | VoiceInk AX read of text around caret                                                                       | None on Mac                               | Read only the 1–2 characters around the caret for spacing and caps                                         |
| Clean-up          | Hex tagger (cannot invent words); Whispering guards; VoiceInk Refine Mini 0.8B                              | Cloud or Apple Intelligence; one prompt   | Guards now; local small model later                                                                        |
| Memory            | Worker exits on unload (Handy); idle benchmarks in CI (Hex)                                                 | Strong                                    | Add an idle-RAM check to release checks                                                                    |
| Updates           | Stable + Dev/Beta channels (Hex, FluidVoice); VoiceInk users ask for it (#417)                              | Signed Tauri updater, one channel         | Add a beta channel later                                                                                   |
| Terminal access   | Private socket (Whispering); CLI without app (Hex)                                                          | Flags that signal the running app         | Socket or stdio only; never a localhost HTTP port                                                          |

---

## 3. What Kalima should combine (ranked)

Ranking: user value in week one, times fit with our principles, divided by effort.
Effort: **S** = days; **M** = 1–3 weeks; **L** = a month or more. File paths are Handy's (`src-tauri/src/…`, `src/…`).
Fit checks: **L** local-first · **C** calm black-and-white UI · **N** no account · **H** honest about what leaves the Mac.

### 1. Never lose a dictation

- **From:** TypeWhisper Dictation Recovery; Muesli failed-dictation recovery and 3-second capture-health warning; Whispering per-dictation `status` and `problem`; nerd-dictation records before the model loads.
- **Why:** Lost words are the top complaint across apps (Handy #1283, #502; VoiceInk #572; OpenSuperWhisper #117 "no error shown").
- **What:**
  - Every take gets a status: pasted, copied only, kept (no speech), failed, each with a reason.
  - Audio is kept until the text has landed.
  - A "Retry" sits on the bar notice and in Home.
  - Warn in the bar if no audio arrives within ~3 s.
- **Effort: M.** `actions.rs` (`finish_without_text`, outcomes), `managers/history.rs` (status + reason columns, new migration), `managers/audio.rs` (first-frame timer), `overlay.rs` + `src/overlay/RecordingOverlay.tsx`, `notices.rs`.
- **Fit:** L ✓ C ✓ N ✓ H ✓.

### 2. Last-dictation keys: paste again, undo, swap to raw

- **From:** Hex Option-Shift-V; TypeWhisper Undo Last + Restore Raw "without touching the clipboard"; VoiceInk paste-last; Whispering "Use original". Handy Discussion #1379.
- **Why:** The fastest fix for a bad paste or a wrong focus. Also makes clean-up safe to leave on.
- **What:** Three bindings: paste last, undo last insert, swap polished ↔ raw. Undo selects and deletes the inserted length, or sends Cmd+Z once.
- **Effort: S–M.** `shortcut/mod.rs` + `settings.rs` (new bindings), `clipboard.rs` / `paste_tx/` (re-paste), `managers/history.rs` (raw and polished already stored), `src/components/settings/ShortcutInput.tsx`. `02-inventory.md` already plans "Undo polish".
- **Fit:** all ✓.

### 3. Safe clean-up rules

- **From:** Whispering (skip under four words, timeout, reject chatty or empty answers, save text before clean-up, re-apply replacements after); Hex tagger "keeps the entire raw transcript if any line fails".
- **Why:** Users fear the model rewriting what they said (HN 50009019: "an elephant, no a monkey" example; FluidVoice #457 cut text).
- **What:**
  - Never wait on clean-up longer than a set limit; fall back to raw text.
  - Reject output that is much longer or shorter than the input, or that answers instead of fixing.
  - Re-apply the dictionary after the model.
- **Effort: S.** `actions.rs` (`post_process_transcription`, `non_blank_post_processed_text`, and the known `<transcript>` tag bug at `build_system_prompt`), `audio_toolkit/text.rs`, `llm_client.rs` (timeout).
- **Fit:** all ✓. Directly supports "honest".

### 4. One dictionary file: hints, replacements, re-applied last

- **From:** Whispering `dictionary.txt` (`heard -> written`); Hex single vocabulary list; Muesli JSON import/export; VoiceInk phonetic matching.
- **Why:** Names and jargon are the daily pain. One list is simpler than Handy's "Custom Words" plus a threshold.
- **What:**
  - One list. A plain word is a hint for models that take one. A `heard -> written` line is a replacement.
  - Import and export as plain text.
  - Arabic and English entries side by side.
- **Effort: S.** `audio_toolkit/text.rs` (`apply_custom_words`), `settings.rs` (`custom_words`), `managers/transcription.rs` (hint plumbing), `src/components/settings/CustomWords.tsx`. Overlaps `feature-matrix.md` #2.
- **Fit:** all ✓.

### 5. Language switch in one key, shown in the bar

- **From:** Hex #883 and #1330; OpenWhispr #233 dual-language profiles; Handy #2230 (follow OS keyboard layout); OpenWhispr translation hotkey.
- **Why:** Arabic/English is Kalima's niche. Auto-detect fails on short clips; people want to pick fast.
- **What:**
  - A chord cycles your preferred languages: Auto, العربية, English.
  - The bar shows the current one.
  - Optional: follow the macOS input source.
  - Later: a translate binding.
- **Effort: S.** `settings.rs` (`preferred_languages` exists), `language_detection/policy.rs`, `shortcut/mod.rs`, `tray.rs`, `src/overlay/RecordingOverlay.tsx`. Input-source follow is M (TIS APIs on Mac).
- **Fit:** all ✓.

### 6. Spacing and capitals that match the cursor

- **From:** VoiceInk `SmartPunctuation` + `PasteTextContextReader` (AX read around the caret; only the insertion changes).
- **Why:** Double spaces, a capital in mid-sentence or a missing space after a full stop are the most visible "dictation tell". Handy only has trailing space (Discussion #223).
- **What:** Read the character before and after the caret over Accessibility. Add or drop a leading space, fix the first letter's case. Do nothing if AX gives no answer.
- **Effort: M.** New `context/macos_ax.rs` (objc2 AX calls), `clipboard.rs` (`paste` before send), `settings.rs` (`append_trailing_space` becomes "smart spacing"). Windows UIA later.
- **Fit:** L ✓ C ✓ N ✓ H ✓, as long as it reads only two characters and stores nothing.

### 7. Shortcut options people keep asking for

- **From:** Hex legacy double-tap to lock; FluidVoice left/right modifiers and hold-Space-to-pause; OpenSuperWhisper mouse buttons; TypeWhisper cancel options and keyboard-drawn conflict view. Handy Discussions #1180, #717, #170.
- **Why:** The trigger is the product. A clash costs the user on day one (HN: Ctrl+Space types control characters in Emacs).
- **What, in order:**
  - Double-tap to lock hands-free.
  - Left/right modifier as a single-key trigger.
  - Thumb mouse button.
  - Hold Space to pause.
- **Effort: M.** `shortcut/handy_keys.rs` (depends on the `handy-keys` crate supporting side-specific modifiers and mouse), `shortcut/mod.rs`, `settings.rs` (`ShortcutActivation`), `src/components/settings/ShortcutActivation.tsx`.
- **Fit:** all ✓.

### 8. "What it stores" and "What runs where", in the app

- **From:** Whispering "What it stores"; anarlog "What runs where" table.
- **Why:** Everyone says "private"; these two show it. HN punished Whispering for "local" wording next to cloud options (HN 44942731).
- **What:**
  - Settings › Privacy lists each file and folder Kalima writes, with sizes and a Reveal button.
  - A four-row table: audio, transcription, clean-up, history, each showing "this Mac" or the provider's name, live from settings.
  - Pairs with the per-dictation receipt planned in `feature-matrix.md` §4.1.
- **Effort: S.** `portable.rs` (data dir), `commands/mod.rs` (sizes), new `src/components/settings/Privacy*.tsx`.
- **Fit:** H is the point.

### 9. A local clean-up model that cannot invent words

- **From:** Hex CleanupTaggerV3 (token tagger, Core ML/ONNX, cannot add words); VoiceInk Refine Mini (Qwen3.5-0.8B, Apache-2.0 weights, run in an XPC service); FluidVoice Ripple. Handy Discussion #1980 (15 upvotes).
- **Why:** Apple Intelligence needs macOS 26+ and supported hardware; a key means text leaves the Mac. A tagger handles fillers, punctuation, casing and numbers with no rewrite risk.
- **What:**
  - Phase 1: rule-based numbers-as-digits (nerd-dictation idea) and spoken punctuation in `text.rs`.
  - Phase 2: ship a small tagger, or a tiny LLM in the existing worker process, so a crash cannot take the app down.
- **Effort: S (phase 1) → L (phase 2).** `audio_toolkit/text.rs`; `engine_supervisor/worker.rs` (host the model); `catalog/catalog.json` (list it); `actions.rs`. Check each model's licence before shipping; Hex's tagger weights licence is not confirmed here.
- **Fit:** L ✓ N ✓ H ✓; C ✓ if it is one switch, "Tidy my words", not a prompt editor.

### 10. Terminal and agent access, local only

- **From:** Hex `hex transcribe` without the app and `hex mcp` (read-only, stdio); Whispering socket CLI and its refusal of localhost HTTP. VoiceInk's top open issue #801.
- **Why:** Developers are the early audience; scripts and agents want "transcribe this file" and "last dictation".
- **What:**
  - `kalima transcribe <file>` runs a headless worker.
  - `kalima last` prints the last dictation.
  - The running app is reached through a socket in the app data folder.
  - Optional `kalima mcp` over stdio, read-only.
- **Effort: M.** `cli.rs`, `managers/transcription_jobs.rs`, `engine_supervisor/` (already runs headless), `main.rs`.
- **Fit:** L ✓ N ✓ H ✓ (no network port). C: no UI cost.

### 11. Per-app _output_ rules, not per-app styles

- **From:** Hex per-app output steps; hyprwhspr per-app paste rules; Whispering's refusal of per-app style.
- **Why:** The real need is mechanical: Terminal wants typing, Slack wants paste + Enter, a password manager wants nothing. Style per app is where VoiceInk's "modes vs enhancements overlap" confusion starts.
- **What:** A short list: app → paste method, auto-submit, clean-up on/off. Frontmost app via NSWorkspace.
- **Effort: M.** `settings.rs` (rules), `clipboard.rs` (`paste_as_configured`), `actions.rs`, new frontmost-app helper (Mac) beside `utils.rs` (Windows has a foreground helper already). `feature-matrix.md` #3 is the larger "modes" version; start with this smaller one.
- **Fit:** all ✓.

### 12. Hands-free that ends itself

- **From:** whisper-writer `voice_activity_detection` and `continuous` modes; VoxtMini end word ("over"); FluidVoice hold Space to pause.
- **Why:** Long dictation with no keyboard (accessibility, walking, cooking).
- **What:**
  - Optional auto-stop after N seconds of silence (VAD already there).
  - Optional end word stripped from the text.
- **Effort: S–M.** `managers/audio.rs`, `audio_toolkit/vad/`, `actions.rs`, `settings.rs`.
- **Fit:** all ✓.

### 13. Later, once the core is calm

| Idea                                          | From                                   | Why                                   | Effort                                             | Note                                                   |
| --------------------------------------------- | -------------------------------------- | ------------------------------------- | -------------------------------------------------- | ------------------------------------------------------ |
| Live words only when stable                   | VoiceInk word agreement                | Less flicker in the bar               | M (`managers/transcription.rs`, overlay)           | Fits C                                                 |
| History kept N days by default, searchable    | Hex (7 days); FluidVoice global search | Privacy by default plus findability   | S (`managers/history.rs` FTS5, `HistoryLimit.tsx`) | Fits H                                                 |
| Export history as Markdown files              | Whispering notes; anarlog              | Your data, readable                   | S                                                  | Fits L, H                                              |
| Beta update channel                           | Hex, FluidVoice; VoiceInk #417         | Test without breaking daily use       | S–M (updater endpoints)                            |                                                        |
| Idle CPU/RAM check before each release        | Hex strobe benches; TypeWhisper #231   | Menu bar apps must sit near zero      | S (script)                                         | Fits a 16 GB Mac                                       |
| Meetings with local diarization               | Muesli, FluidMeet, anarlog, Vibe       | Most-wanted "next" feature everywhere | L                                                  | Diarization models already in catalog                  |
| Phone as microphone over Wi-Fi via QR         | Vibe                                   | No iOS app needed                     | L                                                  | Opens a LAN port: must be off by default and explained |
| Subtitle export with right-to-left done right | Vibe #515 bug                          | Arabic users notice                   | M                                                  | Niche win                                              |

---

## 4. Ideas we should NOT copy

| Idea                                                          | Seen in                                                                                         | Why not                                                                                                        |
| ------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| Accounts, word caps, team spaces, cloud upsell inside the app | OpenWhispr (2,000 words/week free cloud), Voquill enterprise builds                             | Breaks "no account"; turns settings into a sales page                                                          |
| Screen OCR as context, screen history                         | VoiceInk (ScreenCaptureKit + Vision), Muesli "Time Turner"                                      | Needs Screen Recording permission; reads far more than a dictation needs. Selected text, on request, is enough |
| Voice control of the Mac ("Command Mode", computer use)       | FluidVoice, Muesli, VoiceInk assistant                                                          | Big scope and risk; a different product (Talon, Numen)                                                         |
| Typeahead input method                                        | Muesli AutoType                                                                                 | Not dictation; system-wide keystroke hooks for suggestions                                                     |
| Typing live into the field, then backspacing to correct       | nerd-dictation progressive output                                                               | Breaks undo, fights autocomplete, odd in chat apps. Show live words in the bar, paste once                     |
| Chains of prompts, "recipes", many styles to pick from        | Whispering (since removed), VoiceInk modes + enhancements                                       | Whispering's own lesson: mixing fixing with transforming confuses people                                       |
| Localhost HTTP API                                            | Vibe (Swagger), OpenWhispr API                                                                  | Any website can reach a localhost port. Use a socket or stdio                                                  |
| Star-the-repo prompts and remote announcement feeds           | VoiceInk `GitHubStarPromptCard`, `AnnouncementsService`                                         | Nags, and a remote feed is a phone-home we would have to explain                                               |
| Licence keys, trials, Pro badges                              | VoiceInk (Polar), TypeWhisper Premium                                                           | Kalima is free and MIT                                                                                         |
| Electron shell                                                | OpenWhispr, Amical                                                                              | Memory cost for an always-on menu bar app; Tauri is already lighter                                            |
| Python and CUDA set-up for users                              | whisper-writer, Buzz (PyPI path)                                                                | Install friction; unsigned Windows builds                                                                      |
| "No PRs, our agents fix it"                                   | Hex, VoiceInk                                                                                   | Process choice that shrinks the community                                                                      |
| Copying any GPL or AGPL code                                  | VoiceInk, FluidVoice, TypeWhisper, Whispering, whisper-writer, nerd-dictation, Vocalinux, Numen | Licence; ideas only                                                                                            |

---

## 5. Open questions

- Hex's clean-up tagger weights licence: the code repo is MIT, but the model release licence was not checked. Confirm before reuse.
- VoiceInk Refine Mini is Apache-2.0 on Hugging Face, but it is MLX-format and tuned for VoiceInk's prompt. Running it would need a llama.cpp/GGUF or MLX path inside Kalima's worker: not tested.
- Does `handy-keys` (0.3.5) expose left/right modifiers and mouse buttons? Not checked in its source.
- No Reddit threads surfaced in search for these apps; complaints come from GitHub issues and HN.

## Sources

**Repos and READMEs (GitHub, read 7 Dec 2026):** links in §0 and §1. Whispering README: https://github.com/EpicenterHQ/epicenter/tree/main/apps/whispering. Hex docs: https://github.com/anomalyco/hex/blob/dev/docs/cleanup-v3-runtime.md, https://github.com/anomalyco/hex/blob/dev/docs/perf.md. VoiceInk source tree: https://github.com/Beingpax/VoiceInk/tree/main/VoiceInk.

**Models:** https://huggingface.co/beingpax/VoiceInk-Refine-Mini (base Qwen/Qwen3.5-0.8B, apache-2.0), https://huggingface.co/beingpax/VoiceInk-Refine-V1.

**Discussion:**

- Handy on HN: https://news.ycombinator.com/item?id=46628397
- Whistle / dictation thread on HN: https://news.ycombinator.com/item?id=50009019
- Show HN Whispering: https://news.ycombinator.com/item?id=44942731
- Show HN OpenWhisper: https://news.ycombinator.com/item?id=47006248
- Handy Discussions: https://github.com/cjpais/Handy/discussions

**Reviews (note bias):** https://usevoicy.com/blog/voiceink-review/, https://www.getvoibe.com/resources/voiceink-review/ and https://www.getvoibe.com/resources/reviews/ (Voibe sells a competing app), https://notes.nicolasdeville.com/apps/hex/, https://openwhispr.com/ja/changelog.

**This repo:** `src-tauri/src/engine_supervisor/mod.rs`, `paste_tx/mod.rs`, `paste_tx/macos.rs`, `memory.rs`, `clipboard.rs`, `actions.rs`, `transcription_hook.rs`, `cli.rs`, `managers/history.rs`, `audio_toolkit/text.rs`, `shortcut/handy_keys.rs`, `Cargo.toml`.
