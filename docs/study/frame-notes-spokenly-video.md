# Spokenly: frame-by-frame notes from their official demo video

Source: "Spokenly: Type 4x Faster with Your Voice", youtube.com/watch?v=TMw81sYg6sg (48s, 720p, ~30fps), stepped frame by frame on 7 Dec 2026.
Times below are video time. One video frame ≈ 33ms. The key-glyph HUD (⌥, ⌘V, ↩) is a screencast overlay added for the video, not part of the app.

## The indicator is a card, not a pill

- A light frosted rounded rectangle (system material, ~12–14px radius, about 300×56pt at rest), centred near the bottom of the screen.
- Header row: **the target app's real icon and name on the left** ("Notes"), the Spokenly mark and name on the right. It tells you where the words will go before you say them.
- Bottom row: a **scrolling level history** of ~40 tiny marks across the full width. Silence is a flat row of dots. Voice turns dots into short rounded bars. New samples enter on the right and scroll left, so the row reads like a timeline of what you just said.
- A small round **chevron button** sits above the card (expands the prompt picker).
- While recording, a faint **warm red glow** rims the card edge. While the AI step runs, the rim turns **blue**. Colour is the only state cue on the frame; everything else stays neutral.

## Enter (8.90s → 9.10s)

- Frame 1: card already visible but ~8px lower and slightly smaller.
- Frame 2 (+66ms): it overshoots a few px above its resting spot.
- Frame 3 (+100ms): settled. So: a ~100ms rise with a small spring overshoot, no fade-from-nothing.
- The red rim fades in over the next ~3 frames (~100ms), after the card has landed.

## Listening (9.6s → 14.7s)

- First ~0.4s after landing: flat dots (no speech yet). Bars appear from the right edge as soon as speech starts (~10.2s) and fill the row by ~11.4s.
- At ~11.4s, the header (app icon + name) is **replaced by live text** ("This is a"). Live text is grey while tentative and turns black when committed. The card **grows taller** line by line as text arrives; it never scrolls sideways.
- When speech stops, the right end of the history flattens back to dots before the key is released (~14.4s), a quiet "I heard you stop" signal.

## Stop and paste (15.10s → 15.20s)

- The card disappears within **one frame** of releasing the key, and the text is pasted (⌘V) at the same moment.
- There is no "processing" or "done" state in plain dictation. **The speed itself is the feedback.**

## AI prompt mode (31s → 35s)

- Clicking the chevron opens a small menu above the card: "⌘0 Main Prompt", "⌘1 Write as email", with a blue checkmark on the selected one. **Each prompt has a keyboard number** so it can be switched without the mouse.
- The chosen prompt then sits as a small chip above the card ("⌘1 Write as email").
- On release: the live text dims to ~40%, a small spinner + "Transcribing…" appears under it, and the rim changes from red to blue. The rewritten text then pastes and the card goes.

## What makes it feel good

1. It shows _where_ the text will go (target app icon) — trust before speaking.
2. Live words appear while you talk, so you never wonder whether it is working.
3. The only colour is a thin rim that means something (red = listening, blue = thinking).
4. Fast exit: release → gone → pasted. No celebration, no lingering.
5. Keyboard numbers on every prompt make power use feel native.

## Measured: the level row while talking

Method: read the video pixels inside the card's bottom row (9.6s–15.2s, sampled every 1/15s) and measured each mark's height in video px. The card is ~272×68 video px; the row holds **30 marks**.

- **It is a scrolling timeline.** The whole pattern shifts **one mark to the left every ~67ms (≈15 marks a second)**, so the row always shows the last ~2 seconds of your voice. A quiet gap between words (`3333`) can be watched sliding from right to left across the row.
- Silence = 3px dots. Speech = 7–12px bars. Range only ~4× (Wispr's is ~7×): calmer, more like a seismograph than a meter.
- Each new mark enters at the right at its measured level and is then **frozen** — marks don't keep wobbling after they're drawn. Calm comes from that: only the newest edge is "live".
- Small noise blips (a single 4px mark) scroll through during silence, so you can see the mic is alive before you speak.
- A 1px jump of the whole row at 11.13s is the card growing taller as the first words replace the app-name header.
- Release: present at 15.13s, gone at 15.20s — **one frame**, text pasted at the same instant.

## Wispr vs Spokenly while talking (side by side)

|                      | Wispr Flow                                                                            | Spokenly                                               |
| -------------------- | ------------------------------------------------------------------------------------- | ------------------------------------------------------ |
| Marks                | 10 bars in a 72px pill                                                                | 30 marks across a 270px card                           |
| What a mark means    | live level shaped by a travelling ripple                                              | one slice of the last 2s of audio                      |
| Motion               | the peak travels left→right and wraps (~0.9s a sweep); whole row scales with loudness | the row scrolls left at ~15 marks/s; old marks frozen  |
| Range                | 3 → 21px (~7×)                                                                        | 3 → 12px (~4×)                                         |
| Silence              | snaps toward dots within ~3 frames                                                    | flat dots keep scrolling                               |
| Shows the target app | no (label chip on hover only)                                                         | yes, real icon + name until the first words replace it |
| Live text            | no                                                                                    | yes, grey while tentative, black when committed        |
| Release              | bars → dots in 1 frame, purple thinking dots ~0.6s, gone in 2 frames                  | gone in 1 frame, pasted instantly                      |
