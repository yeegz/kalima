# Design language and motion spec v2: meetings, sessions, notes, insights

Written 21 Dec 2026 for Kalima v0.1.10 (branch state at commit `374ddb4a`). This is a spec: no code was changed.

**What this is built on**

- `~/Documents/YOUSOF-DESIGN-LAW.md`, `AGENTS.md`, `docs/study/00-design-study.md`, `01-design-system.md`, `05-depth-motion-polish.md` (sections 0, 4, 6, 8), the two Wispr frame-note files, and this folder's `06`, `07` and `10`.
- The frames in `frames/`. I looked at `kalima-home-dark`, `kalima-styles-dark`, `kalima-settings-dark`, `wispr-app-note-window-transcript`, `wispr-nt-03` and `wispr-nt-04`, `wispr-video-whatdidimiss-15fps`, `wispr-video-iphone-live-bar`, `wispr-video-brief-recording-summary`, `wispr-app-hub-windows`, `granola-02-enhancing` and `granola-03-enhanced`.
- The real code: `src/App.css`, `src/styles/kalima-tokens.css`, `src/styles/theme.css`, `src/components/shell/shell.css` and `board.css`, `src/overlay/RecordingOverlay.{tsx,css}`, `src/components/shared/KalimaBar.tsx` and `kalimaBar.css`, `src/pages/home/home.css`, `src/pages/styles/styles.css`, and `package.json`.
- New evidence gathered for this spec (section 9 lists the commands):
  - Font licences and scripts from Google Fonts' own `METADATA.pb` files. File sizes from the jsDelivr data API.
  - Two type specimens rendered in headless Chromium at 2x, light and dark. I looked at the screenshots.
  - A speaker palette built and scored with a script: WCAG contrast plus simulated protanopia, deuteranopia and tritanopia (Machado 2009).
  - CSS feature support from MDN browser-compat-data 8.1.14.

**Labels.** MEASURED means I read it from code, a screenshot or a script output in this session. INFERRED means it is my judgement. Section 10 lists what is not verified.

---

## 1. Audit: Kalima's design language against Wispr Flow and Granola

### 1.1 Scorecard

| Area              | Wispr Flow (measured in 06 and 10)                                                | Granola (measured in 06 and 10)                           | Kalima today (MEASURED in code and frames)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | Verdict                                                                                   |
| ----------------- | --------------------------------------------------------------------------------- | --------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| Faces             | EB Garamond for titles, Figtree for UI                                            | Quadrant (serif) for titles, Melange for UI               | Four voices: SF Pro for the UI (`shell.css:11-15`), Alexandria 600 for the wordmark and page titles (`shell.css:3-4, 53-58, 209-217`), SF Pro Rounded as Tailwind `--font-display` for onboarding, keycaps and grade chips (`App.css:44-46`), and SF Pro Text in the pill (`RecordingOverlay.css:9-10`). No serif.                                                                                                                                                                                                                     | Behind. There is no document voice, and there is one face too many.                       |
| Display rhythm    | Serif 400, tracking -3%, line height under 1.0                                    | Serif 400, tracking -2%, line height 0.93 to 1.0          | Alexandria 600, 25/32, -0.015em (`shell.css:209-217`). Onboarding title 26 at weight 650 (`OnboardingShell.tsx:218`).                                                                                                                                                                                                                                                                                                                                                                                                                  | Fine for the app's own pages. Titles drift between 25 and 26 px and weights 600 and 650.  |
| Type scale        | One scale                                                                         | One scale                                                 | Two scales: onboarding tokens 26/17/15/13/12/11 at a 15 px root (`App.css:54-60`), and the main window's hand-set 25/17/13/12/11 px in `shell.css` and `board.css`.                                                                                                                                                                                                                                                                                                                                                                    | Inconsistent. Unify (section 2.4).                                                        |
| Arabic            | Not a focus                                                                       | Not a focus                                               | Mixed Arabic and English rows render with the right direction per line (`kalima-home-dark.jpg`). `dir="auto"` is used in Dictionary. But there is **no `:lang(ar)` rule anywhere in `src/`** (`rg` found none), so the -0.015em title tracking and Latin line heights also apply to Arabic.                                                                                                                                                                                                                                            | Ahead in behaviour, behind in typesetting.                                                |
| Ground and ink    | Cream `#FFFFEB`, ink `#1A1A1A`                                                    | White, ink `#292929`                                      | `#F5F6F8` / `#0B0C10` ground, `#141416` / `#F3F3F5` ink (`kalima-tokens.css:87-90, 126-129`). Dark mode is a real tinted near-black with lit surfaces.                                                                                                                                                                                                                                                                                                                                                                                 | **Ahead.** It is the only one of the three with a crafted dark mode.                      |
| Grey inks         | `#71716E`                                                                         | `#72726E`                                                 | `--ink3` is `#6B6B73` light and `#8C8C96` dark. That clears 4.5:1 on every surface (MEASURED: 4.55 on sunk, 4.88 on ground; 4.82 on the dark popover). It is better than the design doc's original `#8A8A92`.                                                                                                                                                                                                                                                                                                                          | Ahead.                                                                                    |
| Colour discipline | Colour only for speakers, the CTA and the "writing" gradient                      | Colour only for the CTA and the AI-text grey              | The design system says the bar is monochrome in every state, and the accent is only for focus. The code breaks this in four places: (1) the pill's AI state is a hard-coded blue `#0A84FF` crest and fill (`KalimaBar.tsx:40`, `kalimaBar.css:35-39, 53-58`); (2) a teal "Enhanced" chip (`home.css:116-138`); (3) an accent-tinted clock tile and today's week bar (`board.css:1219, 1279-1282`); (4) a hard-coded green `#1E9E5A` for download done (`shell.css:320, 327`; `board.css:1730, 1820`) next to the `--color-moss` token. | Drifted. Fix it before adding speaker colour (section 3).                                 |
| Spacing           | 4 pt-ish                                                                          | 4 pt-ish                                                  | The 4 pt grid mostly holds. There are odd values: sidebar 208 (the spec says 212), page padding 26/30/30 (the spec says 32/36/40), and nav gap 9.                                                                                                                                                                                                                                                                                                                                                                                      | Minor.                                                                                    |
| Radii             | Pill 999, cards about 12                                                          | Cards about 12 to 16                                      | Two ladders. Tailwind: panel 16, card 12, control 10, chip 6 (`App.css:62-65`). Shell: navbtn 8, sfield 8, dl-card 10. Pill card 14 (`RecordingOverlay.css:302`), pill menu 12.                                                                                                                                                                                                                                                                                                                                                        | Pick one ladder: 6 / 8 / 12 / 16 / 999 (05 §8.3).                                         |
| Depth             | Flat cream, sticker-style buttons with 2 px borders                               | Flat                                                      | Real elevation tokens: raised, lift, pop, float with top highlights in dark (`kalima-tokens.css:101-120`). The pill is a lit capsule with a ring, top highlight, contact shadow and a glow that follows the voice (`kalimaBar.css:12-23`).                                                                                                                                                                                                                                                                                             | **Ahead**, clearly.                                                                       |
| Pill material     | Solid near-black                                                                  | Light pill                                                | The capsule is solid. But the chips, menu, card and notice use `backdrop-filter: blur(24px)` (`RecordingOverlay.css:165, 240, 304, 339`) in a transparent Tauri window. 05 §0 cites tauri#15512: that cannot blur the desktop, so they show as flat translucent fills. Not checked on screen this session.                                                                                                                                                                                                                             | A risk. Make them solid.                                                                  |
| Icons             | Thin outline, some sparkle                                                        | Minimal                                                   | Own glyph set at 1.25 stroke (`shell.css:109-131`), with real app icons in rows and chips. Custom drawn nib and muted-mic glyphs in the pill (`RecordingOverlay.tsx:126-163`). lucide-react is still used for the check and in older settings.                                                                                                                                                                                                                                                                                         | Ahead in the shell. Finish the move off lucide.                                           |
| Copy voice        | Playful ("Stop saying Bazinga")                                                   | Terse                                                     | Plain and warm: "Tidy up my words", "Who tidies it up", "Kalima hears → It writes", "Swap to what I said" (frames). English strings still hold **10 em dashes** (`translation.json` 9, `models.json` 1) and US spellings: "recognizes", "recognize", "specialized" (`translation.json:529, 741`).                                                                                                                                                                                                                                      | Ahead in tone. Clean up the punctuation and spelling.                                     |
| Motion            | Three speeds: 120-180 ms feedback, 520-700 ms layout, 700 ms per item for reading | Gradient reveals of about 400 ms, mismatched loop periods | A world-class bar engine: one spring per bar with fast attack and slow decay (`KalimaBar.tsx:423-434`), centre-out wake (`:163-166`), a floor that holds through pauses (`:36, 194-195`), and a work state that starts from the live size (`:121-127`). Around it, about 30 distinct durations and 6 curve names, with duplicates (section 1.3).                                                                                                                                                                                       | Ahead on the bar. Behind on system consistency, and with no layout or reading speeds yet. |

### 1.2 Where Kalima already beats both (keep all of this)

1. **The bar is a physical object, not an equaliser.** Each bar runs its own spring: stiffness 900 and damping 38 rising, 260 and 34 falling (`KalimaBar.tsx:428-429`). The voice travels outward from the centre (`:32`). A glow layer swells with loudness (`kalimaBar.css:22-23`). Wispr's site uses sine mixes on a fixed envelope. Granola uses three looping bars.
2. **Truth before beauty in code.** The bar waits for the first mic samples before it shows listening (`captureReady`, `RecordingOverlay.tsx:186`). Dots snap on release (`KalimaBar.tsx:147-149`). A "can't hear you" chip appears after 3 s of silence (`RecordingOverlay.tsx:82-84`). A monotonic session guard stops stale states from flashing (`:224-228`).
3. **Where your words go.** A destination chip with the real app icon, a screen-context chip, and ⌘0-⌘3 style switching inside the pill. Neither leader shows this.
4. **Dark mode and depth.** See the scorecard.
5. **Bilingual by design.** Arabic and English rows sit side by side with the right direction per line.
6. **Retargeting.** Work and fold start from `lastDim` (`KalimaBar.tsx:72`), so a short tap never snaps back to full size first.

