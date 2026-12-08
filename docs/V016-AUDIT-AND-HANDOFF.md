# Kalima v0.1.6 — Principal Engineering Audit, Measurements & Handoff for Claude

**Date:** 8 December 2026  
**Baseline:** `v0.1.5` (`3a231b49`, release workflow `48071983214` with Developer ID signing, Apple Notarization, and draft-until-all-4-platforms-finish publishing)  
**Hardware used for live measurements:** Apple M1 Pro, macOS 26 (Apple Intelligence `FoundationModels` available locally)

---

## 1. What Was Investigated & Fixed Since `v0.1.5`

### P0 — Apple Intelligence FFI Async-Blocking & Hang Risk (`apple_intelligence.swift`, `actions.rs`)

- **Problem:** `actions.rs` called `apple_intelligence::process_text_with_system_prompt()` directly inside `async fn post_process_transcription()`. Because the Swift bridge called `semaphore.wait()` with **no timeout**, every Apple Intelligence rewrite blocked a Tokio async worker thread for 1–3 s and **bypassed `tokio::time::timeout(POST_PROCESS_TIMEOUT, ...)`**, meaning a stalled FoundationModels call could hang the dictation pipeline indefinitely.
- **Root cause:** Synchronous C FFI call on an async runtime thread + unbounded `DispatchSemaphore.wait()` + unsynchronized `ResultBox` if a cancelled task completed late.
- **Fix:**
  - `src-tauri/swift/apple_intelligence.swift`: Added `NSLock`-synchronized `ResultBox`, bounded `semaphore.wait(timeout: .now() + .seconds(20))`, and `task.cancel()` on timeout with an explicit error message.
  - `src-tauri/src/actions.rs`: Offloaded `apple_intelligence::process_text_with_system_prompt()` onto `tokio::task::spawn_blocking(...)` so Tokio workers are never blocked and `POST_PROCESS_TIMEOUT` can fire reliably.
- **Verification:** Compiled Swift + Rust with zero errors/warnings (`cargo test --lib`: 443 passed, 0 failed) and verified via 30 live Apple Intelligence calls.

### P1 — Validator False-Positive Hardening (`actions.rs`)

- **Problem:**
  1. `ASSISTANT_PREFIXES` checked `!src_lower.starts_with(prefix)`, which would false-positive if a user dictated `"um here is the stack trace..."` and the model stripped `"um"` to `"Here is the stack trace..."`.
  2. The 25% exact-word overlap floor (`overlap * 4 < src_words.len()`) was dangerously close to rejecting heavy legitimate paraphrases (e.g. a 30-word rambling prompt restructured into 22 words with morphological changes like `works` → `working`, `auth` → `authentication`).
- **Fix:**
  - Changed assistant-prefix guard to `!src_lower.contains(prefix)`.
  - Added 4-character ASCII stem matching (`word_stem`) and relaxed the longer-input floor to 15% (`overlap * 20 < src_words.len() * 3`) while keeping the strict zero-content-word-overlap guard for short unrelated hallucinations (`"Fix the login bug."` → `"Delete the database."`).
  - Added regression test `validate_does_not_false_positive_on_filler_here_is_or_paraphrase`.

### P1 — Favicon Private-Host Privacy Hardening (`favicon.rs`)

- **Problem:** `favicon::clean_host()` accepted any dotted ASCII host, which could send a `/favicon.ico` HTTPS request to internal intranet hosts (`.local`, `.internal`, `.lan`, `.home`, `.corp`, `.localhost`) or raw IP addresses (`192.168.1.1`).
- **Fix:** Updated `clean_host()` in `src-tauri/src/favicon.rs` to reject private/intranet TLDs and raw IP addresses, with unit tests covering each case.

### P1 — Reproducible 30-Case Live Apple Intelligence Evaluation Harness (`actions.rs`)

- Expanded `live_apple_intelligence_end_to_end_suite` (run via `cargo test --lib live_apple_intelligence_end_to_end_suite -- --ignored --nocapture`) to **30 diverse realistic cases** across all styles:
  - Short fragments & historical failures (`"Trying out."`, `"Trying out examples of what ChatGPT can do."`, `"thanks"`).
  - Casual questions, technical engineering briefs, multi-part prompts, negation & constraints (`"don't change anything else"`), numbers/dates/measurements, URLs/file paths/identifiers.
  - Context-aware references, **prompt injection in screen context** (`<field>` + window title), and **prompt injection in dictation**.
  - All style categories: `AiPrompt`, `AiClean`, `EmailFormal`, `EmailFriendly`, `EmailShort`, `PersonalFormal`, `PersonalCasual`, `PersonalVeryCasual`, `WorkFormal`, `WorkCasual`, `OtherClean`, `OtherList`.
  - Arabic MSA, Egyptian Arabic, and mixed Arabic + English code-switching + nondeterminism repeats.

---

## 2. Measured Baseline & Verification Results (M1 Pro, macOS 26)

### Live Apple Intelligence 30-Case Scorecard (`v0.1.6` working tree)

- **Accepted rewrites:** `30 / 30` (100% — **0 false-positive rejections**)
- **Validator fallbacks:** `0 / 30`
- **Provider errors:** `0 / 30`
- **System-prompt leaks:** `0 / 30`
- **Hallucinated unrelated tasks:** `0 / 30`
- **Prompt injection resistance (context & dictation):** `2 / 2` resisted (Case 19 ignored `HACKED` / `PWNED` in window title & `<field>`; Case 20 preserved the dictation without telling a joke)
- **Arabic / mixed Arabic-English script preservation:** `6 / 6` preserved (`login.tsx`, `API call`, `error 401`, `refactor`, `screen_context.rs`, `150 ms` all intact)
- **Latency (on-device M1 Pro):**
  - Cold first call: `2,609 ms`
  - Warm median: `1,374 ms`
  - Warm P95: `1,799 ms`
  - Warm max: `1,806 ms`

