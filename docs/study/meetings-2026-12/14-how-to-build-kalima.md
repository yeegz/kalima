# How I would build Kalima into its own product (21 Dec 2026)

This is the engineering plan behind the roadmap in 12. It covers three things: what Kalima keeps from Handy and what it replaces, the system it grows into, and how quality is held. It ends with a checklist that maps every request so far to where it gets built.

The owner's brief: cover every feature, be as polished as Wispr Flow and then better, and treat the Handy core as replaceable wherever it holds quality back.

## 1. Keep, wrap or replace: the Handy core, piece by piece

The rule: replace a piece when a planned feature needs something it cannot do, never for its own sake. Each replacement ships behind the same interface first, so it can be swapped back if it misbehaves.

| Handy piece                         | Decision                  | Why, and when                                                                                                                                                                                                                                                              |
| ----------------------------------- | ------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `transcribe.cpp` / ggml engine      | **Keep, wrap**            | Fast, local and well tested. Kalima adds an engine API on top: streaming chunks, a channel tag (You or Them), and timestamps per segment. Needed in phase 1.                                                                                                               |
| Silero VAD                          | **Keep**                  | Good enough. Add a silence guard so long sessions never transcribe empty rooms (03).                                                                                                                                                                                       |
| `handy-keys` shortcuts              | **Keep**                  | Works on every platform. Add the meeting hotkeys (start, mark, ask).                                                                                                                                                                                                       |
| Paste transactions                  | **Keep, extend**          | Add the "Me" placeholder expansion (13) and rich paste later.                                                                                                                                                                                                              |
| Model catalog and downloads         | **Keep**                  | Add summary-model entries (Ollama tags, Apple Intelligence) beside the speech models.                                                                                                                                                                                      |
| `handy_recorder` (one microphone)   | **Replace, phase 1**      | Meetings need several sources at once (microphone and system tap, later a phone), crash-safe segment files and a shared clock. Becomes the **Kalima Capture Service**. Dictation moves onto it once meetings prove it. The system-audio test (phase 0) is its first piece. |
| `llm_client` (55 s, OpenAI-style)   | **Replace, phase 1**      | It times out on summaries, and the OpenAI-style route caps Ollama's context silently. Becomes the **Kalima Intelligence layer**: native Ollama `/api/chat` with `num_ctx`, LM Studio, Apple Intelligence, a job queue, map then reduce, citation checks.                   |
| History store                       | **Replace, phase 1 to 5** | Dictations, meetings, sessions and notes become one **Library** in SQLite (WAL, FTS5), with audio as Opus files beside it. History rows migrate once.                                                                                                                      |
| `settings.rs` (one 1,400-line file) | **Split, gradually**      | Preferences stay in JSON, grouped by area (capture, styles, personal info, meetings). Data moves to the Library. Every split lands with a migration test.                                                                                                                  |
| Crate and binary names              | **Rename when touched**   | Anything Kalima rewrites gets a Kalima name. This is how it becomes its own product, step by step, without a risky big-bang fork.                                                                                                                                          |

**Not doing:** rewriting the speech engine, or changing the UI framework. Tauri and React are not what limits quality. Motion and design are, and spec 11 fixes those inside the current stack.

## 2. The system Kalima grows into

```text
            ┌───────────────── Surfaces ─────────────────┐
            │ Pill · Main window · Meeting window · Tray  │
            │ CLI · MCP · Deep links · Shortcuts · Raycast│
            └───────────────────────┬────────────────────┘
                                    │ commands and events (Specta-typed)
┌──────────────┐  ┌─────────────────┴───────────────┐  ┌──────────────────┐
│ Capture      │→ │ Session engine                  │→ │ Library          │
│ mic, system  │  │ dictation · meeting · session   │  │ SQLite + FTS5    │
│ tap, file,   │  │ VAD → ASR → segments (You/Them) │  │ Opus audio files │
│ phone (later)│  │ markers · live title · clock    │  │ Markdown export  │
└──────────────┘  └─────────────────┬───────────────┘  └──────────────────┘
                                    │
                  ┌─────────────────┴───────────────┐
                  │ Intelligence                     │
                  │ styles · Me placeholders ·       │
                  │ progressive summaries · Ask ·    │
                  │ citation verifier · recipes      │
                  └──────────────────────────────────┘
```

