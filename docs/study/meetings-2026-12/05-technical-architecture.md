# Meetings and long sessions: technical architecture

Study date: 21 Dec 2026. Scope: meeting recording, "leave the mic open" long sessions, organised AI summaries and serverless integrations for Kalima (Tauri 2, Rust, React 18). This is a read-only study. No code was changed and nothing was built or run on hardware. Every claim is tagged with where it came from: **[code]** means read in this repo or in a crate in `~/.cargo/registry`, **[web]** means a cited page, and **[unverified]** means an inference that still needs a hardware or doc check.

---

## 0. Summary of the recommendation

- **Capture**: on macOS 14.4 and later, use a Core Audio process tap for system audio (a global mono tap that excludes Kalima's own process) alongside the existing microphone recorder, as two separate channels. On Windows, use WASAPI endpoint loopback, and per-process loopback where the build supports it. No ScreenCaptureKit in the MVP. The `handy-cpal 0.18.2` crate already in the tree implements both the macOS tap and the WASAPI loopback, so the spike needs no new native code. [code]
- **Pipeline**: run it inside the existing app. Write audio to disk first, always: append-only PCM parts per channel, compacted to Ogg Opus afterwards. Near-live transcription runs on VAD-cut chunks through the existing `TranscriptionManager`/`EngineSupervisor` and yields to dictation, the way `transcription_jobs.rs` already does. A post-session "finalise" job then diarises, optionally re-decodes, and summarises.
- **Speakers**: mic = "You" and system = "Them" comes free from the two channels. The "Them" channel is diarised by Sortformer 4spk through the `DiarizeSession` API that `transcribe-cpp 0.5.2` already exposes. [code]
- **Summary**: hierarchical map-reduce over transcript lines tagged with segment IDs (`[S123 12:34 You]`). The LLM may only cite segment IDs. Rust turns IDs into timestamps, checks that every quote appears verbatim, and drops uncited cards. The default provider is local (Ollama/LM Studio through the existing `llm_client.rs`). Apple Intelligence can be used, but its 4,096-token window forces small map chunks. [web]
- **Storage**: a new `meetings.db` (SQLite WAL + FTS5), separate from `history.db`, with session folders on disk.
- **First slice**: an in-app "Test system audio" capture spike (Developer ID signed, hardened runtime) that records mic and tap to two WAVs and exercises TCC, denial detection, device switching and dictation's mute behaviour. This retires the riskiest assumptions before any UI work.

---

## 1. The current system, mapped from code

| Area                         | What exists                                                                                                                                                                                                                                                                                                                                                 | Evidence                                                                                                                                                                                |
| ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Mic capture                  | `AudioRecordingManager` wraps `handy_recorder::Recorder` (16 kHz mono, 30 ms chunks via `RecorderConfig::speech()`), lazy close after 30 s idle, VAD lent per take                                                                                                                                                                                          | `src-tauri/src/managers/audio.rs` lines 21, 515-555, 902-1023 [code]                                                                                                                    |
| Recorder crate               | `handy-recorder 0.1.2` (handy-computer) on top of `handy-cpal 0.18.2`; it only enumerates **input** devices                                                                                                                                                                                                                                                 | `~/.cargo/registry/src/*/handy-recorder-0.1.2/src/backend/cpal/mod.rs` lines 141-214 [code]                                                                                             |
| System audio already in cpal | `handy-cpal` and `cpal 0.18.2` both contain `host/coreaudio/macos/loopback.rs`. Opening an **output** device as an input stream creates a `CATapDescription` (all processes, unmuted, private, exclusive with an empty list), a process tap and a private aggregate device. On WASAPI, the same call on a render device sets `AUDCLNT_STREAMFLAGS_LOOPBACK` | `cpal-0.18.2/src/host/coreaudio/macos/loopback.rs` lines 83-140, `device.rs` 727-736, `wasapi/device.rs` 854-856; CHANGELOG "Support for loopback recording ... on macOS > 14.6" [code] |
| macOS version gate           | `minimumSystemVersion` is 10.15, and CoreAudio is weak-linked because CPAL links two 14.2+ symbols. cpal has **no runtime version check** before calling `AudioHardwareCreateProcessTap`, so Kalima must gate this itself                                                                                                                                   | `src-tauri/build.rs` (weak_framework comment), `tauri.conf.json` [code]                                                                                                                 |
| Entitlements / plist         | Only `device.microphone` and `device.audio-input`. Only `NSMicrophoneUsageDescription`. CI signs with Developer ID, `hardenedRuntime: true`, and notarises                                                                                                                                                                                                  | `src-tauri/Entitlements.plist`, `src-tauri/Info.plist`, `.github/workflows/build.yml` lines 463-479 [code]                                                                              |
| Swift bridge pipeline        | `build.rs` already compiles a Swift bridge (Apple Intelligence) on aarch64. The same pipeline can host EventKit                                                                                                                                                                                                                                             | `src-tauri/build.rs` `build_apple_intelligence_bridge`, `src-tauri/swift/` [code]                                                                                                       |
| Engine isolation             | Every transcribe.cpp call runs in a child worker (`--transcribe-worker`). **One worker slot, one model at a time**, and unloading kills the worker. Framed JSON+PCM protocol with a 1 GiB section cap (about 70 min of 16 kHz f32)                                                                                                                          | `engine_supervisor/mod.rs` 1-24, `protocol.rs` 16-20 [code]                                                                                                                             |
| Long-form                    | VAD chunker cuts at pauses (target 30 s, max 40 s, min 5 s, Silero thresholds), with a live mode built around a lookahead                                                                                                                                                                                                                                   | `audio_toolkit/chunking.rs` 1-40 [code]                                                                                                                                                 |
| Background jobs              | `TranscriptionJobManager`: one job at a time, chunked, **yields to dictation** (`DICTATION_POLL` 200 ms), cancellable, progress events                                                                                                                                                                                                                      | `managers/transcription_jobs.rs` 1-120, `managers/transcription/job.rs` [code]                                                                                                          |
| Timestamps                   | `transcribe_cpp::Segment` has `t0_ms/t1_ms` and a 1-based `speaker_id`, but Kalima's `join_chunks` keeps only text                                                                                                                                                                                                                                          | `transcribe-cpp-types-0.5.2/src/result.rs` 47-60, `managers/transcription.rs` 2092 [code]                                                                                               |
| Diarisation API              | `Model::diarize_session()` then `DiarizeSession::run(pcm, DiarizeOptions)` returns `Vec<SpeakerSegment{t0_ms,t1_ms,speaker_id,p}>`. Sortformer presets: `VeryHighLatency` (about 30.4 s lookahead, offline point), `HighLatency` (10 s), `LowLatency` (1.04 s). Not yet called anywhere in Kalima, and the worker protocol has no Diarize request           | `transcribe-cpp-0.5.2/src/diarize.rs`, `transcribe-cpp-types-0.5.2/src/family.rs` 84-120 [code]                                                                                         |
| Catalog                      | `diar_streaming_sortformer_4spk-v2.1` (role `diarize`, 118 M params, Q8 139 MB, `curated: false`) and `multitalker-parakeet-streaming-0.6b-v1` (English, 740 M, Q8 873 MB, "for overlapping speakers in meetings"). transcribe.cpp's parakeet arch embeds a Sortformer for the multitalker bundle                                                           | `src-tauri/src/catalog/catalog.json` lines 900-930, 1519-1540; `transcribe-cpp-sys-0.5.2/src/arch/parakeet/parakeet.h` 138-150 [code]                                                   |
| History DB                   | `history.db` through `rusqlite_migration`. Policy: migrations **only add columns**, so a newer DB opens in an older build                                                                                                                                                                                                                                   | `managers/history.rs` 19-36, 320-370 [code]                                                                                                                                             |
| FTS5                         | `libsqlite3-sys 0.35` bundled build sets `-DSQLITE_ENABLE_FTS5`                                                                                                                                                                                                                                                                                             | `libsqlite3-sys-0.35.0/build.rs` line 132 [code]                                                                                                                                        |
| LLM                          | OpenAI-compatible and Anthropic client with JSON-schema structured output. **Shared reqwest client timeout is 55 s**. Local discovery probes Ollama `:11434`, LM Studio `:1234` and llama.cpp `:8080`, and recommends qwen2.5 1.5b/3b/7b and gemma3 4b by RAM                                                                                               | `llm_client.rs` 255-280, 442-500; `local_llm.rs` [code]                                                                                                                                 |
| Apple Intelligence           | Swift bridge `process_text_with_system_prompt_apple(max_tokens, guided)`                                                                                                                                                                                                                                                                                    | `apple_intelligence.rs`, `swift/apple_intelligence.swift` [code]                                                                                                                        |
| Opus                         | `opusic-sys 0.7.7` (libopus built from source) is already linked for decoding, and its FFI exposes `opus_encoder_create` and `opus_encode_float`                                                                                                                                                                                                            | `opusic-sys-0.7.7/src` lines 115, 149 [code]                                                                                                                                            |
| Dictation side effect        | `mute_while_recording` mutes **system output** while dictating, and it defaults to `true` (`settings.rs` 1356). During a meeting that would cut the remote side for the user                                                                                                                                                                                | `managers/audio.rs` 865-887 [code]                                                                                                                                                      |
| CLI / MCP                    | `--history N --json` and `--status`. The MCP server (`integrations/mcp/kalima-mcp.ts`) spawns the CLI. History, dictionary and mic tools are opt-in through env vars                                                                                                                                                                                        | `cli.rs`, `lib.rs` 691-725, `integrations/mcp/README.md` [code]                                                                                                                         |
| Shell UI                     | `MAIN_PAGES = home, styles, dictionary, models`. Settings groups list. Overlay states: `recording, streaming, transcribing, processing, notice, live_notice`. Tray states: Idle, Recording, Transcribing                                                                                                                                                    | `src/components/shell/routes.ts`, `src/overlay/RecordingOverlay.tsx` 43-49, `src-tauri/src/tray.rs` 38-49 [code]                                                                        |
| Context                      | `frontmost.rs` (NSWorkspace frontmost app) and `screen_context.rs` (focused window title via Accessibility)                                                                                                                                                                                                                                                 | [code]                                                                                                                                                                                  |

Measured speed on this M1 Pro (from `docs/study/local-model-speed.csv`, audio seconds per processing second, Metal): parakeet-unified-en-0.6b x40-66, cohere-transcribe-2.0 x27-30, canary-1b-v2 x29-37, whisper-large-v3-turbo x9-21, Qwen3-ASR-1.7B x12-18. On CPU, parakeet runs at x12.5 and cohere-2.0 at x4.2. Peak footprint 150-1000 MiB. (Metal unified memory may not show fully in the footprint column. [unverified]) Arabic WER: cohere-transcribe-2.0 7.91%, cohere-2.0-nano 9.34% (`08-local-model-benchmarks.md`). [code]

---

## 2. Forces

1. **Privacy and "no Kalima servers"**: everything runs locally by default. BYOK cloud LLMs are allowed only by explicit choice, and the summary records `sent_to_cloud` (mirroring history's column).
2. **Crash safety over hours**: losing a 2-hour session is unacceptable. Audio has to reach disk continuously.
3. **Dictation must not regress**: dictation keeps priority on the mic, the engine and latency.
4. **Memory on 16 GB**: the ASR worker, diariser and a 7-8B local LLM must never all be resident at once.
5. **Permissions UX**: the fewest and least scary TCC prompts. No Screen Recording prompt for an audio feature.
6. **Hallucination intolerance**: every card must trace back to transcript time.
7. **Reversibility**: capture and storage formats should outlive the choice of pipeline.

---

## 3. System audio capture

### 3.1 macOS options

|                           | Core Audio process tap                                                                                                                                                                                                                                                                                                                                                    | ScreenCaptureKit audio                                                                                                                                                                                                                                                                                                                   |
| ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| API                       | `CATapDescription` + `AudioHardwareCreateProcessTap` + private aggregate device + IOProc                                                                                                                                                                                                                                                                                  | `SCStream` with `capturesAudio`, `excludesCurrentProcessAudio`                                                                                                                                                                                                                                                                           |
| OS                        | 14.2 API. Community projects gate at **14.4+** for reliable TCC (Screenpipe's `process_tap/macos.rs` header says "macOS 14.4+") [web: [Screenpipe repo](https://github.com/screenpipe/screenpipe), [Recall.ai](https://www.recall.ai/blog/core-audio-taps)]                                                                                                               | 13.0+ for audio [web: [screencapturekit crate](https://docs.rs/crate/screencapturekit/8.0.1)]                                                                                                                                                                                                                                            |
| Permission                | "System Audio Recording Only" (TCC `kTCCServiceAudioCapture`). Needs **`NSAudioCaptureUsageDescription`** in Info.plist. If the key is missing, access is denied silently [web: [AudioCap](https://github.com/insidegui/AudioCap), [dev.to report](https://dev.to/nickdelv/2000-buffers-of-nothing-3i8)]                                                                  | Screen Recording ("Screen & System Audio Recording"). Sequoia added periodic re-prompts, which 15.1 reduced but did not remove [web: [MacRumors](https://macrumors.com/2024/10/07/apple-screen-recording-popup-update), [TidBITS](https://tidbits.com/2024/08/19/apple-reduces-excessive-sequoia-permission-requests-shifts-to-monthly)] |
| When the prompt fires     | The first time the app **starts IO** on an aggregate device that contains a tap (Apple engineer reply) [web: [Apple forum 771864](https://developer.apple.com/forums/thread/771864)]                                                                                                                                                                                      | On first stream start                                                                                                                                                                                                                                                                                                                    |
| Preflight / denial signal | **No public preflight API**. On denial, `AudioHardwareCreateProcessTap` returns `noErr` and the IOProc delivers zero-filled buffers [web: [Apple forum 863750](https://developer.apple.com/forums/thread/863750), [771864](https://developer.apple.com/forums/thread/771864)]                                                                                             | `SCShareableContent` errors                                                                                                                                                                                                                                                                                                              |
| Per-app targeting         | Yes (process object IDs, include or exclude lists)                                                                                                                                                                                                                                                                                                                        | Yes (content filter by app)                                                                                                                                                                                                                                                                                                              |
| Rust                      | `objc2-core-audio 0.3.2` is already in the tree (it has `CATapDescription`, `kAudioHardwarePropertyProcessObjectList`, `kAudioProcessPropertyIsRunningInput`, `kAudioDevicePropertyDeviceIsRunningSomewhere`), `handy-cpal` wraps the tap, and `cidre` is used by Hyprnote, Meetily and Screenpipe [code + web: [crates.io cidre 0.30.1](https://crates.io/crates/cidre)] | `screencapturekit` crate                                                                                                                                                                                                                                                                                                                 |

Entitlements for the notarised Developer ID build: `com.apple.security.device.audio-input` is already present. No extra entitlement is documented for taps. Add `NSAudioCaptureUsageDescription` to `src-tauri/Info.plist`. One guide claims that on macOS 26 the Screen Recording grant also covers taps, but it still advises including the key. [web: search summary, single source, unverified]

**How peers do it (code read through `gh api`, read-only):**

- **Char/Hyprnote** (now `fastrepl/anarlog`): `crates/audio-actual/src/speaker/macos.rs` uses `ca::TapDesc::with_mono_global_tap_excluding_processes`, a private aggregate with `tap_auto_start`, and probes for sample-rate changes during capture. Windows (`speaker/windows.rs`) uses WASAPI endpoint loopback via the `wasapi` crate, reopening on endpoint switches. It has ONNX AEC (`crates/aec`, DTLN-style models). [code via gh]
- **Meetily**: `frontend/src-tauri/src/audio/capture/core_audio.rs` uses cidre taps ("aggregate device + tap"), with ffmpeg-based saving in 30 s checkpoints (`incremental_saver.rs`). [code via gh]
- **Screenpipe**: `core/process_tap/macos.rs` uses Core Audio taps via cidre "without requiring ScreenCaptureKit display enumeration", because SCK returned empty displays after sleep. `core/process_tap/windows.rs` notes that per-PID loopback "requires Windows build 20348+ / Windows 11" and refuses to silently widen to full-endpoint capture. AEC through `sonora` (a pure Rust WebRTC APM port). [code via gh]
- **Granola**: its docs ask users to enable Microphone and "Screen & System Audio Recording" and say it uses system audio with no bot. Which API it calls was not confirmed. [web: [Granola transcription issues](https://docs.granola.ai/help-center/troubleshooting/transcription-issues), [Why no bot](https://www.granola.ai/blog/why-granola-doesnt-use-a-bot)]

**Decision for macOS**: process tap only, gated at runtime on 14.4+. Below that, offer "mic-only meeting mode". Implement Kalima's own small tap module (about 300 lines, `objc2-core-audio`) rather than relying on cpal's loopback, because Kalima needs (a) to **exclude its own PID** so feedback chimes and preview playback stay out of the "Them" channel (cpal passes an empty list = all processes), (b) a mono tap (Meetily/car-voice note that stereo taps misbehave when the output layout changes [web: [car-voice source](https://docs.rs/crate/car-voice/0.8.0/source/src/system_audio_capture.rs)]), (c) silence-based denial detection, and (d) per-app taps later. The phase-0 spike can use cpal's path unchanged.

### 3.2 Windows

- **Endpoint loopback** (`AUDCLNT_STREAMFLAGS_LOOPBACK` on the default render endpoint): works on all supported Windows versions, captures the whole mix, and needs no permission prompt. `handy-cpal` already does it when you open an output device for input. [code] It needs a default-device-change listener to reopen, which Hyprnote handles. [code via gh]
- **Process loopback** (`ActivateAudioInterfaceAsync` with `AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK`, include or exclude a PID tree): Microsoft's reference lists **Windows 10 build 20348** as the minimum, and another page says 20438. In practice that means Windows 11, **not** Windows 10 2004 as the brief assumed. [web: [AUDIOCLIENT_ACTIVATION_TYPE](https://learn.microsoft.com/en-us/windows/win32/api/audioclientactivationparams/ne-audioclientactivationparams-audioclient_activation_type), [ActivateAudioInterfaceAsync](https://learn.microsoft.com/en-us/windows/desktop/api/mmdeviceapi/nf-mmdeviceapi-activateaudiointerfaceasync)] This needs a small amount of `windows` crate code (the `Win32_Media_Audio` features are partly enabled already in `Cargo.toml`). Use it in "exclude Kalima's PID" mode first, which gives the same effect as the macOS self-exclusion.

---

## 4. Echo and duplication

When the user is on speakers, the mic hears the remote side, so the same words appear in both channels. With headphones there is no echo. Do not assume that the meeting app's own echo cancellation helps: it processes Zoom's copy of the mic, not ours. [unverified, check on hardware]

| Option                                                                | How                                                                                                                                                                                                                                                                                                                                       | Cost                               | Failure modes                                                                                                   |
| --------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| A. Gate and dedupe (MVP)                                              | (1) Energy and correlation gate: when the system channel is active and the mic frame correlates with the system frame at a 0-300 ms lag, mark the mic frame as echo and drop it before VAD. (2) Text dedupe: drop a mic segment if a system segment overlaps it within ±1.5 s and token similarity is ≥ 0.6 (Kalima already has `strsim`) | About 200 lines, negligible CPU    | Talk-over (the user speaks while the remote speaks) can drop real user words; a low threshold leaves duplicates |
| B. Software AEC with the system channel as reference                  | `sonora` 0.3.0 (pure Rust WebRTC AEC3/NS/AGC, used by Screenpipe [code via gh; [crates.io](https://crates.io/crates/sonora)]) needs reference alignment and drift handling. Hyprnote's DTLN-ONNX route would bring ORT back, which Kalima removed (`build.rs` comment on ORT)                                                             | 1-2 weeks including an eval matrix | Misalignment after device switches, CPU cost, musical-noise artefacts that hurt ASR                             |
| C. Platform voice processing (macOS VPIO, Windows communications AEC) | System AEC on our mic stream                                                                                                                                                                                                                                                                                                              | Low code, high behaviour risk      | Ducks other audio, changes mic levels, can fight the meeting app's own VPIO                                     |

Recommendation: A in the MVP, with a UI nudge ("Using speakers? Headphones give cleaner notes"). B in phase 4 behind a toggle, only after building a small echo test set (Hyprnote's `crates/audio-actual/data/echo_matrix` is a good model).

**Free "me vs them" diarisation**: the mic channel is speaker `You`, and the system channel is `Them`, sub-diarised by Sortformer (section 7). For in-person meetings (mic only, no system audio), diarise the mic channel and do not use the `You` label.

---

## 5. Meeting detection (prompt, never auto-record by default)

- **macOS, which app holds the mic**: enumerate `kAudioHardwarePropertyProcessObjectList`, read `kAudioProcessPropertyIsRunningInput`, `kAudioProcessPropertyPID` and `kAudioProcessPropertyBundleID`, and ignore Kalima's own PID. This is what Hyprnote's `crates/detect/src/list/macos.rs` does through cidre (`process.is_running_input()`). [code via gh] The constants exist in `objc2-core-audio 0.3.2`. [code] Fallback for older OS versions: `kAudioDevicePropertyDeviceIsRunningSomewhere` on input devices, with property listeners (Hyprnote `mic/macos/device.rs`). [code via gh]
- **Windows**: enumerate active capture-endpoint audio sessions (`IAudioSessionManager2`, then PIDs), as Hyprnote's `crates/detect/src/list/windows.rs` does. [code via gh] The `CapabilityAccessManager\ConsentStore\microphone` registry route (`LastUsedTimeStop == 0` while in use) is a common alternative but was **not verified** in this session because the web search budget ran out.
- **Classify** with a bundle or exe allow-list (zoom.us, Teams, Webex, Slack huddles, FaceTime, Discord), plus browser window titles through the existing Accessibility read in `screen_context.rs` (for example "Meet - ", "Zoom Meeting") and the frontmost app from `frontmost.rs`. Debounce for 5-10 s to absorb mic hand-offs. Hyprnote has trailing-edge debounce tests in `mic/macos/state.rs` worth copying. [code via gh]
- **Calendar**:
  - macOS: EventKit through a new Swift bridge (`swift/eventkit_bridge.swift`, compiled by the existing `build.rs` Swift step). Uses `requestFullAccessToEvents` and `NSCalendarsFullAccessUsageDescription` (TN3152). Under hardened runtime, add `com.apple.security.personal-information.calendars` (Apple documents it for sandboxed apps; Xcode's hardened-runtime "Calendar" resource uses the same key [unverified for non-sandboxed]). [web: [TN3152](https://developer.apple.com/documentation/technotes/tn3152-migrating-to-the-latest-calendar-access-levels.md), [Accessing the event store](https://developer.apple.com/documentation/eventkit/accessing-the-event-store.md)]
  - Cross-platform and serverless: a user-pasted private **ICS feed URL** (Google and Outlook both offer one), polled every 15 min. It needs no OAuth app registration.
  - Microsoft Graph is optional later. It needs an Azure public-client registration (no server, but it is an account Kalima has to own).
- **Behaviour**: when a known app takes the mic, or a calendar event starts, show a non-modal prompt ("Zoom is using your mic. Take notes?") with Record / Not now / Never for this app. Auto-start stays an explicit opt-in per app, because recording-consent laws vary.

---

## 6. Long-form transcription

### 6.1 Streaming vs chunked

- **Chunked near-live (recommended)**: each channel goes through its own `Chunker` (`audio_toolkit/chunking.rs`, live mode), giving 5-40 s chunks cut at pauses. Each chunk is decoded with segment timestamps, offset by the chunk start, and persisted. The live transcript lags about 10-45 s. Silence costs nothing because no chunk is produced. At x27-66 on Metal, a 30 s chunk takes about 0.5-1.1 s, so two channels use under 10% of the engine's time. [code: speed CSV]
- **True streaming** (`StreamRouter`, streaming models): word-by-word live text, but the router is single-session and wired to dictation, and it costs more compute per audio second. Defer it to an optional "live captions" view.

### 6.2 Fitting the worker model

- **MVP: share the one supervisor.** A new `MeetingPipeline` submits chunks through a new `TranscriptionManager::transcribe_segments(pcm, offset_ms)`. That method is a variant of the job path that returns `Vec<Segment>` instead of the joined text. It uses the same yield-to-dictation control as `transcription_jobs.rs` (`ChunkControl::proceed`), so dictation pre-empts it and the backlog catches up. Every chunk calls `touch_activity`, so `ModelUnloadTimeout` never unloads mid-meeting. A session-scoped lease should also block unloads while a meeting is active.
- Model choice: one global model serves both dictation and meetings in the MVP. A per-meeting model (for example multitalker or Qwen3-ASR) would force a model swap on every dictation. Phase 4 option: a **second `EngineSupervisor` instance** dedicated to meetings (`EngineSupervisor::new` creates an independent owner thread and worker slot [code]). It adds one more resident model (+150-900 MB).
- **Dictation interaction fixes**: (1) `apply_mute` must be a no-op while a meeting is recording, or dictating mutes the call for the user. Whether device mute also silences the tap is [unverified]. (2) Both dictation and meetings will open the mic. CoreAudio and WASAPI shared mode allow multiple clients, but `take_headset` (AirPods mode) and the 30 s lazy close need a test.

### 6.3 Crash safety and on-disk layout

Session folder: `<app_data>/meetings/<yyyy>/<session_uuid>/`

```
session.json            manifest: start time (UTC + monotonic), channels, sample rate, app, calendar ref, status
mic/part-0000.pcm       s16le 16 kHz mono, append-only, rotated every 5 min
sys/part-0000.pcm       same for the system channel
markers.jsonl           user marks (hotkey) appended immediately
audio.opus              written after stop (Ogg Opus, 2 channels or 2 files), parts deleted after verification
```

- Raw `.pcm` rather than WAV: a crash never leaves a bad header, recovery is a simple concatenation, and `hound` WAV export is only needed for "Export audio". Flush every chunk (30 ms writes buffered into 1-2 s `write_all` calls), and `fsync` on rotation.
- Segments go straight into `meetings.db` (WAL) in one transaction per chunk. The DB is the single source of truth. A `transcript.jsonl` mirror is not needed for durability because WAL is crash-safe; offer JSONL only as an export format.
- On launch: a session with `status = 'recording'` becomes `interrupted`. Kalima compares `max(t1_ms)` with the audio length, transcribes the tail as a background job, and offers "Recover meeting".
- Clock alignment: both channels are stamped from one monotonic clock at the first callback. Sample-count drift between the mic and tap devices is corrected per 5-min part by tracking callbacks against wall-clock time. The tap sample-rate change probe follows Hyprnote. [code via gh]

### 6.4 Budgets (estimates, to verify on the M1 Pro)

| Item                | Estimate                                                                                                                                                                                                        |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Raw capture         | 16 kHz × 2 bytes = 115.2 MB/hour per channel, so 230 MB/hour for two channels while recording                                                                                                                   |
| Compacted           | Ogg Opus at 24 kb/s mono ≈ 10.8 MB/hour per channel, so about 22 MB/hour. libopus is already linked (`opusic-sys`); add the small pure Rust `ogg` crate as the muxer                                            |
| Transcript + cards  | About 1-2 MB/hour in SQLite                                                                                                                                                                                     |
| RAM during capture  | App + recorder + VAD ≈ the current dictation footprint; ASR worker 150-900 MB depending on model                                                                                                                |
| RAM during finalise | Worker swaps ASR for Sortformer (Q8 139 MB file). PCM for 1 hour = 230 MB f32 in the worker                                                                                                                     |
| RAM during summary  | ASR worker unloaded first. Ollama 7-8B Q4 ≈ 4.5-5 GB of weights + KV cache (about 1 GB at 16k context for a GQA 7B) [unverified]                                                                                |
| CPU                 | Under 10% of the engine time while live (section 6.1). Finalise for 1 hour: ASR re-decode (optional) about 1-2 min, diarisation under 1 min at RTF 0.002 for the offline preset (model card) [web], LLM 2-5 min |

### 6.5 "Leave the mic open" sessions

The same pipeline, plus:

- **Chapters**: split automatically on silence gaps of 5 min or more (configurable), or at user markers. Each chapter gets its own cards, and the session gets a roll-up.
- **Rolling map step**: every 15-20 min of new speech, when the machine is idle, run the map step for the newest window (section 8). Stopping then only needs the reduce step, so a 4-hour session summarises in seconds rather than minutes.
- **Storage choice**: keep full audio (default, for replay), or "speech only", which drops non-speech parts from the Opus file and keeps a time map.
- **Safety caps**: warn at 4 hours and below 2 GB free disk, and pause capture when the lid closes or on sleep (detect sleep and wake, as Hyprnote's `crates/detect/src/sleep.rs` does).

---

## 7. Diarisation

| Option                                                                  | Fit                                                                                                                                          | Limits                                                                                                                                                                                                                                                                                                                                  |
| ----------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Sortformer 4spk v2.1 via transcribe.cpp (recommended)**               | Already in the catalog and in the engine API (`DiarizeSession::run`). One new worker request. GGUF, Metal, process-isolated                  | **At most 4 speakers**, worse with 5 or more. Trained "primarily in English", so non-English may degrade. Designed for multi-hour audio through its arrival-order speaker cache. DER on AMI IHM 15.9 (offline preset) [web: [model card](https://huggingface.co/nvidia/diar_streaming_sortformer_4spk-v2.1)]. NVIDIA Open Model License |
| Multitalker Parakeet (bundle with embedded Sortformer)                  | One pass gives speaker-attributed English text (`Segment.speaker_id`)                                                                        | English only, 873 MB, and speaker IDs are probably per run, so 30 s chunks would renumber speakers [unverified]. Only a finalise-pass option                                                                                                                                                                                            |
| sherpa-onnx (pyannote-seg-3.0 + 3D-Speaker/NeMo embeddings, clustering) | Mature, any number of speakers, Rust bindings [web: [sherpa-onnx docs](https://k2-fsa.github.io/sherpa/onnx/speaker-diarization/index.html)] | Brings ONNX Runtime back (Kalima removed ORT), another model format, and a heavier binary                                                                                                                                                                                                                                               |
| pyannote (Python)                                                       | Best-known quality                                                                                                                           | Needs Python, so not shippable                                                                                                                                                                                                                                                                                                          |

**Plan**:

1. Add `Request::Diarize { options }` (PCM follows) and `Request::DiarizeFile { path, options }` to `engine_supervisor/protocol.rs`. The file variant avoids the 1 GiB frame cap for sessions over about 70 min, because the worker reads the `.pcm` parts itself.
2. Handle them in `worker.rs` (`model.diarize_session()?.run(..)`) and expose `EngineSupervisor::diarize()`.
3. For sessions over 60 min, diarise in 30-min windows with 2-min overlaps, then link labels across windows by maximising co-occurrence in the overlap (Hungarian assignment over 4×4). This bounds worker memory.
4. Assign each ASR segment the speaker with the greatest time overlap, and split segments at speaker turns using word timestamps where the model provides them (`capabilities.timestamps`).

**Speaker naming**: labels start as "Them 1..4". The user renames a speaker once per meeting with a chip on the transcript. Suggestions come from (a) calendar attendees, (b) self-introductions ("Hi, it's Sara"), which the LLM may propose but which are shown as suggestions only, never applied automatically. Cross-meeting voice identity needs a speaker-embedding model, which transcribe.cpp does not expose today (its ECAPA model is a language-ID model). That stays out of scope until an embedding model lands.

---

## 8. Local summarisation

### 8.1 Providers and context limits

- **Apple Intelligence on-device**: **4,096 tokens per session, shared between input and output**. Overflow throws. `contextSize` and `tokenCount(for:)` arrived in macOS 26.4 [web: [Apple TN3193](https://developer.apple.com/tutorials/data/documentation/technotes/tn3193-managing-the-on-device-foundation-model-s-context-window.md), [InfoQ](https://infoq.com/news/2026/03/apple-foundation-models-context)]. Guardrail and refusal false positives are reported [web: [Apple forum 863750](https://developer.apple.com/forums/thread/863750)]. Usable only with map chunks of about 1,800 input tokens (about 10 min of speech), and quality is modest. Whether it supports Arabic was not verified.
- **Ollama / LM Studio (recommended default if installed)**: 1 hour of English conversation ≈ 8-9.5k words ≈ 11-13k tokens. Arabic tokenises at roughly 1.5-2.5× the tokens per word [estimate]. Ollama's OpenAI-compatible `/v1` route **ignores `num_ctx`**, so the context has to come from a Modelfile or `OLLAMA_CONTEXT_LENGTH`, or from the native `/api/chat` with `options.num_ctx`. The native `format` field takes a JSON Schema, and `response_format` also works on `/v1` [web: [Ollama OpenAI compatibility](https://docs.ollama.com/API/openai-compatibility), [Structured outputs](https://docs.ollama.com/capabilities/structured-outputs)]. The default context in current Ollama is reported as either 2048 or 4096 depending on version, so do not rely on it.
- Candidates for 16 GB: Qwen2.5-7B / Qwen3-8B Q4 (strong JSON, decent Arabic), Gemma 3 4B (long context, lighter), Llama 3.2 3B (fallback). Pick from a 10-meeting eval set, not from this table [unverified].
- **Code change**: the shared reqwest client's 55 s timeout (`llm_client.rs` 275) is right for dictation tidy-ups but wrong for summaries. Add a `summary_client()` with a 10-min timeout and streaming, plus an Ollama-native request path that sets `num_ctx` (prompt tokens + 2k).

### 8.2 Hierarchical map-reduce

1. **Prepare lines**: `[S0123 00:12:34 You] text`, one per segment, with stable IDs. Speaker labels are the renamed names where available.
2. **Map**: windows sized to the provider (Apple ≈ 1.8k tokens, Ollama at 16k ctx ≈ 6k tokens), with a 2-segment overlap. Each window returns partial cards (schema below) that cite only `S` IDs. In long sessions this runs as a rolling job.
3. **Reduce**: merge the partial cards (dedupe decisions and actions by similarity), build topics with start and end, and write the overview. Input is the partial cards only, not the transcript, so it fits any context.
4. **Verify (Rust, not LLM)**: see 8.4.
5. **Render**: cards in the UI and Markdown export.

### 8.3 Output schema (JSON Schema for `send_chat_completion_with_schema`)

```json
{
  "type": "object",
  "required": [
    "title",
    "overview",
    "topics",
    "decisions",
    "action_items",
    "open_questions",
    "quotes"
  ],
  "properties": {
    "title": { "type": "string", "maxLength": 80 },
    "overview": {
      "type": "array",
      "maxItems": 5,
      "items": { "$ref": "#/$defs/claim" }
    },
    "topics": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["name", "start_segment", "end_segment", "summary"],
        "properties": {
          "name": { "type": "string" },
          "start_segment": { "type": "string", "pattern": "^S[0-9]+$" },
          "end_segment": { "type": "string", "pattern": "^S[0-9]+$" },
          "summary": { "$ref": "#/$defs/claim" }
        }
      }
    },
    "decisions": { "type": "array", "items": { "$ref": "#/$defs/claim" } },
    "action_items": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["task", "evidence"],
        "properties": {
          "task": { "type": "string" },
          "owner": {
            "type": ["string", "null"],
            "description": "speaker label or a name said in the cited lines"
          },
          "due": {
            "type": ["string", "null"],
            "description": "only if a date or day is said in the cited lines"
          },
          "evidence": { "$ref": "#/$defs/evidence" }
        }
      }
    },
    "open_questions": { "type": "array", "items": { "$ref": "#/$defs/claim" } },
    "quotes": {
      "type": "array",
      "maxItems": 5,
      "items": {
        "type": "object",
        "required": ["text", "segment"],
        "properties": {
          "text": { "type": "string" },
          "segment": { "type": "string", "pattern": "^S[0-9]+$" }
        }
      }
    }
  },
  "$defs": {
    "evidence": {
      "type": "array",
      "minItems": 1,
      "maxItems": 4,
      "items": { "type": "string", "pattern": "^S[0-9]+$" }
    },
    "claim": {
      "type": "object",
      "required": ["text", "evidence"],
      "properties": {
        "text": { "type": "string" },
        "evidence": { "$ref": "#/$defs/evidence" }
      }
    }
  }
}
```

Kalima adds the timestamps (`t0_ms` of the first cited segment) after verification. The model never writes a time.

### 8.4 Hallucination guards (in `meetings/summary/verify.rs`)

- Every cited `S` ID must exist in the session and, for map output, inside the map window. Cards with no valid evidence are dropped. A topic needs start ≤ end.
- **Quotes must appear verbatim** in the cited segment after normalisation: Unicode NFKC, case-fold, collapse whitespace, strip punctuation, and for Arabic strip tashkeel and unify alef/hamza forms, ta marbuta/ha and alef maqsura/ya. On a mismatch, drop the quote.
- An action `owner` must be a speaker label or a token that appears in the cited lines. `due` must have a date or weekday token in the cited lines, otherwise it is set to null.
- Reuse the existing "never said" spirit of the tidy-up guards in `actions.rs` (for example the URL and negation checks) for overview claims: numbers and proper nouns in a claim must appear in the cited lines, otherwise the card is flagged "check this" rather than shown as fact.
- Store the provider, model, prompt version and `sent_to_cloud` with each summary, and keep a "Regenerate" action.

### 8.5 Arabic and English code-switching

- ASR: route per chunk with the existing language routing (`language_routing.rs`, `route_by_language`). Cohere-transcribe-2.0 has the best measured Arabic WER here (7.91%). Mixed-script chunks already go through `split_if_mixed`. [code]
- Summary language: a setting (Auto = the dominant language of the session, or English, or Arabic). The prompt tells the model to keep code-switched terms, names and product words exactly as spoken.
- FTS: index a normalised shadow column (same Arabic normalisation as 8.4).
- UI: quote and transcript blocks render `dir="auto"` per segment.

---

## 9. Data model and storage

Use a **separate `meetings.db`** next to `history.db`. Reasons: `history.db` has a strict "add columns only, a newer DB opens in older builds" policy (`history.rs` 320-330), meetings need several new tables and FTS triggers, retention differs, and the MCP/CLI read path can open it read-only (`SQLITE_OPEN_READ_ONLY`) without running migrations.

```sql
PRAGMA journal_mode = WAL;

CREATE TABLE sessions (
  id INTEGER PRIMARY KEY,
  uuid TEXT NOT NULL UNIQUE,
  kind TEXT NOT NULL CHECK (kind IN ('meeting','open_mic','import')),
  title TEXT,
  started_at INTEGER NOT NULL,          -- unix ms UTC
  ended_at INTEGER,
  status TEXT NOT NULL CHECK (status IN ('recording','interrupted','transcribing','finalising','ready','failed')),
  source_app TEXT, source_app_id TEXT,  -- zoom.us, com.microsoft.teams2, browser
  calendar_uid TEXT, calendar_title TEXT,
  channels TEXT NOT NULL,               -- 'mic', 'mic+sys', 'sys'
  folder TEXT NOT NULL,                 -- relative to <app_data>/meetings
  asr_model_id TEXT, diar_model_id TEXT,
  languages TEXT,                       -- JSON array of detected codes
  duration_ms INTEGER, speech_ms INTEGER,
  saved INTEGER NOT NULL DEFAULT 0,     -- pinned, exempt from retention
  deleted_at INTEGER
);

CREATE TABLE speakers (
  id INTEGER PRIMARY KEY,
  session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
  channel TEXT NOT NULL CHECK (channel IN ('mic','sys')),
  label TEXT NOT NULL,                  -- 'You', 'Them 1'
  display_name TEXT,                    -- user rename
  diar_id INTEGER,                      -- Sortformer 1..4
  UNIQUE (session_id, channel, label)
);

CREATE TABLE segments (
  id INTEGER PRIMARY KEY,               -- shown to the LLM as S<id>
  session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
  channel TEXT NOT NULL,
  speaker_id INTEGER REFERENCES speakers(id),
  t0_ms INTEGER NOT NULL, t1_ms INTEGER NOT NULL,
  text TEXT NOT NULL,
  text_norm TEXT NOT NULL,              -- normalised for FTS and quote checks
  language TEXT,
  confidence REAL,
  echo_suppressed INTEGER NOT NULL DEFAULT 0,
  pass INTEGER NOT NULL DEFAULT 1       -- 1 live, 2 finalise re-decode
);
CREATE INDEX segments_session_time ON segments(session_id, t0_ms);

CREATE VIRTUAL TABLE segments_fts USING fts5(
  text_norm, content='segments', content_rowid='id', tokenize='unicode61 remove_diacritics 2'
);
-- plus the standard AFTER INSERT/UPDATE/DELETE triggers to keep segments_fts in sync

CREATE TABLE summaries (
  id INTEGER PRIMARY KEY,
  session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
  chapter_index INTEGER,                -- NULL = whole session
  provider TEXT NOT NULL, model TEXT NOT NULL, prompt_version INTEGER NOT NULL,
  sent_to_cloud INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL,
  raw_json TEXT NOT NULL                -- model output before verification, for debugging
);

CREATE TABLE cards (
  id INTEGER PRIMARY KEY,
  summary_id INTEGER NOT NULL REFERENCES summaries(id) ON DELETE CASCADE,
  kind TEXT NOT NULL CHECK (kind IN ('overview','topic','decision','action','question','quote')),
  ord INTEGER NOT NULL,
  text TEXT NOT NULL,
  owner TEXT, due TEXT, done INTEGER NOT NULL DEFAULT 0,
  start_segment INTEGER REFERENCES segments(id),
  end_segment INTEGER REFERENCES segments(id),
  evidence TEXT NOT NULL,               -- JSON array of segment ids
  flagged INTEGER NOT NULL DEFAULT 0    -- failed a soft check, shown as "check this"
);

CREATE TABLE markers (
  id INTEGER PRIMARY KEY,
  session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
  t_ms INTEGER NOT NULL,
  label TEXT,
  created_by TEXT NOT NULL CHECK (created_by IN ('hotkey','ui','calendar','silence'))
);

CREATE TABLE exports (
  id INTEGER PRIMARY KEY,
  session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
  target TEXT NOT NULL,                 -- 'markdown','obsidian','apple_notes','notion'
  target_ref TEXT,                      -- file path, note id, page id
  exported_at INTEGER NOT NULL
);
```

- **Search**: FTS5 over `text_norm`, with snippets and `bm25`. Results jump to `t0_ms`. A `trigram` tokenizer variant can be added later for substring search.
- **Retention**: separate settings for audio (default 30 days, then delete the Opus file but keep the transcript) and for transcripts and cards (default forever). `saved` exempts a session. Trash with 30-day restore through `deleted_at`.
- **Exports**: Markdown (with YAML front matter), JSON (session + segments + cards), SRT/VTT (segments), and audio as Opus or WAV.

---

## 10. UI surfaces

- **Sidebar**: add `meetings` to `MAIN_PAGES` in `src/components/shell/routes.ts`, a glyph in `glyphs.ts` and `PAGE_GLYPH`, and a route in `MainWindow.tsx`.
- **`src/pages/meetings/`**:
  - `MeetingsPage.tsx`: list grouped by day with search (FTS), a "Record" button, and an upcoming calendar strip.
  - `MeetingDetail.tsx`: two panes. On the left, cards (Overview, Decisions, Action items with checkboxes, Topics as a timeline, Open questions, Quotes). On the right, the transcript with speaker chips.
  - `AudioScrubber.tsx`: a waveform with topic bands and markers. Every card and segment timestamp seeks the audio. Use the `asset:` protocol (`protocol-asset` is already enabled) to stream the Opus or PCM through an HTML audio element. Opus playback in WKWebView/WebView2 is [unverified]; fall back to on-demand WAV render of a window.
  - `SpeakerChips.tsx` (rename), `useMeeting.ts` (events: `meeting-segment`, `meeting-status`, `meeting-level`), `meetings.css`.
- **Settings**: a new `meetings` group in `SETTINGS_GROUPS` (sources and devices, detect and prompt per app, calendar, summary provider and language, retention, export targets, MCP exposure note). Remember `bun run check:translations`.
- **Recording indicator**: do **not** reuse the cursor-anchored dictation pill, which follows the caret and is transient. Add:
  - `TrayIconState::Meeting` (`tray.rs`) with a distinct icon and menu items Stop, Pause, "Mark this moment" and Open.
  - A small edge-docked meeting pill (new overlay state `meeting`, or a separate tiny window) showing the elapsed time, two level meters (You and Them) and a marker button. When dictation starts during a meeting, the normal dictation pill shows as it does today and the meeting pill dims.
- **Hotkey**: "Mark this moment" and "Start/stop meeting notes" in `kalima_shortcuts.rs`.
- **Prompts**: detection prompt as a non-activating panel (the `tauri-nspanel` pattern already used for the overlay).

---

## 11. Integrations without servers

| Target              | Mechanism                                                                                                                                                                                                                                                                                                                                                                                  | Permissions / limits                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Markdown / Obsidian | Write `<vault>/Kalima/Meetings/2026-12-21 Weekly sync.md` atomically (tmp + rename). YAML front matter: `kalima_id`, date, duration, attendees, tags. Timestamps link to `kalima://meeting/<uuid>?t=754` (needs `tauri-plugin-deep-link`, which is not yet in the tree). Re-export rewrites only the block between `<!-- kalima:start -->` and `<!-- kalima:end -->` so user edits survive | Folder picked through `tauri-plugin-dialog` (already present)                                                                                                                                                                                                                                                                                                                                                                                                                  |
| Apple Notes         | `osascript` with `tell application "Notes" to make new note ... with properties {name:..., body:<html>}`                                                                                                                                                                                                                                                                                   | The hardened runtime needs the **`com.apple.security.automation.apple-events`** entitlement and `NSAppleEventsUsageDescription`, which trigger a per-app Automation TCC prompt [web: [Apple forum 750802](https://developer.apple.com/forums/thread/750802)]. HTML-body behaviour is [unverified]. Lower-friction alternative: ship a Shortcut and call `shortcuts run "Kalima to Notes" -i <file>`, which needs no new entitlement                                            |
| Notion              | The user pastes an internal integration token and picks a parent page or database. `POST /v1/pages`, then `PATCH /v1/blocks/{id}/children`                                                                                                                                                                                                                                                 | **100 blocks per append** and **2,000 characters per rich-text object**, so chunk both [web: [Notion request limits](https://developers.notion.com/reference/request-limits), [Append block children](https://developers.notion.com/reference/patch-block-children)]. Store the token like the LLM keys (`SecretMap` in `settings.rs`, which is redacted in Debug but sits in the settings store in plain text). Moving all secrets to the OS keychain is a separate follow-up |
| Calendar read       | EventKit (macOS) or an ICS URL (both platforms)                                                                                                                                                                                                                                                                                                                                            | Section 5                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| MCP                 | New CLI flags `--meetings N`, `--meeting <uuid>`, `--search-meetings <q>` (all `--json`, read-only open of `meetings.db`). New tools `kalima_list_meetings`, `kalima_get_meeting` (cards + optional transcript, paged and capped at 64 KiB, consistent with the existing payload caps), `kalima_search_meetings`                                                                           | **Disabled by default**, `KALIMA_MCP_ALLOW_MEETINGS=1`. A separate `KALIMA_MCP_ALLOW_MEETING_TRANSCRIPTS=1` controls full text, so a client can see cards without raw speech. Same privacy notice as history. Add cases to `kalima-mcp.test.ts`                                                                                                                                                                                                                                |

---

## 12. Architecture options

### Option A: in-process meeting pipeline on the shared engine (recommended)

`MeetingManager` lives in the Tauri process. Capture runs on two recorders (mic through `handy_recorder` and the tap or loopback through a new `meetings/capture`), writing to disk first. Chunks go to the existing supervisor at low priority, and the finalise and summary steps run as background jobs.

- Failure modes: a native capture bug crashes the app and ends the recording (mitigated because the audio is already on disk and recovery runs on relaunch). Dictation and meetings contend for the single worker, so the backlog grows during long dictations. One global ASR model serves both.
- Cost: lowest. No new processes, one resident model, about 6-8 weeks to a full phase 2.
- Reversibility: high. The contract is "PCM parts + manifest on disk, segments in `meetings.db`", and capture can later move into a process without changing storage or UI.

### Option B: a dedicated meeting worker process

The binary relaunched as `--meeting-worker` owns capture, ASR (its own model) and storage, and the UI only observes it. A recording survives UI crashes and app updates.

- Failure modes: TCC attribution for audio capture from a child process [unverified: usually the responsible app, but must be tested under notarisation]. A second resident model (+150-900 MB). Lifecycle complexity (orphaned recordings, updates while recording). Twice the IPC surface.
- Cost: about +2-3 weeks over A, plus ongoing complexity.
- Reversibility: medium. Collapsing back into A later is easy, but the IPC protocol becomes a maintained surface.

### Option C: record now, transcribe later

Capture to disk only. On stop, run the existing file pipeline (`transcribe_file` path) on both channels, then diarise and summarise.

- Failure modes: no live transcript, and the summary arrives 3-8 min after a long meeting. Open-mic sessions give nothing until stopped, unless rolling jobs are added (and then it becomes A).
- Cost: lowest code, about 3-4 weeks to the MVP.
- Reversibility: very high. It is a strict subset of A.

**Decision**: Option A, built so that C is its degraded mode. If the near-live path fails or lags, the finalise job still produces everything from disk. Revisit B only if crash telemetry from long sessions shows in-process capture crashes, or a per-meeting model becomes a must.

```mermaid
flowchart LR
  subgraph Capture
    MIC[Mic recorder<br/>handy_recorder] --> GATE
    TAP[System audio<br/>Core Audio tap / WASAPI loopback] --> GATE
    GATE[Echo gate + clock align] --> PARTS[(PCM parts<br/>mic/ sys/)]
  end
  GATE --> CHK[VAD chunker per channel]
  CHK --> TM[TranscriptionManager::transcribe_segments<br/>yields to dictation]
  TM --> ES[EngineSupervisor<br/>one worker]
  TM --> DB[(meetings.db<br/>segments + FTS5)]
  STOP[Stop / chapter end] --> FIN[Finalise job]
  PARTS --> FIN
  FIN -->|DiarizeFile| ES
  FIN --> SUM[Map-reduce summary<br/>llm_client / Apple]
  SUM --> VER[verify.rs<br/>citations + verbatim quotes]
  VER --> DB
  DB --> UI[Meetings page]
  DB --> EXP[Markdown / Notes / Notion]
  DB --> CLI[CLI --meetings] --> MCP[MCP tools, opt-in]
  PARTS --> OPUS[Ogg Opus compaction]
```

---

## 13. Files to add and change

**Add (Rust, `src-tauri/src/meetings/`)**

- `mod.rs`: `MeetingManager` (start, stop, pause, mark, recover) and Tauri state.
- `capture/mod.rs`, `capture/tap_macos.rs` (objc2-core-audio tap, self-PID exclusion, mono, silence-denial detector, 14.4 gate), `capture/loopback_windows.rs` (endpoint loopback, process loopback when build ≥ 20348), `capture/clock.rs`.
- `parts.rs`: append-only PCM parts, rotation, recovery, Opus compaction (opusic-sys encoder + `ogg`).
- `pipeline.rs`: per-channel `Chunker`, submission, echo gate (`echo.rs`).
- `diarize.rs`: windowed Sortformer, label linking, segment assignment.
- `summary/{mod.rs,schema.rs,prompts.rs,verify.rs,normalise.rs}`.
- `store.rs`: `meetings.db`, migrations, FTS triggers, retention.
- `detect/{mod.rs,macos.rs,windows.rs}`, `calendar/{mod.rs,eventkit.rs,ics.rs}`.
- `export/{markdown.rs,apple_notes.rs,notion.rs,json.rs}`.
- `src-tauri/src/commands/meetings.rs`, `src-tauri/swift/eventkit_bridge.swift`.

**Change**

- `engine_supervisor/{protocol.rs,worker.rs,supervisor.rs}`: Diarize and DiarizeFile requests, `EngineSupervisor::diarize`.
- `managers/transcription.rs` (+ `transcription/job.rs`): `transcribe_segments` that keeps `Segment` timestamps and offsets, plus a meeting lease that blocks unloads.
- `managers/audio.rs`: skip `apply_mute` while a meeting records, and review the lazy close and `take_headset` when two clients share the mic.
- `llm_client.rs`: `summary_client()` (long timeout, streaming), Ollama native path with `num_ctx`.
- `tray.rs`, `tray_i18n.rs`: Meeting state and menu. `kalima_shortcuts.rs`: marker and meeting hotkeys.
- `cli.rs`, `lib.rs`: `--meetings`, `--meeting`, `--search-meetings`.
- `settings.rs`: `MeetingSettings`, Notion token in `SecretMap`.
- `build.rs`: compile the EventKit bridge.
- `Info.plist`: `NSAudioCaptureUsageDescription`, `NSCalendarsFullAccessUsageDescription`, later `NSAppleEventsUsageDescription`.
- `Entitlements.plist`: `com.apple.security.personal-information.calendars`, later `com.apple.security.automation.apple-events`.
- `Cargo.toml`: `objc2-core-audio` as a direct dependency (already transitive at 0.3.2), `ogg`, later `tauri-plugin-deep-link`, optional `sonora`.
- `catalog.json`: flip Sortformer to `curated: true` once wired. `check:catalog` and `check:model-languages` must still pass.
- Frontend: `src/components/shell/{routes.ts,glyphs.ts,MainWindow.tsx,AppSidebar.tsx}`, `src/pages/meetings/*`, `src/pages/settings/groups.tsx`, `src/overlay/RecordingOverlay.tsx` (or a new meeting-pill window), translations.
- `integrations/mcp/{kalima-mcp.ts,kalima-mcp.test.ts,README.md}`.
- Regenerate `src/bindings.ts` (`cargo run -- --list-models`).

---

## 14. Phased plan

Effort is for one developer working with agents, and is rough.

| Phase                           | Scope                                                                                                                                                                                                                                                                                                                                                    | Effort    | Exit criteria                                                                                                                                                                    |
| ------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **0. Capture spike**            | Settings > Advanced > "Test system audio" (debug flag): opens the mic and cpal's output-as-input tap for 60 s and writes `mic.wav` and `sys.wav`. Windows: endpoint loopback. Runs inside the signed app bundle (a terminal-run CLI would attribute TCC to the terminal)                                                                                 | 3-5 days  | All the hardware checks in section 15 that relate to capture pass on the M1 Pro (macOS 27) and one Windows 11 machine                                                            |
| **1. MVP: meeting notes**       | Manual start and stop from the tray, hotkey and Meetings page. Two channels, disk-first, near-live chunked ASR (shared supervisor), You/Them labels, echo gate A, map-reduce summary with verified citations (Ollama or BYOK, Apple as fallback), clickable timestamps with replay, Markdown/Obsidian export, `meetings.db` + FTS search, crash recovery | 4-5 weeks | A 60-min call gives a transcript and cards within 5 min of stop. A forced kill at minute 40 recovers everything. Dictation latency during a meeting stays within 10% of baseline |
| **2. Long sessions + speakers** | Open-mic mode, chapters, rolling map step, Opus compaction, retention, Sortformer "Them" diarisation (DiarizeFile + windowing), speaker rename and suggestions, JSON/SRT export                                                                                                                                                                          | 3-4 weeks | A 4-hour session summarises within 60 s of stop and uses ≤ 25 MB/hour of storage. 3-4 remote speakers are labelled consistently                                                  |
| **3. Awareness + integrations** | Mic-in-use detection with a prompt, EventKit and ICS calendar, MCP tools (opt-in), Apple Notes (Shortcut first), Notion, Windows process loopback (build ≥ 20348), deep links                                                                                                                                                                            | 3-4 weeks | The prompt appears within 10 s of a Zoom or Meet call starting, with no false prompt during dictation. MCP tests pass with the gates off and on                                  |
| **4. Quality**                  | `sonora` AEC toggle with an echo eval set, optional finalise re-decode with a bigger model, optional multitalker model, per-meeting supervisor, Arabic/English summary eval                                                                                                                                                                              | 2-3 weeks | Echo duplicates on speakers fall below 2% of segments without losing talk-over speech on the eval set                                                                            |

Required checks per phase: the AGENTS.md list (`bun run format:check`, `build`, `lint`, `check:translations`, `check:color-fallbacks`, `check:model-languages`, `check:catalog`, `check:cjk-font`, `cargo test --lib`) plus new unit tests for `verify.rs`, `parts.rs` recovery, label linking and FTS normalisation.

---

## 15. Risks and what to verify on hardware

| #   | Risk                                                                                                                                                              | Verify                                                                                                                               |
| --- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| 1   | TCC for taps under the notarised Developer ID hardened-runtime build: prompt wording, which call triggers it, behaviour after denial (expect silent zero buffers) | Fresh user account, macOS 14.4, 15.x, 26.x, 27; `tccutil reset AudioCapture com.yeegz.kalima` between runs [unverified service name] |
| 2   | cpal's tap has no OS-version guard (weak-linked symbols)                                                                                                          | Confirm the 14.4 gate stops the tap path from being reached on older OS versions                                                     |
| 3   | Kalima's own chimes in the "Them" channel (cpal tap includes all processes)                                                                                       | Play the start chime during the spike, then confirm the custom tap with self-exclusion removes it                                    |
| 4   | Dictation's `mute_while_recording` muting the call, and whether a muted device also silences the tap                                                              | Dictate mid-call on speakers and on AirPods                                                                                          |
| 5   | Device changes: AirPods connect and disconnect (HFP switch), output switch, sample-rate change, sleep and wake                                                    | Hyprnote and Screenpipe both carry handling for these, so expect bugs here                                                           |
| 6   | Echo on speakers, and talk-over dropped by the gate                                                                                                               | 10 scripted calls, half on speakers                                                                                                  |
| 7   | Engine contention: backlog and dictation latency with a meeting running                                                                                           | Measure with `ws-measure` CPU/RAM A/B                                                                                                |
| 8   | Memory during finalise and summary on 16 GB with Ollama 7-8B                                                                                                      | Check with `mem` before and after. The ASR worker must be unloaded before the LLM runs                                               |
| 9   | Sortformer quality on Arabic and code-switched calls (trained primarily on English)                                                                               | 5 Arabic or mixed meetings, scored by hand                                                                                           |
| 10  | LLM summary faithfulness                                                                                                                                          | 10-meeting eval: percentage of cards kept after verification, owner and due accuracy                                                 |
| 11  | Windows: endpoint loopback default-device switching; process loopback on Win11 vs Win10 (docs say build 20348)                                                    | Windows 11 x64 and ARM64; a Windows 10 22H2 box for the fallback path                                                                |
| 12  | Opus playback in WKWebView and WebView2 through `asset:`                                                                                                          | Load a compacted file in both shells                                                                                                 |
| 13  | Legal and consent                                                                                                                                                 | Visible indicator always on, optional consent snippet, per-app auto-start opt-in only                                                |

---

## 16. ADR-M01: meeting capture and processing architecture

Date: 2026-12-21. Status: proposed.

**Context**: Kalima has a hardened single-worker transcription engine, a VAD chunker, background jobs that yield to dictation, an unused diarisation API in transcribe-cpp, Sortformer already in the catalog, and a cpal fork that already implements macOS taps and WASAPI loopback (section 1). The owner wants meeting notes, long open-mic sessions, organised and cited summaries, and serverless integrations.

**Options**: A (in-process, shared engine), B (dedicated meeting process), C (record then transcribe), as in section 12.

**Decision**: A, with C as its built-in degraded mode. Core Audio taps (14.4+) and WASAPI loopback, not ScreenCaptureKit. Two channels give You/Them, Sortformer sub-diarises Them, and summaries go through segment-ID citation and Rust verification. All data lives in a separate `meetings.db`.

**Consequences**: the smallest footprint and the most reuse. Dictation keeps priority. In-process capture crashes are survivable because the audio is already on disk. Costs: engine contention and one shared ASR model until phase 4. Follow-ups: keychain storage for secrets, deep-link plugin, echo eval set. **First slice**: the phase-0 "Test system audio" spike inside the signed app, which proves TCC, denial detection, device switching and the mute interaction before any UI is built.

---

## 17. What this study did not verify

- Nothing was built, run or tested on hardware. All performance and memory figures other than the committed benchmark CSV are estimates.
- TCC prompt wording, the exact triggering call, `tccutil` service names, and whether macOS 26/27 Screen Recording also unlocks taps.
- Whether non-sandboxed hardened-runtime apps need `com.apple.security.personal-information.calendars`.
- Windows `CapabilityAccessManager` registry semantics (web search budget exhausted). Windows process loopback on pre-20348 builds.
- Granola's capture API. Apple Intelligence Arabic support. Current Ollama default `num_ctx`. Multitalker speaker-ID stability across chunks. Opus playback in the webviews. Apple Notes HTML body under hardened runtime.

## Sources

- Apple: [Capturing system audio with Core Audio taps](https://developer.apple.com/documentation/coreaudio/capturing-system-audio-with-core-audio-taps), [Forum 771864](https://developer.apple.com/forums/thread/771864), [Forum 863750](https://developer.apple.com/forums/thread/863750), [Forum 750802](https://developer.apple.com/forums/thread/750802), [TN3152](https://developer.apple.com/documentation/technotes/tn3152-migrating-to-the-latest-calendar-access-levels.md), [Accessing the event store](https://developer.apple.com/documentation/eventkit/accessing-the-event-store.md), [TN3193 context window](https://developer.apple.com/tutorials/data/documentation/technotes/tn3193-managing-the-on-device-foundation-model-s-context-window.md)
- [InfoQ on Foundation Models contextSize](https://infoq.com/news/2026/03/apple-foundation-models-context)
- Microsoft: [AUDIOCLIENT_ACTIVATION_TYPE](https://learn.microsoft.com/en-us/windows/win32/api/audioclientactivationparams/ne-audioclientactivationparams-audioclient_activation_type), [ActivateAudioInterfaceAsync](https://learn.microsoft.com/en-us/windows/desktop/api/mmdeviceapi/nf-mmdeviceapi-activateaudiointerfaceasync)
- Peers (code read through the GitHub API): [fastrepl/anarlog (Hyprnote/Char)](https://github.com/fastrepl/anarlog), [Zackriya-Solutions/meetily](https://github.com/Zackriya-Solutions/meetily), [screenpipe/screenpipe](https://github.com/screenpipe/screenpipe), [Granola transcription issues](https://docs.granola.ai/help-center/troubleshooting/transcription-issues), [Why Granola doesn't use a bot](https://www.granola.ai/blog/why-granola-doesnt-use-a-bot)
- [Recall.ai on Core Audio taps](https://www.recall.ai/blog/core-audio-taps), [AudioCap](https://github.com/insidegui/AudioCap), [2000 buffers of nothing](https://dev.to/nickdelv/2000-buffers-of-nothing-3i8), [car-voice tap source](https://docs.rs/crate/car-voice/0.8.0/source/src/system_audio_capture.rs), [screencapturekit crate](https://docs.rs/crate/screencapturekit/8.0.1)
- macOS screen recording prompts: [MacRumors on 15.1](https://macrumors.com/2024/10/07/apple-screen-recording-popup-update), [TidBITS](https://tidbits.com/2024/08/19/apple-reduces-excessive-sequoia-permission-requests-shifts-to-monthly)
- [NVIDIA Sortformer 4spk v2.1 model card](https://huggingface.co/nvidia/diar_streaming_sortformer_4spk-v2.1), [sherpa-onnx speaker diarisation](https://k2-fsa.github.io/sherpa/onnx/speaker-diarization/index.html)
- Ollama: [OpenAI compatibility](https://docs.ollama.com/API/openai-compatibility), [Structured outputs](https://docs.ollama.com/capabilities/structured-outputs)
- Notion: [Request limits](https://developers.notion.com/reference/request-limits), [Append block children](https://developers.notion.com/reference/patch-block-children)
- Crates: [sonora](https://crates.io/crates/sonora), [cidre](https://crates.io/crates/cidre)
