<div align="center">

<img src="docs/assets/brand/icon.png" alt="" width="88">

<h1>Kalima</h1>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/header-dark.webp">
  <img src="docs/assets/readme/header-light.webp" alt="Say it. It’s written." width="760">
</picture>

Talk in any app and it’s typed, clean. Record a meeting, a lecture or a thought and it comes back as notes.<br>
Free, open source, and all of it runs on your own computer.

<a href="https://github.com/yeegz/kalima/releases/latest"><img src="docs/assets/readme/download.png" alt="Download Kalima" height="52"></a>

macOS · Windows · Linux

[![Latest version](https://img.shields.io/github/v/release/yeegz/kalima?style=flat-square&label=version&labelColor=2b2927&color=ff6a1a)](https://github.com/yeegz/kalima/releases/latest)
[![MIT licence](https://img.shields.io/badge/licence-MIT-ff6a1a?style=flat-square&labelColor=2b2927)](LICENSE)
[![Tests](https://img.shields.io/github/actions/workflow/status/yeegz/kalima/test.yml?branch=main&style=flat-square&label=tests&labelColor=2b2927)](https://github.com/yeegz/kalima/actions/workflows/test.yml)

[Website](https://yousofselim.com/kalima-site/) · [Install](#install) · [Compare](#how-it-compares) · [Docs](docs/README.md) · [Discussions](https://github.com/yeegz/kalima/discussions) · [العربية](README.ar.md)

<picture>
  <source media="(prefers-color-scheme: dark) and (prefers-reduced-motion: reduce)" srcset="docs/assets/readme/demo-still-dark.webp">
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/readme/demo-still-light.webp">
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/demo-dark.webp">
  <img src="docs/assets/readme/demo-light.webp" alt="Talking into an email, a message and a code editor. The bar listens, and the words land tidied in each one." width="800">
</picture>

</div>

## How it works

1. **Hold the key.** `fn` on a Mac, `Ctrl+Space` on Windows, `Ctrl+Alt+Space` on Linux. You can change it.
2. **Talk.** Say it however it comes out, in any app.
3. **Let go.** Your words land where the cursor is. If you want, the ums, repeats and changes of mind come out first.

## An hour of talk, sorted

Record from the app, the menu bar or a shortcut, or bring in an audio file you already have. It works for calls, for meetings in a room, and for both at once. Kalima shows who says what as you record, for up to 8 people, and you can name them or correct a line on the spot. Then it writes the notes. Every point links to the moment it was said.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/meeting-dark.webp">
  <img src="docs/assets/readme/meeting-light.webp" alt="A meeting in Kalima: who spoke, a short summary, then decisions and action items, each with the time it was said." width="100%">
</picture>

- **Meetings** open on decisions, action items, dates and open questions.
- **Lectures** open on main ideas and terms, with questions to revise from.
- **Voice notes** open on the key points.
- **Ask about any of them** and the answer shows where it came from.

<table>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/styles-dark.webp">
        <img src="docs/assets/readme/styles-light.webp" alt="Styles in Kalima: one spoken message written as formal, casual and very casual.">
      </picture>
      <h3>The right tone for each app</h3>
      Casual in Messages, formal in Mail, a full prompt for AI apps. Choose once and Kalima remembers, or write a style of your own.
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/revise-dark.webp">
        <img src="docs/assets/readme/revise-light.webp" alt="Revising a lecture in Kalima: one question at a time, grouped by topic.">
      </picture>
      <h3>Revise from your lectures</h3>
      Each lecture becomes questions grouped by topic. Go through them one at a time and see what’s left.
    </td>
  </tr>
</table>

## And the rest of the day

- **Your languages.** More than 100 to speak, and you can switch mid-sentence. Each part is written in the language you said it in. The app itself comes in 29.
- **Your words.** Names and terms go in the Dictionary and come out spelled your way.
- **Your details, by voice.** Say “my LinkedIn” and the link is typed. Email, phone and address too, each with its own switch.
- **Change it by talking.** Select some text and say “make it shorter”. On Mac and Linux for now.
- **The best model for your language.** Every speech model is [graded for each language](docs/models.md), so you can see which one to pick.

## Make it yours

Any colour for the app, any colour for the bar, three sizes, and your choice of what shows above it. [Try it on the website.](https://yousofselim.com/kalima-site/#look)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/colours-dark.webp">
  <img src="docs/assets/readme/colours-light.webp" alt="The Kalima bar in black, white, orange, teal, blue and wine red." width="100%">
</picture>

## Install

Get the file for your computer from the [latest release](https://github.com/yeegz/kalima/releases/latest).

| Your computer            | The file to pick                                         |
| :----------------------- | :------------------------------------------------------- |
| **Mac**, M1 or newer     | `aarch64.dmg`                                            |
| **Mac**, Intel           | `x64.dmg`                                                |
| **Windows** 10 or 11     | `x64-setup.exe`, or `arm64-setup.exe` on an ARM computer |
| **Ubuntu, Debian, Mint** | `amd64.deb`, or `arm64.deb` on ARM                       |
| **Fedora, RHEL**         | `x86_64.rpm`, or `aarch64.rpm` on ARM                    |
| **Any other Linux**      | `amd64.AppImage`, or `aarch64.AppImage` on ARM           |

Open Kalima and it helps you pick your languages, a speech model and a key.

> [!NOTE]
> The Mac app is signed and checked by Apple. The Windows installer isn’t signed yet, so Windows may warn you the first time. Choose **More info**, then **Run anyway**. More help is in [troubleshooting](docs/troubleshooting.md).

## Private by default

Your voice is turned into text on your computer. There’s no account, no Kalima server and no tracking. Kalima goes online only to:

- download the speech models you choose
- check for updates, if that’s on
- fetch a website’s icon, if that’s on
- clean up your text with an online AI, only if you add your own key. Apple Intelligence, Ollama and LM Studio do it without going online

It skips password fields. [Everything it stores and sends](docs/privacy.md)

## How it compares

|                   | Kalima                | Wispr Flow                                         | Superwhisper                                         | VoiceInk        |
| :---------------- | :-------------------- | :------------------------------------------------- | :--------------------------------------------------- | :-------------- |
| **Price**         | Free                  | Free up to a weekly limit, then $12 to $15 a month | Free with limits, then $8.49 a month or $249.99 once | $25 to $49 once |
| **Open source**   | Yes, MIT              | No                                                 | No                                                   | Yes, GPL        |
| **Works offline** | Yes                   | No                                                 | Yes                                                  | Yes             |
| **Computers**     | macOS, Windows, Linux | macOS, Windows                                     | macOS, Windows                                       | macOS           |
| **Phones**        | Not yet               | iOS, Android                                       | iOS, Android                                         | No              |

Checked in December 2026. The [full comparison](docs/comparisons/README.md) covers more apps, and says where they’re ahead.

## For developers

<details>
<summary><b>Command line</b></summary>

<br>

```bash
kalima --status --json              # model, languages and clean-up in use
kalima --history 10 --json          # your last ten dictations
kalima --dictionary --json          # your Dictionary
kalima --toggle-transcription       # start or stop, from a script or a window manager
kalima --cancel

# Rewrite text. It goes in through stdin, so it never shows in the process list.
echo '{"instruction":"make shorter","selection":"I just wanted to check if you have time next week."}' \
  | kalima --transform-stdin --json
```

</details>

<details>
<summary><b>MCP server</b> for Claude Code, Cursor, Windsurf and Zed</summary>

<br>

```bash
claude mcp add kalima -- bun /path/to/kalima/integrations/mcp/kalima-mcp.ts
```

History, the Dictionary and the microphone are off until you allow each one. An online AI may send what it reads to its own servers. [Setup and permissions](integrations/mcp/README.md)

</details>

<details>
<summary><b>Raycast extension</b></summary>

<br>

Start or cancel dictation, search your history and rewrite selected text. [How to add it](integrations/raycast/README.md)

</details>

<details>
<summary><b>Build it yourself</b></summary>

<br>

You need [Rust](https://rustup.rs/), [Bun](https://bun.sh/) and the [build tools for your system](docs/building.md).

```bash
git clone https://github.com/yeegz/kalima.git
cd kalima
bun install
mkdir -p src-tauri/resources/models
curl -L -o src-tauri/resources/models/silero-vad-v6.2-F32.gguf \
  https://huggingface.co/handy-computer/silero-vad-v6.2-gguf/resolve/main/silero-vad-v6.2-F32.gguf
bun run get:speaker-model
bun run tauri dev
```

</details>

## Help out

[Report a bug](https://github.com/yeegz/kalima/issues/new/choose), [suggest something](https://github.com/yeegz/kalima/discussions), [improve a translation](docs/translating.md) or [change the code](CONTRIBUTING.md). A star helps other people find Kalima.

## Thanks

Kalima is Arabic for “word”. It began as a fork of [Handy](https://github.com/cjpais/Handy) by CJ Pais; thank you to CJ and everyone who built it. Kalima is a separate project and isn’t affiliated with Handy.

It’s made with [Tauri](https://tauri.app), [transcribe.cpp](https://github.com/handy-computer/transcribe-cpp), [ggml](https://github.com/ggml-org/ggml), [Whisper](https://github.com/openai/whisper), [Parakeet](https://huggingface.co/nvidia), [Silero VAD](https://github.com/snakers4/silero-vad) and NVIDIA’s [Nemotron 3 Diarization](https://huggingface.co/nvidia/Nemotron-3-Diarization) ([its licence](src-tauri/resources/models/Nemotron-3-Diarization-LICENSE.txt)).

[MIT licence](LICENSE)
