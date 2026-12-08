# Wispr Flow logo: how it's built

Source: their own logo file `Flow_Logo-black.svg` (from wisprflow.ai, read 7 Dec 2026). Measured from the SVG paths; the file itself is theirs and isn't copied here.

## Geometry

- Canvas 446×125. The mark sits on the left (126 wide) and the wordmark "Flow" on the right.
- **Five bars, all 18 wide, fully rounded (radius 9), 9 apart.** The gap is half the bar width.
- Heights and positions (top → bottom):
  - Bars 1 and 5: full height, 0 → 124.
  - Bars 2 and 4: 55 tall, **sitting low** (57 → 112).
  - Bar 3: 83 tall, **floating in the middle** (20 → 103).
- Because the short bars sit low and the middle one floats, the silhouette reads as a **W** and as a sound wave at the same time. It is not a baseline-aligned equaliser.
- Mirror-symmetric. One colour (#1A1A1A).
- Wordmark: a custom geometric sans with a single-storey feel. The "l" has a squared foot that kicks right, and the "w" has flat pointed joins. Cap height is about 75% of the mark's height.

## What works

1. Logo, app icon and Flow Bar are one idea: the bars in the bar are the bars in the logo.
2. It hides a letter inside a common symbol, so it's ownable without being complicated.
3. It holds up at 16px: five thick strokes with big gaps.

## What's weak (and where Kalima can be different)

1. **Audio bars are the most common voice-app symbol.** Spokenly, Superwhisper and dozens of App Store dictation apps use waveform bars. Only the hidden W makes Wispr's its own.
2. The rounded bar is a generic UI shape, with no cultural or calligraphic root.
3. It says "audio", not "words". It describes the input, not what you get.

## Direction for Kalima

- Root the mark in **Arabic calligraphy's nuqta**: the rhombic dot made by a cut reed pen (qalam). Calligraphers measure every letter in nuqtas (an alif is a set number of them tall). So "the dot that measures every word" is a real, specific story, and no voice app uses it.
- Mark: ة (ta marbuta, the last letter of كلمة): a pill built from bars, with two nuqtas above. Variants: four bars (pick), seven bars, hollow loop with bars inside.
- In the product: no dots inside the pill while it works. While tidying, the bars rise into the logo's pill outline, a light passes across (only if tidying takes longer than 300 ms). No dots above the bar: the two nuqtas are in the logo only.
- Wordmark in **Alexandria** (Google Fonts), an Arabic and Latin family by the Egyptian designer Mohamed Gaber, so "Kalima" and "كلمة" share one voice.
