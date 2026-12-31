# Troubleshooting

## macOS: "Kalima is damaged" or Gatekeeper warning

The Mac app is signed and notarized by Apple, so macOS shouldn't warn about a copy from the [releases page](https://github.com/yeegz/kalima/releases/latest). If it does, delete that copy and download it again from there.

## macOS: using the `fn` / Globe key as your shortcut

macOS reserves the Globe (`fn`) key for Emoji or Input Sources by default. To use `fn` for Hold to talk:

1. Open **System Settings › Keyboard**.
2. Set **Press 🌐 key to** to **Do Nothing**.

## macOS: permissions after an update or reinstall

If your shortcut stops responding or text doesn't paste, toggle **Kalima** off and back on in **System Settings › Privacy & Security › Accessibility** (and **Microphone**), then relaunch Kalima.

## macOS: which permissions Kalima needs

Setup asks for each one with its own button, and the first two are needed.

- **Microphone** and **Accessibility** (setup calls it "Control other apps") are needed: to hear you, to notice your shortcut in every app and to type at the cursor.
- **Computer sound** can be skipped. It's for the others in online meetings, and for suggested answers that listen to a call. It needs macOS 14.2 or later.

If you refused one, its button opens the right page in System Settings. From macOS 27.3 on, control of other apps is a list there: setup shows what to click. You can go on without it, and then your words are copied, ready to paste. Windows only needs the microphone. Linux asks for nothing, but on Wayland the shortcut and pasting need [a few steps](linux.md).

## macOS: shortcuts stopped (Secure Input)

While you type a password, macOS keeps every other app from seeing the keys. That is Secure Input. Sometimes an app leaves it on, and then shortcuts with a letter, a number or Space in them stop. Kalima says so and names the app when macOS tells it which one.

1. Leave the password field, or quit the app Kalima names. The name can be wrong, so try the others below too.
2. In Terminal, turn off **Terminal › Secure Keyboard Entry**. iTerm has the same item in its own menu.
3. Lock the screen and unlock it again.
4. If it stays, log out and back in.

Shortcuts made only of keys like `fn` or Right `⌘` keep working meanwhile, and Kalima takes over most of the others another way until it ends.

## The script doesn't move

- **Look at what the script says.** "Paused", "No microphone" and "No speech model" each name the reason. "Waiting for you" means it hears you talking, but not the words of the script: say the next line, or click the word you're on.
- **Want it to move by itself?** In Scripts › Look, set **What moves the words** to **A steady pace**. It then needs no microphone and no speech model.
- **Words in [brackets]** are shown but not waited for.

## My talk key does nothing while a script is open

While the script follows your voice, Kalima doesn't dictate, or it would type your talk into the app in front. Pause the script (`Ctrl+Option+P`, or `Ctrl+Alt+P` on Windows) or end it, then dictate.

## The script reader's shortcuts

On a Mac they're `Ctrl+Option` and a key, on Windows `Ctrl+Alt` and a key. Scripts lists most of them too.

| Key     | What it does                         |
| :------ | :----------------------------------- |
| `R`     | Start the script you last used       |
| `A`     | Suggest an answer                    |
| `←` `→` | Sentence back or on                  |
| `↑`     | From the top                         |
| `P`     | Pause, or go on                      |
| `W`     | Next view                            |
| `1 2 3` | Lines, one sentence, one word        |
| `D`     | At the top of the screen or floating |
| `B`     | From an answer back to the script    |
| `H`     | Tuck away, or bring back             |
| `X`     | End                                  |

`R` and `A` can be changed in Settings › Shortcuts. If you had already given those keys to something else, the new shortcut starts without any. The others work only while a script is open, and not on Linux, where the start shortcut also ends it.

## A document won't import

Kalima reads `.txt`, `.md`, `.docx`, `.pptx` and `.pdf`, and on a Mac also `.doc`, `.rtf` and `.odt`. A scanned PDF has no text in it to read, and a file with a password has to be unlocked first. A presentation comes in as its speaker notes, or as the text of its slides when it has none. Hidden slides are left out, and so are presentations with macros (`.pptm`).

