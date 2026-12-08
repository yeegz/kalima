# Kalima — Launch & Community Distribution Kit

> **Status:** Drafts prepared for user review. **Nothing has been published externally.**
> **Policy:** Zero fabricated metrics, zero fake testimonials, zero unsupported superlatives. Every number cited below is hardware-measured on Apple M1 Pro or verified directly from the repository.

---

## 1. Distribution & Package Status Ledger

| Channel / Integration                                                  | Status                                                 | Location / Next Action                                                                                                      |
| :--------------------------------------------------------------------- | :----------------------------------------------------- | :-------------------------------------------------------------------------------------------------------------------------- |
| **GitHub Releases (macOS Apple Silicon + Intel, Windows x64 + ARM64)** | **Live & Public**                                      | `https://github.com/yeegz/kalima/releases` (macOS Developer ID signed + Apple Notarized; signed `latest.json` auto-updater) |
| **GitHub Repository Metadata (Description + 20 Topics)**               | **Live & Public**                                      | Configured on `yeegz/kalima`                                                                                                |
| **Homebrew Cask**                                                      | **Implemented (Verified SHA-256), Submission Pending** | `packaging/homebrew/Casks/kalima.rb` — ready to open tap `yeegz/homebrew-kalima` or submit PR to `homebrew/homebrew-cask`   |
| **WinGet Manifests (1.6)**                                             | **Implemented (Verified SHA-256), Submission Pending** | `packaging/winget/` — ready to submit PR to `microsoft/winget-pkgs`                                                         |
| **Raycast Extension (6 commands)**                                     | **Implemented Locally, Store Submission Pending**      | `integrations/raycast/` — ready to test with `ray develop` and submit PR to `raycast/extensions`                            |
| **Local MCP Server (Claude Code / Cursor / Windsurf)**                 | **Implemented & Live-Verified**                        | `integrations/mcp/kalima-mcp.ts` — zero-dep stdio JSON-RPC 2.0 server                                                       |

---

## 2. Hacker News (`Show HN`)

- **Title (<= 80 chars):**
  `Show HN: Kalima – Free, open-source, offline AI dictation for macOS and Windows`
- **URL:** `https://github.com/yeegz/kalima`
- **First Comment (Maker Note):**
  > Hi HN! I built **Kalima** (كلمة — "word" in Arabic), an MIT-licensed local speech-to-text and contextual rewriting app for macOS and Windows, forked from CJ Pais's Handy.
  >
  > Why I built it: I wanted Wispr Flow-style contextual writing (formatting for email, chat, notes, and coding prompts in Claude Code / Cursor) without mandatory cloud processing, a $12–$15/mo subscription, or broken Arabic/English code-switching.
  >
  > A few engineering details under the hood:
  >
  > - **Local speech models:** Runs Whisper, NVIDIA Parakeet, Cohere Transcribe, and Moonshine locally via `transcribe.cpp` + Silero VAD in an isolated `--transcribe-worker` process that unloads on idle (measured 65–77 MB RSS idle on an M1 Pro).
  > - **Hardened Apple Intelligence rewriting:** Uses strict `<transcript>` isolation, 20 s native timeout + cancellation, concurrency semaphore, and validation guards (leak detection, assistant-reply rejection, negation/number/URL preservation) with clean fallback to raw text.
  > - **Arabic & mixed-language first-class:** Full RTL Arabic UI across 29 locales, Arabic spelling-variant folding (`أ/إ/آ→ا`, `ة→ه`, `ى→ي`) in the dictionary/snippets, and curated Arabic-strong models.
  > - **Developer tooling:** Headless JSON CLI (`--status`, `--history`, `--dictionary`, `--transform-selection`), a zero-dependency local stdio MCP server for Claude Code / Cursor, and a 6-command Raycast extension.
  >
  > Honest gaps today: no Linux releases yet (upstream Handy is great for Linux) and no mobile companion app yet. Would love feedback from anyone trying local dictation or multilingual dev workflows!

---

## 3. Reddit Communities

### `r/macapps` & `r/opensource`

- **Title:** `Kalima — Free, open-source (MIT), 100% offline AI dictation for macOS & Windows (Apple Intelligence + Whisper/Parakeet + Arabic/English + MCP/Raycast)`
- **Body highlights:** Lead with the notarized DMG, offline privacy, zero subscription, M1 Pro idle RAM (`65–77 MB RSS`), GIF demo, and honest comparison against Wispr Flow / Handy / Spokenly. Follow subreddit flair/self-promotion rules (`Developer` / `Open Source` flair).

### `r/LocalLLaMA`, `r/ClaudeAI`, `r/cursor`

- **Angle:** Voice-to-prompt workflow for Claude Code & Cursor — dedicated `AI Prompt` writing style that preserves file paths, CLI flags, SQL, and code identifiers, plus the zero-dep local MCP server (`claude mcp add kalima -- bun .../kalima-mcp.ts`) and `--transform-selection` CLI.

---

## 4. Product Hunt

- **Name:** `Kalima`
- **Tagline (<= 60 chars):** `Offline, open-source AI dictation for macOS & Windows`
- **Topics:** Productivity, Open Source, Developer Tools, Artificial Intelligence, Mac
- **Maker Comment:** Share the origin story (eliminating the compromise between paid cloud dictation and barebones local tools, plus first-class Arabic & mixed-language support) and link directly to the notarized releases and open-source comparison matrix.

---

## 5. Arabic Tech Communities (X / LinkedIn / Arabic Dev Discords & Newsletters)

> **كلمة (Kalima) — صوتك. كلماتك. قواعدك.**
>
> تطبيق إملاء صوتي ذكي، مجاني ومفتوح المصدر (MIT) لنظامي macOS و Windows:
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
