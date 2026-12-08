<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/brand/lockup-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/brand/lockup-light.png">
    <img src="docs/assets/brand/lockup-light.png" alt="Kalima — كلمة" width="300">
  </picture>
</p>

<p align="center"><b>Hold a key, talk, and the text lands where your cursor is.</b><br>Local speech-to-text for macOS and Windows. Open source (MIT).</p>

<p align="center">
  <img src="docs/assets/gifs/kalima-demo.gif" width="680" alt="Kalima dictation preview: the 10-bar floating pill wakes up, listens, and writes clean English, Arabic, and mixed English-Arabic text into Notes, Messages, and Notion">
</p>

## Install

Download the latest release from [GitHub Releases](https://github.com/yeegz/kalima/releases/latest):

- **macOS (Apple silicon & Intel):** download the `.dmg` (`aarch64` for M1+, `x64` for Intel) and drag **Kalima** to Applications. Requires macOS 10.15+.
- **Windows (x64 & ARM64):** download the NSIS `-setup.exe` (standard or portable mode) or `.msi` installer. Requires Windows 10 or 11.

Kalima checks for signed updates automatically in the background (or from the menu bar and Settings › About). macOS releases are signed with an Apple Developer ID and notarized by Apple; first-launch notes for Windows SmartScreen and the macOS `fn` key live in [docs/troubleshooting.md](docs/troubleshooting.md).

## What's different from Handy

Kalima keeps Handy's local transcription engine (`transcribe.cpp`, Silero VAD, `ggml`, shortcuts, paste) and rebuilds the entire application layer on top:

- **Redesigned desktop app & guided onboarding:** Welcome with a 17-language + English–Arabic live preview, Languages & Speech model sheets, Permissions, Shortcut (`Hold to talk` + `Hands-free` with side-specific Left/Right modifier labels like `Right ⌘`), optional "Tidy up your words?" setup, live Try it with Mail preview, an interactive skippable Guide, and You're set.
- **Multilingual & Arabic-first:** pick multiple spoken languages, set per-language dialects, accents, and scripts ("How you speak") across 101 languages, route each language to its best model, and switch seamlessly into full right-to-left Arabic across 29 complete locales.
- **Floating dictation bar (Board D):** 54×8 docked handle that grows to a 128×36 capsule while you speak (hover to peek, click to dictate) or auto-hide, bottom / top / cursor-anchored placement, live destination app / browser-tab, style (`⌘0`–`⌘3`), and on-device context chips, and **Paste where I started** if you switch windows mid-dictation.
- **Home, Styles, Dictionary & Models:** weekly word/time stats, day-grouped history with Paste again / Swap to what I said / Fix a word, per-app and per-site writing styles (including Claude → Prompt and Gmail → Email), on-device screen context for local rewrites (macOS), text snippets, language-aware filler removal (preserving Arabic "يعني" when meaningful), and four-step accuracy meters backed by our 102-language M1 Pro benchmark study.

<p align="center">
  <img src="docs/assets/gifs/kalima-tour.gif" width="760" alt="Tour of Kalima: Home with weekly stats and history, Styles per app, Dictionary with snippets and filler rules, Models with four-step quality meters, and Settings">
</p>

| Light mode                                                                                                                                          | Dark mode                                                                                              |
| --------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| <img src="docs/assets/screens/home-light.png" alt="Kalima Home in light mode with weekly word stats and day-grouped English and Arabic dictations"> | <img src="docs/assets/screens/home-dark.png" alt="Kalima Home in dark mode on deep near-black ground"> |

| Models & four-step ratings                                                                                                                | Full right-to-left Arabic                                                                                                                      |
| ----------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| <img src="docs/assets/screens/models-dark.png" alt="Kalima Models page in dark mode with four-step quality meters and on-Mac speed bars"> | <img src="docs/assets/screens/onboarding-arabic.png" alt="Kalima onboarding in right-to-left Arabic with mixed English-Arabic Notion preview"> |

## Privacy

Audio is transcribed locally on your device and never uploaded to Kalima — there are no Kalima servers and no telemetry. Network requests occur only for model downloads from Hugging Face, optional signed update checks against GitHub Releases, a one-time cookie-free `/favicon.ico` request per website when dictating in a browser tab (cached locally as a 64 px PNG to show the site's icon), or an optional external LLM provider you configure with your own key. On macOS, on-device screen context (window title and text before the cursor) never reads password fields, is never saved to history, and is only passed to on-device models (Apple Intelligence or localhost). See [docs/privacy.md](docs/privacy.md).

## Models & benchmarks

Every curated model is rated per language on a four-step scale (**Excellent**, **Very good**, **Good**, **Fair**, **Poor**, **Not tested**) using published FLEURS scores and our own M1 Pro benchmarks across 102 languages (329 accuracy runs, 163 speed runs). See [docs/models.md](docs/models.md) and [docs/study/08-local-model-benchmarks.md](docs/study/08-local-model-benchmarks.md).

## Platforms & building from source

Kalima targets **macOS** and **Windows**. Upstream Handy's Linux and Nix files (`nix/`, `flake.nix`) remain in the repository on a community-only basis and are not part of Kalima's release matrix.

```bash
bun install
mkdir -p src-tauri/resources/models
curl -L -o src-tauri/resources/models/silero-vad-v6.2-F32.gguf \
  https://huggingface.co/handy-computer/silero-vad-v6.2-gguf/resolve/main/silero-vad-v6.2-gguf/silero-vad-v6.2-F32.gguf
bun run tauri dev
```

See [BUILD.md](BUILD.md) for macOS and Windows toolchain details.

## Contributing

Bug reports go to [Issues](https://github.com/yeegz/kalima/issues); ideas and questions go to [Discussions](https://github.com/yeegz/kalima/discussions). Translations across all 28 locales are welcome (`bun run check:translations`). If you use AI tools on a pull request, disclose it and test the change yourself. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Credits

> Kalima began as a fork of [Handy](https://github.com/cjpais/Handy) by CJ Pais, released under the MIT licence. Thank you to CJ and the Handy contributors. Kalima is an independent project and is not affiliated with or endorsed by Handy.

Built with [Tauri](https://tauri.app), [transcribe.cpp](https://github.com/handy-computer/transcribe-cpp), [ggml](https://github.com/ggml-org/ggml), [Whisper](https://github.com/openai/whisper), [Parakeet](https://huggingface.co/nvidia), and [Silero VAD](https://github.com/snakers4/silero-vad).

## License

MIT. See [LICENSE](LICENSE).