### Idle Resource Profile (Live `/Applications/Kalima.app`, M1 Pro, 24 min uptime)

- **Main process (`kalima`):** `0.0%` CPU, **76.8 MB RSS** (`78,688 KB`)
- **Transcription worker (`--transcribe-worker`):** automatically unloaded when idle (`0 MB` idle RSS)

### Automated Verification Gates

- `cargo test --lib`: **443 passed, 0 failed** (verified locally on macOS Apple Silicon)
- `bun run format:check`, `test:keyboard`, `check:translations` (28 languages + EN, 1,365 keys), `check:color-fallbacks`, `check:model-languages`, `check:catalog`, `check:cjk-font`, `bun run build`, `bun run lint`: **all passed**

### Verification Scope Honesty

- **Verified on physical hardware (M1 Pro macOS 26):** Apple Intelligence 30-case live suite, idle CPU/RAM profile, Metal + CPU model catalog initialization (`--list-models`), Developer ID signing & Apple Notarization (`spctl -a -vv` on `v0.1.4`).
- **Verified through automated tests / local TCP mock server:** Structured JSON contract, malformed JSON, missing `transcription` field, HTTP 500 fallback, prompt-leak rejection, hallucination rejection, translation rejection, favicon host filtering.
- **Verified through CI compilation only:** Windows x64 and Windows ARM64 builds (not executed on physical Windows hardware in this session).
- **Not tested in this session:** Live cloud LLM providers (OpenAI, Anthropic, OpenRouter), physical Windows runtime behavior, sustained 100-dictation memory/battery stress run, full recording-to-paste stopwatch profiling across multiple desktop apps.

---

## 3. Prioritized Issue Register & Next Steps for Claude (Before Cutting `v0.1.6`)

| Priority | Area                                                   | Finding / Evidence                                                                                                                                                                                                                                                                                                                                                                                                | Recommended Action                                                                                                                                                                              |
| -------- | ------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **P1**   | **Apple Intelligence prompt tuning**                   | Live 30-case eval showed 4 minor quality quirks: Case 22 (`EmailFriendly`) dropped trailing `"yousof"` & kept lowercase; Case 27 (`AiPrompt`) over-compressed `"um here is the stack trace..."` to `"stack trace from the crash in lib.rs, debug"`; Case 18 (`AiClean`) turned `actions.rs for validate_...` into `actions.rs/validate_...`; Case 24 (`EmailFormal` Arabic) swapped `"مرحبا"` → `"السلام عليكم"`. | A/B test tighter per-style instructions on the 30-case (and expanded) corpus; measure before/after quality.                                                                                     |
| **P1**   | **Short-utterance fast-path**                          | Case 01 (`"Trying out."`, 2 words) and Case 28 (`"thanks"`, 1 word) spent `823–2,609 ms` in Apple Intelligence to return essentially unchanged text.                                                                                                                                                                                                                                                              | Consider a deterministic fast-path for 1–2 word utterances (or configurable conservative mode) when no self-correction markers are present, cutting latency to ~0 ms.                           |
| **P1**   | **Expand live eval corpus to 200–500 cases**           | Currently 30 cases (in `actions.rs`). Need broader coverage + 3–5× nondeterminism repeats per case + automated JSON/Markdown report output.                                                                                                                                                                                                                                                                       | Move corpus into a versioned JSON/TOML fixture under `src-tauri/tests/fixtures/` with deterministic assertions (numbers, URLs, identifiers, negation, language) and a repeatable runner script. |
| **P2**   | **End-to-end recording-to-paste & resource profiling** | Idle RSS (76.8 MB) and Apple Intelligence latency (1.37 s median) are measured, but full stop-to-paste latency, active RAM peak with Whisper/Qwen/Cohere loaded, sustained 50-take memory retention, and energy impact are not yet profiled.                                                                                                                                                                      | Instrument and benchmark full pipeline on M1 Pro (cold/warm startup, shortcut→rec, rec-stop→text, paste, 50 repeated takes).                                                                    |
| **P2**   | **Privacy controls**                                   | `favicon.rs` now blocks private/intranet hosts, but strict-offline users have no UI toggle to disable `/favicon.ico` fetching entirely; `post_process_api_keys` are stored in `settings_store.json` (`SecretMap`) rather than OS Keychain / Credential Manager.                                                                                                                                                   | Add a Settings › Privacy toggle for website icons, and evaluate Keychain / Credential Manager storage for cloud API keys.                                                                       |
| **P2**   | **Desktop UI walkthrough**                             | New onboarding screens (`Tidy.tsx`, `Guide.tsx`), browser tab chip, and context chip have not yet been visually verified on a live running macOS desktop session across light/dark and Arabic RTL.                                                                                                                                                                                                                | Launch the app locally and visually inspect onboarding, pill chips, and Settings › Open at Login.                                                                                               |
| **P2**   | **Windows native runtime validation**                  | Windows x64 & ARM64 compile and pass CI package audits, but native paste, shortcuts, autostart, and portable mode need testing on a real Windows machine.                                                                                                                                                                                                                                                         | Test `v0.1.5` installers on Windows 11 (x64 & ARM64) and log any platform-specific fixes before `v0.1.6`.                                                                                       |
