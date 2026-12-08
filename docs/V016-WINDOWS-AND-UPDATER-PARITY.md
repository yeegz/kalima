# Kalima v0.1.6 — Windows Parity Matrix & Software Update Architecture

**Date:** 8 December 2026  
**Companion to:** `docs/V016-AUDIT-AND-HANDOFF.md`

---

## 1. Software Update System Upgrades Implemented (`v0.1.6-prep`)

- **Centralized updater store (`src/stores/updaterStore.ts`):**
  - Single source of truth shared by startup checks, periodic 6-hour wake checks (enforcing a 24-hour GitHub Releases cadence), native tray/menu bar `"Check for updates…"`, **Settings › App**, and **Settings › About**.
  - Full state machine: `idle`, `checking`, `up-to-date`, `available`, `downloading`, `installing`, `error`, `offline`.
  - Request deduplication (ignores duplicate clicks while `checking`, `downloading`, or `installing`).
  - Persisted `lastCheckedAt` timestamp and `dismissedVersion` in `localStorage`.
  - Manual checks (`checkForUpdates({ manual: true })`) work even when **Automatic update checks** is turned off.
- **Settings › App & About UI (`src/pages/settings/groups.tsx`, `src/i18n/locales/en/settings.json`):**
  - Renamed the toggle from `"Check for updates"` → **`"Automatic update checks"`**.
  - Added a dedicated **`"Updates"` / `"Check for updates"`** action row directly beneath `"Automatic update checks"` in **Settings › App** (and unified **Settings › About** to use the exact same row and live state), displaying current version, last-checked time, live download percentage, and actionable **Install** / **Check now** controls.
- **Release pipeline (`release.yml`, already shipped in `60e592d9`):**
  - Releases stay `draft: true` until all 4 target builds (`macos-aarch64`, `macos-x64`, `windows-x64`, `windows-arm64`) succeed and upload all installers + `latest.json`, then `publish-release` promotes the release to `Latest`.

### Remaining Updater Work for Claude (Before `v0.1.6` Release)

- Consolidate check/download orchestration into a dedicated Rust updater service (`src-tauri/src/updater.rs`) with typed Tauri events/commands, active-recording guard (refuse `relaunch()` while a take is recording/transcribing), and portable-Windows manual-update fallback.
- Add controlled local-HTTP updater integration tests (current version, newer version, downgrade rejection, invalid signature, missing platform asset, malformed manifest, offline/timeout).
- Update `"Automatic update checks"` translations across the other 28 locales (currently updated in `en/settings.json`).

---

## 2. Cross-Platform Feature Parity Matrix (Honest Verification Status)

