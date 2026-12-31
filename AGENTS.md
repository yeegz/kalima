# Kalima — Agent & Contributor Notes

Kalima (`com.yeegz.kalima`, binary `kalima`) is an open-source local speech-to-text desktop app for macOS, Windows and Linux, built with Tauri 2, Rust (`src-tauri`), React 18, TypeScript, Vite, Zustand, and i18next.

## Supported platforms

- **macOS:** Apple silicon and Intel `.dmg`, signed and notarised.
- **Windows:** x64 and ARM64, NSIS `.exe` and `.msi`.
- **Linux:** x86_64 and ARM64, `.AppImage`, `.deb` and `.rpm`, plus the Nix flake (`flake.nix`, `nix/`).

What has been tested on each is in `docs/platforms.md`. The index of every guide is `docs/README.md`.

## Architecture boundaries

- **Core engine (inherited from Handy, kept stable):** audio capture, Silero VAD, `transcribe.cpp` / `ggml`, shortcut hooks, paste transactions, model downloads.
- **Kalima layer:** 4-step onboarding (`src/components/onboarding/`), main shell (`src/components/shell/`), Home/Meetings/Lectures/Voice notes/Styles/Dictionary/Models/Scripts/Settings pages (`src/pages/`), per-language routing (`src-tauri/src/language_routing.rs`), per-app styles (`src-tauri/src/kalima_styles.rs`), language-aware dictionary (`src-tauri/src/dictionary.rs`), Home stats (`src-tauri/src/home/`), script reader and suggested answers (`src-tauri/src/reader/`, `src/reader/`, `src/pages/scripts/`), cursor-anchored floating bar (`src/overlay/`, `src-tauri/src/caret.rs`, `src-tauri/src/frontmost.rs`), and signed auto-updates (`src/hooks/useAutoUpdater.ts`).

## Required checks before committing

```bash
bun run format:check
bun run build
bun run lint
bun run check:translations
bun run check:color-fallbacks
bun run check:model-languages
bun run check:catalog
bun run check:cjk-font
cd src-tauri && cargo test --lib
```

When Rust commands or Specta types change, regenerate `src/bindings.ts` with:

```bash
cd src-tauri && cargo run -- --list-models
```
