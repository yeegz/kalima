# Kalima: gap analysis and roadmap (21 Dec 2026)

The decision document for this study. It pulls together files 01 to 11 in this folder. Every claim about a competitor is sourced in those files; this file only cites them by number.

**The bar:** match Wispr Flow's polish everywhere, then beat it where Kalima can win outright.

---

## 1. Where the market moved since 8 December

1. **Dictation and meeting notes merged.** Wispr launched Notetaker on 5 Aug 2026 (now on Mac, Windows, iPhone and Linux). Superwhisper, Aqua, Spokenly and MacWhisper added bot-free meetings. Granola and Fireflies went the other way and added dictation. A dictation app without meetings now looks unfinished. (01, 02)
2. **Kalima's old headline advantages are eroding.** Wispr and Superwhisper now run on Linux. macOS 27, Windows Copilot+ PCs and Gboard on Pixel (with Arabic) do basic clean-up for free. Five competitors now ship a CLI. (04)
3. **MCP is table stakes for anything that stores notes.** Wispr, Granola, Aqua, Monologue and Willow all ship one; Spokenly lets agents ask the user questions by voice. (01, 02, 04)
4. **Trust is the open wound.** Wispr reads on-screen text and sends it to the cloud by default, and that is its top complaint. Limitless was absorbed by Meta and Rewind shut down, so users lost their data. Otter, Granola, Fireflies and Fathom all face recording or biometric lawsuits. (01, 02, 03)
5. **Switching tools are now a weapon.** Wispr, Superwhisper and Willow import from Granola, Otter and each other. (01, 04)

## 2. Where Kalima can win outright

| Kalima lane                                  | Why nobody else can follow easily                                                                                                                                                                             |
| -------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Meetings that never leave the Mac**        | Wispr, Granola and Otter transcribe and summarise in the cloud with no opt-out. Kalima already has local ASR, local LLMs and system-audio capture code in its dependency tree (05).                           |
| **Files you own**                            | Plain Markdown and Opus audio in a folder you choose. A direct answer to the Limitless and Rewind data loss (03).                                                                                             |
| **Arabic and code-switching, done properly** | No studied product handles Arabic and English mixed in one meeting well; local tools hallucinate English on Arabic (02). Formal Arabic minutes (محضر اجتماع) and dialect-aware output are unclaimed (02, 04). |
| **Provable privacy**                         | Show exactly what was read and where it went, per dictation and per meeting. Nobody shows it; everybody claims it (feature-matrix §4, 04 idea 6).                                                             |
| **Agent-native and local**                   | A two-way local MCP (agents read meetings; agents ask you by voice), deep links, a local event stream. No server, no token (04).                                                                              |
| **Lightweight**                              | Kalima idles at about 203 MB for the whole process tree. Wispr reportedly idles near 800 MB (Electron) and used nearly 1 GB recording a meeting (01).                                                         |
| **Transcribes existing files**               | Wispr cannot transcribe uploaded audio or video on any plan. Kalima already can (01).                                                                                                                         |

## 3. Gap analysis by area

Status: ✅ Kalima has it, ◐ partial, ✗ missing. "Best in class" names who does it best today.

### 3.1 Capture and meetings

| Capability                                  | Kalima | Best in class           | Kalima plan (local-first)                                                                              |
| ------------------------------------------- | ------ | ----------------------- | ------------------------------------------------------------------------------------------------------ |
| Mic + system audio, bot-free                | ✗      | Wispr, Granola, anarlog | Two channels: mic (existing recorder) + Core Audio tap / WASAPI loopback, already in `handy-cpal` (05) |
| You / Them labels                           | ✗      | Wispr, Granola          | Free from the two channels; no voiceprints stored (03, 05)                                             |
| Named speakers                              | ✗      | Wispr (calendar match)  | Sortformer 4spk locally on "Them"; names from local Calendar; rename once applies everywhere           |
| Live transcript                             | ✗      | Wispr, Granola          | VAD-chunked near-live transcript into a narrow notes panel                                             |
| My notes that steer the summary             | ✗      | Granola, Wispr          | "My notes" tab; your text stays ink, AI additions in grey                                              |
| What did I miss? (mid-call recap)           | ✗      | Wispr                   | Rolling local summary of the last N minutes                                                            |
| Markers / highlights                        | ✗      | Plaud                   | A "mark this" hotkey; marked moments become priority cues in the summary (03)                          |
| Meeting detection                           | ✗      | anarlog, Wispr          | Mic held by a call app for 15 s → card with Record / Not now; Kalima on others' ignore lists (02)      |
| Calendar awareness and pre-meeting brief    | ✗      | Granola, Wispr          | EventKit or ICS URL; a brief from your past local meetings with those people                           |
| Long open-mic session (lecture, brainstorm) | ✗      | Omi, Plaud              | Bounded "Session" mode first; Off / Only meetings / Always on later (03)                               |
| Crash-safe long recording                   | ✗      | Meetily, Screenpipe     | Append-only PCM segments, manifest, compact to Opus (≈22 MB/h) after (05)                              |
| Consent notice                              | ✗      | Granola (optional)      | **On by default**, bilingual line, plus hide Kalima windows from screen share (02)                     |

