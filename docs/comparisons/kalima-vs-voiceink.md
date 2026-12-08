# Kalima vs. VoiceInk

> **Last verified:** December 2026
> **Sources:** [VoiceInk Official Site](https://tryvoiceink.com) · [Kalima Repository](https://github.com/yeegz/kalima)

## Quick Verdict

- **Choose Kalima** if you want **both macOS and Windows support**, **free pre-built signed & notarized binaries** (no \$25–\$49 license fee and no Xcode self-compilation required), **permissive MIT licensing**, **first-class Arabic & RTL UX**, and **CLI / MCP / Raycast developer integrations**.
- **Choose VoiceInk** if you are **macOS Apple Silicon-only**, prefer a **native Swift/SwiftUI Mac app**, and want a paid one-time license (\$25–\$49) with direct developer support.

---

## Side-by-Side Comparison

| Feature                   | Kalima                                                                                            | VoiceInk                                                                                                                |
| :------------------------ | :------------------------------------------------------------------------------------------------ | :---------------------------------------------------------------------------------------------------------------------- |
| **License**               | **MIT** (permissive open source)                                                                  | **GPL v3** (copyleft open source)                                                                                       |
| **Pricing**               | **Free signed & notarized downloads** for macOS & Windows                                         | \$25 (1 Mac), \$39 (2 Macs), \$49 (3 Macs) one-time license for pre-built app + updates; free if self-compiled in Xcode |
| **Platforms**             | **macOS (Apple Silicon + Intel) + Windows (x64 + ARM64)**                                         | **macOS only** (Apple Silicon required for local models; no Windows version planned)                                    |
| **Offline Local Models**  | Whisper, Parakeet, Cohere, Moonshine, SenseVoice, GigaAM, Canary                                  | Local Whisper & Parakeet on Apple Silicon                                                                               |
| **Contextual Modes & AI** | 15 built-in styles, per-app & browser-tab rules, Apple Intelligence + Ollama/LM Studio/cloud BYOK | Contextual modes + BYOK / local LLM                                                                                     |
| **Developer Ecosystem**   | Headless JSON CLI, local stdio MCP server, 6-command Raycast extension                            | macOS UI focused                                                                                                        |
| **Arabic & Multilingual** | Full Arabic RTL UI (29 languages), Arabic spelling folding in dictionary, curated Arabic models   | Standard multilingual                                                                                                   |

---

## Where VoiceInk Is Currently Ahead

1. **Pure native Swift/SwiftUI macOS app:** VoiceInk is written specifically for macOS without a WebView layer.
2. **Established macOS community:** Mature native Mac-only feature polish and paid support tiers.

## Where Kalima Expands Beyond VoiceInk

1. **Cross-platform desktop parity:** Works on macOS (Apple Silicon and Intel) **and** Windows 10/11 (x64 and ARM64).
2. **Free notarized releases:** No need to compile in Xcode or pay \$25–\$49 just to get signed auto-updates.
3. **Developer automation:** Built-in CLI, MCP server for Claude Code / Cursor, and Raycast extension.
