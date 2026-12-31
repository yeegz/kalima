# What works where

Kalima 0.4.0, December 2026. The same list for programs is in [`platforms.json`](platforms.json).

Kalima is built and used on an Apple silicon Mac. Windows and Linux are built and tested by GitHub's machines, and **nobody has yet sat down with 0.4.0 on a real Windows or Linux computer**. If you do, [tell us how it went](https://github.com/yeegz/kalima/issues).

- **Used**: run on a real computer.
- **Tested**: its automated tests pass on that system. The tests cover the logic, not the microphone or the screen.
- **Built**: it compiles and packages. Nothing more is known.
- **Partly**: works with the limits written below.
- **No**: doesn't work there in 0.4.0.

|                                        | Mac, Apple silicon | Mac, Intel | Windows, x64 | Windows, ARM | Linux, x64 | Linux, ARM |
| :------------------------------------- | :----------------- | :--------- | :----------- | :----------- | :--------- | :--------- |
| **Speech to text**                     | Used               | Built      | Tested       | Built        | Tested     | Built      |
| **Runs on the graphics chip**          | Used               | No         | Built        | No           | Tested     | Built      |
| **Recordings and their notes**         | Used, from files   | Built      | Tested       | Built        | Tested     | Built      |
| **Recording the computer's own sound** | Partly ¹           | Built      | Built        | Built        | No         | No         |
| **Telling voices apart** ²             | Used               | Built      | Built        | Built        | Built      | Built      |
| **Tidying with Apple Intelligence**    | Used               | No         | No           | No           | No         | No         |
| **Tidying with Ollama or LM Studio**   | Used               | Built      | Built        | Built        | Built      | Built      |
| **Change it by talking**               | Tested             | Built      | Built ³      | Built ³      | Partly ⁴   | Partly ⁴   |
| **Paste where I started**              | Used               | Built      | Built ⁵      | Built ⁵      | Partly ⁴   | Partly ⁴   |
| **Reading the screen for context**     | Used               | Built      | Partly ⁶     | Partly ⁶     | Partly ⁶   | Partly ⁶   |
| **Script reader** ⁹                    | Used, from files   | Built      | Built        | Built        | Partly ¹⁰  | Partly ¹⁰  |
| **Hidden from screen recordings** ¹¹   | Used               | Built      | Built        | Built        | No         | No         |
| **Phone as the script's remote** ¹²    | Tested             | Built      | Built        | Built        | Built      | Built      |
| **Suggested answers** ¹³               | Used, from files   | Built      | Built        | Built        | Built      | Built      |
| **Bar sizes and your own colours**     | Used               | Built      | Tested       | Built        | Tested     | Built      |
| **The bar in the notch** ¹⁴            | Used               | Built      | No           | No           | No         | No         |
| **Updates itself**                     | Used               | Built      | Built        | Built        | Built ⁸    | Built ⁸    |
| **Signed**                             | By Apple           | By Apple   | Not yet ⁷    | Not yet ⁷    | Updates ⁸  | Updates ⁸  |
| **The app in 29 languages**            | Used               | Tested     | Tested       | Tested       | Tested     | Tested     |

1. Needs macOS 14.2 or later, and your permission: Kalima asks during setup or when the first online recording starts. It records what the computer plays, never the screen. A long live meeting hasn't been recorded by hand yet.
2. In recordings of up to two hours. Longer ones keep every word, without saying who spoke. Since 0.3.0 this also happens while a recording runs, for up to eight people in each of the room and the call. Measured on made-up meetings and one public recording, not on many real rooms.
3. New on Windows in 0.2.1. It reads the selected text through UI Automation, and hasn't been tried on a real Windows computer yet.
4. Needs X11. Wayland doesn't tell apps which window is in front. Kalima never raises a window on Linux: when you've moved on, an edit is copied for you to paste.
5. Since 0.2.1 it remembers the window you started in. It hasn't been tried on a real Windows computer yet. In a browser with several windows, it returns to the browser, not always to the same window.
6. The window's title only, not what's in the field. Password managers are skipped.
7. Windows may warn you the first time. See [troubleshooting](troubleshooting.md).
8. The updates Kalima downloads are signed on every system. The Linux packages themselves aren't. The AppImage, the `.deb` and the `.rpm` update themselves. With the last two that's new in 0.4.0, so 0.4.0 has to be installed by hand once, and nobody has tried the update after it yet.
9. New in 0.4.0. Run on the Mac with recorded speech, not yet with a person reading a long talk. A speech model you use has to hear the script's language, and the script says so when none does. For Hebrew that means a Whisper model, and Hebrew hasn't been tested with real speech. At a steady pace it needs no microphone and no speech model.
10. Only the shortcuts that start it and suggest an answer work on Linux, and there the first also ends it. The rest is done with the buttons on the script. On Wayland the system decides where the window sits.
11. Kalima's window, the dictation bar and the script. Tested on macOS 27 with Apple's own capture, not on older versions and not in a real Zoom, Meet or Teams call. [Some developers report](https://github.com/tauri-apps/tauri/issues/14200) that apps can still record hidden windows on macOS 15 and later. Windows can leave a window out since Windows 10 version 2004, and this hasn't been tried on a real Windows computer. Linux has no way to do it. Suggested answers stay visible on purpose. [What is hidden and what isn't](privacy.md#recordings-and-shared-screens)
12. A page in the phone's browser, on the same Wi-Fi, opened with a code. It never gets the words of the script. Tested with real connections, in Chromium and in macOS's own WebKit. It hasn't been opened on a real phone.
13. Written by Apple Intelligence on an Apple silicon Mac with macOS 26 or later, or by a model you run in Ollama, LM Studio or llama.cpp on the same computer. Ollama's cloud models are never used. Apple Intelligence was run with recorded questions, not in a real conversation. The others were tested only against a stand-in server, not a real Ollama or LM Studio. On Linux it hears your microphone only, not the other side of a call. Suggested answers stay visible to others in a shared screen, and the window says so. Still being improved.
14. On a Mac without a notch, or on another screen, it comes out of the top edge. While a script is up there, the bar goes to the bottom. It uses a part of macOS that Apple doesn't document to stay in front of other notch apps; without it the bar still works, but such an app can cover it. Not tried with two real screens, over full-screen apps, or next to another notch app that is running.

## Long recordings

Tried on an M1 Pro Mac with 16 GB, 22 December 2026:

- **An hour of speech, as a file, in the 0.2.0 app.** It was a computer voice reading made-up sentences, which is easier than people talking. All 60 spoken minute markers came back at the right time, and 99% of the words matched. The words took about six minutes and telling the voices apart took one more.
- **Notes for a 33-minute talk, with Apple Intelligence, in the 0.2.1 code.** They are now read while the recording goes on, and were ready 41 seconds after it ended. For a file there is nothing to read ahead of, so notes take longer: a file of about four minutes had its notes under two minutes after its words. An hour hasn't been timed again.
- **Four hours of made-up sound, through the code that cuts a recording into parts.** Nothing was lost or moved, and live recording never held more than 14 seconds in memory. What's recorded is saved to disk as it goes, so a crash should cost at most the last half minute.

Hours of live recording from a real microphone, on battery, with headphones coming and going, is still to be tried.

## Rules for this page

"Built" is never written as "Used". Speeds measured on a Mac are never given as speeds for Windows or Linux.
