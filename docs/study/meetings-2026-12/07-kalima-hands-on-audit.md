# Kalima hands-on audit (v0.1.10), 21 Dec 2026

Inspected the real React UI in the dev harness (`harness/index.html?showcase=1&theme=dark`, the app's own code against fixtures) because the installed app's WebKit window does not paint while in the background. Screens: Home, Home row expanded, Styles, Dictionary, Settings › Shortcuts. Frames are in `frames/kalima-*.jpg`.

## What is strong already

- **Home** is calm and fast to read: day-grouped rows, real app icons, mixed Arabic and English rendered with correct direction per line, an "Enhanced" chip only where AI changed the text, time and duration on every row. The top-right stat chip rotates between "About 1 h 52 min saved" and "4,812 words this week" over a 7-day mini bar chart.
- **Styles** copies the best idea from Wispr's onboarding: three cards showing the same message as Formal, Casual and Very casual, chosen per category (Personal messages, Work messages, Email, AI and code, Everything else), plus per-app overrides and a clear "Who tidies it up" chooser (Apple Intelligence, a model on this Mac, a cloud provider), each with an honest one-line privacy note.
- **Dictionary** reads as "Kalima hears → It writes", including Arabic, plus a filler-word list with Arabic fillers.
- **Shortcuts** has thoughtful extras nobody else ships together: Paste the last dictation, Swap to what I said, Switch language, Hold threshold.

## Gaps found by using it

| #   | Gap                                                                                                                                                                                                                                                  | Why it matters                                                                                                |
| --- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| 1   | **No long-form capture at all.** No meeting, lecture or "leave the mic open" session; no system-audio capture; "Transcribe a file" is the only long-audio path.                                                                                      | This is now table stakes: Wispr Notetaker, Granola, Superwhisper, Spokenly and MacWhisper all have it.        |
| 2   | **No notes surface.** Everything is a one-line dictation row. There is no place to keep a thought, a list or a session with structure.                                                                                                               | Wispr has Notes/Scratchpad, Monologue has Voice Notes, Granola is a notepad.                                  |
| 3   | **History is a log, not a library.** Audio replay exists (`AudioPlayerGroup` in `HomePage.tsx`; the harness had no audio files, so it did not show), but there is no star or pin, no tags or folders, no export, and no "re-run with another style". | VoiceInk and Superwhisper re-process; Wispr has folders. Without these, history stops mattering after a week. |
| 4   | **Integrations are invisible in the app.** The MCP server, Raycast extension and CLI exist but nothing in Settings mentions them or helps set them up.                                                                                               | Wispr and Granola sell MCP on their homepages. Kalima has it and hides it.                                    |
| 5   | **No insights page.** Only the rotating week line (words, time saved, pace). No streak, top apps, most active time, filler coaching or "your voice" portrait.                                                                                        | Wispr's Insights tab is a retention engine; all of it can be computed locally.                                |
| 6   | **Dictionary learns only when asked.** A manual "learn this correction" flow exists (`LearnCorrection.tsx`), but nothing notices your edits after paste and offers "add X → Y?".                                                                     | Wispr, Willow and VoiceInk all learn from edits.                                                              |
| 7   | **Lots of unused space.** Home, Styles and Dictionary leave the bottom half of a 980×680 window empty.                                                                                                                                               | Room for a "Sessions" strip, a weekly card or quick actions without crowding.                                 |
| 8   | **Small polish:** the "Personal messages" tab in Styles wraps onto two lines while the other tabs sit on one.                                                                                                                                        | Breaks the even rhythm of the tab bar; shorten to "Personal" or let the bar size tabs to content.             |

## Harness notes (dev only)

- On the first load the page stayed blank until `src/main.tsx` was imported a second time from the console. Looks like a mount race in `harness/main.ts` (top-level `await import` right after `mockIPC`). Worth a look so README captures are reliable.
- The harness fixtures add missing bindings but not `edit_selection`, so Voice Edit does not appear in Settings › Shortcuts in the harness (the real app's settings defaults do include it at `ctrl+option+e` / `ctrl+alt+e`).
