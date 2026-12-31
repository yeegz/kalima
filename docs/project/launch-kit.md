# Kalima — Launch & Community Distribution Kit

> **Status:** Drafts prepared for user review. **Nothing has been published externally.**
> **Policy:** Zero fabricated metrics, zero fake testimonials, zero unsupported superlatives. Every number cited below is hardware-measured on Apple M1 Pro or verified directly from the repository.

---

## 1. Distribution & Package Status Ledger

| Channel / Integration                                                                        | Status                                                     | Location / Next Action                                                                                                                                                                        |
| :------------------------------------------------------------------------------------------- | :--------------------------------------------------------- | :-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **GitHub Releases (macOS Apple Silicon + Intel, Windows x64 + ARM64, Linux x86_64 + ARM64)** | **Live & Public**                                          | `https://github.com/yeegz/kalima/releases` (macOS Developer ID signed + Apple Notarized; Linux AppImage/deb/rpm; signed `latest.json` auto-updater)                                           |
| **GitHub Repository Metadata (Description + 20 Topics)**                                     | **Live & Public**                                          | Configured on `yeegz/kalima`                                                                                                                                                                  |
| **Homebrew Cask**                                                                            | **Implemented (SHA-256 for `v0.1.6`), Submission Pending** | `packaging/homebrew/Casks/kalima.rb` — run `bun scripts/update-package-manifests.ts <version>` first, then ready to open tap `yeegz/homebrew-kalima` or submit PR to `homebrew/homebrew-cask` |
| **WinGet Manifests (1.6)**                                                                   | **Implemented (SHA-256 for `v0.1.6`), Submission Pending** | `packaging/winget/` — run the same script first, then ready to submit PR to `microsoft/winget-pkgs`                                                                                           |
| **Raycast Extension (6 commands)**                                                           | **Implemented & Typechecked, Store Submission Pending**    | `integrations/raycast/` — verified with `tsc --noEmit`; ready to test with `ray develop` and submit PR to `raycast/extensions`                                                                |
| **Hardened Local MCP Server (Claude Code / Cursor / Windsurf)**                              | **Implemented & Tested (6/6 Security Tests)**              | `integrations/mcp/kalima-mcp.ts` — zero-dep stdio JSON-RPC 2.0 server, default-deny opt-in scopes                                                                                             |

---

### What 0.4.0 adds: facts to use

Only what's here may be said about 0.4.0. Numbers come from [docs/benchmarks/0.4.0.md](../benchmarks/0.4.0.md) and nowhere else.

- **A script by the camera.** Shown at the top of the screen, at the notch on Macs that have one, or floating anywhere. It listens on the computer and moves with the voice, word by word. It waits when you go off script and finds you again when you skip.
- **Or a steady pace**, 60 to 260 words a minute, with no microphone.
- **Import** of text, Word, PowerPoint (speaker notes) and PDF, tidied into parts.
- **The phone as a remote:** a page in the phone's browser, on the same Wi‑Fi, opened with a code. Pause, go on, a sentence back or on, from the top, time left. Nothing to install, and the words of the script never go to the phone. It is not a phone app: say "in your phone's browser".
- **A countdown** of three seconds before the words move, optional.
- **Views and look:** lines, one sentence, one word; size, width, font, colours, glow, underline, presets, time left, and mirrored text for teleprompter glass.
- **Out of recordings by default:** Kalima's window, the dictation bar and the script, through macOS and Windows. Not possible on Linux. Tested on macOS 27 with Apple's own capture.
- **Suggested answers**, from notes the person wrote, written on the computer by Apple Intelligence (Apple silicon, macOS 26 or later) or by a model in Ollama or LM Studio. The last two were tested only against a stand-in server. They stay visible to others in a shared screen. Still being improved.
- **Names on every icon**, in all 29 languages.

**Always say, wherever suggested answers come up:** they stay visible to others in a screen share, and the window says so.

**Never say:** that Kalima can't be detected, or that it helps with cheating or proctored tests. No accuracy or speed for suggested answers.

**Not tried, and to be said when asked:** a real Zoom, Meet or Teams call, hiding on macOS before 27, a real Windows or Linux computer, and a person reading a long speech.

---

## 2. Hacker News (`Show HN`)

- **Title (<= 80 chars):**
  `Show HN: Kalima – Free, open-source, offline AI dictation (macOS/Win/Linux)`
