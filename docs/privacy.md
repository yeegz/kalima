# Privacy in Kalima

Speech transcription in Kalima runs locally on your computer. Your audio is never uploaded to Kalima's servers — Kalima has no servers and no telemetry.

## What leaves your computer (and when)

- **Model downloads:** downloading a speech model fetches files from Hugging Face. Once downloaded, transcription works completely offline.
- **Update checks (optional):** if Automatic updates are enabled in Settings › App, Kalima checks `https://github.com/yeegz/kalima/releases/latest/download/latest.json` for signed updates.
- **Website icons (browser tabs, macOS):** when you dictate into a browser tab, Kalima makes a single cookie-free request to `https://<host>/favicon.ico` so the pill and history can show the site's icon instead of the browser's. The icon is cached locally as a 64 px PNG under `favicons/` and never fetched again.
- **Optional AI clean-up:** "Clean up what I say" is off by default. If you configure a cloud LLM provider in Settings with your own API key, the transcribed text (never the raw audio and never on-device screen context) is sent to that provider. Using Apple Intelligence or a local model keeps both text and screen context on your device. Password fields and password managers are never read. On your device, Kalima also uses the text before the cursor to spell names and file names the way they are written there; only the text it pastes is saved to history, never what was on the screen.

## What Kalima stores locally

All app data stays in your system's standard application data directory:

- **macOS:** `~/Library/Application Support/com.yeegz.kalima/`
- **Windows:** `%APPDATA%\com.yeegz.kalima\` (or `Data\` beside `kalima.exe` in portable mode)

Inside that folder:

- `settings_store.json` — your preferences, shortcuts, spoken languages, styles, and personal dictionary
- `history.db` — recent transcriptions (capped at 500 entries by default; can be cleared any time from Settings › Privacy)
- `recordings/` — audio clips for recent entries (kept 14 days by default; can be disabled or cleared in Settings › Privacy)
- `favicons/` — locally cached 64 px PNG site icons for browser tabs
- `models/` — downloaded speech models and Silero VAD