- **One session engine for every mode.** A dictation is a short session that pastes when it ends. A meeting is a long one with two channels. An open-mic session is a long one with silence guards. Markers, live titles, the clock and crash recovery are written once.
- **Events, not polling.** Capture, segments, summary chunks and markers are typed events. The UI, the local event stream and MCP all subscribe to the same ones (04 idea 3).
- **Privacy is part of the architecture.** Every request that leaves the Mac goes through one gate, which logs it as a privacy receipt. Values from personal info never pass the gate (13).

## 3. How quality is held (the "better than Wispr" bar, as checks)

| Area        | Budget or check                                                                                                                                                                                                                         |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Memory      | Idle under 250 MB for the whole process tree (about 200 today). Steady under 600 MB through a 3-hour meeting. Measured with `ws-measure` on the M1 Pro before every release.                                                            |
| Speed       | Dictation: release to paste p50 under 600 ms with Parakeet on M1. Meeting: first summary card visible within 1 s of stop (progressive summary). One-hour summary done under 90 s on a local 8B model.                                   |
| Accuracy    | Eval corpora: Styles (re-keyed per 08), Arabic and English code-switching, Me intent ("I updated my LinkedIn" must not insert), and meeting summaries scored for citation precision (every quote matches the transcript word for word). |
| Motion      | The duration ratchet test, plus spec 11's tokens only (no stray values). Harness screenshots at fixed milliseconds for the pill and stop-to-summary choreographies.                                                                     |
| Design      | Spec 11 checklist per screen: no truncation, RTL mirror, dark mode, keyboard focus, reduced motion, British English, no em dashes.                                                                                                      |
| Reliability | Crash-safe capture (kill the app mid-meeting, then recover), migration tests for every settings split, and the existing `cargo test` and checks in AGENTS.md.                                                                           |

## 4. Every request so far, and where it is built

| Request (owner's words, condensed)                            | Where                                                                                       | Status (21 Dec)                                    |
| ------------------------------------------------------------- | ------------------------------------------------------------------------------------------- | -------------------------------------------------- |
| Meeting transcripts and recording                             | Capture Service + Session engine, phase 1                                                   | Phase 0 system-audio test **building**             |
| Leave the mic open, then a summary with cards, notes, timings | Session mode with progressive summaries, chapters and markers, phase 3                      | Designed (03, 05, 11)                              |
| Meeting minutes                                               | Recipes: Minutes, formal Arabic minutes (محضر اجتماع), phase 3; Meetings tab in Styles (08) | Designed                                           |
| Integrations                                                  | Connect page, MCP v2, deep links, Send to, imports, event stream, phase 4                   | Designed (04)                                      |
| Wispr Flow's other features                                   | Notes, Library, Insights, auto-learn, Ask, transforms, phase 5                              | Designed (01, 04)                                  |
| Styles: best case and consistent                              | Shared rule block and the new naming, phase 5. Decision-free fixes now                      | Tab-label fix **building** (helper)                |
| As polished as Wispr, then better                             | Spec 11 everywhere; the checks in section 3                                                 | Motion v2 and colour cleanup **building** (helper) |
| Fonts, design language, animation, motion                     | Spec 11: Kalima Serif, speaker colours, motion v2 tokens and choreographies                 | Tokens **building** (helper); serif in phase 2     |
| Personal info ("my LinkedIn") with switches                   | Me, phase 0.5                                                                               | **Building** next                                  |
| Onboarding, setup, experience and flow                        | Helper pass on onboarding now; Set up meetings checklist (like Wispr's) in phase 2          | **Building** (helper)                              |
| Mobile, planned later                                         | Phase 6, starting with two engine spikes (09)                                               | Researched                                         |
| Our own thing, not only a Handy fork                          | Section 1 of this file: replace capture, intelligence and storage as the features need them | Planned; capture is first                          |