### 1.3 Every motion value in the Kalima layer today (MEASURED)

**Tokens and curves**

| Token                                                | Value                                                                         | Where                                                            | Note                                                                                                                                             |
| ---------------------------------------------------- | ----------------------------------------------------------------------------- | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `--ease-out`                                         | `cubic-bezier(.2,.8,.2,1)`                                                    | `kalima-tokens.css:5`                                            | **The same value as `--ease-move`** under another name. 05 §8.6 defines `--ease-out` as the quint `(.23,1,.32,1)`, so the name means two things. |
| `--ease-move`                                        | `cubic-bezier(.2,.8,.2,1)`                                                    | `App.css:75`                                                     |                                                                                                                                                  |
| `--ease-glide`                                       | `cubic-bezier(.22,1,.36,1)`                                                   | `App.css:73`                                                     | Nearly the quint. Merge them.                                                                                                                    |
| `--ease-mark`                                        | `cubic-bezier(.24,.74,.26,1)`                                                 | `App.css:76`                                                     | Logo play only.                                                                                                                                  |
| `--spring-smooth`, `--spring-snappy`, `--spring-pop` | `linear()` curves                                                             | Defined **twice**: `kalima-tokens.css:6-86` and `App.css:77-157` | Same values. Keep one source.                                                                                                                    |
| Named in 05 but **not in code**                      | `pill`, `glide`, `surface`, `step` springs; `--ease-out-soft`; `--ease-inout` | 05 §8.6a                                                         | Spec drift.                                                                                                                                      |

**Durations by job**

| Job                  | Values found (file:line)                                                                                                                                                                                                                                                                         | Problems                                                                                                                                                                                                                                                  |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Press                | 90 ms at scale 0.97 (`shell.css:80-81, 92-93`; `board.css:46-48, 297-299, 358-361, 526, 670, 697, 1139, 1175`); 100 ms (`board.css:1457`); 70 ms (`Keycaps.tsx:62`); scale 0.94 (`shell.css:307`)                                                                                                | Release uses the same 90 ms as press. Spec: 80 ms in, 160 ms out. Scale varies between 0.94 and 0.97.                                                                                                                                                     |
| Hover                | 120 ms both ways (`shell.css:78`, `board.css:191, 422, 628`); 130 (`board.css:1457`); 140 (`board.css:526, 772, 1018`); 160 (`home.css:116-118`)                                                                                                                                                 | Spec: 0 ms in, 150 ms out. **Sidebar rows tint on hover** (`shell.css:83-86`). 05 §8.5 says never on rows.                                                                                                                                                |
| Focus ring           | No transition (`box-shadow` jumps)                                                                                                                                                                                                                                                               | Matches the spec.                                                                                                                                                                                                                                         |
| Page change          | 210 ms, opacity from 0.56 plus a 5 px rise (`shell.css:199, 218-227`; `App.css:162, 247-252`); 160 ms `.detail` (`board.css:821`)                                                                                                                                                                | Spec: a 120 ms fade with no slide. It also starts from 56% opacity, which reads as a flash.                                                                                                                                                               |
| Popover and menu     | 220 ms `--spring-snappy` (`board.css:546, 911`); 160 ms `kp-drop` (`RecordingOverlay.css:245, 309, 349`); 160 ms `--animate-drop` (`App.css:177`)                                                                                                                                                | Three timings for one job. **No exit animation anywhere**: menus snap closed.                                                                                                                                                                             |
| Sheet                | 340 ms `--spring-smooth`, scrim 160 ms (`board.css:976, 991`)                                                                                                                                                                                                                                    | No exit.                                                                                                                                                                                                                                                  |
| Segment thumb        | 380 ms `--spring-snappy` (`board.css:508`)                                                                                                                                                                                                                                                       | Spec: 240.                                                                                                                                                                                                                                                |
| Switch knob          | 180 ms `cubic-bezier(.34,1.4,.64,1)` (`board.css:432`)                                                                                                                                                                                                                                           | Spec: the `pop` spring. Fine as an overshoot, but untokenised.                                                                                                                                                                                            |
| Row expand           | Margin 220 ms quint (`home.css:93-97`); margin 260 ms `--spring-smooth` (`board.css:584-588`); disclose 180 ms (`board.css:1649`); open 260 ms (`board.css:650`)                                                                                                                                 | **Two implementations of one interaction with different timings.** Both animate `margin`, a layout property.                                                                                                                                              |
| Progress             | `width 300ms --spring-smooth` (`shell.css:246`, `board.css:1918`)                                                                                                                                                                                                                                | Animates layout. Spec: `transform: scaleX`.                                                                                                                                                                                                               |
| Toast and notice in  | 320 ms `--spring-smooth` (`App.css:164`, `shell.css:261`, `board.css:1791, 1802`)                                                                                                                                                                                                                | OK.                                                                                                                                                                                                                                                       |
| Exits                | 320 ms ease-in card out with blur (`shell.css:334, 346-351`); 340 ms fold out (`board.css:1898`); 170-220 ms ease-in on the week line (`board.css:1333-1346`)                                                                                                                                    | Exits run longer than entrances. Ease-in is applied inconsistently.                                                                                                                                                                                       |
| Week line            | Bars 420 ms (`board.css:1213`); copy 240-420 ms with 45/90 ms delays (`board.css:1310-1327`)                                                                                                                                                                                                     | Fine. It is a rare moment.                                                                                                                                                                                                                                |
| Logo play and mascot | 560 / 1100 / 420 ms (`App.css:166-173`)                                                                                                                                                                                                                                                          | Onboarding only.                                                                                                                                                                                                                                          |
| Pill stage           | Enter 180 ms, exit 200 ms (`RecordingOverlay.css:62-66`); window fade wait 300 ms (`RecordingOverlay.tsx:60`)                                                                                                                                                                                    | **The exit is slower than the entrance.**                                                                                                                                                                                                                 |
| Pill chips           | 140 ms with a 120 ms delay (`RecordingOverlay.css:121-133`); status layer 160 ms (`:146-147`); done pop 340 ms (`:400`); check 260 ms after 60 (`:405`); nib 900 ms × 3 (`:395`)                                                                                                                 | OK.                                                                                                                                                                                                                                                       |
| Bar engine           | Grow 200 ms easeOutBack 1.3 (`KalimaBar.tsx:115`); unpeek 200 (`:119`); work 220 (`:124`); done 160 plus a 280 ms pop (`:129-134`); fold 180 (`:31`); dismiss 210 (`:33`); rest 1800, then fade 260 (`:29-30`); crest period 1050 (`:38`); bar wake 110 ms plus up to 130 ms spread (`:163-166`) | Dismiss at 210 ms is slower than the 200 ms grow, but the comment on line 32 says the opposite was intended (Wispr closes in about 130 ms). **The work crest has no 8 s cap**, so it runs as long as a slow cloud rewrite does (05 §8.6 asked for a cap). |
| Endless loop         | `key-slot` 1.2 s infinite (`App.css:181`)                                                                                                                                                                                                                                                        | It ends when a key is captured and has `motion-reduce:animate-none`. Acceptable.                                                                                                                                                                          |

**Reduced motion, gaps found**

1. The pill reads `prefers-reduced-motion` **once, at module load** (`RecordingOverlay.tsx:121-123`). Changing the setting while Kalima runs does nothing until restart.
2. Under reduced motion, the bar paints a **fixed mid-speech shape** while you talk (`STILL`, `KalimaBar.tsx:27`; used at `:46-48`). Silence then shows tall bars. That breaks "truth before beauty", and 05 §8.6 says live levels should stay.
3. `kalimaBar.css` (a 220 ms shadow transition) and `home.css` (margin transitions) have no reduced-motion rule. Neither do `Dialog.tsx`, `Dropdown.tsx` (a 200 ms chevron rotate) or `AudioPlayer.tsx` (15 transition uses) (MEASURED with `rg`). Most are colour-only. The margin and rotate ones move.
4. Onboarding's View Transitions are guarded properly (`viewTransitions.ts:18-19`). The `[data-onboarding]` 1 ms override (`App.css:327-334`) is a blunt but valid fallback.

**Snaps that should move, and moves that should snap**

| Should move, but snaps                                                           | Should snap, but moves                                                     |
| -------------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| Menu, popover and sheet closing (no exits)                                       | Sidebar navigation: a 210 ms rise on every page change. Use a 120 ms fade. |
| Toast and notice dismissal (`kp-notice` has only an entrance)                    | Sidebar row hover fill: rows should not respond to hover at all            |
| Style card selection ring in Styles (focus only, no selection transition)        | `.page` starting at 0.56 opacity on every navigation                       |
| Progress fill, which is a layout tween (it should be a compositor `scaleX` move) |                                                                            |

### 1.4 Truncation (design law: no ellipsised copy)

`rg` finds **35** uses of `text-overflow: ellipsis` or `truncate` in `src/`. Those in Kalima's own surfaces: the pill destination name, context title, menu name and notice (`RecordingOverlay.css:192-195, 207-210, 277-282, 351-354`), and the download card title (`shell.css:276-282`). App names and window titles are content that isn't ours, so a fade mask is allowed there. Notices and the download title are our copy, so rewrite them to fit.

---

## 2. Typography for documents

### 2.1 Should Kalima add a serif? Yes, for documents only

Both leaders set meeting and note titles in a serif, so a note reads as a document, not a database row (MEASURED in 10: Wispr EB Garamond, Granola Quadrant). Kalima is about to grow its first documents: meetings, notes and summaries. Without a second voice, a meeting title in SF Pro 13 looks exactly like a dictation row.

The rule that keeps it from spreading:

- **SF Pro / SF Arabic** for everything you operate.
- **Alexandria** for Kalima's own voice: the wordmark, page titles and big numbers.
- **The serif** for things that are _yours as a record_: document titles, quotes and the voice portrait.
- **No serif below 18 px, and never in lists.** That keeps three faces from crowding one view.
- **Retire SF Pro Rounded.** Point `--font-display` at Alexandria, so onboarding, keycaps and grade chips share the brand face.

### 2.2 Candidates (licences and scripts verified on the web this session)

All candidates are under the SIL Open Font License, which allows bundling inside an app (https://openfontlicense.org). Licence and subsets come from each family's `METADATA.pb` at `https://raw.githubusercontent.com/google/fonts/main/ofl/<family>/METADATA.pb`. Descriptions come from `DESCRIPTION.en_us.html` in the same folder. Sizes are Fontsource woff2 files from `https://data.jsdelivr.com/v1/packages/npm/<package>@<version>?structure=flat`.

| Family                                                    | Script(s) in METADATA                         | Axes                        | woff2 size (normal)                                                 | Character                                                                                           | Verdict                                                          |
| --------------------------------------------------------- | --------------------------------------------- | --------------------------- | ------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| Newsreader (Production Type)                              | latin, latin-ext, vietnamese                  | wght 200-800, opsz 6-72     | 56.7 KB (wght file, latin); 128.9 KB (opsz file); latin-ext 35.4 KB | "Intended for continuous on-screen reading in content-rich environments" (Google Fonts description) | **Pick for Latin**                                               |
| Source Serif 4 (Frank Grießhammer)                        | latin, latin-ext, cyrillic, greek, vietnamese | wght 200-900, opsz 8-60     | 49.7 KB                                                             | Transitional, Fournier-based; reads as "documentation"                                              | Solid but anonymous                                              |
| Literata (TypeTogether)                                   | latin, latin-ext, cyrillic, greek             | wght 200-900, opsz 7-72     | 51.3 KB                                                             | Book face for Google Play Books; heavy at title sizes in the specimen                               | Second choice                                                    |
| Fraunces (Undercase)                                      | latin, latin-ext, vietnamese                  | wght, opsz, SOFT, WONK      | 35.6 KB                                                             | "Old Style soft-serif" display with wonky glyphs                                                    | Too much character for a tool; overused on AI-made sites         |
| Instrument Serif                                          | latin                                         | none                        | n/a                                                                 |                                                                                                     | **Excluded by the design law** ("Instrument and Funnel are out") |
| Markazi Text (Izadpanah, Runge, Ross; Reading and Google) | **arabic**, latin, latin-ext, vietnamese      | wght 400-700                | Arabic 40.4 KB, Latin 24.9 KB                                       | A Naskh with "moderate contrast", plus a Latin "echoing key design characteristics" (description)   | **Pick for Arabic**                                              |
| Amiri (Khaled Hosny)                                      | arabic, latin, latin-ext                      | static 400/700 plus italics | Arabic 106.0 KB per weight                                          | A revival of the Bulaq (Amiria) Press Naskh, for running text                                       | Beautiful but classical; tall descenders in the specimen; heavy  |
| Noto Naskh Arabic (Google)                                | arabic, latin, math, symbols                  | wght 400-700                | 91.8 KB                                                             | "Suitable … for use together with serif fonts"; neutral                                             | Safe fallback, bland                                             |
| IBM Plex Sans Arabic                                      | arabic, latin                                 | static                      | n/a                                                                 |                                                                                                     | **Excluded by the design law** (IBM Plex is out as the UI voice) |
| Alexandria (Gaber, Ulanovsky)                             | arabic, latin, latin-ext, vietnamese          | wght 100-900                | Variable: Arabic 30.6 KB plus Latin 29.4 KB                         | "The Arabic companion of Montserrat"                                                                | Keep as the brand face                                           |
| Readex Pro                                                | arabic, latin, latin-ext, vietnamese          | wght 160-700, HEXP          | Arabic 22.3 KB                                                      | A geometric sans, close to Alexandria in the specimen                                               | Not needed beside Alexandria                                     |

### 2.3 What I saw in the specimen (MEASURED)

I rendered four pairings, the same title in both scripts, a mixed-script title, and Arabic display faces, in headless Chromium at 2x. Files: `/private/tmp/claude-501/s/287955468771/scratchpad/specimen/specimen-light.png`, `spec2-light.png` and `spec2-dark.png`.

- **Markazi alone (Latin and Arabic)**: the Arabic is lovely. At the same weight, the Latin looks small and heavy next to it, and the mixed title "Sync with Omar: خطة الإطلاق" looks uneven.
- **Newsreader with Markazi Arabic**: the mixed title balances. The weight 450 Latin and weight 500 Arabic share the same moderate contrast. At 28 px Latin with 31 px Arabic, the cap height and the alif height read as one line.
- **Literata with Noto Naskh**: the Latin is heavier and wider. Noto Naskh is fine but generic.
- **Source Serif 4 with Amiri**: Amiri's descenders and calligraphic swashes clash with a transitional Latin, and it costs 106 KB per weight.
- **Newsreader's opsz file against its wght file at 28 px**: almost the same. The opsz file is a hair tighter. That does not justify 72 KB more, so ship the wght file.

### 2.4 Decision: "Kalima Serif" = Newsreader (Latin) + Markazi Text (Arabic)

- **One CSS family, two files, split by `unicode-range`**: Newsreader Latin and Latin-ext, plus Markazi Text Arabic. A mixed title then needs no markup.
- **Bundle cost:** 56.7 + 35.4 (Latin-ext, for names like Łukasz or Şükrü) + 40.4 = **132.5 KB**. That is about the same as what Alexandria's static 500 and 600 cost today across four subsets. Swap Alexandria to its variable file (60 KB for every weight in Latin and Arabic) and the net cost of the whole change is around +110 KB.
- **No italics.** Arabic has no italic tradition. Upright quotes in both scripts keep the RTL treatment identical. `font-synthesis: none` is already set (`App.css:343`), so nothing fakes one.
- **Why it belongs to Kalima:** كلمة means "word". A bilingual product gets a bilingual record voice. Markazi ("central") comes from an Arabic type tradition designed with a Latin partner, and Newsreader is made for reading on screen. No other dictation product sets Arabic with care.
- **Windows:** the files are bundled, so they render identically. The UI face falls back to Segoe UI Variable, which has Arabic.

**Type scale (13 px Mac UI base). Sizes are px; line heights are px.**

| Role                                                             | Face         | Latin size / LH | Weight             | Tracking | Arabic size / LH | Arabic notes                                                                                                                                                               |
| ---------------------------------------------------------------- | ------------ | --------------- | ------------------ | -------- | ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Window and page title (Home, Sessions, Notes, Insights, Connect) | Alexandria   | 26 / 32         | 600                | -0.015em | 26 / 40          | Alexandria Arabic 600, tracking 0                                                                                                                                          |
| Document title (meeting, note), window at least 480 wide         | Kalima Serif | 28 / 34         | 450                | -0.01em  | 31 / 44          | Markazi 500; +10% size, as the specimen showed                                                                                                                             |
| Document title, narrow (under 480)                               | Kalima Serif | 24 / 30         | 450                | -0.01em  | 27 / 38          |                                                                                                                                                                            |
| Quote card text; Insights voice portrait                         | Kalima Serif | 18 / 28         | 400                | 0        | 20 / 32          | Upright, with curly quotes “ ” (Latin) or « » (Arabic, by locale)                                                                                                          |
| Big numbers (Insights, week line)                                | Alexandria   | 32 / 36         | 600                | -0.02em  | 32 / 40          | Lining figures. Tabular only where the number ticks live.                                                                                                                  |
| Card heading (Overview, Decisions…)                              | SF Pro       | 13 / 18         | 600                | 0        | 13 / 22          | SF Arabic 600. Sentence case. **No tracked caps** (design law).                                                                                                            |
| Body (summary text, notes)                                       | SF Pro       | 14 / 22         | 400                | 0        | 14 / 24          | Align paragraphs by their own language (`dir="auto"`)                                                                                                                      |
| Transcript text                                                  | SF Pro       | 14 / 22         | 400                | 0        | 15 / 26          | +1 px for Arabic in a dense running column, which reads smaller (INFERRED; check at the 140% zoom of the harness)                                                          |
| Speaker label                                                    | SF Pro       | 12 / 16         | 600                | 0        | 12 / 18          | Speaker colour (section 3). **Not small caps** (Wispr uses small caps; the design law bans tracked caps).                                                                  |
| Timestamps (transcript gutter, citation chip, chapter column)    | SF Pro       | 11 / 16         | 500                | 0        | 11 / 16          | `font-variant-numeric: tabular-nums`. These are data columns, not body text, so the law's "no tabular figures in body text" still holds. Digits follow the locale setting. |
| Live clock in the pill                                           | SF Pro       | 13 / 16         | 600                | 0        | 13 / 16          | Tabular. Hard cut every second, never tweened (Wispr does the same, 06).                                                                                                   |
| Metadata (date, duration, people)                                | SF Pro       | 12 / 16         | 400                | 0        | 12 / 18          | `--ink2`                                                                                                                                                                   |
| Pill labels and chips                                            | SF Pro       | 12 / 16         | 600                | 0        | 12 / 18          | Keeps the existing 26 px chip slot                                                                                                                                         |
| Button and tab labels                                            | SF Pro       | 13 / 18         | 500 (selected 600) | 0        | 13 / 20          |                                                                                                                                                                            |
| Hint and kbd                                                     | SF Pro       | 11 / 14         | 500                | 0        | 11 / 16          |                                                                                                                                                                            |

**RTL and Arabic rules** (expanding 05 §6; none of these exist in code yet):

```css
:lang(ar),
[dir="rtl"] :lang(ar) {
  letter-spacing: 0 !important;
} /* never track Arabic */
:lang(ar) {
  line-height: calc(1em * var(--lh-ar, 1.6));
} /* per-role values from the table */
.doc-title:lang(ar) {
  font-size: calc(var(--doc-title) * 1.1);
}
```

- Wrap every piece of user content (titles, transcript turns, names, notes) in `<bdi>` or give it `dir="auto"`.
- Speaker labels use logical alignment (`text-align: start`).
- Digits: never reverse a number. Sequences that show progress (chapters, the timeline) follow the UI direction. Western or Eastern Arabic digits follow the locale, with an override in Settings › Languages (HIG via 05 §6).
- No per-letter animation, gradient or opacity on Arabic text. Every write-in effect in section 5 works on whole words or phrases.

---

## 3. Colour additions

### 3.1 Where colour may appear (the only places)

| Allowed                                                                                                    | Colour                                             | Why                                            |
| ---------------------------------------------------------------------------------------------------------- | -------------------------------------------------- | ---------------------------------------------- |
| Speaker identity: labels, owner names, timeline segments, the line tint behind a cited or highlighted turn | Speaker palette (3.2)                              | Colour means **who**. Wispr does this (06 §1). |
| Focus ring, text caret, text selection                                                                     | The user's macOS accent, read in Rust (05 §0)      | System convention                              |
| Errors and destructive links; warnings; success                                                            | `--color-error`, `--color-warning`, `--color-moss` | Status, always next to words                   |
| **Everything else**                                                                                        | Ink and greys                                      | Kalima's black-and-white core                  |

**Colour must not be used for:**

- The AI-writing reveal. It is luminance only (section 5.3).
- Markers. They are ink diamonds, yours.
- The pill in any state.
- Chips or status pills. The design law says "status in words".

**Remove before shipping meetings:**

| Item                                       | Where                                            | Change                                                                                                                                                 |
| ------------------------------------------ | ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| The pill's blue AI crest and fill          | `KalimaBar.tsx:40`, `kalimaBar.css:35-39, 53-58` | A monochrome crest. The done state becomes a warm-white `#F7F6F2` capsule with an ink check: an inverted, lit moment that still sits inside the brand. |
| The teal "Enhanced" chip                   | `home.css:116-138`                               | The word "Tidied" in `--ink2` with the nib glyph. This also frees the teal hues.                                                                       |
| The accent clock tile and today's week bar | `board.css:1219, 1279-1282`                      | Ink                                                                                                                                                    |
| The hard-coded `#1E9E5A` green             | `shell.css:320, 327`; `board.css:1820`           | `--color-moss`                                                                                                                                         |

### 3.2 Speaker palette (MEASURED with a script; values to ship)

Built in OKLCH, then checked in sRGB. Constraints:

- Contrast at least 4.5:1 against every surface it can sit on: surface, ground and sunk in light; surface, ground and popover in dark.
- At least 22° of OKLCH hue away from the semantic hues: red 29°, amber 58° and 84°, green 158°, blue 256°.
- The highest possible worst-case OKLab distance under simulated protanopia, deuteranopia and tritanopia.

**"You" is always ink and never uses a palette slot.** You are the constant; colour marks the other people.

| Slot (assignment order) | Name   | Light hex | Light min contrast | Dark hex  | Dark min contrast |
| ----------------------- | ------ | --------- | ------------------ | --------- | ----------------- |
| You                     | Ink    | `#141416` | 15.7               | `#F3F3F5` | 16.0              |
| Them 1                  | Cyan   | `#0B6677` | 5.70               | `#92DFF2` | 10.74             |
| Them 2                  | Rose   | `#972F50` | 6.35               | `#F5A3B5` | 8.22              |
| Them 3                  | Olive  | `#5D600A` | 5.78               | `#D2D982` | 10.67             |
| Them 4                  | Indigo | `#3C449B` | 7.27               | `#8F9EEF` | 6.34              |
| Them 5                  | Orchid | `#9B488B` | 4.91               | `#D381C2` | 5.87              |
| Them 6                  | Plum   | `#54286C` | 9.52               | `#D2A6EE` | 7.98              |

**Scores (OKLab ΔE, worst pair including ink):**

| Vision       | Light | Dark  |
| ------------ | ----- | ----- |
| Typical      | 0.094 | 0.095 |
| Protanopia   | 0.047 | 0.050 |
| Deuteranopia | 0.066 | 0.074 |
| Tritanopia   | 0.064 | 0.082 |

The nearest semantic colour sits 0.100 away in light (cyan to moss) and 0.087 in dark (olive to warning).

**Why six and not eight.** The same search for seven hues inside the contrast band dropped the worst colour-blind distance to 0.035. Eight dropped it to 0.018, effectively the same colour for some people. Six plus ink is the honest maximum. Wispr's seven saturated mid-tones (10) only work on cream, and they would fail contrast in a dark mode.

**More than six other people:** reuse slots in order. The timeline segment switches to a 1.5 px outline, so Speaker 7 and Speaker 1 differ in shape as well as colour. Names are always printed, so colour is never the only cue (WCAG 1.4.1).

**Derived tints** (use `color-mix`, with precomputed copies for `check:color-fallbacks`):

| Use                                    | Light                                                                       | Dark                                        |
| -------------------------------------- | --------------------------------------------------------------------------- | ------------------------------------------- |
| Turn tint (highlight, citation settle) | `color-mix(in srgb, S 8%, var(--surface))`                                  | `color-mix(in srgb, S 10%, var(--surface))` |
| Citation pulse peak                    | 18%                                                                         | 22%                                         |
| Timeline segment                       | S at 100% on the `--sunk` track (non-text contrast at least 4.5:1 measured) | S at 100% on `#1D1E24`                      |
| "You" segment                          | ink at 85%                                                                  | ink at 85%                                  |

I looked at the palette in `spec2-light.png` and `spec2-dark.png`. The labels, owner names and timeline segments are distinct and calm. The light olive is the least lovely, but it passes everything. Swap it last if taste demands.

---

## 4. Component designs for the new surfaces

Shared rules for every component here:

- Radii 6 / 8 / 12 / 16 / 999.
- Elevations e1 (cards), e2 (popovers) and e3 (pill), as in 05 §8.4.
- Inset dividers only.
- Logical properties only.
- Every string fits, or is rewritten shorter.
- Every list has empty, loading and error states drawn below it.

### 4.1 The recording pill

The pill stays **one object** in the existing overlay window (360×104 compact, 400×196 live, from `overlay.rs:51-56`). It grows from the existing `KalimaBar` capsule. It is never a new window per state.

| State                          | Shape (W×H, radius 999)                      | Contents, in reading order (logical)                                                                                                                                                                | Chip slot (26 px above, or below for a top pill)                                                                                            | Interaction                                                                                                    |
| ------------------------------ | -------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| Rest (optional)                | 54×8 handle                                  | none                                                                                                                                                                                                | none                                                                                                                                        | Hover peeks; a click starts hands-free (exists)                                                                |
| Listening (dictation)          | 140×44                                       | 10 bars                                                                                                                                                                                             | Destination and style (exists)                                                                                                              | Exists                                                                                                         |
| **Open mic (bounded session)** | 196×44                                       | Bars at 60% scale (10 bars at 3 px with 3 px gaps = 57 px) · 12 · clock `12:04` · 10 · stop button 28                                                                                               | "Open mic until 3:40 pm" (words, not a ring). At 2 min left, "Ends in 2 min" plus a soft cue.                                               | The session hotkey stops it. Click opens the session.                                                          |
| **Recording meeting**          | Hugs content, 228 to 340 × 44                | Bars (57) · 12 · clock · 10 · title (12/500 `--ink2` on the pill, here `#B9B9C2`) · 12 · marker button 28 · 6 · stop button 28 · 8                                                                  | Hidden by default. Shows "Only your mic" if system audio is not granted.                                                                    | Click the body to open the window. Buttons have 28 px visuals in 36 px hit areas inside the panel.             |
| Title                          |                                              | "Meeting" until a title exists. After about 3 min, a generated title written to fit **176 px at 12/500** (the generator gets a measured width budget and is asked again, shorter, if it overflows). |                                                                                                                                             | Titles you type get a 16 px fade mask at the inline end, never an ellipsis, with the full text in the tooltip. |
| **Paused**                     | Same width                                   | Bars become still dots at 40% · clock in `#8C8C96` · title replaced by "Paused" · resume (play) replaces the marker · stop                                                                          | none                                                                                                                                        | No blinking. Stillness says paused.                                                                            |
| **Marker added**               | Same                                         | Bars play one crest from the centre (section 5)                                                                                                                                                     | "Marker at 12:04" for 1.4 s                                                                                                                 | Holding the marker key and speaking makes the words the marker's label (5.2)                                   |
| **Summarising**                | 112×32 (existing work size)                  | Dots with the monochrome crest                                                                                                                                                                      | "Writing your summary". After 8 s the crest stops and the chip reads "Still writing, about 20 s", with a real estimate from the token rate. | Click opens the window to the live write-in                                                                    |
| **Done**                       | 112×32, warm-white fill `#F7F6F2`, ink check | Check                                                                                                                                                                                               | "Summary ready · Open" (Open is a button)                                                                                                   | Holds 4 s, paused while hovered, then folds into the handle. No toast.                                         |
| Error                          | Same footprint (existing notice)             | Muted glyph and words: "System audio stopped. Your mic is still recording."                                                                                                                         |                                                                                                                                             | Never a raw error. Recording continues wherever possible.                                                      |

**Pill details:**

- The clock is `#F7F6F2` at 13/600, tabular.
- The buttons are 28 px circles in `rgb(255 255 255 / 0.08)`, hover 0.14, with drawn glyphs: a square for stop, the logo's **diamond nuqta** for marker, two bars for pause.
- No red recording dot (the design law bans status dots). The bars moving with real audio are the proof, and macOS shows its own mic indicator.
- **RTL:** contents mirror, so the clock sits at the inline start and the buttons at the end. The bars never mirror; they are a level, not a timeline. The digits keep their order.

### 4.2 The session window (My notes / Transcript / Summary)

A separate Tauri window, so it can dock beside a call (Wispr does the same; frame `wispr-app-note-window-transcript.png`). Default 520×760, minimum 420×560, remembered per display. Opaque, with the same chrome as the main window (05 §8.1).

| Region       | Spec                                                                                                                                                                                                                                                                                              |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Title strip  | 52 px; traffic lights; inline end holds Share (export menu) and More. Drags the window.                                                                                                                                                                                                           |
| Header       | Padding 24 / 24 / 16. Title in Kalima Serif 28/34 (24/30 under 480 wide); you can edit it in place. Meta row 12/16 `--ink2`: "Today, 2:00 pm · 42 min · You, Sara, Omar". Each name is in its speaker colour; "You" is ink. No avatar stack.                                                      |
| Tabs         | An equal-width three-segment control, 32 high, track `--sunk` with radius 8, thumb radius 6, labels 13/500 (selected 600) with 14 px glyphs: pencil "My notes", lines "Transcript", page "Summary". It slides on `--dur-layout` (section 5).                                                      |
| Body         | A scroller with a 24 px top fade mask (05 §8.4a). Content column up to 640 px.                                                                                                                                                                                                                    |
| Timeline     | A 40 px band above the control bar (4.5).                                                                                                                                                                                                                                                         |
| Control bar  | 56 px. Stop (or Resume) is a 32 px primary ink button with a lip. Marker is a secondary icon button. The Ask field fills the rest: 32 high, `--sunk`, placeholder "Ask about this meeting". "What did I miss?" is a text button. After the meeting it is replaced by the recipe chips row (4.10). |
| Consent line | 11/14 `--ink3`, centred under the control bar while recording: "Let people know you are recording." Shown once per session, gone after 60 s.                                                                                                                                                      |

- **My notes:** a plain editor, SF 15/24. Your lines are ink. When Summary uses your notes as its skeleton, AI additions shown in My notes render in `--ink2` (Granola's rule, 06 §2), with a toggle "Show what Kalima added". Kalima never edits your text.
- **Transcript:**
  - Each turn has a speaker label (12/600 in colour) and a timestamp (11/500 `--ink2`, tabular) on one row, then text at 14/22.
  - No bubbles. Turns are separated by 12 px, and consecutive turns from one speaker merge.
  - Live words write in (5.3). The live edge carries a 2 px ink caret that stops when speech stops.
  - "Jump to live" appears as a 28 px chip when you have scrolled up. Auto-follow never yanks you while you read.
- **Summary:** the cards in 4.3.

| State                | Treatment                                                                                                                               |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| Empty (before audio) | Transcript: "Words appear here as people speak." Summary: "Kalima writes the summary as the meeting goes." No illustration.             |
| Loading              | Never a spinner. The pill and window show the live state. If the model is still loading: "Getting the speech model ready (about 10 s)". |
| Error                | Inline under the affected tab, with a recovery verb ("Try again", "Use the mic only").                                                  |
| RTL                  | The whole window mirrors. Transcript turns align by their own language.                                                                 |

### 4.3 Summary cards

Cards are e1, radius 12, padding 20 (the row-group variant uses padding 4 with 44 px rows). There are 16 px between cards. Each heading is SF 13/18/600 with a count in `--ink3` ("Action items 4").

| Card           | Layout                                                                                                                                                                                                                                                                                | States                                                                                                   |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| Overview       | No card box: sits on the ground under the header. A 15/24 paragraph, at most 3 sentences. A meta line "Reads in 2 min" in `--ink2` (no "1 MINUTE READ" eyebrow chip; the design law bans those).                                                                                      | Live: writes in. Ready: static.                                                                          |
| Decisions      | Rows: decision text 14/22, then a citation chip at the inline end                                                                                                                                                                                                                     | Empty: "No decisions yet." Card hidden after the meeting if empty.                                       |
| Action items   | Row (min 44): checkbox 18 (existing `.cbox`), text 14/22; second line: **owner** in speaker colour 600 ("Sara", or "You" in ink) · "by Fri 21 Mar" in `--ink2` · citation chip at the end. The due date is in words and localised. Checked items fade to `--ink3` and strike through. | Hover shows "Copy" and "Send to…" (Connect). Owners can be changed with a click (a popover of speakers). |
| Open questions | Text plus "Asked by Omar" in colour, plus a citation chip                                                                                                                                                                                                                             |                                                                                                          |
| Chapters       | Rows: 48 px tabular timestamp column (11/500) · title 14/600 · one-line gist 13/20 `--ink2`. A click seeks the audio and the transcript.                                                                                                                                              |                                                                                                          |
| Quotes         | Kalima Serif 18/28 upright with curly quotes. Attribution "Omar, 23:10" at 12/16 in colour. At most 3.                                                                                                                                                                                |                                                                                                          |

**Citation chip.**

- 22 high, padding 0 8, radius 6, fill `--sunk`, text 11/500 tabular "12:04" with a 9 px play glyph at the inline start.
- Hover: fill +6% ink, 0 ms in and 150 ms out. Focusable. Enter opens the popover; Space plays 8 s from that point.
- Accessible name: "Play from 12 minutes 4 seconds, said by Sara".

**Citation popover.**

- e2, radius 12, width 340, 6 px from the chip. It grows from the chip edge.
- Contents: the speaker label and time; then the cited turn with one turn of context on either side (neighbours in `--ink2`, the cited sentence in ink with the speaker tint at 8%); then a row with "Play from 12:04" (secondary button) and "Open in transcript ›" (link).
- Esc closes it. Focus returns to the chip.
- While audio plays, the current word gets a 1.5 px ink underline that follows the audio (5.5).

### 4.4 Sessions on Home

Home's empty bottom half (07 gap 7) gets a **Sessions** section above the day-grouped dictations.

- **Rows** are 64 high in an e1 card with 4 px padding.
  - Leading: a 40×40 `--sunk` plate (radius 8) holding a **mini timeline**. That is 12 vertical bars drawn from the real speaker segments in their colours: each session's own fingerprint, never a generic icon.
  - Title: SF 14/600 (the serif is not used in lists).
  - Meta: "Today, 2:00 pm · 42 min · 3 people".
  - Trailing, in words: "4 actions" or "2 open questions".
- **A live session** pins to the top as "Recording now · 12:04", with live mini bars (they move only while there is sound).
- **Empty:** a single row-sized line, "Start a meeting with ⌃⌥M or from the menu bar", with the keys drawn as keycaps. No card.
- **Loading:** rows appear at once from local SQLite. No skeletons.

### 4.5 Timeline scrubber

- **Track:** 8 px high with a 24 px hit area, radius 4, `--sunk`, full content width.
- **Segments:** turn spans in the speaker's colour ("You" ink at 85%), separated by 1 px gaps. Silence shows the bare track.
- **Markers:** 8 px ink diamonds (the logo nuqta) sitting 4 px above the track, with a 1 px stem. A marker label shows as a tooltip.
- **Chapters:** 1 px `--line` ticks running through the track.
- **Playhead:** a 2 px ink line, with a 12 px knob that appears on hover or focus. While a citation plays, it glides there on the `surface` spring.
- **Hover** shows a time tooltip (11/500 tabular) above the cursor.
- **Keyboard:** ← and → step 5 s; Shift steps 30 s; Home and End; M adds a marker. `role="slider"` with `aria-valuetext` reading "12 minutes 4 seconds, Sara speaking".
- **RTL:** the scrubber does **not** mirror. It is media playback, and Apple's HIG keeps playback progress in its physical direction. That HIG point is from my recollection, not re-fetched this session, so verify it. The Insights time charts **do** mirror (05 §6).

### 4.6 Notes

- A list and editor in the main window under a "Notes" sidebar item. List rows: title 14/600, then the first line at 13/20 `--ink2`, then "Edited 2 h ago".
- **Editor:** title in Kalima Serif 28/34, body SF 15/24. A floating 36 px dictate button at the bottom inline end appends dictation at the caret. The selection toolbar holds "Fix with voice" and "Tidy".
- **Empty:** "Hold ⌥Space here to think out loud." **Error saving:** an inline line under the title with "Try again". Saves are automatic, with no toast (05 §8.8).

### 4.7 Insights

- **Lead with numbers:** four facts in one row, each in Alexandria 32/36 with a 12/16 label: words this week, words per minute, time saved, and "12 days in a row".
- **Then:**
  - Top apps: real icons, with bars in ink at 70%.
  - Most active time, written as words ("Weekdays around 10 am").
  - A 7×N heatmap in **ink tints** (no green).
  - Filler coaching: "You said ‘basically’ 41 times across 9 sessions", with the evidence count in `--ink3`. A click lists the sessions.
  - **Your voice:** one line in Kalima Serif 22/30. It is computed locally, labelled "Written by Kalima on this Mac", and refreshed weekly.
- **Empty (under about 2,000 words):** the numbers you do have, plus "Your voice unlocks after about 2,000 words", with real progress in words, not a bar.
- **RTL:** charts mirror, with the earliest time on the right.

### 4.8 Connect (integrations)

- One page with rows in an e1 card. Each row: the **real app icon** (Claude, Raycast, Terminal, Obsidian, Calendar…), a name at 14/600, and status in words ("Connected to Claude Desktop, used 2 h ago" or "Not set up").
- One primary "Set up" per row. It opens a sheet with exactly the steps and a copyable config block (mono is allowed here because it is code). The copy button morphs to a check (05 §8.6b moment 7).
- **Errors** come with a reason and a fix: "Claude Desktop isn't installed. Get it ↗". Never a raw stack trace.

### 4.9 "What did I miss?" panel

- Grows out of the pill or the Ask field (5.4). 360 wide, at most 320 high, radius 14, e3 when it comes from the pill.
- Top: your question as a 24 px ink chip at the inline end. Then the answer as bullets at 14/22, each ending in a citation chip. At the bottom: a follow-up field.
- **Empty case:** "Nothing new in the last 5 minutes."
- **Model unavailable:** "Your summary model is off. Turn it on in Styles › Who tidies it up."

### 4.10 Post-meeting recipe chips

- After the meeting, the control bar becomes a wrapping row of chips: 32 high, radius 999, `--sunk`, 13/500, each with a 14 px glyph.
- Chips: "Minutes", "Follow-up email", "Action list", "Translate to Arabic" (or "Translate to English" when the meeting was in Arabic: the other language you dictate in), and "New recipe…".
- **A tap:** the chip shows a crest for as long as it runs. The result arrives as a new card at the top of Summary, titled with the recipe name, with Copy and Send. It writes in (5.3). Recipes run offline on the local model, and each card says where it ran: "Written on this Mac".

---

## 5. Motion system v2

### 5.1 Token table

One source file: `src/styles/kalima-tokens.css`. Delete the copies in `App.css` `@theme` and reference these from there. Durations are in ms.

| Token                                | Value                                                      | Grounded in                                                                                | Use                                                           |
| ------------------------------------ | ---------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------------------------- |
| `--dur-instant`                      | 0                                                          | Native sidebars; Linear hover-in (05 §3)                                                   | Selection, hover in, focus in, clock ticks                    |
| `--dur-press` / `--dur-release`      | 80 / 160                                                   | 05 §8.5; Wispr stop press 117 down and 143 up (06)                                         | Every pressable                                               |
| `--dur-micro`                        | 120                                                        | 05 global reduced-motion fade                                                              | Fades, focus out, page fade, every reduced-motion variant     |
| `--dur-out`                          | 150                                                        | Linear hover-out                                                                           | Hover out, check revert                                       |
| `--dur-quick`                        | 180                                                        | Wispr icon and label exit 180 (06)                                                         | Small exits, label swaps                                      |
| `--dur-step`                         | 130                                                        | Wispr What-did-I-miss steps of about 130 (06 §4)                                           | One step of a pill morph; also the collapse of a folding pill |
| `--dur-pop`                          | 220                                                        | Emil 150-250 (05 §4.2)                                                                     | Popover and menu enter (exit `--dur-out`, opacity only)       |
| `--dur-word` / `--stagger-word`      | 420 / 40                                                   | Wispr words 420 ms apart by 120 (06 §1); ours is faster because real ASR arrives in bursts | Live transcript words                                         |
| `--dur-layout`                       | 520                                                        | Wispr tab underline 520 (06)                                                               | Tab thumb, scroll-to, panel slide                             |
| `--dur-morph`                        | 560                                                        | Wispr pill collapse 560 (06)                                                               | Pill width changes                                            |
| `--dur-scroll`                       | 700                                                        | Wispr make-room scroll 700                                                                 | Transcript make-room                                          |
| `--stagger-read`                     | clamp(380, 220 + 8 × words-before, 700)                    | Wispr reading pace 700 fixed (06); ours adapts to length                                   | First-visit card reveal                                       |
| `--cap-wait`                         | 8000                                                       | 05 §8.6                                                                                    | Any indeterminate motion stops and turns into words           |
| `--ease-out`                         | `cubic-bezier(.23,1,.32,1)`                                | Emil's quint; replaces `--ease-glide`                                                      | Enters and reveals                                            |
| `--ease-move`                        | `cubic-bezier(.2,.8,.2,1)`                                 | Existing                                                                                   | Small on-screen moves                                         |
| `--ease-layout`                      | `cubic-bezier(.45,0,.25,1)`                                | Wispr scroll and tabs (06)                                                                 | Long moves with a start and an end                            |
| `--ease-reveal`                      | `cubic-bezier(.2,.7,.2,1)`                                 | Wispr summary items (06)                                                                   | Reading-pace reveals                                          |
| `--ease-exit`                        | `cubic-bezier(.4,0,1,1)`                                   | Wispr 180 ms ease-in exits; the week line already uses it                                  | **Only** for exits of 180 ms or less                          |
| `--ease-out-soft`                    | `cubic-bezier(.25,.46,.45,.94)`                            | 05 §8.6                                                                                    | Press, colour, opacity                                        |
| `--spring-surface`                   | `linear()` from 05 §8.6a (0.32 / 1.0), 430                 | 05                                                                                         | Cards, panels, list inserts; no bounce                        |
| `--spring-pill`                      | `linear()` 0.22 / 0.78, 277                                | 05                                                                                         | Pill grow (replaces `back(1.3)` in `KalimaBar.tsx:44-49`)     |
| `--spring-morph`                     | `linear()` sampled from `cubic-bezier(.34,1.22,.5,1)`, 560 | Wispr pill collapse                                                                        | Pill width changes, a 1-2% overshoot                          |
| `--spring-pop`                       | existing, 364                                              | 05                                                                                         | Checks, diamonds, knobs                                       |
| `--spring-smooth`, `--spring-snappy` | existing                                                   |                                                                                            | Keep, and alias `--spring-snappy` to the thumb                |

**Retire:** `--ease-glide` (merged into `--ease-out`), the duplicate spring blocks, the 210 ms page rise, and the 0.94 press scale.

**Fix:**

- The pill exit must be shorter than its entrance: stage exit 140 against enter 180.
- `DISMISS_MS` 210 becomes 130.
- The crest gets the 8 s cap.
- The pill's reduced-motion setting must react live (`matchMedia(...).addEventListener('change', …)`), and the bars stay live in reduced motion.

### 5.2 Where Kalima goes further than Wispr and Granola

1. **One continuous object morph.** Wispr builds What did I miss? from four discrete steps of about 130 ms (06 §4). Kalima runs a single retargetable spring from pill to panel, with the bars and clock as a shared element that docks into the panel header (FLIP). It is interruptible at any frame.
2. **Voice-driven motion.**
   - A marker's crest takes its height from your voice level at the moment you press.
   - Holding the marker key while you speak writes the label live inside the chip.
   - While a citation plays, the underline follows the audio word by word.
3. **No dead screen from stop to summary.** The summary has been writing in during the meeting, in chunks every 2-3 min on the local model. Stop only finishes the last chunk. Wispr shows a 3.4 s sparkle turn (06); Kalima shows the cards already there.
4. **Ink settling, not a rainbow.** AI text writes in as phrases going from `--ink3` to ink over 600 ms. Monochrome, readable in both scripts, and never per letter.
5. **The citation pulse.** Opening a citation scrolls the transcript and pulses the cited turn once in that **speaker's** tint (peak 18%, settling at 8%). The colour itself answers "who said it".
6. **Reading pace that adapts.** The stagger scales with how much text came before it, and it is skippable: any input completes the reveal.
7. **Never under the pointer.** Live inserts wait until the pointer leaves that card (design law).

### 5.3 The write-in primitives (used by several choreographies)

| Primitive              | Motion                                                                                                                                                                                                                                                                            | Reduced motion                                                         |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| Live word              | A word group of 1-4 words, as ASR emits it, goes opacity 0→1 over 420 `--ease-out` with a 2 px rise, 40 ms apart inside a burst. A whole burst finishes within 400 ms, so it never lags the audio. Tentative words sit in `--ink3` and turn ink on commit with a 160 colour fade. | Words appear at once. The commit colour fade stays (it is not motion). |
| Make room              | When a new turn needs space, the column translates up by its height over `--dur-scroll` 700 `--ease-layout`, only while the user is following live. The live words write in at the same time.                                                                                     | Jump                                                                   |
| Ink settling (AI text) | A phrase of 3-6 words appears at `--ink3`, then goes to ink over 600 `--ease-out-soft`, the next phrase 90 ms later. The pace matches the real generation rate.                                                                                                                   | Text appears at ink                                                    |
| Insert row             | Grid rows 0fr→1fr on `--spring-surface` 430; content fades 120 at +60; siblings move by FLIP (`--ease-move` 220)                                                                                                                                                                  | Appears with a 120 fade                                                |
| Section heading        | Rise 7 px plus opacity, 560 `--ease-reveal` (Wispr)                                                                                                                                                                                                                               | 120 fade                                                               |

### 5.4 Choreographies (t = ms from the trigger)

**A. Start a meeting** (hotkey ⌃⌥M, the menu bar, or Home's "Start a meeting")

| t                                                                     | Pill                                                                                                           | Window and Home                                                                       | Sound                       |
| --------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------- | --------------------------- |
| 0                                                                     | If clicked: press 80. The panel is already ordered front at alpha 0 (prewarmed).                               |                                                                                       |                             |
| 0 to ready                                                            | If capture isn't live within 150: the handle shows arming dots at 40%                                          |                                                                                       |                             |
| R (both streams live, or the mic alone with the "Only your mic" chip) | Capsule grows handle → meeting width on `--spring-pill` (90% by about 100 ms); rises 6 px; opacity 0→1 over 80 |                                                                                       |                             |
| R+40                                                                  | Bars wake centre-out, 12 ms per pair                                                                           |                                                                                       |                             |
| R+60                                                                  |                                                                                                                |                                                                                       | Start cue, only now (truth) |
| R+120                                                                 | Clock fades in at "0:00" (120)                                                                                 | Home: a "Recording now" row inserts (Insert row), unless the pointer is over the list |                             |
| R+160 / R+200                                                         | Marker button, then stop button: scale .9→1 plus opacity, `--spring-pop`                                       |                                                                                       |                             |
| About 3 min                                                           | Title crossfades "Meeting" → generated title (240, blur 2 px→0); width retargets on `--spring-morph` 560       | Window title updates the same way                                                     |                             |
| Reduced motion                                                        | Pill appears at full size with a 120 fade; bars live; no stagger                                               | Row appears with a 120 fade                                                           | Same                        |

**B. Add a marker**

| t                         | Pill                                                                                                                                                     | Window                                                                                                                                                      | Reduced motion                    |
| ------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------- |
| 0                         | Button press 80, or none for the hotkey. The marker time is the key-down time, snapped back to the start of the sentence in progress (at most 4 s back). |                                                                                                                                                             | Same                              |
| 0 to 260                  | One crest runs centre-out across the bars. Amplitude = 4 px + 8 px × voice level at t0.                                                                  |                                                                                                                                                             | No crest                          |
| 40                        | Chip "Marker at 12:04" drops in: 220 `--ease-out`, rise 4                                                                                                | A diamond lands on the timeline at the playhead: scale .6→1 `--spring-pop` (364). The transcript turn at that time gets a diamond in its gutter (120 fade). | Chip and diamond fade in over 120 |
| Holding the key, speaking | The chip text becomes "Marker: " plus your live words (live-word primitive)                                                                              | The label is saved on release                                                                                                                               | Words appear at once              |
| 1440                      | Chip out 150, opacity only                                                                                                                               |                                                                                                                                                             | Same                              |

**C. What did I miss?** (one continuous morph)

| t                                                                                                   | Pill → panel                                                                                                                                      | Content                                                                                                                                  | Reduced motion                         |
| --------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------- |
| 0                                                                                                   | Press 80                                                                                                                                          | Bars and clock **keep running** (recording never looks paused)                                                                           |                                        |
| 0 to 120                                                                                            | Title label out (120 `--ease-exit`)                                                                                                               |                                                                                                                                          |                                        |
| 0                                                                                                   | The window is pre-sized to the panel's maximum in the same frame (transparent, so nothing shows)                                                  |                                                                                                                                          |                                        |
| 60 to 490                                                                                           | Shape: `clip-path` from the pill to the panel, radius 22→14, on `--spring-surface` (90% by about 200). Bars and clock FLIP into the panel header. |                                                                                                                                          | Panel appears complete with a 120 fade |
| 120 to 280                                                                                          |                                                                                                                                                   | The question chip lands at the top inline end: rise 4, opacity, 160                                                                      | Appears                                |
| 240                                                                                                 |                                                                                                                                                   | Follow-up field fades in, 120                                                                                                            | Appears                                |
| First token (local model target under 600; if later, the header reads "Reading the last 5 minutes") |                                                                                                                                                   | Bullets write in (ink settling) as the model produces them. Each bullet's citation chip pops in at the end of its line (`--spring-pop`). | Text appears as it is produced         |
| Close (Esc, or a click outside)                                                                     | Reverse morph, 220 `--ease-exit`, no bounce; title back at +120; the window shrinks after the animation ends                                      |                                                                                                                                          | 120 fade                               |

Click to first content is about 280 ms of motion, plus the model's own latency. Wispr's version takes 530 ms of motion to the first line (06).

**D. Stop to summary** (no dead screen)

| t                     | Pill                                                                                                                                                                                      | Window (if open)                                                                                                                                        | Reduced motion                         |
| --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------- |
| 0                     | Stop press: scale .92, 80 down and 160 up. **The same frame:** bars snap to dots and the clock freezes. Stop cue.                                                                         |                                                                                                                                                         | Same, without the scale                |
| 0 to 180              | Stop glyph scales .6 and fades; marker fades (180 `--ease-exit`)                                                                                                                          |                                                                                                                                                         | 120 fade                               |
| 40 to 600             | Width collapses to the 112×32 work size on `--spring-morph` 560                                                                                                                           |                                                                                                                                                         | Crossfade to the work state, 120       |
| 160                   | Crest starts (monochrome)                                                                                                                                                                 |                                                                                                                                                         | No crest; chip text only               |
| 250                   | Chip "Writing your summary" fades in (Wispr's Resume label enters at +252)                                                                                                                |                                                                                                                                                         | Appears                                |
| 120 to 640            |                                                                                                                                                                                           | Tab thumb Transcript → Summary, 520 `--ease-layout`. **The cards written during the meeting are already there.**                                        | Tab switches instantly                 |
| From 640              |                                                                                                                                                                                           | The final chunk writes in: a new heading uses the section-heading primitive; new rows use Insert row and ink settling, 380-700 apart (`--stagger-read`) | Rows appear with 120 fades             |
| Ready                 | Crest fades 60; chip crossfades to "Summary ready · Open" (220, blur 2 px→0); capsule fills warm white `#F7F6F2`, ink check draws (existing done path: 160 fill, 280 pop, check from +30) | Overview's "Reads in 2 min" appears                                                                                                                     | Fill and check appear without the draw |
| Ready + 4000          | Fold to the handle: `--dur-step` 130, `--ease-out-soft`, no bounce (paused while hovered)                                                                                                 |                                                                                                                                                         | 120 fade                               |
| More than 8 s waiting | Crest stops. Chip: "Still writing, about 20 s"                                                                                                                                            | Write-in continues                                                                                                                                      | Same                                   |

**E. Open a citation**

| t                    | Chip and popover                                                                     | Transcript and audio                                                                                                                                           | Reduced motion                                          |
| -------------------- | ------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------- |
| 0                    | Press 80                                                                             |                                                                                                                                                                |                                                         |
| 0 to 220             | Popover grows from the chip edge: scale .96→1 plus opacity, `--dur-pop` `--ease-out` |                                                                                                                                                                | 120 fade                                                |
| "Open in transcript" | Popover out, 150 opacity                                                             | If needed, the tab switches (520 `--ease-layout`) while the scroller animates to centre the turn over 520 `--ease-layout` (scroll-position animation; see 5.6) | Instant jump                                            |
| Arrival (about 520)  |                                                                                      | The cited turn's tint goes 0 → 18% over 180 `--ease-out`, then down to 8% over 700 `--ease-out-soft`. It holds 3 s, then 8 → 0 over 400. One pulse only.       | Tint appears at 8%, holds, then fades                   |
| "Play from 12:04"    |                                                                                      | Playhead glides to the time on `--spring-surface`; audio starts. The current word gets an ink underline that steps with each word (hard cuts at 60 Hz).        | Playhead jumps; the underline still follows (live data) |

**F. First visit against repeat visits**

| Case                                                                | Motion                                                                                                                                                                                                                                                                                                                                                      | Reduced motion              |
| ------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------- |
| First open of a finished summary (`seen = false`)                   | Page fade 120 → Overview heading at 0 (section-heading primitive) → paragraph at +120 → each card at `--stagger-read` (380-700, scaled by the words in the card before it) with rise 6 px, 420 `--ease-reveal` → rows inside a card 60 apart. **Total capped at 2.4 s. Any key, scroll or click completes the reveal at once.** Then mark the summary seen. | One 120 fade for everything |
| Repeat visit                                                        | Everything is present. Page fade 120 only.                                                                                                                                                                                                                                                                                                                  | Same                        |
| Content new since the last visit (a recipe result, an edited owner) | That item alone gets the citation-style tint pulse in ink at 6%                                                                                                                                                                                                                                                                                             | No pulse                    |
| Live meeting                                                        | No reveal choreography. Only the write-in primitives as content arrives.                                                                                                                                                                                                                                                                                    |                             |

### 5.5 Reduced motion, as a system

- The source of truth is `prefers-reduced-motion`, listened to live, plus Rust's `data-reduce-motion` (05 §8.6).
- Every movement becomes a 120 ms opacity fade.
- Live data still moves: bars, clock, playback underline and caret. Nothing pretends: no still mid-speech bars.
- Infinite or long indeterminate motion (crests, the nib) is replaced by words.

### 5.6 Implementation notes for a Tauri webview

1. **CSS first.** Hover, press, focus, popovers and inserts run as CSS transitions on `transform` and `opacity`, with the `linear()` springs. These run on the compositor. They are the only path to 120 Hz smoothness, because `requestAnimationFrame` in WKWebView is capped at 60 fps (WebKit bugs 294338 and 272226, cited in 05 §8.6a).
2. **WAAPI for the choreographies.** Use `el.animate()` sequences chained on `animation.finished`, with an `AbortController` so a new trigger cancels and retargets from the current computed value. Supported in Safari since 13.1 (MDN BCD).
3. **Spring library.** `package.json` has **none** (MEASURED). Don't add the full `motion` package (about 33 kB, 05 §4.3). If exit choreography gets painful, `motion/react-mini` `useAnimate` (3.3 kB) is the ceiling.
4. **`linear()` needs a fallback.** MDN BCD 8.1.14: `linear()` needs Safari 17.2, `@starting-style` 17.5, `transition-behavior` 17.4. `interpolate-size` is not in Safari at all, so keep the grid-rows trick for heights. But `tauri.conf.json:42` sets `minimumSystemVersion` to **10.15**, and the system WebKit on macOS 10.15 and 11 is older than 17.2. A `var(--spring-*)` that holds `linear()` becomes invalid at computed-value time there, and the whole `transition` declaration drops, so motion silently snaps (INFERRED from the CSS spec; not run on an old Mac). Add:
   `@supports not (transition-timing-function: linear(0, 1)) { :root { --spring-surface: cubic-bezier(.2,.8,.2,1); --spring-pill: cubic-bezier(.34,1.3,.64,1); … } }`
   Or raise the floor to macOS 12. WebView2 on Windows is Chromium 113 or later, which is fine.
5. **No layout thrash.**
   - Replace the `margin` row expands (`home.css:93-97`, `board.css:584-588`) with a transform on a background layer.
   - Replace the `width` progress fills with `scaleX`.
   - Batch reads (`getBoundingClientRect`) before writes in FLIP.
   - Set `will-change` only for the duration of an animation.
6. **Pill window sizing.** Native window resizes per frame stutter. Pre-size the overlay window to the largest size the next state needs, in one `set_size` call at t0. Animate inside with `clip-path` (a small element alone in its window, as 05 accepts). Shrink the window after the animation ends.
7. **The bar engine stays in JS.** It is live data at 60 fps. It currently writes `style.width` and `style.height` per frame (`KalimaBar.tsx:271-272`). Moving the capsule to `clip-path: inset(... round 999px)` on a fixed box removes the layout work.
8. **Scrolling a transcript to a citation.** `scrollIntoView({behavior:'smooth'})` has a fixed, unbranded curve. Use a rAF scroll-position tween (60 Hz, short), or translate the content inside an `overflow: clip` wrapper and commit `scrollTop` at the end, for compositor smoothness.
9. **Long transcripts.** Virtualise past about 400 turns. Write-in effects apply only to the last 20 turns. Older text renders static.
10. **Measure.**
    - Each choreography plays in the harness at 1x and 0.25x speed (`document.getAnimations().forEach(a => a.playbackRate = .25)`).
    - Use Safari Web Inspector's timeline for layout and paint during the C and D sequences: there should be zero layout events in the movement phases.
    - Run `powermetrics` with the pill idle: zero frames.

---

## 6. Presentation and polish checklist ("better than Wispr")

Tick each item per screen: the pill, the session window (three tabs), Home Sessions, Notes, Insights, Connect, the citation popover, and What did I miss?

**Content and copy**

- [ ] No truncated copy of ours: no `text-overflow: ellipsis` or `truncate` on our strings. User content may fade-mask, never ellipsise. Generated titles are written to fit a measured width.
- [ ] British English ("summarise", "colour", "recognise"). The 3 US spellings in `translation.json` fixed.
- [ ] No em dashes in UI copy (`grep -c "—" src/i18n/locales/en/*.json` returns 0; today it is 10).
- [ ] Status in words ("Recording now · 12:04", "4 actions"). No status dots, no coloured status pills, no tracked caps, no eyebrow chips.
- [ ] Each heading says it once. No helper sentence under headings. No label that restates its control.
- [ ] Every surface has designed empty, loading, error, retry, disabled and selected states, with recovery verbs.

**Type and colour**

- [ ] Kalima Serif only on document titles, quotes and the voice line, at 18 px or larger, never in lists.
- [ ] Alexandria for page titles and big numbers; SF for UI; no SF Pro Rounded left.
- [ ] Timestamps and clocks tabular; body text not tabular.
- [ ] Colour appears only as speaker identity, the system accent for focus, caret and selection, and semantic status next to words. "You" is always ink.
- [ ] Speaker labels at least 4.5:1 on every surface in both themes (table 3.2). Names are always printed beside the colour.
- [ ] No hard-coded blues or greens outside tokens (`rg "#0a84ff|10, 132, 255|#1e9e5a" src` returns only the token files).

**RTL and Arabic**

- [ ] The whole screen mirrored in `ar` and `he`. Screenshot both.
- [ ] Arabic is never tracked. Arabic line heights come from table 2.4. The document title uses Markazi at +10%.
- [ ] User content uses `<bdi>` or `dir="auto"`. Paragraphs align by their own language.
- [ ] Do not mirror: the bars, the logo diamond, checks, clocks, and the playback scrubber (pending the HIG check). Do mirror: Insights charts, tabs order, navigation, and progress fills.
- [ ] Digits follow the locale, with the Settings override honoured.

**Theme and depth**

- [ ] Light and dark both captured at 980×680 and at the minimum size. Dark is the tinted near-black with lit surfaces, never grey.
- [ ] Depth from e1, e2 and e3 only. Inset dividers only. No stacked hairlines. No `backdrop-filter` in the pill window.
- [ ] Increase Contrast tested (05 §8.4 rules).

**Interaction**

- [ ] Keyboard only: logical tab order, a visible `:focus-visible` ring in the system accent, Esc closes popovers and panels and returns focus, and the scrubber works as a slider.
- [ ] Targets at least 28 px visual and 36 px hit area in the pill; 32 px controls in windows (the documented Mac departure from 48).
- [ ] VoiceOver reads the pill state, the clock (throttled to once a minute), the citation names and the slider value.
- [ ] Hover 0 in / 150 out on buttons only. Press 80/160 at 0.97 everywhere. Rows don't hover.

**Motion**

- [ ] Every duration and curve comes from the 5.1 tokens (`rg "cubic-bezier|[0-9]+ms" src --glob '*.css'` shows only token files and documented exceptions).
- [ ] Exits are shorter than entrances. Nothing bounces on large surfaces. Nothing starts from `scale(0)`.
- [ ] Nothing loops without an end. Indeterminate motion turns into words at 8 s.
- [ ] Reduced motion tested live: toggle it while Kalima runs and confirm the pill obeys without a restart. Bars stay live.
- [ ] 120 Hz: in-window movements are compositor `transform` and `opacity` only. Zero layout events during C and D in Web Inspector.
- [ ] Live inserts never move a list under the pointer.
- [ ] The `linear()` fallback is present, or the macOS floor is raised.

**The final test** (design law §3)

- [ ] Screenshot each screen beside the matching Wispr frame in `frames/`, in light, dark and RTL.
- [ ] Would a designer put it in their portfolio? Could someone tell it apart from Wispr, Granola or AI output at a glance? The signature elements to look for: the diamond markers, the mini-timeline fingerprints, the bilingual serif, and the warm-white done capsule.

---

## 7. Decisions summary

| #   | Decision                                                                                                                                                                       |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 1   | Add **Kalima Serif = Newsreader (Latin) + Markazi Text (Arabic)**, both OFL, 132.5 KB with Latin-ext. Only for document titles, quotes and the voice line, at 18 px or larger. |
| 2   | Three voices with strict jobs: SF (operate), Alexandria (Kalima speaks), Kalima Serif (your records). Retire SF Pro Rounded.                                                   |
| 3   | One type scale (table 2.4), with Arabic sizes, line heights and zero tracking finally in code.                                                                                 |
| 4   | Colour means "who": six speaker hues, with "You" always in ink, plus the system accent for focus. Everything else is monochrome.                                               |
| 5   | Remove the drift first: the blue AI pill, the teal Enhanced chip, the accent clock tile, and the hard-coded greens.                                                            |
| 6   | The pill stays one object through every meeting state. No red dot. The done state is a warm-white capsule.                                                                     |
| 7   | Markers are the logo's diamond nuqta: on the timeline, in the gutter and on the pill button.                                                                                   |
| 8   | Each session row gets a mini speaker timeline as its fingerprint.                                                                                                              |
| 9   | Motion v2: about 14 named durations and curves, grounded in Wispr's three speeds, replacing about 30 ad hoc values.                                                            |
| 10  | The progressive summary removes the dead screen between stop and summary.                                                                                                      |
| 11  | What did I miss? is one continuous, retargetable morph, faster than Wispr's four steps.                                                                                        |
| 12  | Reduced motion listens live. Live data keeps moving. Everything else becomes a 120 ms fade.                                                                                    |
| 13  | Add a `linear()` fallback (or raise the macOS floor). Remove the layout-property animations.                                                                                   |

---

## 8. Where this departs from the design law

- **Controls are 32 px**, not 48. This is the same documented Mac departure as in 01 and 05. The pill buttons are 28 px visuals in 36 px hit areas.
- **A third face.** The law asks for a single characterful face. Kalima keeps the system UI face for operating the app, because it is a Mac utility, and adds a serif for records. Alexandria stays the brand.
- **Colour boldly but with meaning.** Kalima uses colour only for speakers. The "fancy charm" comes from material (the lit capsule), the signature diamonds and fingerprints, and the write-in motion, not from tinting pages.

## 9. Evidence: commands run this session

| What                 | Command (abridged)                                                                             | Result                                                                                                                               |
| -------------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| Licences and scripts | `curl https://raw.githubusercontent.com/google/fonts/main/ofl/<f>/METADATA.pb` for 12 families | All OFL. Arabic subset in Markazi Text, Amiri, Noto Naskh Arabic, Readex Pro, Alexandria and IBM Plex Sans Arabic.                   |
| Descriptions         | `curl .../DESCRIPTION.en_us.html`                                                              | Quoted in 2.2                                                                                                                        |
| File sizes           | `curl https://data.jsdelivr.com/v1/packages/npm/<pkg>@<ver>?structure=flat`                    | Table 2.2                                                                                                                            |
| Specimens            | Playwright headless Chromium 1255, 2x, light and dark                                          | `/private/tmp/claude-501/s/287955468771/scratchpad/specimen/specimen-light.png`, `spec2-light.png`, `spec2-dark.png`                 |
| Palette              | `python3 scripts/evalset.py` and `search2.py` / `search3.py` (OKLCH, WCAG, Machado 2009 CVD)   | Table 3.2. The scripts are in `/private/tmp/claude-501/s/287955468771/scratchpad/scripts/`.                                          |
| CSS support          | MDN `@mdn/browser-compat-data` 8.1.14 via unpkg                                                | `linear()` Safari 17.2; `@starting-style` 17.5; `transition-behavior` 17.4; `interpolate-size` not in Safari; `Element.animate` 13.1 |
| Motion inventory     | `rg` over `src/` for transition, animation, cubic-bezier, `linear(` and `*_MS` constants       | Section 1.3                                                                                                                          |
| Reduced-motion gaps  | A per-file count of motion uses against reduced-motion rules                                   | Section 1.3                                                                                                                          |
| Copy                 | `grep "—" src/i18n/locales/en`; a US-spelling grep                                             | 10 em dashes; 3 US spellings                                                                                                         |
| Grey contrast        | Script                                                                                         | ink3 at least 4.55:1 everywhere; accent menu highlight with white text 4.02:1 (the native macOS pattern, slightly under 4.5)         |

## 10. Not verified

- No component in section 4 was built or prototyped. The design law asks for 2-3 rendered directions before propagating. Do that for the session window and the meeting pill first.
- The specimens rendered in Chromium, not WKWebView. Arabic shaping and hinting in Kalima's real webview may differ slightly.
- The `backdrop-filter` pill chips were judged from code plus 05's citation of tauri#15512, not from a screenshot of the running pill over another app.
- Apple HIG's rule on mirroring playback scrubbers in RTL is from my recollection, not re-fetched.
- Markazi's coverage of Persian and Urdu letters beyond the "arabic" subset was not checked glyph by glyph.
- I did not test the `linear()` behaviour on macOS 10.15 or 11.
- All timings for Kalima's new choreographies are INFERRED from the measured Wispr and Granola numbers. Tune them in the harness at 0.25x.