### 3.2 Summaries and memory

| Capability                             | Kalima | Best in class                       | Kalima plan                                                                                                             |
| -------------------------------------- | ------ | ----------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| Structured summary                     | ✗      | Wispr, Granola, Superwhisper        | Overview · Decisions · Action items (owner, due, checkbox) · Open questions · Chapters · Quotes; empty sections omitted |
| Every claim cites the transcript       | ✗      | Meetily, Granola (quote popover)    | Model cites segment IDs only; Rust checks quotes verbatim and drops uncited cards (05)                                  |
| Progressive summary during the meeting | ✗      | nobody (Wispr drafts after)         | Summarise each 15 to 20 minute window as it closes; stop only finishes the last chunk (03)                              |
| Ask across meetings with citations     | ✗      | Wispr Ask, Granola Chat             | SQLite FTS5 + local model; answers cite moments                                                                         |
| Templates / recipes                    | ✗      | Granola, anarlog (17 MIT templates) | Local recipes: Minutes, Follow-up email, Action list, Translate, Arabic minutes                                         |
| Coaching across meetings               | ✗      | Wispr ("31 meetings")               | Local filler and pace insights with an evidence count; no emotion scoring (EU AI Act) (02)                              |
| Commitments ledger                     | ✗      | nobody                              | Promises you made this week, from your own dictations and meetings (04 idea 9)                                          |

### 3.3 Dictation and editing

