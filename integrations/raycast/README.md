# Kalima for Raycast

Control **Kalima** directly from Raycast using Kalima's local CLI (`kalima --toggle-transcription`, `--toggle-post-process`, `--cancel`, `--history 50 --json`, `--status --json`). No network server, no direct SQLite access, and no external telemetry.

## Commands

- **Toggle Dictation** — Start or stop local speech-to-text dictation.
- **Toggle Dictation (Tidy Up)** — Start or stop dictation with AI tidy-up enabled.
- **Cancel Dictation** — Cancel an active recording or transcription.
- **Search Dictation History** — Search your 50 most recent dictations and copy or paste them.
- **Kalima Status** — View your Kalima version, active speech model, spoken languages, and tidy-up status.

## Local development

```bash
cd integrations/raycast
npm install
npm run dev
```
