# Wispr Flow website: measured pill and motion values

Source: wisprflow.ai, read live on 7 Dec 2026 from computed styles, CSS rules and the page's own `flow-stack.js` constants.
This is their marketing re-creation of the Flow bar. It is the closest measurable proxy for the in-app bar we have until the app is installed and recorded.
These numbers are for learning the feel. We do not reuse their code, colours or gradients.

## The pill

- Background `#1A1A1A` (near-black, not pure black), fully round (`border-radius: 100vw`).
- Outer ring: 2–3px light border (`#EEEBE3`) around the black pill, so it reads on any background.
- Padding 5px vertical. Wave area fixed at 72px wide, so the pill doesn't change width as levels change.
- Small mobile variant: 56×30.

## Idle dots → live bars (the signature)

- 10 marks. At rest they are **dots**: 2.25px circles, 2px gap, white at 40% opacity.
- When voice starts they grow into **bars**: 3px wide, 3px gap, height between 3px and 14px, colour warm white `#FFFFEB`.
- Bars follow a fixed bell envelope, so the middle is always tallest:
  `[0.16, 0.42, 0.70, 0.92, 1.00, 0.88, 0.66, 0.46, 0.28, 0.14]` (slightly skewed left, not symmetric, which reads as more organic).
- Dot→bar change: opacity .22s ease, transform .38s and height .45s on `cubic-bezier(.34,1.56,.64,1)` (an overshoot spring), with a **30ms stagger** left to right.
- Simulated audio: each bar is a mix of two sines with random phase plus a travelling wave across the row (`AUDIO_WAVE 0.72` travelling, 0.28 jagged), with a slow envelope; min height 24% of max. So the motion is a smooth wave travelling sideways, never random jitter.

## States and timings

- Pill out: 240ms. Next item in: 300ms after.
- Characters of the label stagger in at **18ms per character**: opacity .2s, transform .28s on the same overshoot curve, starting 160ms after the pill.
- Pill wrapper enters with `transform .3s cubic-bezier(.34,1.56,.64,1), opacity .18s`: opacity finishes well before the scale settles, so it never looks like a fade.
- "Polishing" (AI clean-up) state: an animated conic-gradient ring 2px wide travels around the pill (2.2s linear loop). The text being polished gets a moving gradient fill (3.2s alternate).
- "Done": the ring turns pale (cream sweep), the content scales to 0.4 and fades in .24s, then the dots come back.
- Spinner: 1.6s linear rotation, grey `#71716E`.
- Reduced motion: ring animation off, dot transitions ~0ms.

## Website language

- Warm off-white page, EB Garamond display serif ("Don't type, _just speak._") with italics, Figtree body.
- Sentence-case nav, one primary button. Strong use of a single deep green band.
- Takeaway for us: their in-app UI is calm and black/neutral; the brand around it is warm and editorial. The contrast between the two is part of why it feels premium.
