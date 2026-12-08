# Kalima design system (first draft, 7 Dec 2026)

The live version is the "Design system" board on the design canvas. This file holds the values for the code.

## Brand

- Mark: B1. Four bars in a pill shape, with two diamond dots (nuqtas) above. Together they form ة, the last letter of كلمة. Fill #F7F6F2 on a near-black squircle.
- Name and big moments (onboarding titles, stats numbers): Alexandria 600. Everything else: SF Pro, with SF Arabic for Arabic.
- The live bar never shows dots: not inside the pill, and not the nuqtas above it. The nuqtas are in the logo only.

## Colour (light / dark)

Black and white, like Wispr Flow and Spokenly (decided 7 Dec). No brand colour in the app. The bar stays monochrome in every state. Links are ink with an underline.

| Token      | Light                              | Dark                          | Use                                                                                           |
| ---------- | ---------------------------------- | ----------------------------- | --------------------------------------------------------------------------------------------- |
| ground     | #F5F6F8                            | #0B0C10                       | window background                                                                             |
| surface    | #FFFFFF                            | #15161B                       | panels, cards                                                                                 |
| sunken     | #ECEEF2                            | #1D1E24                       | fields, tracks, segmented controls                                                            |
| pill       | #131315                            | #131315 (+1px white 10% ring) | dictation bar; bars are warm white #F7F6F2                                                    |
| ink        | #141416                            | #F3F3F5                       | text, primary button                                                                          |
| ink-2      | #5C5C63                            | #A3A3AC                       | secondary text                                                                                |
| ink-3      | #8A8A92                            | #6E6E77                       | hints, placeholders                                                                           |
| mark       | #F7F6F2                            | #F7F6F2                       | logo                                                                                          |
| mac accent | system (#007AFF default)           | system (#0A84FF default)      | focus rings, text caret, checkmarks. Use the user's macOS accent colour, never a brand colour |
| selected   | ink 6%                             | white 8%                      | selected row, checked menu item                                                               |
| red        | #C8372B                            | #FF6B5E                       | delete links only                                                                             |
| line       | ink 8%                             | white 8%                      | inset dividers                                                                                |
| glass      | white 74% + blur 24 + saturate 1.6 | #1E1F25 74%                   | only things that float over other apps                                                        |

## Shape

- Grid: 4 pt. Radii: keys 6, controls 9, cards 14, panels 20, pill 999. Onboarding buttons use 40 pt height and radius 12.
- Depth: flat (rows), raised (panels: 0 1 2 /5%, 0 12 32 /7%), floating (glass: 0.5px ring, 0 16 40 /18%).
- Primary button: ink fill with a grey lip in light mode; a raised light button in dark mode.

## Motion

| Name      | Value                                                                                                                                                                                                                                                                                      | Use                                               |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------- |
| Enter     | 180 ms, spring (back 1.3), 6 pt rise, opacity done by 100 ms                                                                                                                                                                                                                               | bar, chips, menus                                 |
| Exit      | 120 ms, ease-in, no bounce                                                                                                                                                                                                                                                                 | bar leaving as the text pastes                    |
| Press     | 90 ms, scale 0.97                                                                                                                                                                                                                                                                          | buttons, chips, cards                             |
| Hover     | 120 ms fill                                                                                                                                                                                                                                                                                | buttons only, never list rows                     |
| Move      | 240 ms, cubic-bezier(.2,.8,.2,1)                                                                                                                                                                                                                                                           | segment thumbs, sheets, panes                     |
| Switch    | 180 ms, cubic-bezier(.34,1.4,.64,1)                                                                                                                                                                                                                                                        | switch knobs                                      |
| Bar level | rise τ 70 ms, fall τ 140 ms (exponential)                                                                                                                                                                                                                                                  | bars following the voice                          |
| Working   | on release: bars fade in 90 ms; the pill shrinks 96×28 → 64×10 in 200 ms (ease-out cubic); app and style chips fade in 120 ms; a 36 px band of white light (0 → 50% → 0) sweeps left to right every 620 ms until the text is ready; then 130 ms back to the 40×6 handle as the text pastes | after you let go, while it transcribes and tidies |

- Reduce Motion: every move becomes a 120 ms fade.
- Nothing loops forever.

## Where this departs from the design law

- Controls are 32 pt high (the Mac's size), not 48. Onboarding uses 40.
