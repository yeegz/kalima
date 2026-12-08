# Kalima — Agent & Contributor Notes

Kalima (`com.yeegz.kalima`, binary `kalima`) is an open-source local speech-to-text desktop app for macOS and Windows, built with Tauri 2, Rust (`src-tauri`), React 18, TypeScript, Vite, Zustand, and i18next.

## Supported platforms

- **Primary targets:** macOS (Apple silicon & Intel `.dmg`) and Windows (x64 & ARM64 NSIS `.exe` / `.msi`).
- **Linux / Nix:** upstream Handy's Linux & Nix scaffolding (`nix/`, `flake.nix`) remains in the tree on a community-only basis and is not part of Kalima's release matrix.

## Architecture boundaries

- **Core engine (inherited from Handy, kept stable):** audio capture, Silero VAD, `transcribe.cpp` / `ggml`, shortcut hooks, paste transactions, model downloads.
- **Kalima layer:** 5-step onboarding (`src/components/onboarding/`), main shell (`src/components/shell/`), Home/Styles/Dictionary/Models/Settings pages (`src/pages/`), per-language routing (`src-tauri/src/language_routing.rs`), per-app styles (`src-tauri/src/kalima_styles.rs`), language-aware dictionary (`src-tauri/src/dictionary.rs`), Home stats (`src-tauri/src/home/`), cursor-anchored floating bar (`src/overlay/`, `src-tauri/src/caret.rs`, `src-tauri/src/frontmost.rs`), and signed auto-updates (`src/hooks/useAutoUpdater.ts`).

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
