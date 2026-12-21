# Type and colour, measured live (21 Dec 2026)

Read from computed styles and `document.fonts` on wisprflow.ai/notetaker and granola.ai. Marketing sites, but both apps reuse the same faces in-product (Wispr's hub uses the serif for titles; Granola's note titles use its serif). For learning the system, not copying it.

## Wispr Flow

| Role                | Face                     | Size / line height / tracking  | Weight  | Colour                                  |
| ------------------- | ------------------------ | ------------------------------ | ------- | --------------------------------------- |
| Display (h1)        | EB Garamond              | 96 / 91.2 (0.95) / −2.88 (−3%) | 400     | #1A1A1A                                 |
| Display accent      | EB Garamond **italic**   | same                           | 400     | same; the second line of every headline |
| Section (h2)        | EB Garamond              | 75 / 71.25 / −2.25 (−3%)       | 400     | cream on a dark green band              |
| Sub-section (h3)    | EB Garamond              | 48 / 52.8 (1.1)                | 400     | #000                                    |
| UI, nav, buttons    | Figtree                  | 16 / 16                        | 600     | nav at 70% ink                          |
| Body                | Figtree                  | 14–16 / 1.3                    | 400–500 |                                         |
| In-app speaker name | Figtree, small caps feel | ≈0.75× body, +0.5px tracking   | 600     | per-speaker colour                      |
| In-app bubble text  | Figtree                  | body / 1.5                     | 500     | #30302F on #F5F4F0, radius ≈ 1× body    |
| In-app tab          | Figtree                  | body                           | 600     | inactive #71716E, active #30302F        |

- Page ground **#FFFFEB** (warm cream, not white). Ink **#1A1A1A**. Secondary grey **#71716E**.
- Primary CTA: lilac **#F0D7FF** fill, **2px #1A1A1A border**, radius 12, padding 16×24, no shadow. Outlined and flat, like a sticker.
- Speaker palette (from the transcript mock): teal #247872, violet #965ACE, orange #FFA946, ochre #D7892A, rose #DD6582, lilac #C9A2EF, pink #FFBCF2. Saturated mid-tones, readable on cream.
- Rhythm: display tracking −3%, line height under 1.0; UI type is heavier (600) than body (400–500) so controls read as controls.

## Granola

| Role               | Face             | Size / line height / tracking   | Weight | Colour                                                                    |
| ------------------ | ---------------- | ------------------------------- | ------ | ------------------------------------------------------------------------- |
| Display (h1)       | Quadrant (serif) | 68 / 63.24 (0.93) / −1.36 (−2%) | 400    | #292929                                                                   |
| Section (h2)       | Quadrant         | 48 / 48 (1.0)                   | 400    | #0E0F0C                                                                   |
| Subtitle           | Melange (sans)   | 20 / 28                         | 400    | #0E0F0C                                                                   |
| Note title in app  | Quadrant         | 20 / 28                         | 400    | #292929                                                                   |
| AI section heading | Melange          | body                            | 600    | transparent text with a moving gradient fill (the "being written" reveal) |
| Your own notes     | Melange          | body / 1.6                      | 400    | #292929 (AI text is lighter grey)                                         |
| Pill label         | Melange          | 13 / 16 / +0.13                 | 400    | #72726E                                                                   |

- Ground white; ink is never pure black (#292929, #0E0F0C). Primary CTA is a deep olive pill with white text.
- Faces loaded: Melange 300/400/500/600, Quadrant 400. One serif weight only: hierarchy comes from size, not weight.

## Shared pattern (both leaders)

1. **A serif for titles and moments, a sans for everything you operate.** Meeting titles are set in the serif, so each note feels like a document, not a database row.
2. **One serif weight (400), tight tracking (−2 to −3%), line height below 1.0** for display sizes.
3. **Near-black ink and a warm or neutral ground**, never pure #000 on #FFF.
4. **Colour only means something:** speaker identity, the single CTA, the "AI is writing" gradient. Everything else is ink and greys.

## Kalima today, for comparison

From `docs/study/01-design-system.md` and `src/App.css`: Alexandria 600 for the name and big moments, SF Pro / SF Arabic for UI, black-and-white palette with no brand colour, system accent for focus. Kalima has no serif and no per-speaker colour system yet, because it has had no documents or multi-speaker surfaces. Meetings and notes will need both.
