# Contributing to Kalima

Thanks for helping. Bug reports, fixes, translations and ideas are all welcome.

| You want to               | Go to                                                                      |
| :------------------------ | :------------------------------------------------------------------------- |
| Report a bug              | [New issue](https://github.com/yeegz/kalima/issues/new/choose)             |
| Suggest something         | [Discussions](https://github.com/yeegz/kalima/discussions)                 |
| Report a security problem | [Privately, here](https://github.com/yeegz/kalima/security/advisories/new) |
| Translate Kalima          | [Translating guide](docs/translating.md)                                   |
| Build and change the code | Keep reading                                                               |

## Report a bug

Try the [latest release](https://github.com/yeegz/kalima/releases/latest) first, then tell us:

- your Kalima version and operating system
- the app you were talking into, and the speech model you use
- what you did, what you expected and what happened

A short screen recording helps a lot. Leave out anything private.

## Set up

You need [Rust](https://rustup.rs/), [Bun](https://bun.sh/) and the build tools for your system, listed in [Building Kalima](docs/building.md).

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

## Find your way around

| Folder              | What's in it                                                 |
| :------------------ | :----------------------------------------------------------- |
| `src/pages/`        | Home, recordings, Styles, Dictionary, Models and Settings    |
| `src/overlay/`      | The floating bar                                             |
| `src/components/`   | Onboarding, the main window's frame and shared controls      |
| `src/i18n/locales/` | Every word in the app, in 29 languages                       |
| `src-tauri/src/`    | Audio, speech models, shortcuts, pasting, styles, recordings |
| `integrations/`     | The MCP server and the Raycast extension                     |
| `packaging/`        | Homebrew and WinGet files                                    |
| `docs/`             | Guides, comparisons, test results and research               |

[AGENTS.md](AGENTS.md) has the architecture in more detail.

## Before you open a pull request

For anything bigger than a fix, start a [discussion](https://github.com/yeegz/kalima/discussions) first, so nobody's work is wasted.

```bash
bun run format:check
bun run lint
bun run build
bun run check:translations
cd src-tauri && cargo test --lib
```

- Keep each pull request to one change.
- Start commit messages with `feat:`, `fix:`, `docs:`, `refactor:`, `test:` or `chore:`.
- Add before and after pictures for anything people can see, in light and dark.
- Say which systems you tested on.
- AI tools are fine. Say what you used and check the result yourself.

## Licence

Contributions are released under the [MIT licence](LICENSE). Please follow the [code of conduct](.github/CODE_OF_CONDUCT.md).
