# Privacy in Kalima

Speech transcription in Kalima runs locally on your computer. Your audio is never uploaded to Kalima's servers — Kalima has no servers and no telemetry.

## What leaves your computer (and when)

- **Model downloads:** downloading a speech model fetches files from Hugging Face. Once downloaded, transcription works completely offline.
- **Update checks (optional):** if Automatic updates are enabled in Settings › App, Kalima checks `https://github.com/yeegz/kalima/releases/latest/download/latest.json` for signed updates.
- **Website icons (browser tabs, macOS):** when you dictate into a browser tab, Kalima makes a single cookie-free request to `https://<host>/favicon.ico` so the pill and history can show the site's icon instead of the browser's. The icon is cached locally as a 64 px PNG under `favicons/` and never fetched again.
- **Optional AI clean-up:** "Clean up what I say" is off by default. If you configure a cloud LLM provider in Settings with your own API key, the transcribed text (never the raw audio and never on-device screen context) is sent to that provider. The same provider then writes the notes for meetings, lectures and voice notes and answers your questions about them, so their words are sent to it too. Using Apple Intelligence or a local model keeps both text and screen context on your device. Password fields and password managers are never read. On your device, Kalima also uses the text before the cursor to spell names and file names the way they are written there; only the text it pastes is saved to history, never what was on the screen.

## What Kalima stores locally

All app data stays in your system's standard application data directory:

- **macOS:** `~/Library/Application Support/com.yeegz.kalima/`
- **Windows:** `%APPDATA%\com.yeegz.kalima\` (or `Data\` beside `kalima.exe` in portable mode)

Inside that folder:

- `settings_store.json` — your preferences, shortcuts, spoken languages, styles, and personal dictionary, and the details and API keys you gave it. `settings_store.json.bak` beside it is a copy of the last save, used if the file is ever damaged. A damaged file is kept as `settings_store.damaged-<time>.json`, which you can delete
- `history.db` — recent transcriptions (capped at 500 entries by default; can be cleared any time from Settings › Privacy)
- `recordings/` — audio clips for recent entries (kept 14 days by default; can be disabled or cleared in Settings › Privacy). If `history.db` can't be opened, the words of a new dictation wait in a small `.unsaved` file beside its recording, and move to History the next time it opens
- `sessions/` — meetings, lectures and voice notes: their words, notes and speaker names. Their sound is deleted once the words are written, unless you turn on **Keep the sound**. A part that couldn't be transcribed keeps its sound, so you can try again
- `reader.json` — your scripts, how the script reader looks, the notes for suggested answers, writing samples you gave it, and up to 80 suggested sentences you went on to say (Scripts › Answers › Forget clears the last two)
- `favicons/` — locally cached 64 px PNG site icons for browser tabs
- `models/` — downloaded speech models and Silero VAD

Kalima also keeps a log of up to 500 KB (`kalima.log`) for finding problems. It has times, app names, model names and errors in it, not your words, your details or the websites you dictate into. Earlier versions did write your details and snippets there, so 0.4.0 empties such a log when it first opens. Nothing sends the log anywhere.

## The script reader

- **Listening:** while a script is open and follows your voice, or after **Start listening** in Scripts › Answers, Kalima listens to the microphone and turns what it hears into text on your computer. The last half minute of sound is kept in memory only, and neither the sound nor the words go into History. Pausing or ending closes the microphone and drops the sound. A script at a steady pace doesn't use the microphone.
- **Your phone as a remote:** off until you turn it on for the script that is open. Kalima then opens a small page on your local network, at one address, with a new random secret in the code each time. The page can pause, go on, move a sentence and start over, and it shows the state and the time left. It never gets the words of your script, your notes or your history. The connection isn't encrypted, so someone on the same network with the right tools could see those commands, copy the secret and send them too, or put a page of their own in its place. It ends when you press **Disconnect**, turn it off, close the script or quit Kalima, and after 20 wrong guesses of the secret.
- **Importing:** text, Word, PowerPoint and PDF files are read on your computer. Kalima keeps the text, not the file.
- **Suggested answers:** when you press the shortcut, the last half minute of sound is turned into text by your speech model, and Apple Intelligence or a model you run in Ollama, LM Studio or llama.cpp writes the answer, all on your computer. Ollama's cloud models are never used for it. Nothing is sent anywhere, and the question isn't saved. The computer's sound, which has the other side of a call, is heard only if you turn on **Listen to the other side of a call**. macOS asks you for permission first. Kalima checks each suggested sentence against your notes in **What Kalima may use**. Your scripts are never used for answers. Suggested answers stay visible to others in a shared screen.
- **How you talk:** to word an answer the way you talk, Kalima goes by phrases you often use and how long your sentences usually are. It works these out on your computer from your last 100 dictations in History, the writing samples you gave it and the suggested sentences you went on to say. **Learn how I talk** in Scripts › Answers is on by default. Turn it off and it stops reading your dictations and stops keeping those sentences. Samples and sentences it already has are used until you press **Forget**.

## Recordings and shared screens

By default Kalima asks macOS and Windows to leave its windows out of screen recordings and shared screens. **Hide from recordings and shared screens**, in Scripts or Settings › Privacy, turns this off. Screenshots leave them out too.

- **Hidden:** Kalima's own window, with everything in it, the dictation bar and the script.
- **Not hidden:** a suggested answer and the question it's for, for as long as they're on the screen. The window says that others can see it, and an answer may repeat anything in your notes. The script is hidden again when you go back to it.
- **Not covered:** what the system draws for Kalima, such as its menu in the menu bar and the box for picking a file. Nor are your words once they're in another app.
- **Linux** has no way to hide a window, so everything is visible there.

This was tested on a Mac with macOS 27 and Apple's own screen capture. It hasn't been tried on older versions of macOS, in a real Zoom, Meet or Teams call, or on a real Windows computer. [Some developers report](https://github.com/tauri-apps/tauri/issues/14200) that apps can still record hidden windows on macOS 15 and later. Check your sharing app's preview before you present.
