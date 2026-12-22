# What works where

Kalima 0.2.0, December 2026. The same list for programs is in [`platforms.json`](platforms.json).

Kalima is built and used on an Apple silicon Mac. Windows and Linux are built and tested by GitHub's machines, and **nobody has yet sat down with 0.2.0 on a real Windows or Linux computer**. If you do, [tell us how it went](https://github.com/yeegz/kalima/issues).

- **Used**: run on a real computer.
- **Tested**: its automated tests pass on that system. The tests cover the logic, not the microphone or the screen.
- **Built**: it compiles and packages. Nothing more is known.
- **Partly**: works with the limits written below.
- **No**: doesn't work there in 0.2.0.

|                                        | Mac, Apple silicon | Mac, Intel | Windows, x64 | Windows, ARM | Linux, x64 | Linux, ARM |
| :------------------------------------- | :----------------- | :--------- | :----------- | :----------- | :--------- | :--------- |
| **Speech to text**                     | Used               | Built      | Tested       | Built        | Tested     | Built      |
| **Runs on the graphics chip**          | Used               | No         | Built        | No           | Tested     | Built      |
| **Recordings and their notes**         | Used, from files   | Built      | Tested       | Built        | Tested     | Built      |
| **Recording the computer's own sound** | Partly ¹           | Built      | Built        | Built        | No         | No         |
| **Telling voices apart** ²             | Used               | Built      | Built        | Built        | Built      | Built      |
| **Tidying with Apple Intelligence**    | Used               | No         | No           | No           | No         | No         |
| **Tidying with Ollama or LM Studio**   | Used               | Built      | Built        | Built        | Built      | Built      |
| **Change it by talking**               | Tested             | Built      | No ³         | No ³         | Partly ⁴   | Partly ⁴   |
| **Paste where I started**              | Used               | Built      | Partly ⁵     | Partly ⁵     | Partly ⁴   | Partly ⁴   |
| **Reading the screen for context**     | Used               | Built      | Partly ⁶     | Partly ⁶     | Partly ⁶   | Partly ⁶   |
| **Bar sizes and your own colours**     | Used               | Built      | Tested       | Built        | Tested     | Built      |
| **Updates itself**                     | Used               | Built      | Built        | Built        | AppImage   | AppImage   |
| **Signed**                             | By Apple           | By Apple   | Not yet ⁷    | Not yet ⁷    | Updates ⁸  | Updates ⁸  |
| **The app in 29 languages**            | Used               | Tested     | Tested       | Tested       | Tested     | Tested     |

1. Needs macOS 14.2 or later. A long live meeting hasn't been recorded by hand yet.
2. In recordings of up to two hours. Longer ones keep every word, without saying who spoke.
3. Kalima can't read the selected text on Windows in 0.2.0, so it says nothing is selected. The fix is written and waits for a test on a real Windows computer.
4. Needs X11. Wayland doesn't tell apps which window is in front. Kalima never raises a window on Linux: when you've moved on, an edit is copied for you to paste.
5. It can return to the wrong window if you switch while Kalima works. The fix is written and waits for the same test.
6. The window's title only, not what's in the field. Password managers are skipped.
7. Windows may warn you the first time. See [troubleshooting](troubleshooting.md).
8. The updates Kalima downloads are signed on every system. The Linux packages themselves aren't.

## Long recordings

Tried on an M1 Pro Mac with 16 GB, 22 December 2026:

- **An hour of speech, as a file, in the 0.2.0 app.** It was a computer voice reading made-up sentences, which is easier than people talking. All 60 spoken minute markers came back at the right time, and 99% of the words matched. The words took about six minutes and telling the voices apart took one more. The notes are the slow part: Apple Intelligence reads an hour in small pieces, which takes well over ten minutes.
- **Four hours of made-up sound, through the code that cuts a recording into parts.** Nothing was lost or moved, and live recording never held more than 14 seconds in memory. What's recorded is saved to disk as it goes, so a crash should cost at most the last half minute.

Hours of live recording from a real microphone, on battery, with headphones coming and going, is still to be tried.

## Rules for this page

"Built" is never written as "Used". Speeds measured on a Mac are never given as speeds for Windows or Linux.