## The phone can't open the remote

- The phone and the computer have to be on the same Wi‑Fi. Guest, hotel and office networks often keep devices apart: use your phone's hotspot instead, with the computer connected to it.
- If the computer has more than one network, choose the other one beside the code.
- A firewall may ask whether Kalima may accept connections. Allow it for private networks.
- Each code works for one script. After you close the script or press **Disconnect**, turn the remote on again and scan the new code.
- Some phones turn the screen off after a while. The page is back as soon as you wake the phone.

## The script stays where it is, with a language and "No speech model"

The speech model you use can't hear the language the script is written in. In **Models**, download one that can and choose it for that language. For Hebrew, take one of the Whisper models; it hasn't been tried with real Hebrew speech yet. A script at a steady pace needs no model.

## Others can see the script in my recording or shared screen

- Check that **Hide from recordings and shared screens** is on in Scripts or Settings › Privacy. Linux has no way to do this.
- Suggested answers stay visible to others on purpose, and the window says so.
- It was tested on macOS 27 with Apple's own capture, not on older versions of macOS and not in a real Zoom, Meet or Teams call. Look at your sharing app's preview before you present.

## Kalima is missing from my own screenshot

The same setting hides Kalima from screenshots. Turn off **Hide from recordings and shared screens** in Scripts, take the picture and turn it on again.

## No suggested answer

- **"No AI to write it":** on an Apple silicon Mac with macOS 26 or later, turn on Apple Intelligence in System Settings. Anywhere else, run a model in Ollama or LM Studio. Scripts › Answers says which one writes the answers.
- **"No question heard":** Kalima has to be listening when the question is asked, with a script open that follows your voice, or after **Start listening** in Scripts › Answers. A script that's paused or at a steady pace isn't listening. For a question on a call, turn on **Listen to the other side of a call**.
- **"No answer this time":** usually nothing in your notes was close enough to the question. Write one short fact per line under **What Kalima may use**, each ending with a full stop.

Suggested answers stay visible to others in a shared screen, and the window says so.

## A recording misses the others in a call, or uses the wrong microphone

- **The call has to play on the computer's default sound output.** If Zoom or Teams plays on another speaker or headset, choose the same one in the system's sound settings.
- **When the microphone you chose isn't connected**, Kalima uses the system's default one, and says so in the recording. On Linux, versions before 0.4.0 always recorded with the default.

## Bluetooth headsets and AirPods

AirPods can take a moment to switch into microphone mode. Keep **AirPods mode** enabled in Settings › Microphone, or select your built-in microphone if the bar stays flat.

## Windows: SmartScreen warning

Because the Windows NSIS installer is not yet signed with a commercial code-signing certificate, Windows SmartScreen may show "Windows protected your PC" on first run. Click **More info → Run anyway**.

## Windows: portable mode

The Windows installer supports portable mode (`/PORTABLE` or choosing Portable in the installer wizard), which stores settings, history, and models in a `Data` folder beside `kalima.exe`.

## Linux: no tray icon

The tray icon needs a library that some systems don't have: `libayatana-appindicator3-1` on Debian and Ubuntu, `libappindicator-gtk3` on Fedora, `libayatana-appindicator` on Arch. Install it and start Kalima again. GNOME also needs the [AppIndicator extension](https://extensions.gnome.org/extension/615/appindicator-support/) to show any tray icon.

Without the library, Kalima always opens its window at the start, and closing the window quits it. Before 0.4.0 it didn't start at all.

## Debug mode and CLI flags

- Press `Cmd+Shift+D` (macOS) or `Ctrl+Shift+D` (Windows) to toggle Debug mode.
- CLI flags: `--toggle-transcription`, `--toggle-post-process`, `--cancel`, `--start-hidden`, `--no-tray`, `--debug`, `--list-devices`, `--list-models`, `--help`.
