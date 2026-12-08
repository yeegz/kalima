# Kalima vs. Spokenly

> **Last verified:** December 2026
> **Sources:** [Spokenly Official Site](https://spokenly.app) · [Kalima Repository](https://github.com/yeegz/kalima)

## Quick Verdict

- **Choose Kalima** if you want **100% open-source (MIT) auditable code**, **zero paid tiers for UI styles or local AI**, **built-in on-device Apple Intelligence rewriting with zero API keys**, **first-class Arabic & RTL support**, and a **local CLI + Raycast + MCP toolkit**.
- **Choose Spokenly** if you need **Linux, iOS, or Android** support, want to use your **phone as a remote microphone**, need **multi-speaker file transcription with SRT/VTT exports**, or want optional **managed cloud transcription** with cross-device sync.

---

## Side-by-Side Comparison

| Feature                | Kalima                                                                                                                                     | Spokenly                                                                                            |
| :--------------------- | :----------------------------------------------------------------------------------------------------------------------------------------- | :-------------------------------------------------------------------------------------------------- |
| **License**            | **MIT Open Source**                                                                                                                        | Proprietary                                                                                         |
| **Pricing**            | **Free forever** — all local models, overlay styles, and MCP included                                                                      | Free local + BYOK + MCP; Local+ \$29–39 one-time (sync & UI styles); Pro \$12–15/mo (managed cloud) |
| **Offline Mode**       | **100% offline** (Whisper, Parakeet, Cohere, Moonshine, Apple Intelligence)                                                                | **100% offline** (Whisper, Parakeet, Local-Only mode)                                               |
| **Platforms**          | macOS, Windows                                                                                                                             | macOS, Windows, **Linux, iOS, Android**                                                             |
| **MCP Integration**    | **Yes** (`integrations/mcp/kalima-mcp.ts`, local stdio, 0 deps)                                                                            | **Yes** (built-in MCP server for Claude Code / Cursor / Codex)                                      |
| **AI Rewriting**       | Built-in Apple Intelligence (zero config on Mac) + any local/cloud OpenAI-compatible provider (Ollama, LM Studio, OpenAI, Anthropic, etc.) | Custom AI modes via BYOK or Pro managed cloud                                                       |
| **File Transcription** | Single-file transcription (`--transcribe-file` CLI + app)                                                                                  | Full audio/video file transcription with speaker labels & Markdown/SRT/VTT export                   |
| **Arabic & RTL**       | Native Arabic RTL interface, Arabic spelling folding in dictionary, curated Arabic models                                                  | Standard multilingual transcription                                                                 |

---

## Where Spokenly Is Currently Ahead

1. **Broadest platform coverage:** Spokenly supports macOS, Windows, Linux, iOS, and Android, including using your phone as a remote mic for your desktop.
2. **Rich file & meeting transcription:** Built-in speaker diarization and SRT/VTT subtitle exports.
3. **Managed cloud option & cross-device sync:** Users who want zero-setup cloud models and synced preferences across phone and desktop can upgrade to Local+ or Pro.

## Where Kalima Competes

1. **Open-source transparency (MIT):** Every line of audio capture, network behavior, and prompt handling is inspectable and forkable.
2. **Zero paywalled desktop polish:** All 15 contextual styles, per-app/browser-tab rules, floating pill UX, and local Apple Intelligence rewriting are free with no upsell.
3. **Arabic & mixed-language craftsmanship:** Designed from day one for bilingual Arabic–English workflows, not just as a checkbox language.