- **URL:** `https://github.com/yeegz/kalima`
- **First Comment (Maker Note):**
  > Hi HN! I built **Kalima** (كلمة — "word" in Arabic), an MIT-licensed local speech-to-text and contextual rewriting app for macOS, Windows, and Linux, forked from CJ Pais's Handy.
  >
  > Why I built it: I wanted Wispr Flow-style contextual writing (formatting for email, chat, notes, and coding prompts in Claude Code / Cursor) without mandatory cloud processing, a $12–$15/mo subscription, or broken Arabic/English code-switching.
  >
  > A few engineering details under the hood:
  >
  > - **Local speech models:** Runs Whisper, NVIDIA Parakeet, Cohere Transcribe, and Moonshine locally via `transcribe.cpp` + Silero VAD in an isolated `--transcribe-worker` process that unloads on idle (measured via macOS `footprint` on Apple M1 Pro: 47 MB main process / ~203 MB complete idle UI tree including WebKit helpers at 0.0% CPU; 497 MB total when Cohere Q8 is warm in Metal).
  > - **Hardened AI rewriting & backend-driven status:** Strict `<transcript>` isolation, 20 s native Apple Intelligence timeout + cancellation, concurrency semaphore, validation guards (leak detection, assistant-reply rejection, negation/number/URL/math-answer preservation), and a live pill + History indicator showing whether text was actually enhanced, kept verbatim, or fell back to the original transcript.
  > - **Native Voice Editing (`⌃⌥E` / `Ctrl+Alt+E`):** Strictly separated from ordinary dictation, with destination verification and instant undo.
  > - **Arabic & mixed-language first-class:** Full RTL Arabic UI across 29 locales, Arabic spelling-variant folding (`أ/إ/آ→ا`, `ة→ه`, `ى→ي`) in the dictionary/snippets, and curated Arabic-strong models.
  > - **Script reader (new in 0.4.0):** a teleprompter beside the camera that follows your voice on-device, or runs at a steady pace. It stays out of screen recordings by default on macOS and Windows (tested on a Mac with Apple's own capture, not in a real call). Suggested answers from your own notes, written on your computer by Apple Intelligence or a model you run in Ollama or LM Studio, stay visible to others in a screen share, and the window says so.
  > - **Developer tooling:** Headless JSON CLI (`--status`, `--history`, `--dictionary`, `--discover-local-llm`, stdin-based `--transform-stdin`), a hardened opt-in local stdio MCP server for Claude Code / Cursor (history/dictionary/mic disabled by default), and a 6-command Raycast extension.
  >
  > Honest gaps today: no mobile companion app, upstream Homebrew/WinGet/Raycast registry submissions are still pending, and physical Windows & Linux desktop interactive QA is ongoing alongside our CI builds and container tests. Would love feedback from anyone trying local dictation or multilingual dev workflows!

---

## 3. Reddit Communities

### `r/macapps` & `r/opensource`

- **Title:** `Kalima — Free, open-source (MIT), 100% offline AI dictation for macOS, Windows & Linux (Apple Intelligence + Whisper/Parakeet + Arabic/English + MCP/Raycast)`
- **Body highlights:** Lead with the notarized DMG, offline privacy, zero subscription, honest M1 Pro process-tree `footprint` (`47 MB` main / `~203 MB` complete idle UI tree at `0.0%` CPU), GIF demo, and evidence-backed comparison against Wispr Flow / Handy / Spokenly. Follow subreddit flair/self-promotion rules (`Developer` / `Open Source` flair).

### `r/LocalLLaMA`, `r/ClaudeAI`, `r/cursor`

- **Angle:** Voice-to-prompt workflow for Claude Code & Cursor — dedicated `Clear prompt` writing style that preserves file paths, CLI flags, SQL, and code identifiers, read-only local Ollama/LM Studio discovery (`--discover-local-llm`), plus the hardened opt-in local MCP server (`claude mcp add kalima -- bun .../kalima-mcp.ts`) and secure stdin `--transform-stdin` CLI.

---

## 4. Product Hunt

- **Name:** `Kalima`
- **Tagline (<= 60 chars):** `Offline, open-source AI dictation for macOS, Win & Linux`
- **Topics:** Productivity, Open Source, Developer Tools, Artificial Intelligence, Mac
- **Maker Comment:** Share the origin story (eliminating the compromise between paid cloud dictation and barebones local tools, plus first-class Arabic & mixed-language support) and link directly to the notarized releases and open-source comparison matrix.

---

## 5. Arabic Tech Communities (X / LinkedIn / Arabic Dev Discords & Newsletters)

> **كلمة (Kalima) — صوتك. كلماتك. قواعدك.**
>
> تطبيق إملاء صوتي ذكي، مجاني ومفتوح المصدر (MIT) لأنظمة macOS و Windows و Linux:
>
> - يعمل محليًا بالكامل بدون إنترنت وبدون اشتراك شهري.
> - دعم أصيل للغة العربية والخلط بين العربي والإنجليزي (مثل مصطلحات البرمجة و Claude Code و Cursor).
> - إعادة صياغة ذكية حسب التطبيق (إيميل، رسائل، ملاحظات، أو برومبت برمجي) عبر Apple Intelligence أو Ollama محليًا.
> - واجهة سطر أوامر CLI وخادم MCP وإضافة Raycast.
>
> التحميل والكود المصدري: https://github.com/yeegz/kalima

---

## 6. Open-Source Directories (Submission Checklist)

- [ ] `AlternativeTo` (list as open-source alternative to Wispr Flow, Spokenly, Superwhisper, Aqua Voice)
- [ ] `awesome-mac` / `awesome-tauri` / `awesome-whisper` / `awesome-mcp-servers` (submit concise PRs following each repo's contribution guidelines)
- [ ] `homebrew/homebrew-cask` & `microsoft/winget-pkgs` (using the verified manifests in `packaging/`)
- [ ] `raycast/extensions` (using `integrations/raycast/`)
