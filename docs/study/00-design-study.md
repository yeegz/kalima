# Design study: what makes the best dictation apps feel crafted, and what we'll do

Written 7 Dec 2026 from the files in this folder. Each claim here is backed by a source in one of those files:

- frame-notes-\*.md: measured frame by frame from the apps' own videos and the Wispr website code.
- wispr-flow.md, spokenly-and-peers.md, raycast-and-mac-craft.md: design studies.
- feature-matrix.md: features compared against Handy.
- models.md: speech and clean-up models.

What we still haven't verified: none of the reference apps has been installed and recorded live. Every timing below comes from video (about 33 ms per frame) or from the Wispr website's own animation code.

---

## 1. What we learned, in one page

**The indicator is the product.** People spend their time with the floating bar, not the settings window. All three leaders put their craft there:

|                 | Wispr Flow                                                                                      | Spokenly                                                                                                    | Raycast 2.0                          |
| --------------- | ----------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | ------------------------------------ |
| At rest         | a tiny grey handle, always docked above the Dock                                                | hidden                                                                                                      | hidden                               |
| While listening | 10 bars in a fixed-width near-black pill; a travelling ripple scaled by loudness; range 3→21 px | a frosted card: the target app's icon and name, then live words; a 30-mark timeline scrolling at 15 marks/s | a glass pill with waveform and timer |
| Colour          | none, except tiny purple "thinking" dots                                                        | a thin rim: red while listening, blue while thinking                                                        | none                                 |
| On release      | bars snap to dots in 1 frame; about 0.6 s of thinking dots; gone in 2 frames                    | gone in 1 frame, pasted at the same instant                                                                 | pastes                               |
| Signature       | the logo _is_ the bars                                                                          | it shows where your words will land                                                                         | it disappears into the Mac           |

**Rules all three follow:**

1. **Truth before beauty.** The bar shows "listening", and the start sound plays, only once the mic is really live. Silence looks flat. A stop is instant.
2. **One shape that changes state.** Never a new window per state. The layout never jumps, and the width stays fixed while levels move.
3. **Calm motion.** The marks are heavily smoothed, moving 1–2 px per frame and never jittering. Only the newest edge is live.
4. **Colour means one thing.** The chrome is monochrome. A single accent appears only for "listening" or "thinking".
5. **Fast in, faster out.** The bar enters in about 100–200 ms with a small overshoot and leaves in 35–130 ms with none. The paste itself is the success state: no confetti, no toast.
6. **Nothing is ever lost.** Audio is kept for retry, a cancel can be undone, and text falls back to the clipboard when there's nowhere to paste.
7. **Show the outcome, not the setting.** Styles are picked by seeing the same message written several ways. The dictionary is a list of "wrong → right" pairs.
8. **Onboarding is your first real dictation.** Mic test with a live meter, then press the hotkey, then practise, then done. Wispr's version runs 21–42 screens and people complain about it. We can beat it on length.

**Where they fall short, which is where we'll stand out:**

- Wispr's bar covered Send buttons for a year, and it uses about 800 MB of memory. We're Tauri: small, and movable from day one.
- Nobody lets you take back the AI rewrite after it pastes.
- Nobody tells you what left your Mac.
- Nobody handles mixed Arabic and English well.
- Spokenly's free "Panel" can feel large. Superwhisper's window is called intrusive.

## 2. Our decisions (my calls, to confirm when we look at directions)

**The bar**

- **One element, four sizes.** Each size grows out of the previous one:
  1. Rest: an optional docked handle, off by default.
  2. Listening: a compact capsule, about 184×40 pt, the same proportions Handy already uses.
  3. Live words: an optional mode that grows upward, line by line.
  4. Notice: an inline message in the same footprint.
- **Our own signature motion.** It must be neither Wispr's bars nor Spokenly's scrolling timeline. See the directions document.
- **It shows where your words will land.** The target app's real icon appears as you start. Spokenly proves this builds trust, and Handy can read the frontmost app.
- **Motion budget:**
  - Enter: 180 ms on a spring, rising 6 pt with a small overshoot; opacity finishes by 100 ms.
  - Stop: instant (1 frame).
  - Thinking state: only if the step takes longer than 300 ms, drawn inside the same footprint.
  - Exit: 120 ms with no bounce, at the same moment as the paste.
  - Reduce Motion: opacity changes only.
- **Colour:** the chrome stays monochrome. One accent means "listening" and one means "thinking", and both stay subtle. No status dots (design law).
- **Movable:** bottom centre, the edges, or near the cursor; remembered per display; "hide for 1 hour" from right-click.

**Sound:** our own short, soft cues, about 80–150 ms with no jingle. Start only when live, stop only if the start sound played, and an even softer cancel. One toggle.

**Onboarding:** five screens, each one action, never a feature tour:

1. Welcome, with the bar animating as the hero.
2. Permissions, shown as cards that tick themselves when granted.
3. Mic test: "Say something" with the real bar moving.
4. Pick and press your hotkey, then dictate a sentence into a practice field.
5. Done. The model downloads in the background, and Apple's built-in speech covers the wait.

**Main window:** light and dark, neutral surfaces, real app icons, history you can search, and stats (words per minute, words dictated, time saved). Styles are picked by example. The dictionary is "wrong → right".

**Features to add on top of Handy** (from feature-matrix.md, "Must-have"):

- AI clean-up that works well with no setup
- Word replacements and snippets
- A writing style per app
- Editing selected text by voice
- The current app and selected text passed to the AI
- History search, plus "paste last" and "retry last"
- Local stats

**Stand-out features, all ours:**

- **"Undo polish":** one key swaps the AI-rewritten text back to what you actually said.
- **"Where did my words go?":** a per-dictation note showing what left the Mac.
- **Mixed Arabic and English dictation.**
- **Fix the last dictation by voice** without selecting it.

**Models** (from models.md; I'll time them on this Mac before choosing defaults):

- Default for English: Parakeet Unified EN.
- Fastest: Parakeet 110M.
- Most accurate: Qwen3-ASR 1.7B.
- Arabic: Cohere Transcribe Arabic.
- Instant first run: Apple SpeechAnalyzer while the real model downloads.
- Clean-up: Apple Intelligence on the Mac, or a fast cloud model.
- Also fix the `<transcript>` tag bug at `src-tauri/src/actions.rs:162`.

## 3. Where this departs from the design law

The brief is calm black and white. The design law says sparse minimalism reads as "dead". The two fit together like this:

- The tool stays quiet.
- Depth comes from material: real glass or frost, soft diffused shadow, a top-edge highlight.
- Life comes from the one signature motion.
- The brand (website, onboarding hero, icon) carries the warmth, the way Wispr's editorial brand wraps a monochrome tool.

Raycast's "no hover highlights" rule applies to rows in the main window. Buttons still get the design law's hover, press and focus states.
