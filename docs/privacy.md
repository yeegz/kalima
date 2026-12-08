# Privacy in Kalima

Speech transcription in Kalima runs locally on your computer. Your audio is never uploaded to Kalima's servers — Kalima has no servers and no telemetry.

## What leaves your computer (and when)

- **Model downloads:** downloading a speech model fetches files from Hugging Face. Once downloaded, transcription works completely offline.
- **Update checks (optional):** if Automatic updates are enabled in Settings › App, Kalima checks `https://github.com/yeegz/kalima/releases/latest/download/latest.json` for signed updates.
- **Optional AI clean-up:** if you configure a cloud LLM provider in Settings with your own API key, the transcribed text (never the raw audio) is sent to that provider. Using a local model (or leaving post-processing off) keeps text on your device.

## What Kalima stores locally

All app data stays in your system's standard application data directory:

- **macOS:** `~/Library/Application Support/com.yeegz.kalima/`
- **Windows:** `%APPDATA%\com.yeegz.kalima\` (or `Data\` beside `kalima.exe` in portable mode)

Inside that folder:

- `settings_store.json` — your preferences, shortcuts, spoken languages, styles, and personal dictionary
- `history.db` — recent transcriptions (capped at 500 entries by default; can be cleared any time from Settings › Privacy)
- `recordings/` — audio clips for recent entries (kept 14 days by default; can be disabled or cleared in Settings › Privacy)
- `models/` — downloaded speech models and Silero VAD
