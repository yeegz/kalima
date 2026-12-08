<p align="center"><img src="src-tauri/icons/128x128@2x.png" width="128" alt="Kalima"></p>

<h1 align="center">Kalima</h1>

<p align="center"><b>Hold a key, talk, and the text lands where your cursor is.</b><br><sub>كلمة, Arabic for "word". Local speech-to-text for macOS and Windows.</sub></p>

## Install

Download the latest release from [GitHub Releases](https://github.com/yeegz/kalima/releases/latest):

- **macOS (Apple silicon & Intel):** download the `.dmg` (`aarch64` for M1 and newer, `x64` for Intel) and drag **Kalima** to Applications. Requires macOS 10.15 or later.
- **Windows (x64 & ARM64):** download and run the `-setup.exe` NSIS installer (supports standard and portable installs). Requires Windows 10 or 11.

Kalima checks for signed updates automatically in the background (or via **Check for updates…** in the menu bar and Settings › About). See [docs/troubleshooting.md](docs/troubleshooting.md) for first-launch Gatekeeper / SmartScreen notes and macOS `fn` key setup.

## How it works

1. **Hold your shortcut** (`fn` or any key you choose) — or tap your hands-free shortcut.
2. **Speak** in any of your chosen languages.
3. **Release** and Kalima transcribes locally and pastes the text right where you started, even if you switched apps while it worked.

On first launch, onboarding walks through your spoken languages, speech model download, permissions (Microphone and Accessibility on macOS; Microphone on Windows), shortcuts, and a live test take.

## What it does

- **Local speech-to-text:** runs Whisper, Parakeet, Moonshine, and SenseVoice models on your own computer via `transcribe.cpp` and `ggml` (Metal on macOS, Vulkan/CPU on Windows).
- **Multi-language & Arabic-first:** pick multiple spoken languages, set dialects, accents, and scripts ("How you speak"), route each language to its best model, and use full right-to-left Arabic UI.
- **Writing styles per app:** switch styles live while recording (`⌘0`–`⌘3`) or assign defaults per app (Mail, Messages, Notes, Terminal).
- **Personal dictionary & snippets:** add custom names and terms, expand text snippets, and strip filler words with language-aware rules that keep Arabic words like "يعني" when they carry meaning.
- **Floating bar & Home history:** quiet docked handle or cursor-anchored bar, weekly talking stats, day-grouped history with audio playback, Paste again, Swap to what I said, and Fix a word.
- **28 interface languages:** menus follow your main spoken language, in light or dark mode, with reduced-motion support.

## Privacy

Audio is transcribed on your device and never uploaded to Kalima — there are no Kalima servers and no telemetry. Network requests happen only when you download a model from Hugging Face, check for signed GitHub releases, or opt into an external LLM clean-up provider with your own API key. See [docs/privacy.md](docs/privacy.md) for the exact files Kalima stores on disk.

## Models

Every curated model is rated per language with a four-step meter from published FLEURS scores and our on-device M1 Pro benchmarks across 102 languages. See [docs/models.md](docs/models.md) and [docs/study/08-local-model-benchmarks.md](docs/study/08-local-model-benchmarks.md).

## Build from source

```bash
bun install
mkdir -p src-tauri/resources/models
curl -L -o src-tauri/resources/models/silero-vad-v6.2-F32.gguf \
  https://huggingface.co/handy-computer/silero-vad-v6.2-gguf/resolve/main/silero-vad-v6.2-gguf/silero-vad-v6.2-F32.gguf
bun run tauri dev
```

See [BUILD.md](BUILD.md) for macOS, Windows, and Linux toolchain requirements.

## Contributing

Bug reports go to [Issues](https://github.com/yeegz/kalima/issues); ideas and questions go to [Discussions](https://github.com/yeegz/kalima/discussions). Translations across all 28 locales are welcome (`bun run check:translations`). If you use AI tools on a pull request, disclose it and test the change yourself. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Credits

> Kalima began as a fork of [Handy](https://github.com/cjpais/Handy) by CJ Pais, released under the MIT licence. Thank you to CJ and the Handy contributors. Kalima is an independent project and is not affiliated with or endorsed by Handy.

Built with [Tauri](https://tauri.app), [transcribe.cpp](https://github.com/handy-computer/transcribe-cpp), [ggml](https://github.com/ggml-org/ggml), [Whisper](https://github.com/openai/whisper), [Parakeet](https://huggingface.co/nvidia), and [Silero VAD](https://github.com/snakers4/silero-vad).

## License

MIT. See [LICENSE](LICENSE).