| Capability                                                   | macOS Apple Silicon                                                     | macOS Intel                                                        | Windows x64                                                                                                           | Windows ARM64                                | Notes                                                                                         |
| ------------------------------------------------------------ | ----------------------------------------------------------------------- | ------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- | --------------------------------------------------------------------------------------------- |
| **Local speech recognition (`transcribe.cpp` + Silero VAD)** | Implemented & runtime-verified (Metal GPU)                              | Implemented, CI-compiled                                           | Implemented, CI-compiled (Vulkan GPU + dynamic CPU)                                                                   | Implemented, CI-compiled (static CPU-only)   | Windows ARM64 links statically with zero DLLs; x64 ships Vulkan + VC++ redist.                |
| **On-device AI rewriting**                                   | Implemented & runtime-verified (Apple Intelligence 30-case live eval)   | Unsupported (Apple Intelligence requires Apple Silicon + macOS 26) | Platform-specific alternative needed (Ollama / local OpenAI-compatible server; Foundry Local / ONNX research pending) | Platform-specific alternative needed         | Cloud LLM providers (user API key) work on all 4 targets.                                     |
| **Writing styles & per-app routing**                         | Implemented & runtime-verified                                          | Implemented, CI-compiled                                           | Implemented, CI-compiled (`app_catalog.rs`: `GetForegroundWindow` + `QueryFullProcessImageNameW` + browser title)     | Implemented, CI-compiled                     | Windows runtime behavior not yet verified on physical hardware.                               |
| **Browser-tab site icon (`favicon.rs`)**                     | Implemented & runtime-verified                                          | Implemented, CI-compiled                                           | Unsupported (`to_png` returns `None` on non-macOS)                                                                    | Unsupported                                  | Needs cross-platform ICO/PNG decoder (e.g. `image` crate) for Windows parity.                 |
| **Screen context engine (`screen_context.rs`)**              | Implemented & runtime-verified (AX API, skips `AXSecureTextField`)      | Implemented, CI-compiled                                           | Unsupported (stub returns empty `ScreenContext`)                                                                      | Unsupported                                  | Needs Windows UI Automation (`IUIAutomation`, skipping `IsPassword`) for parity.              |
| **Reliable paste & clipboard restore (`paste_tx/`)**         | Implemented & runtime-verified (lazy `NSPasteboard`)                    | Implemented, CI-compiled                                           | Implemented, CI-compiled (`WM_RENDERFORMAT` delayed render + full format snapshot)                                    | Implemented, CI-compiled                     | Windows runtime behavior not yet verified on physical hardware.                               |
| **Paste where I started (`frontmost.rs`)**                   | Implemented & runtime-verified (`AXFrontmost` / `NSRunningApplication`) | Implemented, CI-compiled                                           | Unsupported (`imp_pid` returns `None` / `false`)                                                                      | Unsupported                                  | Needs Win32 `GetForegroundWindow` + `SetForegroundWindow` (subject to foreground lock rules). |
| **Global shortcuts & Left/Right modifiers (`handy-keys`)**   | Implemented & runtime-verified                                          | Implemented, CI-compiled                                           | Implemented, CI-compiled (`GetAsyncKeyState` in `kalima_shortcuts.rs`)                                                | Implemented, CI-compiled                     | Physical Windows keyboard testing still required.                                             |
| **Autostart (`autostart.rs`)**                               | Implemented & runtime-verified (`SMAppService` on macOS 13+)            | Implemented, CI-compiled                                           | Implemented, CI-compiled (`tauri-plugin-autostart`)                                                                   | Implemented, CI-compiled                     | Physical Windows login test still required.                                                   |
| **Code signing & installer trust**                           | Developer ID signed & Apple notarized (`spctl` verified)                | Developer ID signed & Apple notarized                              | Unsigned (Azure Trusted Signing secrets not configured; SmartScreen warning applies)                                  | Unsigned                                     | Do not claim Windows builds are Authenticode-signed until `AZURE_*` secrets are provisioned.  |
| **Signed auto-updater (`latest.json` + minisign)**           | Implemented & manifest-verified                                         | Implemented & manifest-verified                                    | Implemented & manifest-verified (NSIS / MSI)                                                                          | Implemented & manifest-verified (NSIS / MSI) | Portable Windows mode needs explicit manual-download fallback notice.                         |

---

## 3. Priority Windows Engineering Backlog for Claude (`v0.1.6`)

1. **Windows `frontmost.rs` (`remember_start` / `return_to_start` + destination name/icon):** Implement Win32 `HWND` tracking for **Paste where I started** and destination chip display.
2. **Windows `screen_context.rs`:** Implement UI Automation (`IUIAutomation`) focused-window title + focused edit control text capture while strictly skipping `UIA_IsPasswordPropertyId == true` and elevated-process boundaries.
3. **Windows-native local AI enhancement research:** Evaluate **Microsoft Foundry Local** / **Ollama** auto-detection on `localhost` so Windows users get a smooth, privacy-first local rewriting path without manual URL configuration.
4. **Windows CI tests:** Expand `.github/workflows/test.yml` to run `cargo test --lib` on `windows-latest` so Windows-gated Win32 code is unit-tested on every push, not only compiled during releases.
5. **Physical Windows 11 validation:** Test NSIS, MSI, portable mode, WASAPI mic switching, `WM_RENDERFORMAT` paste across Chrome/VS Code/Notepad/Teams, and upgrade from `v0.1.5` → `v0.1.6` on real Windows hardware before removing the "CI-compiled only" caveat.