| Capability                                                     | Kalima             | Best in class                    | Kalima plan                                                                                |
| -------------------------------------------------------------- | ------------------ | -------------------------------- | ------------------------------------------------------------------------------------------ |
| Context styles per app and site                                | ✅                 | Wispr                            | Keep; consistency pass from the Styles audit (08)                                          |
| Voice edit of a selection                                      | ✅                 | Wispr Command Mode, Aqua         | Keep; add "Ask Kalima" for questions with no selection (04 #7)                             |
| Transforms with their own shortcuts                            | ◐                  | Wispr Transforms                 | Custom prompts per shortcut with writing samples                                           |
| Auto-learn from edits                                          | ◐ (manual)         | Willow, VoiceInk                 | Watch the field after paste, ask first (04 #6)                                             |
| Offline spoken commands                                        | ✗                  | Aqua, Superwhisper               | "send it", "new line", "scratch that" by rules before any LLM                              |
| Re-run history with another style                              | ✗                  | Spokenly, Superwhisper           | One action on the history row (04 #20)                                                     |
| Voice plus pointing                                            | ✗                  | Aqua Pen, Superwhisper Draw      | Region capture pasted with the text (04 #8)                                                |
| Arabic script choice and dialects                              | ✗                  | nobody                           | Arabic script, Arabizi, MSA / Egyptian / Gulf / Levantine (04 #21, idea 7)                 |
| Safety net                                                     | ◐                  | Willow, Superwhisper             | Silent-mic warning, keep cancelled takes, insertion panel (04 #10)                         |
| Personal info ("my LinkedIn" → link), per-item and main switch | ◐ (plain snippets) | Wispr Snippets, Willow About You | Typed "Me" profile; inserts only when you are giving it; values never reach the model (13) |

### 3.4 Library, notes and insights

| Capability                  | Kalima        | Best in class               | Kalima plan                                                         |
| --------------------------- | ------------- | --------------------------- | ------------------------------------------------------------------- |
| History with audio replay   | ✅            | Wispr (14 days)             | Keep                                                                |
| Star, tags, folders, export | ✗             | Wispr folders               | Library view across dictations, notes and meetings                  |
| Notes / scratchpad          | ✗             | Wispr Scratchpad, Monologue | Markdown files in a folder you choose, quick-capture hotkey (04 #4) |
| Insights page               | ◐ (week line) | Wispr Insights              | Streak, top apps, most active time, filler coaching, Your Voice     |
| Recap and share card        | ✗             | Aqua Wrapped, Willow        | Local PNG, never uploaded (04 #13)                                  |

### 3.5 Integrations

| Capability               | Kalima                   | Best in class                             | Kalima plan                                                                                                          |
| ------------------------ | ------------------------ | ----------------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| MCP                      | ◐ dictation only, hidden | Wispr (16 tools), Spokenly                | Meetings, notes, search tools; `ask_user` by voice; one-click Claude Code / Cursor setup; a Connect page in Settings |
| Deep links and Shortcuts | ✗                        | Superwhisper, MacWhisper                  | `kalima://` + App Intents (04 #1)                                                                                    |
| Destinations ("Send to") | ✗                        | MacWhisper (Notion), Monologue (webhooks) | Markdown folder, Obsidian, Apple Notes (Shortcut), Notion (your token), local webhook                                |
| Import from competitors  | ✗                        | Superwhisper, Willow                      | Wispr, Granola, Otter, Superwhisper, Aqua exports (04 #5)                                                            |
| Local event stream       | ✗                        | nobody                                    | Socket or named pipe with a documented schema (04 idea 3)                                                            |
| Coding-agent voice loop  | ✗                        | Superwhisper plugins                      | Hooks that open the pill when Claude Code or Codex stops (04 #3)                                                     |

### 3.6 Platforms

| Capability             | Kalima           | Best in class     | Plan                              |
| ---------------------- | ---------------- | ----------------- | --------------------------------- |
| macOS, Windows         | ✅               | all               | Keep                              |
| Linux                  | ✅ (incl. ARM64) | Wispr x86-64 only | Keep; say ARM64                   |
| Mobile                 | ✗                | Wispr, Spokenly   | Planned later; research in 09     |
| Phone as a desktop mic | ✗                | Spokenly only     | Strong first mobile step (04 #22) |

### 3.7 Design, type and motion

See 06 (frame study), 10 (type and colour measured) and 11 (design language and motion spec). The short version: both leaders pair a serif for titles and documents with a sans for controls, keep colour for meaning only (speakers, one CTA, the AI-writing reveal), and carry each interaction in one object that changes shape (pill → bar → panel). Kalima's pill already matches their interaction speed; meetings need the slower reading-pace layer and a document typeface that also works in Arabic.

**Decisions from 11:**

- **Type.** Add "Kalima Serif" for records only: Newsreader for Latin and Markazi Text for Arabic. Both are OFL, about 132 KB together, split by `unicode-range` so mixed titles need no markup, and used at 18 px or larger.
- **Three faces, three jobs.** SF is for operating the app, Alexandria is Kalima speaking, Kalima Serif is your records. One unified type scale, with Arabic sizes and line heights, and `:lang(ar)` rules that never track Arabic.
- **Colour means "who".** Six speaker hues (cyan, rose, olive, indigo, orchid and plum), each 4.9:1 or better on every surface in both themes and tested for colour blindness. "You" is always ink. Everything else stays monochrome. First remove the drift: the blue AI pill, the teal chip and the hard-coded greens.
- **Signatures.**
  - The pill stays one object through every meeting state.
  - Markers are the logo's diamond nuqta.
  - Each session row carries a mini speaker timeline as its fingerprint.
- **Motion v2.** About 14 named tokens grounded in Wispr's three speeds replace about 30 ad hoc values.
  - The progressive summary means stop shows cards that are already written: no dead screen, where Wispr shows a 3.4 s sparkle.
  - "What did I miss?" is one continuous morph that can change course mid-way, faster than Wispr's four steps.
  - Reduced motion reacts live.
- **Hygiene found on the way:**
  - 10 em dashes in the English UI strings
  - no `:lang(ar)` rule anywhere
  - layout-property animations to remove
  - a `linear()` fallback needed for macOS before Safari 17.2

### 3.8 Styles

See 08 (Styles consistency audit, run on the real Styles page in light, dark and Arabic). The main problems:

- Naming is inconsistent. "Formal" is three different styles, and labels mix four grammars.
- Five previews break their own style's rules.
- Arabic previews and History labels are still in English.
- The legacy "Tidy up" pill row runs an old prompt.
- Fillers are defined three ways, and no style has a rule for numbers or dates.
- The eval mostly tests a style that is nobody's default.

The proposal is one shared rule block with per-style differences on top, and the same three-part pattern per tab:

- Chats: Formal · Casual · Very casual
- Email: Formal · Casual · Short
- AI and Notes: Bulleted · Clean · Exact
- Meetings: Minutes · Summary · Action items

"As said" becomes one row in every tab, and every label fits on one line. The work is a 12-step change list, and five owner decisions are listed in 08.

---

## 4. Phased roadmap

Effort: S days, M 1 to 3 weeks, L a month or more. Each phase ships on its own and is verified on hardware before the next.

| Phase | Name                        | Scope                                                                                                                                                                                                                                                                                                                                                                              | Effort           | Proof it works                                                                                                         |
| ----- | --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- | ---------------------------------------------------------------------------------------------------------------------- |
| 0     | Spike                       | Debug "Test system audio" button in the signed app: 60 s of mic + tap to two WAVs; check the permission prompt, AirPods, output switching, chime leak, and the `mute_while_recording` trap (05)                                                                                                                                                                                    | S                | Two clean WAVs on M1 Pro; prompt wording recorded                                                                      |
| 0.5   | Me (personal info)          | Typed profile, per-item switches, a main switch, intent-aware insertion, keychain for sensitive items, Undo toast (13)                                                                                                                                                                                                                                                             | S to M           | "I updated my LinkedIn" inserts nothing; "here's my LinkedIn" inserts the link; values absent from every model request |
| 1     | Meetings MVP                | Manual start and stop, two channels, near-live transcript, You / Them, summary cards with verified citations, click to replay, Markdown export, search, crash recovery, consent line on by default                                                                                                                                                                                 | L (4 to 5 weeks) | A real 45-minute call recorded, summarised offline, every card's citation checked by hand                              |
| 2     | Polish to beat Wispr        | Recording pill states, stop-to-summary with no dead screen, My notes, What did I miss?, markers, live title, design language v2 (serif + speaker colours), motion v2 (11)                                                                                                                                                                                                          | M                | Side-by-side screen recording with Wispr; timings within the 11 spec; RTL and reduce-motion pass                       |
| 3     | Long sessions and memory    | Bounded Session mode, progressive summaries, chapters, Sortformer speaker split, Opus compaction, Ask across meetings, recipes, Arabic minutes                                                                                                                                                                                                                                     | L                | A 3-hour lecture recorded with steady RAM; Arabic/English meeting summary reviewed by a native speaker                 |
| 4     | Integrations                | Connect page, MCP v2 (meetings, notes, ask_user), deep links + Shortcuts, Send to (Markdown, Obsidian, Notes, Notion, webhook), imports, meeting detection, calendar brief                                                                                                                                                                                                         | M to L           | Claude Code reads a meeting over MCP; Shortcut starts a session; Granola export imports cleanly                        |
| 5     | Library, notes and insights | Library (star, tags, folders, export), Notes with quick capture, Insights and coaching, recap card, auto-learn, re-run history, Styles consistency fixes (08)                                                                                                                                                                                                                      | M                | Week-long dogfood; no truncated copy; Styles eval corpus green                                                         |
| 6     | Mobile (plan later)         | Spike 1: build transcribe-cpp for iOS and Android and run Cohere nano (about 528 MB, 9.34% Arabic WER) on a phone. Spike 2: print `DictationTranscriber` locales on a real iPhone. Then phone as a LAN mic (Bonjour, QR pairing, no server), then the app: iOS keyboard that hands off to the app for local models, Action Button with a Live Activity, Android bubble or IME (09) | L to XL          | Decided after phases 1 to 3 land; 12 open decisions in 09                                                              |

### Things to fix whatever the order

- `mute_while_recording` defaults to on and would silence the call during a meeting (05).
- `llm_client.rs` has a 55 s timeout, too short for summaries; Ollama's `/v1` ignores `num_ctx`, so long summaries silently get a 4k context (03, 05).
- Core Audio taps need macOS 14.2+ (14.4 for the `handy-cpal` path); Kalima's README says 10.15+. Meeting mode needs its own minimum and a clear message on older systems (02, 05).
- Ask anarlog, Granola and others to add Kalima to their dictation-app ignore lists, or Kalima dictation will look like a meeting to them (02).

## 5. Decisions only the owner can make

1. **Meetings MVP first, or quick integration wins first?** Phase 1 is the biggest user-visible gap; the integration plumbing (deep links, MCP v2, Markdown notes) is smaller and compounds. Recommendation: Phase 0 spike now, then Phase 1, with deep links slipped in alongside.
2. **Minimum macOS for meetings:** 14.4 (reuse `handy-cpal`) or 14.2 (custom tap from day one)?
3. **Default summariser:** a local Ollama or LM Studio model (needs a download, best quality), or Apple Intelligence (built in, 4k window, so smaller chunks)?
4. **Document typeface:** adopt Kalima Serif (Newsreader + Markazi Text, about 132 KB) for meeting and note titles only, per 11. Also from 11: whether to raise the macOS floor instead of adding a `linear()` fallback.
5. **Mobile:** when to start planning it in detail, and whether "phone as a desktop mic" is the first step.
