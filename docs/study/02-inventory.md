# Everything Kalima has to cover (7 Dec 2026)

This maps every screen, setting and system in Handy to where it lives in Kalima, plus what Kalima adds. The designs (canvas boards) and the build plan both follow this list. Nothing in Handy is dropped without a reason written here.

## 1. Onboarding (Handy: `src/components/onboarding`)

| Handy step                                                                                                          | Kalima screen  | What changes                                                                              |
| ------------------------------------------------------------------------------------------------------------------- | -------------- | ----------------------------------------------------------------------------------------- |
| Welcome: pick languages, app language, Chinese script                                                               | 1 Welcome      | Bar hero animation; language chips; Arabic + English shown first for mixed dictation      |
| Permissions: Microphone, Accessibility, "welcome back" after relaunch                                               | 2 Permissions  | Cards that tick themselves; macOS 27 calls Accessibility "Device Control and Data Access" |
| Model: 3 picks (Recommended, Faster, More accurate), "Show all N", grades, download in background, pause and resume | 3 Speech model | Same logic; new list design; download strip stays at the bottom of every later screen     |
| Demo: hold vs tap, change shortcut                                                                                  | 4 Shortcut     | Pick hold or tap; record keys; conflicts explained                                        |
| TryIt: practise in a note, mascot, slow-model hint, "nothing landed"                                                | 5 Try it       | No mascot (Handy brand); the real bar; plain hints                                        |
| (none)                                                                                                              | 6 You're set   | Where the menu bar icon is; model status; Apple speech covers the wait                    |
| ModelMigration, LinuxGuide, StandaloneScreens                                                                       | kept as states | Restyled only                                                                             |

States to design: download checking, downloading (speed, time left), paused, failed + retry, ready; permission waiting, denied, granted; no languages picked; a language no model hears well.

## 2. The bar (Handy: `src/overlay`, `overlay.rs`)

Rest handle (off by default), listening (app chip + style chip + bars), live words (optional), working (shrinks to 64×10 with a light sweep), pasting, notice (inside the pill), loading model, cancelled. Positions: bottom, top, near cursor. Settings already in Handy: `overlay_position`, `overlay_style`, show overlay.

## 3. Main window

Handy's sidebar: General, History, Models, Advanced, Post Process, Debug (hidden), About.
Kalima's sidebar (one home per idea):

| Kalima section | Contains (Handy settings it absorbs)                                                                                                                                                          | New in Kalima                                                                                                   |
| -------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Home           | History list, search, copy, delete, save, retranscribe, transcribe a file (drag and drop), recordings                                                                                         | Stats (words, words a minute, time saved), paste last, retry last, "Undo polish", "What left your Mac" per item |
| Styles         | Post-processing on/off, provider, API key, base URL, model, prompts, the clean-up hotkey                                                                                                      | Styles picked by example; a style per app; Apple Intelligence as the default with no setup                      |
| Dictionary     | `custom_words`, filler word removal, custom filler words, word correction threshold                                                                                                           | "When I say → Write" replacements; snippets                                                                     |
| Models         | Models list (on this computer / for your languages / untested), download, delete, cancel, legend, rescan, retired notice, languages, language detection, translate to English, Chinese script | Timed on this Mac, not on a test laptop                                                                         |
| Settings       | see below                                                                                                                                                                                     |                                                                                                                 |

Settings groups:

- **Shortcut:** bindings, hold or tap (`shortcut_activation`), hold threshold, keyboard implementation (debug).
- **Microphone:** device, channel, clamshell mic, always-on mic, AirPods mode, mute while recording, extra recording buffer.
- **Bar:** show bar, position, style, live words.
- **Sound:** feedback on/off, sound theme, volume, output device.
- **Pasting:** paste method, typing tool, external script, clipboard handling, auto-submit + key, trailing space, paste delays, reliable paste.
- **Privacy:** history limit, keep recordings for (`recording_retention_period`), what leaves the Mac, delete all history.
- **App:** start at login, start hidden, menu bar icon, app language, theme, update checks, show what's new.
- **Advanced:** acceleration + GPU device, voice activity detection + backend, long-form chunking, model unload timeout, lazy stream close, experimental features, data folder, logs.
- **About:** version, check for updates, licence, "Built on Handy by CJ Pais".
- **Debug** (Cmd+Shift+D only): log level, live log, keyboard diagnostic, paste delay, recording buffer, onboarding preview, what's new preview, language detection window.

## 4. Menu bar (Handy: `tray.rs`, `TrayPanel.tsx`)

Handy's tray: Settings, Check for Updates, Copy Last Transcript, Unload Model, Model submenu, Language submenu, Quit, Cancel, Secure Input warning.
Kalima: a small panel with:

- the last dictation (copy, paste again, undo polish);
- the style and language for now;
- the model and its status;
- notices;
- links to Settings and Quit;
- Cancel while recording.

## 5. Systems (backend)

Kept from Handy: audio capture, VAD, transcription (transcribe-cpp), model manager (download, resume, verify, delete), history (SQLite), settings store, shortcuts (rdev), notices, overlay window, tray, updater, CLI flags, single instance, i18n.

To build for Kalima:

- Rename everything: bundle id, product name, icons, tray, strings, data folder migration.
- Clean-up: fix the `<transcript>` tag bug (`actions.rs:162`); Apple Intelligence provider; per-app styles from the frontmost app; selected-text context.
- Dictionary: replacements and snippets applied after transcription.
- Stats: words, words a minute, time saved, stored locally.
- Undo polish: keep the raw transcript next to the cleaned text; a shortcut swaps them in place.
- What left your Mac: log per dictation, with provider, bytes and whether audio or text was sent.
- Mixed Arabic and English: a model choice and a language setting.
- The bar: rebuild the overlay to the new design, including the app chip (frontmost app icon), the style chip and the working sweep.
- Timing models on this Mac for the speed grades.
