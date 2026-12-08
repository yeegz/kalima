# Kalima vs. Aqua Voice

> **Last verified:** December 2026
> **Sources:** [Aqua Voice Official Site](https://aquavoice.com) · [Kalima Repository](https://github.com/yeegz/kalima)

## Quick Verdict

- **Choose Kalima** if you want **100% offline, local-first developer dictation** with **zero subscription fees**, **local MCP + CLI + Raycast integrations**, **open-source (MIT) privacy**, and **first-class Arabic + English–Arabic code-switching**.
- **Choose Aqua Voice** if you want **Avalon cloud speech accuracy**, **inline voice Edit Mode**, **cross-platform desktop + mobile sync**, and a **managed remote MCP / hosted API** — and you are comfortable with cloud-only processing and \$10–\$12/month pricing.

---

## Side-by-Side Comparison

| Feature                         | Kalima                                                                                                                                                                  | Aqua Voice                                                                 |
| :------------------------------ | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------- | :------------------------------------------------------------------------- |
| **License & Architecture**      | **MIT Open Source** · 100% local speech & local AI option                                                                                                               | Proprietary · Cloud-only (_Avalon_ speech model)                           |
| **Pricing**                     | **Free forever** — unlimited words                                                                                                                                      | Free ~2,000-word lifetime allowance; Pro \$10–12/mo; higher business tiers |
| **Offline Mode**                | **Yes** — works completely offline                                                                                                                                      | **No** — requires an active internet connection                            |
| **Developer Integrations**      | **Hardened opt-in local stdio MCP server**, headless JSON CLI (`--status`, `--history`, `--dictionary`, `--discover-local-llm`, `--transform-stdin`), Raycast extension | **Remote MCP** (Claude Code, Cursor, VS Code, Zed), CLI & paid API         |
| **Code & Technical Vocabulary** | Personal dictionary + fuzzy matching + Clear prompt style tuned to preserve identifiers, paths, flags, SQL, and URLs                                                    | Strong technical & developer vocabulary via Avalon                         |
| **Voice Editing**               | Native desktop Voice Edit hotkey (`⌃⌥E` / `Ctrl+Alt+E` with destination check & instant undo) + CLI, Raycast, and MCP (strictly separated from dictation)               | Built-in inline Edit Mode on highlighted text                              |
| **Platforms**                   | macOS (Apple Silicon + Intel), Windows (x64 + ARM64), Linux (x86_64 + ARM64)                                                                                            | macOS, Windows, **iOS, Android**                                           |
| **Arabic & Multilingual**       | First-class Arabic RTL UI (29 locales), Arabic spelling folding, Cohere Arabic + Whisper                                                                                | Cloud multilingual                                                         |

---

## Where Aqua Voice Is Currently Ahead

1. **Cloud Avalon model speed & complex editing:** Aqua Voice's hosted Avalon speech model and cloud LLM handle complex inline voice edits without local model size trade-offs.
2. **Mobile companion & meeting notetaker:** iOS/Android support plus automated meeting transcription.
3. **Turnkey remote MCP:** Connects directly to your cloud Aqua account without pointing to a local binary.

## Where Kalima Eliminates Aqua Voice's Compromises

1. **Strict local privacy for proprietary source code:** When dictating internal architecture, secrets-adjacent debugging notes, or client code in Claude Code / Cursor, your audio never leaves your machine.
2. **No 2,000-word trial wall or recurring monthly fee:** Unlimited dictation and local MCP access for \$0.
