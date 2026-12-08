# Kalima vs. Wispr Flow

> **Last verified:** December 2026
> **Sources:** [Wispr Flow Official Docs & Pricing](https://wisprflow.ai) · [Kalima Repository](https://github.com/yeegz/kalima)

## Quick Verdict

- **Choose Kalima** if you want **100% offline speech-to-text**, **zero subscription fees**, **open-source (MIT) transparency**, **first-class Arabic and English–Arabic code-switching**, **local Apple Intelligence rewriting**, and **local CLI / MCP / Raycast developer workflows**.
- **Choose Wispr Flow** if you want a **turnkey cloud-synced experience across Mac, Windows, iOS, and Android**, enterprise **SOC 2 / HIPAA BAA** compliance, and polished **inline voice-command editing** without managing local models — and you are comfortable paying \$12–\$15/month and requiring an internet connection.

---

## Side-by-Side Comparison

| Feature                    | Kalima                                                                                                                                                   | Wispr Flow                                                                                                                                    |
| :------------------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------- | :-------------------------------------------------------------------------------------------------------------------------------------------- |
| **Pricing**                | **Free forever (MIT open source)** — no weekly word cap                                                                                                  | Free tier (~2,000 words/week on desktop); Pro \$15/mo (\$12/mo annual); Growth/Enterprise higher                                              |
| **Offline Mode**           | **100% offline** — speech models (Whisper, Parakeet, Cohere, Moonshine, etc.) and Apple Intelligence run locally on your machine                         | **No offline mode** — requires an active internet connection for transcription and AI cleanup                                                 |
| **Privacy**                | Audio and transcripts stay on your device by default; zero telemetry; optional cloud LLM only if you configure your own key                              | Audio transmitted to cloud servers (TLS 1.2+); opt-out of model training available; SOC 2 Type II / ISO 27001 / HIPAA BAA on enterprise plans |
| **Operating Systems**      | macOS (Apple Silicon + Intel), Windows (x64 + ARM64)                                                                                                     | macOS, Windows, iOS, Android                                                                                                                  |
| **Context-Aware Writing**  | 15 built-in styles (Email, Messages, Notes, AI Prompt for Claude Code / Cursor, etc.), per-app & browser-tab style rules, on-device macOS screen context | Deep app-aware formatting and adaptive tone across desktop & mobile                                                                           |
| **Voice Editing**          | Explicit selection transformation via CLI (`--transform-selection`), Raycast extension, and MCP server (strictly separated from ordinary dictation)      | Built-in inline voice command editing                                                                                                         |
| **Arabic & Multilingual**  | First-class Arabic + English RTL UI, Arabic spelling-variant dictionary folding, Cohere Arabic + Whisper models, mixed Arabic–English support            | Cloud multilingual support                                                                                                                    |
| **Developer Integrations** | Local CLI (`--status`, `--history`, `--dictionary`, `--transform-selection`), zero-dep local MCP server, 6-command Raycast extension                     | No local CLI or MCP server                                                                                                                    |
| **Resource Usage**         | Measured `65–77 MB RSS` idle on Apple M1 Pro; speech worker unloads when idle                                                                            | Lightweight client (heavy lifting happens in cloud)                                                                                           |

---

## Where Wispr Flow Is Currently Ahead

1. **Mobile ecosystem & cross-device sync:** Wispr Flow has native iOS and Android apps with synced history and custom dictionaries. Kalima is currently desktop-only.
2. **Inline voice-command hotkey:** Wispr Flow lets you highlight text and speak an edit command directly with a single desktop shortcut. Kalima's selection-transform engine is currently invoked via CLI, Raycast, or MCP (desktop hotkey planned).
3. **Enterprise compliance paperwork:** Wispr Flow provides SOC 2 Type II reports and signed HIPAA BAAs for regulated teams that prefer managed cloud services.

## Where Kalima Eliminates Wispr Flow's Compromises

1. **Works on airplanes, strict corporate VPNs, and air-gapped machines:** Because Kalima runs speech recognition and Apple Intelligence locally, your dictation never fails when Wi-Fi drops.
2. **No subscription fatigue or 2,000-word weekly cliff:** Write 50,000 words a week in Claude Code, Slack, and email for \$0.
3. **Auditable open-source code:** Every network call (optional update check and optional, toggleable website icon fetch) is inspectable in Rust and TypeScript source code.
