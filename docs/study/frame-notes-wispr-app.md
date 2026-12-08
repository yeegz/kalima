# Wispr Flow app: frame notes from video

Sources: "Wispr Flow Review 2026" (youtube.com/watch?v=t_nnBqXpodo, 4 months old, 7:13), "Get Started With Wispr Flow" (official, BEWYvMbKAyw, 2 years old, mostly talking head; skipped). Stepped on 7 Dec 2026.

## Hub (main window)

- Warm off-white page, large **serif display headings** (EB Garamond-style) with sans body. Left sidebar: Home, Insights, Dictionary, Snippets, Style, Notes, Settings; small "Flow Pro" card at the bottom of the sidebar.
- **Insights** has three tabs: Your Usage, Your Voice, Leaderboard.
  - Your Usage: words-per-minute with a semicircle gauge ("148 words per minute"), total words this week, "363,550 total words dictated", per-app usage list with real app icons and percentages ("Desktop usage"), and a **streak heatmap** ("19 day streak", GitHub-style grid in deep green).
  - Your Voice: an AI-written portrait of how you speak ("Delegation Mastery … you frequently use voice to map out detailed processes"), quotes of your most-said phrases in serif italics, "Saturday at 5pm" most-active time, with a small hand-drawn character illustration.
- **Dictionary** ("Flow spells the way you do"): a photo banner header, filter chips (Add new word, Wispr Flow, …), a list of words, and an "Add to vocabulary" modal with "Correct a misspelling" toggle (wrong → right pair) and "Share with team".

## Onboarding / Style

- Style is chosen per context with **three side-by-side preview cards** — "Formal." / "Casual" / "Excited!" — each showing the _same_ chat message rendered in that style, with the context's real app icons next to the question ("How do you write your **work messages**?" + Slack, Teams, LinkedIn icons). Short progress dashes at the top; Back / Next at the bottom right.
- Categories as tabs: Personal messages, Work messages, Email, Other, Auto Cleanup (beta).
- Lesson: **show the outcome, don't describe the setting.** No toggles, no jargon — you pick what your message should look like.

## Pricing (context)

- Free: 2,000 words/week desktop, 1,000 on iPhone; custom dictionary and snippets; 100+ languages; privacy mode.
- Pro $15/user/month: unlimited words, Command Mode for editing, team features.
- Enterprise: SOC 2, HIPAA, SSO.

## The Flow bar, frame by frame

Source: official "Intro to Wispr Flow" (youtube.com/watch?v=x6XJIbRksgI, 1 year old, 2:08, 720p ~30fps), 12.0s–17.0s.

- **At rest it never fully disappears.** A tiny dark-grey capsule (about 36×6pt, like the iPhone home indicator) sits docked at the bottom centre just above the Dock. It's a permanent, quiet "I'm here" — no menu-bar hunting.
- **Expand (12.40 → 12.60s, ~6 frames ≈ 200ms):** the handle grows sideways and taller into a solid black pill (~76×24pt) holding a row of ~10 small white dots. At the same time a black label chip fades and rises in above it ("Dictating with Wispr Flow"), on a hover or the first press.
- **Listening:** the dots stretch vertically into white bars driven by the voice, tallest in the middle. Silence collapses them back to dots, so the shape always tells you whether it's hearing you.
- **Processing (after release, ~14.9–15.4s):** the bars fall to dots, and 2–3 small **purple dots** pulse on the right end of the pill. It's the only colour in the whole bar, and it only means "thinking".
- **Collapse (15.40 → 15.53s, ~4 frames ≈ 130ms):** the pill and label drop in opacity together (one frame at ~50%) and shrink back into the handle. Collapse is faster than expand.
- Proportions: pill height ≈ 3× the handle height; dot pitch ≈ 5pt; the pill keeps a fixed width while listening so it never jitters.

## Measured: bar heights per frame while talking

Method: read the video's pixels (37.0s–41.6s of x6XJIbRksgI, 30fps) inside the pill and measured each white bar's height in video pixels. One row per frame. Raw data was 139 frames; the pattern below is what it shows.

| Moment                       | What the 10 bars do (heights in video px)                                                                                                                                                                                                       |
| ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| At rest                      | all `3` — dots                                                                                                                                                                                                                                  |
| Wake-up 37.17–37.40s         | bar 1 rises to 5 first, then bar 2 (≈160ms later). A ripple starts on the left before the whole row responds.                                                                                                                                   |
| Voice arrives 37.43s         | whole row jumps in ~3 frames: `7 7 7 5 5…` → `11 11 13 13 11 11 9 9 9 9`                                                                                                                                                                        |
| Speaking                     | heights 9–21; middle not always tallest; **the peak travels left → right**: at 39.37s the peak is bar 2, 39.47 bar 3, 39.57 bar 4, 39.67 bar 5, then it reappears at the right end and wraps to the left (~1 bar per 80–100ms, ~0.9s per sweep) |
| Between words 38.73s, 39.90s | the whole row dips to 7–11 within 2–3 frames, keeps its shape, then rises again — loudness scales the entire wave                                                                                                                               |
| Frame-to-frame change        | usually ±1–2px, max ~4px: heavily smoothed, never jittery                                                                                                                                                                                       |
| Release 40.73 → 40.77s       | **every bar snaps back to a 3px dot in a single frame** — no decay animation                                                                                                                                                                    |
| Processing 41.13–41.33s      | 2 small marks flicker at the right end (the purple "thinking" dots) for ~0.6s                                                                                                                                                                   |
| Close 41.37–41.43s           | the pill is gone in 2 frames                                                                                                                                                                                                                    |

What this tells us:

1. The wave is **a travelling ripple whose overall height is the voice level**, not one bar per frequency band. That's why it reads as calm and "alive" rather than as an equaliser.
2. Range is ~7× (3 → 21), with a floor of ~9 while speaking, so the bar never looks dead mid-sentence.
3. Release is instant. The user feels "it stopped" in under 35ms.
4. Total release-to-gone: ~650ms including the AI step, which is drawn as tiny dots, not a spinner.
