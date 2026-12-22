# Kalima: everything designed, item by item

Written 8 Dec 2026 from the design boards (`docs/design-drafts/`), `docs/project/history/build-plan.md`, `docs/project/handoff.md`, the owner's notes and `docs/study/`.

> **Updated 8 Dec 2026 (v0.1.3 release)** on `kalima/rebrand`: added Left/Right modifier keycap labels (`Right ⌘` / `Left ⌘`), hold-only Right ⌘ tap guard, larger floating pill (`54×8` → `128×36`), browser tab style detection & cached site icons (Claude → Prompt, Gmail → Email), macOS on-device screen context engine + context chip, new onboarding Tidy & Guide steps (29 locales), tighter on-device style prompts, and Tidy up my words off by default. All 430 Rust tests, `tsc && vite build`, `eslint`, and all 6 Kalima check scripts pass.

How to read the list below: one line per item, `- [ ] item — status — where`. `[x]` means built and matching the board (a note in brackets says where it differs in a small, deliberate way). "partly" says exactly what is still missing or different. "not built" means nothing in the app does it yet. "unverified: needs the running app" says what to check by hand, because reading code can't settle it.

## Design system and motion

Boards: `ds_css.txt`, `canvas-project/System.dc.html` (Colour, Type, Shape and depth, Motion, Controls), `canvas-project/Kalima.dc.html` (the mark), `canvas-project/Names.dc.html` (name chosen: Kalima). Boards A (Main), B (Words) and C (Card) are bar directions that lost to D, so they are not listed as items.

### Colour

- [x] Ground: #F5F6F8 light, #0B0C10 dark (deep near-black, not grey) — built — `src/styles/kalima-tokens.css` (`--ground`), `src/styles/theme.css` (`--light/dark-color-background`)
- [x] Ink (text and primary button fill): #141416 / #F3F3F5 — built — `kalima-tokens.css` (`--ink`, `--btnBg`), `theme.css` (`--color-text`, `--color-background-ui`)
- [x] Surface, Sunken, Selected tint, Ring, Glass and Raised shadow tokens, light and dark — built (used by the main window, Settings and onboarding) — `src/styles/kalima-tokens.css`
- [x] Float shadow token for things over other apps (`--float`) — built (token light and dark; only onboarding uses it so far) — `src/styles/kalima-tokens.css`
- [ ] Ink 2 #5C5C63 / #A3A3AC and Ink 3 #8A8A92 / #6E6E77 — partly: `--ink2`/`--ink3` match the board and the main window uses them; Tailwind `text-ink-2`/`text-ink-3` (NoticePanel, onboarding shell, shared model table) still map to 60% text and a fixed #808080 — `src/styles/kalima-tokens.css`, `src/styles/theme.css`
- [x] Line for inset dividers (#E7E8EC / #1F2025) — built (the board's `rgba(20,22,30,.08)` / `rgba(255,255,255,.08)` `--line`) — `src/styles/kalima-tokens.css`
- [ ] Mac accent follows the user's System Settings accent (focus ring, caret, checkmarks) — partly: fixed #007AFF / #0A84FF (`--accent`); nothing reads the system accent — `src/styles/kalima-tokens.css`, `theme.css`
- [ ] No colour beyond the accent; red only for delete links — partly: amber `text-warning` still used for onboarding warnings, and amber/moss tokens remain; the green-to-orange rating meter is from the boards — `src/components/onboarding/OnboardingShell.tsx`, `screens/Model.tsx`, `theme.css`
- [x] No pink, no brand colour in the app — built — `kalima-tokens.css`, `theme.css`
- [x] Primary button: ink fill with a lip (`--btnEdge`), brightens on hover — built — `src/components/shell/board.css` (`.btn.primary`), `src/components/ui/Button.tsx`
- [ ] Main window and Settings use the new tokens (surface, sunk, select) — partly: pages and Settings use them; the notice toast and the Debug group are still Handy Tailwind (`bg-background`, `border-line`) — `src/components/notices/NoticePanel.tsx`, `src/components/settings/debug/*`

### Type

- [x] UI type is the system font (SF Pro; SF Arabic for Arabic; Segoe on Windows) — built (not visually checked in Arabic) — `src/components/shell/shell.css` (`.kalima-app`), `src/App.css` (`--font-ui`)
- [ ] Alexandria for the name and big moments (display 34/40, Arabic display 30/40, numbers 30) — partly: Alexandria (`@fontsource/alexandria`) is used for main-window titles, display and numbers; onboarding's `.display`/`.title` still use SF Pro Rounded (`--font-display`) — `src/components/shell/shell.css`, `board.css`, `src/components/onboarding/onboarding.css`
- [x] Wordmark "Kalima" / "كلمة" set in Alexandria next to the mark — built — `src/components/shell/AppSidebar.tsx`, `shell.css` (`.sidebar-wordmark`), `src/i18n/locales/*/shell.json` (`shell.brand`)
- [ ] Type scale: Title 22/28 semibold, Headline 15/20, Body 13/19, Secondary 12/16 — partly: main window follows the app board (page title 25/32, headline 15/20, body 13, sub 12/17), not 22/28; onboarding keeps its own px scale and the root is still 15/24 — `src/components/shell/board.css`, `shell.css`, `src/App.css`

### Shape and depth

- [ ] Corner radii: keys 6, controls 9, cards 14, panels 20, pill fully round — partly: main window has keys 6, controls 9, panels 20, round pill, but cards mostly 16 (`.card`, `.mrow`); onboarding's Tailwind radii are 6/10/12/16 — `src/components/shell/board.css`, `src/App.css` (`--radius-*`)
- [x] Depth: rows flat, panels raised (soft wide shadow), glass only for things floating over other apps (chips, style menu, live words card) — built — `board.css` (`.panel` `--raised`), `src/overlay/RecordingOverlay.css` (`.kp-chip`, `.kp-menu`, `.kp-card`)

### The mark and icons

- [x] Mark B1: four bars plus two nuqtas (ة), warm white #F7F6F2 on near-black — built — `src/components/icons/KalimaMark.tsx`, `src-tauri/icons/*`
- [x] App icon drawn from the mark — built (PNG/ICNS set) — `src-tauri/icons/`
- [ ] App icon as an Icon Composer `.icon` (Liquid Glass looks: Default, Dark, Clear, Tinted), mark at ~60% width — not built: no `.icon` file; `@tauri-apps/cli` is ^2.11.0 (needs 2.12.6+) — `docs/study/05-icons.md` summary 1-2, `package.json`
- [x] Menu bar mark as a template image — built (`set_icon_with_as_template(…, true)`; PNGs now 36 × 36 px) — `src-tauri/src/tray.rs`, `docs/design-drafts/tray-icons.swift`
- [ ] Own in-app icon set (16 px grid, 1.25 px round stroke, outline at rest, filled when selected), drop `lucide-react` — partly: own glyphs (`NavGlyph` outline/filled, `ActionGlyph`) drive the main window; 19 files still import `lucide-react`, live ones incl. RecordingOverlay, NoticePanel, AudioPlayer, Dialog, ModelTable, DownloadMark — `src/components/shell/Glyph.tsx`, `glyphs.ts`, `package.json`
- [x] Icons on action buttons (copy, paste, download and so on) — built — `src/components/shell/Glyph.tsx` (`ActionGlyph`), `src/pages/home/HistoryRow.tsx`, `src/pages/models/*`, `src/pages/settings/rows.tsx`

### Motion

- [x] Onboarding step enters as one piece from the direction of travel: 240 ms, 10 px, (.2,.8,.2,1), mirrored in Arabic — built — `src/App.css` (`--animate-step-in`), `src/components/onboarding/stepMotion.ts`
- [x] Main-window page rises in, 210 ms — built — `src/components/shell/shell.css` (`.page`, `kalima-pagein`)
- [x] Notice drops in (320 ms spring) — built — `src/App.css` (`--animate-note-in`), `src/components/notices/NoticePanel.tsx`
- [x] Finish screen plays the Kalima mark once — built — `src/App.css` (`.mark-play`), `screens/Finish.tsx`
- [ ] Enter: 180 ms spring with a 6 pt rise (bar, chips, menus) — partly: pill fades in over 180 ms and the bar grows with an overshoot over 200 ms, but chips rise 4 px in 120 ms and menus drop 4 px in 160 ms — `src/overlay/RecordingOverlay.css`, `src/components/shared/KalimaBar.tsx`
- [x] Exit: 120 ms ease-in, no bounce (bar leaving as text pastes) — built (stage fades 120 ms ease-in; bar folds in 130 ms on paste) — `src/overlay/RecordingOverlay.css`, `src/components/shared/KalimaBar.tsx`
- [ ] Press: 90 ms, scale to 0.97 on every button, chip and card — partly: board buttons, nav, chips, style cards and onboarding have it; history icon buttons (`.iconbtn`), segment buttons and the pill's chips do not — `src/components/shell/board.css`, `src/overlay/RecordingOverlay.css`
- [ ] Move: 240 ms (.2,.8,.2,1) for segment thumbs, sheets and panes — partly: the segment thumb moves in 380 ms (`--spring-snappy`) and sheets open in 340 ms (`--spring-smooth`), copied from the app board, not 240 ms — `src/components/shell/board.css` (`.segthumb`, `kb-sheetin`)
- [x] Switch knob: 180 ms with a small overshoot — built — `src/components/shell/board.css` (`.sw span`), `src/components/ui/Switch.tsx`
- [x] Bar level: rise τ 70 ms, fall τ 140 ms, 60 fps — built — `src/components/shared/KalimaBar.tsx` (used by `src/overlay/RecordingOverlay.tsx`)
- [ ] Reduce Motion: every move becomes a 120 ms fade — partly: main window turns moves into 120 ms fades; onboarding cuts every animation to 1 ms (no fade) and the pill turns transitions off — `src/components/shell/board.css`, `src/App.css`, `RecordingOverlay.css`
- [ ] Nothing loops; motion only answers an action or a real change — partly: the shortcut capture slot's dashed edge breathes on an infinite loop while waiting for keys (the old laptop demo is gone) — `src/App.css` (`--animate-key-slot`), `src/components/shared/Keycaps.tsx`
- [ ] One focus ring everywhere (3 px accent ring) — partly: main window, onboarding, `ui/Button` and `ui/Switch` use it; NoticePanel, `ui/Dialog` and the shared model table still use `ring-1` — `src/components/notices/NoticePanel.tsx`, `src/components/ui/Dialog.tsx`, `src/components/shared/modelTable/*`

### Controls

- [x] Buttons are Mac-sized (32 pt) in the window and 40 pt in onboarding; primary, secondary, text link, small red delete link — built — `src/components/shell/board.css` (`.btn`, `.btn.large`, `.link`, `.link.danger`), `onboarding.css`
- [x] Fields: filled sunken box, turns surface with a focus ring — built — `board.css` (`.field`), `shell.css` (`.sfield`); `ui/Input.tsx` is left only in unused Handy settings
- [x] Keycaps (one cap per key, small lip) — built — `src/components/shared/Keycaps.tsx`
- [x] Segmented control with a sliding thumb — built — `src/pages/dictionary/DictionaryPage.tsx` (`.seg2`), `screens/Finish.tsx`
- [x] Glass chip (blur 24, saturate 1.6, hairline ring) — built — `src/overlay/RecordingOverlay.css` (`.kp-chip`)
- [x] Light and dark follow the Mac, or are forced by the Appearance setting — built — `kalima-tokens.css`, `theme.css` (`data-theme`)

## Onboarding

Board: `docs/design-drafts/onb_markup.html`, `onb_css.txt`, `onb_script.js` (renderVals), `onb_ui_strings.json`, `onb_varieties.json`, `onb_modeldata.json`. Code: `src/components/onboarding/`. The app now follows the board: five steps (`welcome, permissions, shortcut, try, done` in `onboardingStore.ts` STEP_ORDER; Permissions is skipped when nothing is needed), with Languages and Speech model as sheets over Welcome (`sheets/LanguagesSheet.tsx`, `sheets/ModelSheet.tsx`). `screens/Model.tsx` is no longer in the flow; it only backs the "replace a retired model" screen (`StandaloneScreens.tsx` ReplaceModel).

### Window frame and chrome

- [x] Fixed window, 720 × 620, the same size on every step and never resizing — built — `src-tauri/src/utils.rs` (`MAIN_WINDOW_SIZE` 720 × 620), `src-tauri/src/lib.rs` set_main_window_mode (not resizable in onboarding), `src/App.tsx`, `onboarding.css` `.onboarding-window`
- [x] Five steps in the board's order: Welcome, Permissions, Shortcut, Try it, You're set — built — `onboardingStore.ts` STEP_ORDER, `OnboardingFlow.tsx`
- [x] Progress dashes centred in the top bar, one per step: done and current steps solid, later steps faded, read as "Step n of m" — built — `OnboardingShell.tsx`, `onboarding.css` `.onboarding-chrome`
- [x] Dashes slide over to the new step on a step change — built — `OnboardingShell.tsx` (dashIndex, 300 ms)
- [x] Back is an icon button at the top left, hidden on the first step — built — `OnboardingShell.tsx` (`back-slot`), `screens/Welcome.tsx` passes no onBack
- [x] Footer: status on the left, main button at the bottom right — built — `OnboardingShell.tsx`
- [x] Main button stays disabled until the step is done (a language picked, both permissions allowed, not capturing keys, model ready and one take done) — built (Try it also has a Skip link at the top right) — `screens/Welcome.tsx`, `screens/Permissions.tsx`, `screens/Shortcut.tsx`, `screens/Practice.tsx`
- [x] Globe button at the top right shows the interface language's name and opens a menu — built — `AppLanguageMenu.tsx`
- [ ] Interface menu offers English, العربية, Français and Español, with a check on the current one — partly: it lists every app locale (`SUPPORTED_LANGUAGES`), not just the four — `AppLanguageMenu.tsx`
- [x] Picking an interface language makes it the main (first) spoken language — built — `screens/Welcome.tsx` changeUiLanguage
- [x] Kalima's menus follow the main (first) spoken language, so Arabic as main switches onboarding to Arabic, right to left — built — `screens/Welcome.tsx` updateLanguages, `src/i18n/index.ts`
- [x] Right to left for Arabic: page direction and the step motion are mirrored — built — `src/i18n/index.ts`, `OnboardingShell.tsx` (rtl flips `--step-dx`)

### Welcome

- [x] Large title "Talk. Kalima writes." with no subtitle — built — `screens/Welcome.tsx`, en `onboarding.welcome.boardTitle`
- [x] Preview card: app icon and name, the dictated text with a caret, and the 10-bar pill with a light sweep docked below — built — `screens/Welcome.tsx` `.welcome-preview`, `shared/KalimaBar.tsx`
- [x] Examples in your languages: the first two languages' samples, then the mixed English–Arabic line in Notion when both are picked; the cycle plays once, then rests — built — `data/samples.ts` welcomeExamples, `screens/Welcome.tsx`
- [x] Sample sentences for 17 languages (en, ar, fr, es, de, pt, it, nl, tr, ru, hi, ur, id, ms, zh, ja, ko) — built — `data/samples.ts` PREVIEW_SAMPLES
- [x] Example timing: press at 380 ms, talk until 2150 ms, paste at 2700 ms, words land over 545 ms, the note lifts 4 px, then a 2.3 s gap — built — `screens/Welcome.tsx` (PRESS_MS…PERIOD_MS)
- [x] Chinese and Japanese examples type in 1–3 character chunks — built — `screens/Welcome.tsx` chunksOf
- [x] Reduced motion shows the resting example with no cycle — built — `screens/Welcome.tsx` (reducedMotion)
- [x] Languages summary row: "Main: X", the first four native names, "+N more", and an Edit button that opens the Languages sheet — built — `screens/Welcome.tsx`
- [x] "None yet" in the row when no language is picked — built — `screens/Welcome.tsx`, en `onboarding.welcome.noneYet`
- [ ] Speech model summary row: plan name · size · speed, and Change opens the Speech model sheet — partly: the row reads model name · size, with no plan name or speed word; Change opens the sheet — `screens/Welcome.tsx`
- [x] Note "No published test for {langs} with this model." when the model lacks a language — built — `screens/Welcome.tsx`, en `onboarding.welcome.untestedNote`
- [x] Main button "Download 1.6 GB" with a download icon starts the download and moves on; it reads Continue once the download has started — built — `screens/Welcome.tsx`, `OnboardingFlow.tsx` startModel
- [x] Footer note "You can keep setting up while it downloads." — built — en `onboarding.welcome.downloadHint`, `screens/Welcome.tsx`
- [x] Continue saves the spoken languages — built — `OnboardingFlow.tsx` saveWelcomeChoices (`spoken_languages`)
- [x] Chinese script picked as part of How you speak ("Write in" chips) — built (Simplified and Traditional only; no separate Hong Kong choice) — `sheets/LanguagesSheet.tsx`, `src-tauri/src/language_routing.rs` chinese_output_script

### Languages sheet

- [x] Centred sheet over a dimmed backdrop, titled "Languages", with a Done button — built — `sheets/LanguagesSheet.tsx`
- [x] Search field "Add a language" — built — `sheets/LanguagesSheet.tsx`
- [x] Matches English name, native name or code, with prefix matches first, up to 40 — built — `sheets/LanguagesSheet.tsx` matches (MAX_RESULTS 40)
- [x] A click or Return adds the first match and clears the field, ready for the next — built — `sheets/LanguagesSheet.tsx` addLanguage
- [x] Result rows show a code tile, the native name, the English name and "Add" — built — `sheets/LanguagesSheet.tsx`
- [x] "No languages match." when nothing matches — built — en `onboarding.sheets.languages.noMatch`
- [x] "Your languages" list in the order picked — built — `sheets/LanguagesSheet.tsx`
- [x] Main tag on the first language — built — `sheets/LanguagesSheet.tsx` (`plan-tag`)
- [x] "Make main" action on the other rows (appears on hover) — built — `sheets/LanguagesSheet.tsx`, `onboarding.css` `.make-main`
- [x] Remove button (×) on each language — built — `sheets/LanguagesSheet.tsx` removeLanguage
- [x] Empty list says "Search above to add a language." — built — en `onboarding.sheets.languages.empty`
- [x] Sheet motion: backdrop fades in over 180 ms, the sheet scales from .98, content rises over 220 ms, rows press to .98 — built — `onboarding.css` (`kalima-fade`, `kalima-sheet`, `kalima-view`)

### How you speak (per language)

- [ ] "How you speak" line under each language showing the choice, or "Any accent", and opening a panel — partly: the line reads "How you speak: {choice}"; the board shows only the choice — `sheets/LanguagesSheet.tsx`
- [ ] Dialect chips (Standard or Modern Standard, then dialects), each with a 4-bar rating meter and word from `onb_varieties.json` — partly: the meter has no word next to it (no tooltip or screen-reader text either) — `sheets/LanguagesSheet.tsx`, `onboarding.css` `.speak-chip`, `src/lib/languages/varieties.json`
- [x] Accent chips: Any, Apple's regions first, then "{n} more" shows the rest — built (raw-key bug fixed in the working tree) — `sheets/LanguagesSheet.tsx`, `src/i18n/locales/en/languages.json`
- [x] "Write in" script chips: Usual, then the language's scripts — built (raw-key bug fixed in the working tree; only Chinese is actually converted, see Languages) — `sheets/LanguagesSheet.tsx`, `src/i18n/locales/en/languages.json`
- [x] Dialect, accent and script saved per language — built — `OnboardingFlow.tsx` saveWelcomeChoices (setLanguageVariety), `src-tauri/src/settings.rs` `language_varieties`
- [x] Panel opens over 220 ms, chevron turns over 200 ms, chips press to .96 — built — `onboarding.css` `.speak-panel`, `.speak-chev`, `.speak-chip`

### Speech model sheet

- [x] Sheet over Welcome titled "Speech model", with Done — built — `sheets/ModelSheet.tsx`
- [x] Three plain choices: Recommended, Fastest, Most accurate — built (fewer show when two plans are the same model) — `sheets/ModelSheet.tsx` plans
- [x] Coloured icon tile on each choice: ink star, amber bolt, blue target — built — `sheets/ModelSheet.tsx` PLAN_STYLE, `onboarding.css` `.plan-ic`
- [x] "Kalima's pick" tag on Recommended — built — `sheets/ModelSheet.tsx`
- [x] Size and a speed word on each choice — built — `sheets/ModelSheet.tsx` modelMeta
- [x] Selected choice lists each language with a 4-bar coloured meter and a word (Excellent, Very good, Good, Fair, Not tested) — built — `sheets/ModelSheet.tsx` (`plan-langs`)
- [x] Unselected choices collapse to "Great for X of Y languages", or "{quality} for {language}" with one language — built — `sheets/ModelSheet.tsx` summaryFor
- [x] Legend of the five meter levels under the choices — built — `sheets/ModelSheet.tsx` LEGEND
- [ ] One model when it keeps the same grade in every language, otherwise a set ("2 speech models") — not built: every plan is a single model; onboarding never builds a per-language set — `sheets/ModelSheet.tsx`, `useOnboardingModels.ts`
- [x] Choice motion: radio pops in over 240 ms, press to .985 — built — `onboarding.css` `.plan-radio svg`, `.plan:active`
- [x] "More options" disclosure — built — `sheets/ModelSheet.tsx` (`adv-toggle`)
- [ ] By language: each language row shows its model, meter and word, and opens that language's model list — partly: rows show the one shared model; picking in a language's list replaces the model for all languages (onboarding never writes `language_models`) — `sheets/ModelSheet.tsx`, `src-tauri/src/language_routing.rs`
- [ ] Per-language model list: back, the language as title, "Search models", rows with name, size · speed, meter, word and check, recommended first, "Hide/Show untested models", "No models match." — partly: all there, but rows sort by tested error, not recommended first — `sheets/ModelSheet.tsx` drillModels
- [x] Language detection: Automatic or Manual, with a one-line hint for each — built — `sheets/ModelSheet.tsx`, `OnboardingFlow.tsx` saveWelcomeChoices (`selected_language`)

### Download

- [x] Download starts from Welcome's button and runs while setup continues — built — `screens/Welcome.tsx`, `OnboardingFlow.tsx` startModel, `downloadPick.ts`
- [x] Footer status on Permissions and Shortcut: "{model} · 42% · 12 s left" with a progress bar — built — `DownloadStatus.tsx`, `screens/Permissions.tsx`, `screens/Shortcut.tsx`
- [x] Pause and Resume button for the download — built — `DownloadStatus.tsx`
- [x] Paused line "{model} paused at {p}%" — built — `DownloadStatus.tsx`, en `onboarding.download.pausedAt`
- [x] Failed: "Download stopped" and a Retry that picks up where it stopped — built ("{model} stopped downloading") — `DownloadStatus.tsx`, `screens/Practice.tsx`
- [x] Installing: "Installing {model}…" after 100% — built — `DownloadStatus.tsx` (checking state)
- [x] Ready: "{model} is ready" — built — `DownloadStatus.tsx`
- [x] Only state changes are announced to screen readers, not every percent — built — `DownloadStatus.tsx`

### Permissions

- [x] Title "Let Kalima listen and type", with no subtitle — built — `src/components/onboarding/screens/Permissions.tsx`, en `onboarding.permissions.boardTitle`
- [x] Two cards side by side, each with an icon plate, name, one reason and a button — built as one list of two rows, which is what the board's final CSS draws (`onb_css.txt` .permissions-list one column) — `src/components/onboarding/screens/Permissions.tsx`, `src/components/onboarding/onboarding.css`
- [x] Microphone reason: "Hear your voice while you dictate." — built — en `onboarding.permissions.microphone.boardWhy`
- [x] Second permission named "Control other apps": "Use your shortcut and type at the cursor." — built — en `onboarding.permissions.accessibility.boardName`, `boardWhy`
- [ ] Allow button with an icon, then "Waiting…", then "Allowed" with a check — partly: icon, spinner and Allowed with a check are there; the label reads "Waiting" with no ellipsis — `src/components/onboarding/screens/Permissions.tsx`, en `onboarding.permissions.waiting`
- [ ] Help line while waiting: "Click Allow in the box macOS shows." for the microphone; "Turn on Kalima in System Settings › Privacy & Security, then come back…" for the other — partly: own help line now, microphone line matches; the other reads "Turn on Kalima in System Settings, then come back here." (no "› Privacy & Security", no "This updates by itself"), and the microphone button still becomes "Open settings" after the first ask — `src/components/onboarding/screens/Permissions.tsx`, en `onboarding.permissions.turnOnMac`
- [x] Status updates by itself once granted — built — `src/components/onboarding/usePermissions.ts` (polling)
- [x] Continue only when both are allowed — built — `src/components/onboarding/screens/Permissions.tsx`
- [x] Relaunch path: "Relaunch Kalima" link, the relaunch returns here, then "Welcome back" — built (kept from Handy, as the plan says) — `src/components/onboarding/screens/Permissions.tsx`

### Shortcut

- [x] Title "Your shortcuts" over two shortcut cards — built — `src/components/onboarding/screens/Shortcut.tsx` (Demo.tsx is gone)
- [x] Hold to talk card: icon, name, "Hold the key to speak. Release it to paste.", large keycaps, Change — built — `src/components/onboarding/screens/Shortcut.tsx`
- [x] Hands-free card: fn Space, "Tap to start. Tap again to stop.", with its own Change — built — `src/components/onboarding/screens/Shortcut.tsx`, `hands_free` binding in `src-tauri/src/settings.rs` (kalima_default_bindings), `src-tauri/src/transcription_coordinator.rs`
- [x] Defaults are fn for Hold to talk and fn + Space for Hands-free — built (macOS) — `src-tauri/src/settings.rs` (get_default_settings, kalima_default_bindings)
- [x] Change: keys show "…" with a ring, the button becomes Cancel, new keys go in, Esc cancels — built — `src/components/onboarding/screens/Shortcut.tsx`, `src/hooks/useShortcutCapture.ts`, `onboarding.css` .shortcut-card[data-capturing]
- [x] fn alone, Right ⌘ alone, or modifiers only (⌃⌥) can be a shortcut — built: modifier-only capture commits, `fn` and `command_right` validate (tests); not tried on a real keyboard — `src/hooks/useShortcutCapture.ts`, `src-tauri/src/shortcut/handy_keys.rs`
- [x] "Hold-to-talk presets": Fn / Globe, Right ⌘, Control + Option — built (macOS only) — `src/components/onboarding/screens/Shortcut.tsx` MAC_PRESETS
- [x] Hint while capturing: "Press the new keys" — built ("Press the new keys. Esc cancels.") — `src/components/onboarding/screens/Shortcut.tsx`, en `onboarding.shortcut.captureHint`
- [x] Warning when ⌘ Space clashes with Spotlight, with the fix — built — `src/components/onboarding/screens/Shortcut.tsx` isSpotlightClash, en `onboarding.shortcut.spotlightWarning`
- [x] Continue disabled while capturing keys — built — `src/components/onboarding/screens/Shortcut.tsx`
- [x] No endless loop: the board's Shortcut step is still — built: the step is static cards; the Demo laptop animation and `demo.css` are gone — `src/components/onboarding/screens/Shortcut.tsx`

### Try it (Practice)

- [x] Waiting view until the model is ready: title "Getting dictation ready", "Installing your speech model", "Download paused" or "Download interrupted", plus a download card (model, status, Pause/Resume/Retry, bar) — built — `src/components/onboarding/screens/Practice.tsx` (!ready branch), en `onboarding.waiting`
- [x] "Choose a speech model" button when nothing is downloading — built (opens the model sheet on Welcome) — `src/components/onboarding/screens/Practice.tsx`, `OnboardingFlow.tsx`
- [x] Title "Try it" — built — `src/components/onboarding/screens/Practice.tsx`
- [x] Microphone row: icon, "Microphone", device name, "Change mic" / "Done" — built — `src/components/onboarding/screens/Practice.tsx`
- [x] Microphone list as radio rows with a check, opening over 180 ms — built — `src/components/onboarding/screens/Practice.tsx`, `src/components/onboarding/kalimaUi.css` .disclosure
- [x] Live microphone level drives the bar — built — `src/components/onboarding/screens/Practice.tsx` useMicLevel, `src-tauri/src/overlay.rs` watch_mic_levels
- [x] Practice-language buttons when detection is Manual and several languages have samples — built — `src/components/onboarding/screens/Practice.tsx` (sheet-seg), `src/components/onboarding/data/samples.ts`
- [x] Mail preview with the real Mail app icon and the label "Mail preview" — built — `src/components/onboarding/screens/Practice.tsx`, `src/components/onboarding/assets/mail.png`
- [x] Prompt sentence in quotes in the practice language (en, ar, fr, es on the board) — built — `src/components/onboarding/data/samples.ts` PRACTICE_PROMPTS
- [x] Hold button: "Hold to talk" with its keycap, then "Release to insert", then "Hold to try again"; works by pointer or by the real shortcut — built — `src/components/onboarding/screens/Practice.tsx`, `src-tauri/src/commands/transcription.rs` practice_hold
- [ ] A real spoken take lands in the message — unverified: needs the running app — check a held take with a downloaded model pastes into the Mail preview (history event plus 450 ms late paste) — `src/components/onboarding/screens/Practice.tsx`
- [ ] Status line: "Listening. Release to insert the text.", then "Writing…", then "Sample inserted." — partly: listening and writing lines match; the last reads "Inserted." not "Sample inserted." — `src/components/onboarding/screens/Practice.tsx`, en `onboarding.practice.inserted`
- [x] Too-short hold hint: "Hold a little longer before releasing." — built (under 250 ms) — `src/components/onboarding/screens/Practice.tsx` SHORT_HOLD_MS
- [x] Result line "{language} · {model}" after a take — built (replaced by the slow-model line when slow) — `src/components/onboarding/screens/Practice.tsx`
- [x] "Microphone help" toggle with a hint, plus an AirPods-specific hint — built — `src/components/onboarding/screens/Practice.tsx`
- [ ] Compare "What Kalima wrote" / "What you said" after a take, swapping the text — partly: only shown when the two texts differ (the board shows it after every take) — `src/components/onboarding/screens/Practice.tsx`
- [x] Bar on this step: 10 bars that rise and fall smoothly, a sweep while writing, hidden 2 s after the paste — built (1.8 s rest, then fade); motion not seen running — `src/components/shared/KalimaBar.tsx` REST_MS
- [ ] Skip in the top bar; Continue appears only after a take — partly: Skip sits in the top bar and goes after a take, but Continue is always shown (disabled) instead of appearing after a take — `src/components/onboarding/screens/Practice.tsx`

### You're set

- [x] Kalima mark plays once (scales .76 → 1.065 → 1) — built — `src/components/onboarding/screens/Finish.tsx` KalimaMark play, `src/components/onboarding/screens/finish.css` kalima-ready
- [x] Title "You're set." — built — `src/components/onboarding/screens/Finish.tsx`
- [x] Languages row: first four native names, then "+N more" — built (SHOWN = 4); the row opens the languages sheet on Welcome and comes back here — `src/components/onboarding/screens/Finish.tsx`
- [x] Speech model row: plan name with a check — built (or the live download until ready; opens the model sheet and comes back) — `src/components/onboarding/screens/Finish.tsx`
- [x] To talk row: Hold [keys] — built — `src/components/onboarding/screens/Finish.tsx`
- [x] Open Kalima from: Menu bar or Dock, with a sliding highlight (250 ms) and a hint line; saved as `show_tray_icon` — built — `src/components/onboarding/screens/Finish.tsx`, `src/components/onboarding/screens/finish.css`
- [x] Choosing Dock reveals a shelf with real Finder, Notes, Mail and Terminal icons, and the mark shrinks into it — built — `src/components/onboarding/screens/Finish.tsx`, `src/components/onboarding/assets/`, `finish.css` [data-place="dock"]
- [x] "Keep the bar on screen" switch, with hint (on: "It stays as a small line you can click."; off: "Off: it hides 2 s after you talk.") — built — `src/components/onboarding/screens/Finish.tsx`, `overlay_keep_on_screen` in `src-tauri/src/settings.rs`, `src-tauri/src/kalima_settings.rs`, `src-tauri/src/overlay.rs`
- [ ] Main button "Start using Kalima", which then reads "Kalima is ready" — partly: "Start using Kalima" closes onboarding at once; there is no "Kalima is ready" state or string — `src/components/onboarding/screens/Finish.tsx`, `OnboardingFlow.tsx` finish
- [x] Start at login switch, saved when onboarding finishes — built (the board's finish step doesn't show it; Settings › App has it) — `src/components/onboarding/screens/Finish.tsx`, `src/components/onboarding/OnboardingFlow.tsx` finish
- [ ] You're set can't be reached until the model is ready — partly: Skip on Try it (even in the waiting view) reaches it, and "Start using Kalima" is not gated on the model — `src/components/onboarding/screens/Practice.tsx`, `src/components/onboarding/screens/Finish.tsx`

### Motion and strings (onboarding-wide)

- [x] Step entrance: the content moves as one piece, 240 ms, 10 px from the direction of travel, opacity .5 → 1, mirrored in Arabic — built — `src/App.css` step-in, `src/components/onboarding/OnboardingShell.tsx`, `src/components/onboarding/stepMotion.ts`
- [x] Disclosures open over 180 ms (opacity .45, 4 px rise) — built — `src/components/onboarding/kalimaUi.css`
- [x] Sheet entrances (180 ms backdrop, sheet scale, 220 ms content) and "More options" over 200 ms — built — `src/components/onboarding/onboarding.css` (.sheet-scrim, .sheet, kalima-view, .adv), `sheets/ModelSheet.tsx`
- [x] Interface menu drops in (4 px, .97 scale, 160 ms) — built — `src/components/onboarding/AppLanguageMenu.tsx`, `onboarding.css` kalima-menu
- [x] Press feedback: buttons scale to .97 on press — built in onboarding (.btn, .text-action, .icon-action :active) — `src/components/onboarding/onboarding.css`
- [x] Switch knob springs over 180 ms — built — `src/components/onboarding/screens/finish.css`
- [x] Reduced motion: onboarding animations off or instant — built — `src/App.css` `[data-onboarding]` rule, `finish.css`
- [x] Arabic strings for every onboarding screen — built: every en `onboarding.*` key has an Arabic value — `src/i18n/locales/ar/translation.json`
- [x] French and Spanish strings (`onb_ui_strings.json`) — built: every en `onboarding.*` key has fr and es values — `src/i18n/locales/fr/translation.json`, `src/i18n/locales/es/translation.json`

## Pill / recording overlay

Board: `canvas-project/Pill.dc.html` (direction D, chosen), `Kalima.dc.html` ("the bar becomes the mark"), `System.dc.html` ("Things that float over other apps"), Settings › Bar in `app_script.js`. The pill is built: `src/overlay/RecordingOverlay.tsx` and `.css` (stage, chips, style menu, live card, notice), `src/components/shared/KalimaBar.tsx` (the bar's motion), `src-tauri/src/overlay.rs` (non-key NSPanel, show/settle/rest), `frontmost.rs`, `caret.rs`. Commit 4776d7d2 enlarged the bar about 1.35× over the board (handle 54 × 8, talking 128 × 36, working 88 × 14), so items whose only gap is size say so. Hover and clicks on the never-key panel still need a check in the running app.

- [ ] Rest: a 40 × 6 handle stays docked at the bottom centre — partly: docks when "Keep the bar on screen" is on, but the handle is 54 × 8 (enlarged in 4776d7d2) — `KalimaBar.tsx`, `RecordingOverlay.tsx` (`overlay-rest`), `overlay.rs` `keeps_rest`
- [ ] Hover or press: handle grows to a 96 × 28 pill in 200 ms with a small overshoot — unverified: needs the running app — check hover reaches the never-key panel (macOS panel has no accept_first_mouse); code grows 54 × 8 → 128 × 36 in 200 ms with easeOutBack — `KalimaBar.tsx` peek, `RecordingOverlay.tsx` `kp-handle`, `overlay.rs`
- [ ] Hover hint "Hold fn to dictate" — unverified: needs the running app — check the native tooltip shows on the never-key panel; it is a `title` reading "Hold {{keys}} to dictate" with the real shortcut — `RecordingOverlay.tsx`, `src/i18n/locales/en/bar.json`
- [x] Pill colour #131315 in both modes, warm-white bars, light ring in dark mode — built — `src/components/shared/kalimaBar.css`, `src/styles/theme.css` (`--bar-ring`)
- [ ] Listening: 10 bars wake left to right 30 ms apart, then follow loudness (3-21 px) with a ripple travelling left to right — partly: wake, ripple and loudness are built, but bars run 4-27 px (enlarged in 4776d7d2) — `KalimaBar.tsx`
- [x] Bars smooth, not jittery (rise τ 70 ms, fall τ 140 ms, ~4 Hz syllable modulation) — built (the syllable rhythm is the board's demo voice, `voiceLevel`; the pill follows the real mic level) — `KalimaBar.tsx`, `RecordingOverlay.tsx` `mic-level`
- [x] No dots anywhere in the live bar (not inside, not the two nuqtas above) — built: ten bars and a sweep only — `KalimaBar.tsx`
- [ ] Release: bars fade in 90 ms while the pill shrinks to a 64 × 10 capsule in 200 ms — partly: 90 ms fade and 200 ms shrink are built, but to 88 × 14 (enlarged in 4776d7d2) — `KalimaBar.tsx` work phase
- [x] Working: a band of light sweeps across the capsule (620 ms cycle) until the text is ready — built — `KalimaBar.tsx`, `kalimaBar.css` `.kalima-bar-sweep`
- [x] Pasting: tucks back to the handle in 130 ms as the text lands — built (`PASTE_MS`, `overlay-pasted` from `settle_recording_overlay`) — `KalimaBar.tsx`, `src-tauri/src/overlay.rs`, `actions.rs`
- [x] Bar hides 2 s after you finish unless "Keep the bar on screen" is on — built (setting in Settings › Bar and onboarding Finish) — `overlay.rs` `OVERLAY_SETTLE_MS`, `KalimaBar.tsx` `REST_MS`, `src/pages/settings/groups.tsx`
- [x] Destination chip: the frontmost app's real icon and name (for example Mail) — built — `src-tauri/src/frontmost.rs`, `RecordingOverlay.tsx` `kp-dest`
- [ ] Style chip with ⌄ opens the style menu: ⌘0 Just my words, ⌘1 Email, ⌘2 Message, ⌘3 Notes, check on the current one — unverified: needs the running app — check a click on the ⌄ chip reaches the never-key panel; the menu, keys and check are built — `RecordingOverlay.tsx` `kp-menu`, `src-tauri/src/overlay.rs`
- [x] ⌘0-⌘3 switch the style while recording; the pasted text changes with it — built (macOS keys registered only while recording; `pill_picked` shapes the take) — `src-tauri/src/shortcut/mod.rs` `apply_style_key`, `shortcut/handler.rs`, `src-tauri/src/kalima_styles.rs`
- [x] Chips fade in 120 ms after listening starts and fade out 120 ms after release — built — `RecordingOverlay.css` `.kp-chips`
- [ ] Style menu is glass — unverified: needs the running app — check it blurs the app behind it; it is a CSS translucent fill with backdrop-filter in a transparent webview, no native vibrancy — `RecordingOverlay.css` `.kp-menu`
- [x] Optional live words card above the pill: sure words in ink, unsure words muted (streaming models only) — built — `RecordingOverlay.tsx` `kp-card`
- [ ] Notice in the same pill: "Couldn't paste here. It's copied." with ⌘V keycap — partly: wording and ⌘V keycap are built, but the notice is a separate glass capsule (light in light mode) with a "!" badge, not the near-black pill the board shows — `RecordingOverlay.tsx` `kp-notice`, `RecordingOverlay.css`, `System.dc.html`
- [x] Pill notice uses no traffic-light colours or dots — built: the glyph is muted grey and `level-*` has no styles — `RecordingOverlay.css` `.kp-notice-glyph`
- [x] Position: Bottom, Top, or Near the text — built (Near the text falls back to the bottom when the app hides its caret) — `src-tauri/src/settings.rs` `OverlayPosition`, `src-tauri/src/caret.rs`, `overlay.rs`, `groups.tsx`
- [ ] Enter 180 ms spring / exit 120 ms ease-in; reduced motion turns them into fades — partly: exit is 120 ms ease-in, but enter is a 180 ms ease-out opacity fade with no spring or rise (only the bar springs), and reduced motion removes the transitions instead of making them 120 ms fades — `RecordingOverlay.css`
- [x] Pill window never takes focus and never shows foggy glass (non-key window) — built: non-activating NSPanel, `can_become_key_window: false`, `no_activate`, `focusable(false)`, no native vibrancy — `src-tauri/src/overlay.rs`

## Menu bar (tray) and its panel

Board: `Kalima.dc.html` (menu bar mark), `docs/study/05-icons.md` §2 (menu bar states), Settings › App "Show in the menu bar", onboarding Finish "Menu bar or Dock". There is no menu bar panel board yet: the memory note lists "the menu bar panel and notices board" as the next design step, so the panel itself is undesigned.

- [x] Idle icon: the mark as a template image — built — `src-tauri/src/tray.rs`, `resources/tray_idle*.png`
- [x] Recording icon: bars stand tall, no nuqtas — built — `resources/tray_recording*.png`, `tray-icons.swift`
- [x] Working icon: the pill outline with short bars — built — `resources/tray_transcribing*.png`
- [x] Needs attention: "!" replaces the last bar (no colour dot) — built — `resources/tray_idle_warning*.png`, `tray.rs` `get_icon_path`
- [x] Downloading icon: bars fill in four steps while a model downloads — built — `src-tauri/resources/tray_downloading_{0..3}*.png`, `tray.rs` `set_download_progress`, `src-tauri/src/lib.rs`
- [x] Icons drawn for 18 pt (36 × 36 px template) — built (every `tray_*.png` is 36 × 36 px) — `src-tauri/resources/`
- [x] Nothing in the menu bar animates — built (download icon steps per quarter, never animated) — `tray.rs`
- [x] Menu items have no icons — built — `tray.rs` `build_menu`
- [x] Menu wording in Kalima's terms and the main language (Settings, Paste the last dictation, Check for updates, Quit Kalima) — built (Handy's language submenu kept on purpose; version moved to the tooltip) — `tray.rs` `build_menu`, `src-tauri/src/tray_i18n.rs`, `src/i18n/locales/*/translation.json` (`tray`)
- [ ] Check for updates in the menu works — unverified: needs the running app — check the item is enabled and finds `latest.json` on `yeegz/kalima` releases (`KALIMA_UPDATE_FEED_READY = true`, own key) — `tray.rs`, `src-tauri/src/lib.rs` (`check_updates`), `settings.rs`
- [x] Notice line in the menu opens the window — built — `tray.rs` (`notice` item), `lib.rs`
- [x] Cancel item while recording or working — built — `tray.rs`
- [x] Show in the menu bar off: Dock icon instead, reopen from Dock, Applications or Spotlight — built — `src/pages/settings/groups.tsx` (`menubar` row), `src-tauri/src/lib.rs` (activation policy, `RunEvent::Reopen`)
- [ ] Menu bar panel (a popover with recent dictations, model status and so on) — not built, and no board exists yet — memory `project-handy-fork-dictation-app.md`

## Main window: sidebar and Home

- [x] Window frame: 980 × 680, traffic lights sit inside the sidebar (hidden title bar), no window title text — built: overlay title bar with hidden title once onboarding is done (820 × 560 minimum) — `src-tauri/src/lib.rs` `set_main_window_mode`, `src-tauri/src/utils.rs` `APP_WINDOW_SIZE`, `src/components/shell/MainWindow.tsx` `useAppWindowFrame`
- [x] Sidebar 208 px on its own sidebar tint, no divider lines — built — `src/components/shell/shell.css` `.side`, `src/styles/kalima-tokens.css` `--side`
- [x] Sidebar top: Kalima mark (B1) and "Kalima" wordmark side by side, Alexandria 17 px, theme ink — built — `src/components/shell/AppSidebar.tsx` `.sidebar-brand`, `src/components/shell/shell.css`
- [x] Nav items Home, Styles, Dictionary, Models, each with its own 16 px stroke icon — built — `src/components/shell/AppSidebar.tsx`, `src/components/shell/routes.ts` `MAIN_PAGES`/`PAGE_GLYPH`, `src/components/shell/glyphs.ts`
- [x] Selected nav item: grey select fill, ink text, weight 600; others ink-2 — built — `src/components/shell/shell.css` `.navbtn[aria-current="page"]`
- [x] Nav hover fill and 90 ms press scale, focus ring — built: real buttons — `src/components/shell/shell.css` `.navbtn`
- [x] Settings button pinned at the bottom of the sidebar — built — `src/components/shell/AppSidebar.tsx`
- [x] Opening Settings swaps the sidebar to "‹ Kalima" back, "Search settings" field with ⌘F hint and the 10 group list — built (Debug group added only in debug mode) — `src/components/shell/AppSidebar.tsx`, `src/components/shell/routes.ts` `SETTINGS_GROUPS`
- [x] No footer bar (board has none) — built: `MainWindow` renders no footer; old `src/components/footer/` and `src/components/Sidebar.tsx` are unused dead files — `src/App.tsx`, `src/components/shell/MainWindow.tsx`
- [x] Download card at the bottom of the sidebar on every page, Settings too: model name, "Downloading · 46%", progress bar — built — `src/components/shell/DownloadCard.tsx`, `src/components/shell/AppSidebar.tsx`
- [ ] Download card paused state: "Paused · 46%", grey bar — partly: shows correctly, but "paused" lives only in the card's local state; the card remounts when the sidebar swaps to or from Settings (and on restart), so a paused download's card disappears — `src/components/shell/DownloadCard.tsx`, `src/components/shell/AppSidebar.tsx`
- [x] Download card Pause / Resume icon button (24 px, labelled) — built — `src/components/shell/DownloadCard.tsx` `.dl-card-btn`
- [x] Download card shows "· +N" when more than one model is downloading — built — `src/components/shell/DownloadCard.tsx`, `src/i18n/locales/en/shell.json` `download.more`
- [x] Download card finish: "On your Mac", bar turns green, check pops in (380 ms), holds about 1.4 s, then slides out and fades (320 ms) — built — `src/components/shell/DownloadCard.tsx` `DONE_HOLD_MS`/`DONE_OUT_MS`, `src/components/shell/shell.css` `.dl-card-done`/`.dl-card.out`
- [x] Download card enters with noteIn 320 ms; plain fade under reduced motion — built — `src/components/shell/shell.css` `.dl-card`
- [x] Clicking the download card opens Models with that model selected — built — `src/components/shell/AppSidebar.tsx` `openModel`, `src/pages/models/ModelsPage.tsx` `focus`
- [x] Page change: content rises in 210 ms (5 px, from 0.56 opacity); plain fade under reduced motion — built — `src/components/shell/shell.css` `.page` `kalima-pagein`
- [ ] Main window right-to-left when Kalima's language is Arabic (sidebar on the right, arrows and back chevron flipped) — unverified: needs the running app — check in Arabic that the sidebar sits right, the back chevron flips, and where the macOS traffic lights land — `src/components/shell/MainWindow.tsx` `dir`, `src/components/shell/shell.css` `.flipx`, `src/i18n/locales/ar/shell.json`
- [x] Home page with "Home" title as the default page — built — `src/components/shell/MainWindow.tsx`, `src/pages/home/HomePage.tsx`
- [x] Week line beside the title: "4,812 words this week" over "in 34 minutes of talking" — built — `src/pages/home/WeekLine.tsx`, `src/i18n/locales/en/home.json` `week`
- [x] 7-day strip: one small bar per day with weekday letters, today marked, empty days as stubs; bars grow in (420 ms) — built — `src/pages/home/WeekLine.tsx`, `src/components/shell/board.css` `.week-day`
- [x] Week line rotates once: words → "About 1 h 26 min saved / compared with typing" → "142 words a minute / your pace this week" → back to words, 3.2 s apart, 6 px roll with blur, then rests; no rotation under reduced motion — built — `src/pages/home/WeekLine.tsx`, `src/pages/home/homeModel.ts` `rotationOrder`, `src/components/shell/board.css` `.week-text`
- [x] Hover or focus on the week line holds the rotation — built — `src/pages/home/WeekLine.tsx`
- [x] Rotation restarts when you come back to Home — built: Home remounts per visit — `src/components/shell/MainWindow.tsx` `routeKey`, `src/pages/home/WeekLine.tsx`
- [x] Clicking the week line opens a "This week" popover: Last week, Talking, Your pace, Time saved, each with an icon; outside click closes — built — `src/pages/home/WeekLine.tsx`, `src/pages/home/HomePage.tsx`
- [x] Backend for week stats: words and talking time per entry, summed per day, totals only — built: `word_count`/`duration_ms` columns and a `word_totals` table — `src-tauri/src/home/stats.rs`, `src-tauri/src/home/commands.rs` `get_week_stats`, `src-tauri/src/managers/history.rs`
- [x] History search field "Search what you said" with ⌘F hint — built — `src/pages/home/HomePage.tsx`
- [x] App filter chip with a menu (Any plus each app with its real icon) — built: app saved per entry (`app_name`, `app_id`) — `src/pages/home/FilterChip.tsx`, `src/pages/home/AppIcon.tsx`, `src-tauri/src/managers/history.rs`
- [x] Language filter chip: Any, English, Arabic, Both in one — built ("Both in one" only when your languages use different scripts) — `src/pages/home/HomePage.tsx`, `src/pages/home/homeModel.ts` `languageChoices`
- [x] "Transcribe a file" button with icon above the list — built — `src/pages/home/HomePage.tsx`
- [x] History grouped by day under sticky "Today" / "Yesterday" headers — built — `src/pages/home/HomePage.tsx`, `src/pages/home/homeModel.ts` `groupByDay`
- [x] Row: real app icon, tidied text on one line, app name, then recording time (clock icon) and clip length (wave icon) with tooltips — built — `src/pages/home/HistoryRow.tsx`
- [x] Copy icon appears on row hover — built — `src/pages/home/HistoryRow.tsx` `.rowacts`, `src/pages/home/home.css`
- [x] Row opens in place and lifts one layer (260 ms); one open at a time — built — `src/pages/home/HomePage.tsx` `openId`, `src/pages/home/home.css` `.home-row.open`, `src/components/shell/board.css` `.hitem`
- [x] Open row: Copy (button with icon) and Paste again — built — `src/pages/home/HistoryRow.tsx`, `src-tauri/src/home/commands.rs` `paste_again`
- [x] "More" / "Less" toggle reveals details (180 ms) — built — `src/pages/home/HistoryRow.tsx`, `src/components/shell/board.css` `.history-details`
- [x] Row text is what Kalima wrote (tidied) — built — `src/pages/home/homeModel.ts` `shownText`/`writtenText`
- [x] Details: "You said" well with your exact words — built — `src/pages/home/HistoryRow.tsx`, `src/pages/home/homeModel.ts` `saidText`
- [x] Details action Play — built — `src/pages/home/HistoryRow.tsx` `AudioPlayer`
- [x] Details action "Use what I said" (swap to the raw words) — built (shown only when Kalima changed the words) — `src/pages/home/HistoryRow.tsx`, `src-tauri/src/home/commands.rs` `set_history_use_said`
- [x] Details action "Fix a word" (adds it to Dictionary) — built: opens Dictionary's add form with the selected word — `src/pages/home/HistoryRow.tsx`, `src/pages/dictionary/DictionaryPage.tsx`
- [x] Details facts: Processing time, Style, which model heard it, "What left your Mac" — built — `src/pages/home/HistoryRow.tsx` `.history-technical`
- [x] Delete as a small red text link with icon — built (asks to confirm first) — `src/pages/home/HistoryRow.tsx`
- [x] Failed row: plain reason, "Try again" (primary) and "Try another model" — built — `src/pages/home/HistoryRow.tsx`
- [x] Search with no hits: "Nothing matches. Try fewer words." — built — `src/pages/home/HomePage.tsx`
- [x] First day: app icons arrive staggered (40 ms apart, 520 ms pop) in the Home card — built: real icons of apps on this Mac — `src/pages/home/FirstDay.tsx`, `src/components/shell/board.css` `.arrive`
- [x] First day text: "Say your first words" / "Dictate in any app. Your recent dictations appear here." — built — `src/pages/home/FirstDay.tsx`, `src/i18n/locales/en/home.json` `first`
- [x] First day button "Hold [keys] to try" showing the Hold to talk shortcut as keycaps (fn shows a globe icon) — built — `src/pages/home/FirstDay.tsx`
- [x] Holding the real Hold shortcut (or the button) listens; release under 300 ms shows "Hold a little longer, then release."; while held "Listening… release to insert." with wave motion; then "Writing your sample…" — built — `src/pages/home/FirstDay.tsx`, `src-tauri/src/commands/transcription.rs` `practice_hold`
- [x] After the sample, the first history row appears and Home switches to the list — built — `src/pages/home/useHomeHistory.ts`, `src/pages/home/HomePage.tsx` `firstDay`
- [x] Week stats hidden on the first day — built — `src/pages/home/HomePage.tsx` `showWeek`

## Models

- [x] Page header: "Models" title, quiet "How grades work" link, Compare / List toggle button with icon — built — `src/pages/models/ModelsPage.tsx`
- [x] "How grades work" popover with close button — built (Escape closes, focus returns) — `src/pages/models/ModelsPage.tsx`, i18n `models.gradeNote`
- [x] List view: model list on the left, detail panel on the right — built — `src/pages/models/ModelsPage.tsx`, `src/pages/models/ModelDetail.tsx`
- [x] "Kalima's pick for English and Arabic" row at the top of the list — built — `src/pages/models/ModelsPage.tsx` pickId, i18n `models.pickFor`
- [x] Filter chips with icons: All, On Mac, Fastest, Most accurate — built — `src/pages/models/ModelsPage.tsx` FILTERS, `src/pages/models/modelView.ts` filterViews
- [x] Ratings as a word plus a four-step coloured meter per language (Excellent, Very good, Good, Fair, Poor, Not covered) — built — `src/components/shared/RatingMeter.tsx`, `src/lib/models/rating.ts`
- [x] Row second line is its state: In use / Downloading N% / Paused · N% / On this Mac / Needs download · size / size — built — `src/pages/models/ModelsPage.tsx` stateText, i18n `models.state.*`
- [x] Downloading row: percent and Pause; paused row: Resume — built — `src/pages/models/ModelsPage.tsx`, `src/hooks/useModelRouting.ts` pause/resume
- [x] Detail header: model icon, name, maker · licence — built — `src/pages/models/ModelDetail.tsx`, `src/lib/models/kalimaModels.ts` MAKERS
- [x] Detail "In use for English and Arabic" line with check icon — built — `src/pages/models/ModelDetail.tsx` useLine
- [x] Detail "Chosen for X · download it to start" / "· ready when the download finishes" — built — `src/pages/models/ModelDetail.tsx` chosen-line
- [x] Detail while downloading: "Downloading · 46% of 528 MB", bar, Pause / Resume button — built — `src/pages/models/ModelDetail.tsx` model-detail-progress
- [x] Detail "Download · 528 MB" primary button with icon — built — `src/pages/models/ModelDetail.tsx`
- [x] "Use for all my languages" button — built (per-language routing replaces the single model) — `src/pages/models/ModelDetail.tsx`, `src/hooks/useModelRouting.ts` assignToAll, `src-tauri/src/language_routing.rs`
- [x] Remove a model that's on the Mac and not in use, red, with a confirm — built (confirm says what it frees) — `src/pages/models/ModelDetail.tsx`, i18n `models.detail.removeAsk`
- [x] "Best for" one-line purpose per model ("English and Arabic, even in one sentence") — built (catalog description as fallback) — `src/pages/models/ModelDetail.tsx`, i18n `models.best.*`
- [x] Detail "Your languages": meter, word and "4.9 wrong words in 100" or "Does not know this language" per language — built — `src/pages/models/ModelDetail.tsx`
- [x] Detail "Use it for" language chips (assign this model to a language; greyed if it can't) — built — `src/pages/models/ModelDetail.tsx`
- [x] "Assigned models" box: each language → its model, detection mode, "Language settings" link to Settings › Languages — built — `src/pages/models/ModelDetail.tsx` model-routing
- [x] On this Mac: speed bars plus "0.48 s for 10 s of speech", note "Measured on this MacBook Pro (M1 Pro), median of 5 runs" or "Not measured on this Mac yet" — built — `src/pages/models/ModelDetail.tsx`, `src/pages/models/MacSpeedBars.tsx`, `src/lib/models/macSpeed.json`
- [x] Detail facts: download size, number of languages, licence — built — `src/pages/models/ModelDetail.tsx`
- [x] Detail panel fades in on change (160 ms) — built (keyed by model, `.detail` kb-pagein 160 ms) — `src/pages/models/ModelDetail.tsx`, `src/components/shell/board.css`
- [x] Compare view: table Model / Accuracy / Speed / Size, only models that cover all your languages — built (plus a Status column) — `src/pages/models/ModelsPage.tsx` CompareTable, `src/pages/models/modelView.ts` compareViews
- [x] Compare sort by clicking a head (↓ marks the active one) — built — `src/pages/models/ModelsPage.tsx`, i18n `models.compareTable.sorted`
- [x] Compare row: Download button with icon for models not on the Mac, state text for the rest; name opens it in List — built — `src/pages/models/ModelsPage.tsx` CompareTable
- [ ] Ratings from docs/study (FLEURS now; Mac benchmark and stress results when merged) — partly: FLEURS from the catalog and Mac speeds bundled; stress results not used anywhere — `src/lib/models/catalog.ts` errorFor, `src/lib/models/macSpeed.json`, `docs/study/08-local-model-benchmarks.md`

## Languages / How you speak

- [x] Settings › Languages is its own group with a globe icon — built — `src/components/shell/routes.ts` GROUP_GLYPH, `src/pages/settings/SettingsPage.tsx`, `src/pages/settings/languages/LanguagesGroup.tsx`
- [x] "Languages you speak" row: your languages as text, "Change" button, detail "Kalima picks a model for each one." — built — `src/pages/settings/languages/LanguagesGroup.tsx`
- [x] Languages sheet: title, close button, scrim, sheet rises in (340 ms) — built — `src/pages/settings/languages/LanguagesSheet.tsx`, `src/components/shell/board.css` kb-sheetin
- [x] Sheet search "Search 7,038 languages" over the full registry — built (count comes from the data: reads "Search 7,037 languages") — `src/pages/settings/languages/LanguagesSheet.tsx`, `src/lib/languages/registry.json`
- [x] Sheet sections "On your keyboards" then "All languages" — built — `src/pages/settings/languages/LanguagesSheet.tsx`, `src-tauri/src/keyboard_languages.rs`
- [x] Sheet row: checkbox, native name with English name under it — built — `src/pages/settings/languages/LanguagesSheet.tsx` row
- [x] Sheet row status: assigned model name / "downloading N%" / "paused N%" / "needs download" / "No model yet · closest: X" / "Omnilingual · not graded on Mac yet" — built — `src/pages/settings/languages/LanguagesSheet.tsx` statusOf, i18n `languages.status.*`
- [x] Sheet row rating: meter and word for the assigned model — built — `src/pages/settings/languages/LanguagesSheet.tsx`
- [x] Sheet footer: "N chosen" and Done — built — `src/pages/settings/languages/LanguagesSheet.tsx`
- [x] "How you speak <language>" row for every language you speak (e.g. "Egyptian · Egypt", else "Any accent") — built — `src/pages/settings/languages/HowYouSpeak.tsx`, `src/lib/languages/varieties.ts` varietyLabel
- [x] Per-language dialect, accent and script choices from onb_varieties.json (101 languages, tested rating or "Not tested", Apple regions first) — built — `src/pages/settings/languages/HowYouSpeak.tsx`, `src/lib/languages/varieties.json`, `src-tauri/src/settings.rs` language_varieties
- [ ] Script choice — partly: chips shown for zh, az, tk, ur, uz, but only Chinese output is converted; the other scripts are saved and never applied — `src/pages/settings/languages/HowYouSpeak.tsx`, `src-tauri/src/language_routing.rs` chinese_script_for
- [x] Dialect and accent sent as a prompt hint and custom words — built (prompt when the model takes one, else added to vocabulary) — `src-tauri/src/language_routing.rs` variety_prompt, `src-tauri/src/managers/transcription.rs`
- [x] "Learn from my fixes" switch (corrected words go to Dictionary) — built — `src/pages/settings/languages/LanguagesGroup.tsx`, `src-tauri/src/commands/languages.rs` learn_dictation_correction, `src/pages/home/LearnCorrection.tsx`
- [x] "Language detection" Automatic / Manual segmented control with a detail line that changes — built — `src/pages/settings/languages/LanguagesGroup.tsx`
- [x] Manual: "Dictation language" segmented control of your languages — built — `src/pages/settings/languages/LanguagesGroup.tsx`
- [x] Automatic: detect one language per recording and use that language's assigned model — built — `src-tauri/src/language_routing.rs`, `src-tauri/src/managers/transcription.rs` recording_model/model_after_detection
- [x] "Translate to English" switch, "Speak any language, get English text." — built — `src/pages/settings/languages/LanguagesGroup.tsx`

## Styles

- [x] Styles page in the sidebar with "Styles" title — built — `src/components/shell/routes.ts` MAIN_PAGES, `src/pages/styles/StylesPage.tsx`
- [x] "Tidy up my words" switch beside the title, on by default — built (on by default on Apple silicon only) — `src/pages/styles/StylesPage.tsx`, `src-tauri/src/settings.rs` default_post_process_enabled
- [x] Styles dim (40%) when tidy-up is off — built — `src/pages/styles/StylesPage.tsx` dim
- [x] Four category choices with icons: Personal messages, Work messages, Email, Everything else — built — `src/pages/styles/StylesPage.tsx` CATEGORIES, CATEGORY_GLYPHS
- [x] Three style cards per category showing the same sample in each style (Formal / Casual / Very casual; Formal / Casual / Just my words; Formal / Friendly / Short; Clean / As a list / Just my words); ring and check on the picked one, saved on click — built — `src/pages/styles/StylesPage.tsx`, `src-tauri/src/kalima_styles.rs`
- [x] "For each app" card: real app icon, app name, style select per app — built — `src/pages/styles/StylesPage.tsx` PerAppCard, `src/pages/styles/controls.tsx` AppIcon
- [x] "Add an app" action with icon — built (running apps, or choose an .app) — `src/pages/styles/StylesPage.tsx`, `src-tauri/src/commands/kalima_styles.rs` list_running_apps
- [x] Per-app style applied from the frontmost app at paste time — built (frontmost app noted when the take starts; a pill pick wins) — `src-tauri/src/kalima_styles.rs` decide_for_take, `src-tauri/src/actions.rs`, `src-tauri/src/app_catalog.rs`
- [x] "Who tidies it up": Apple Intelligence, "On this Mac. Free, no key, nothing leaves." as the default — built (default on Apple silicon; OpenAI elsewhere) — `src/pages/styles/StylesPage.tsx` EngineCard, `src-tauri/src/settings.rs` default_post_process_provider_id
- [x] "A model on this Mac" (Ollama or LM Studio at 127.0.0.1) — built — `src/pages/styles/StylesPage.tsx` LocalFields
- [x] "A cloud provider": Provider select and "Your key" field open under it — built — `src/pages/styles/StylesPage.tsx` CloudFields
- [x] Cloud note: "Your text (never the audio) is sent to this provider. Each item in Home shows when that happened." — built — `src/pages/styles/StylesPage.tsx`, i18n `styles.cloudNote`

## Dictionary

- [x] Dictionary page in the sidebar with "Dictionary" title — built — `src/components/shell/routes.ts`, `src/pages/dictionary/DictionaryPage.tsx`
- [x] Header buttons: Import (secondary) and Add word / Add snippet (primary), both with icons — built — `src/pages/dictionary/DictionaryPage.tsx`
- [x] Words / Snippets segmented tabs with a sliding thumb (380 ms spring) — built — `src/pages/dictionary/DictionaryPage.tsx`, `src/components/shell/board.css` .segthumb
- [x] Words table "Kalima hears → It writes" (arrow flips in Arabic), edit icon on row hover — built — `src/pages/dictionary/DictionaryPage.tsx`, `src-tauri/src/dictionary.rs`
- [x] Add a word — built — `src/pages/dictionary/DictionaryPage.tsx` EditorRow
- [x] Edit a word — built (edit icon or double-click; delete in the editor) — `src/pages/dictionary/DictionaryPage.tsx` EditorRow
- [x] Import words — built (.txt/.csv, "heard → written" or tab lines) — `src/pages/dictionary/DictionaryPage.tsx` importFile, `src-tauri/src/dictionary.rs` parse_import/merge_import
- [x] Snippets "When I say → It writes", expanded after transcription and before paste — built — `src-tauri/src/dictionary.rs` apply_snippets, `src-tauri/src/actions.rs`
- [x] Words empty state: icon tile, "No words yet", "Add names and words Kalima should always spell right.", Add word button — built — `src/pages/dictionary/DictionaryPage.tsx`
- [x] Snippets empty state: "No snippets yet", "Say a short phrase, get a longer text.", Add snippet button — built — `src/pages/dictionary/DictionaryPage.tsx`
- [x] Filler words card on the Words tab: "Remove filler words" switch with "um, uh, er, يعني, اممم" — built — `src/pages/dictionary/DictionaryPage.tsx` FillerCard
- [x] Filler words "Edit list" action — built (with Use defaults) — `src/pages/dictionary/DictionaryPage.tsx` FillerCard, `src-tauri/src/dictionary.rs` clean_filler_words

## Settings

Board: `docs/design-drafts/app_script.js` settings array `G` (lines ~2547-3160) and `app_markup.html` lines ~210-260 (settings sidebar) and ~1843-2160 (settings page). The Languages group is listed in its own section. Settings is now rebuilt as Kalima's own page (`src/pages/settings/`); the defaults below are the board's for new installs (`get_default_settings` in `src-tauri/src/settings.rs`). No migration changes existing users' stored values, so someone upgrading from Handy keeps Handy's values (e.g. sounds off, history 5, start at login off).

### Settings page

- [x] Settings is one page opened from the sidebar's Settings button; the sidebar turns into the group list with "‹ Kalima" at the top to go back — built — `src/components/shell/AppSidebar.tsx`, `src/components/shell/MainWindow.tsx`, `src/pages/settings/SettingsPage.tsx`
- [x] Ten groups in the board's order with their own drawn icons (Shortcuts, Languages, Microphone, Bar, Sound, Pasting, Privacy, App, Advanced, About), selected group shown with a fill — built (Debug added at the end only in debug mode) — `src/components/shell/routes.ts`, `src/components/shell/glyphs.ts`, `src/components/shell/shell.css`
- [x] "Search settings" field at the top of the group list, with a ⌘F hint — built (⌘F focuses it) — `src/components/shell/AppSidebar.tsx`
- [x] Search results: matching rows from every group, listed under their group names, matching on row name and detail — built — `src/pages/settings/SettingsPage.tsx`
- [x] Search empty state: "Nothing matches. Try fewer words." — built — `src/pages/settings/SettingsPage.tsx`, `src/i18n/locales/en/settings.json` `kalimaSettings.noResults`
- [x] Group page title is the group name, large, with no lead sentence under it — built — `src/pages/settings/SettingsPage.tsx`
- [x] Row layout: name, at most one grey detail line shown inline, control on the trailing edge, divider between rows only — built — `src/pages/settings/rows.tsx` `Row`, `src/pages/settings/settings.css`
- [x] Switch control (track + sliding knob) — built — `src/pages/settings/rows.tsx` `Switch`
- [x] Segmented control for short choices (Paste / Type it / Copy only, Soft / Click / Pop, Text size, Kalima's language) — built — `src/pages/settings/rows.tsx` `Segmented`, `src/pages/settings/groups.tsx`
- [x] Picture picker: small window pictures with the pill drawn in place, ring on the selected one (used for bar position and appearance) — built — `src/pages/settings/rows.tsx` `Pictures`, `groups.tsx` `THEME_PICS`/`BAR_PICS`
- [x] Select row: current value plus a down chevron — built (opens the native menu) — `src/pages/settings/rows.tsx` `Select`
- [x] Shortcut row shows one keycap per key plus a "Change" button with a keys icon — built — `src/pages/settings/rows.tsx` `ShortcutKeys`
- [x] Shortcut row with no keys shows "+ Add shortcut" — built — `src/pages/settings/rows.tsx` `ShortcutKeys`
- [x] Recording state: large "Press the new keys" box plus a "Cancel" button; Esc cancels; keys appear as you press them — built (Esc does not cancel on Cancel's own row) — `src/pages/settings/rows.tsx`, `src/hooks/useShortcutCapture.ts`
- [x] Slider row with value shown at the end (Hold threshold, Keep a little more at the end, Volume) — built — `src/pages/settings/rows.tsx` `Slider`, `groups.tsx`
- [x] Value row (read-only text, e.g. Version, Licence, What leaves this Mac) — built — `src/pages/settings/rows.tsx` `Value`, `groups.tsx`
- [x] Link rows with an icon (folder, file, code, flag) — built — `src/pages/settings/rows.tsx` `LinkAction`, `groups.tsx`
- [x] Group footnote line under a group (Advanced: "Debug tools: ⌘⇧D") — built — `src/pages/settings/groups.tsx` (advanced `note`), `SettingsPage.tsx`
- [x] Handy rows that the board does not have, to be removed, hidden or moved: Input channel, Show What's New, Support Handy button, ggml acknowledgments group, Typing tool, auto-submit key choice, paste method extras (Ctrl+Shift+V, Shift+Insert, external script), post-processing shortcut — built: none are in the new groups; remaining Handy tools live only in the Debug group (⌘⇧D) — `src/pages/settings/groups.tsx`, `src/components/settings/debug/DebugSettings.tsx`

### Shortcuts

- [x] Hold to talk — default fn (Globe); "Talk while you hold it. Let go and the text is pasted." — built (macOS default `fn`; existing users keep their old key) — `src/pages/settings/groups.tsx`, `src-tauri/src/settings.rs` `get_default_settings`
- [x] Hands-free — its own shortcut, default fn Space; "Press once to start and again to stop." — built — `src-tauri/src/settings.rs` `kalima_default_bindings`, `src-tauri/src/transcription_coordinator.rs` `HANDS_FREE_BINDING`
- [x] Paste the last dictation — default ⌃⌘V; "For when the text landed in the wrong place." — built — `src-tauri/src/kalima_shortcuts.rs` `paste_last`, `settings.rs` `kalima_default_bindings`
- [x] Swap to what I said — default ⌥⌘Z (was ⌃⌥Z, too hard to reach); replaces the tidied text with your exact words — built — `src-tauri/src/kalima_shortcuts.rs` `swap_to_said`, `src-tauri/src/settings.rs` `SWAP_SAID_DEFAULT` (new default and migration uncommitted)
- [x] Switch language — default ⌃⌥L; cycles your dictation languages — built — `src-tauri/src/kalima_shortcuts.rs` `switch_language`
- [x] Translate to English — shortcut row, empty by default ("+ Add shortcut") — built — `src-tauri/src/kalima_shortcuts.rs` `TRANSLATE_BINDING`, `src/pages/settings/groups.tsx`
- [x] Cancel — esc; "Throws away the recording in progress." — built (hidden on Linux) — `src/pages/settings/groups.tsx`, `src-tauri/src/settings.rs`
- [x] Hold threshold slider, 250 ms; "A tap shorter than this starts hands-free instead." — built (250 ms for new installs; serde fallback for a missing key is 300) — `src/pages/settings/groups.tsx`, `src-tauri/src/settings.rs` `hold_threshold_ms`

### Microphone

- [ ] Microphone select; "Kalima comes back to this one when AirPods disconnect." — unverified: needs the running app — check that it returns to the chosen mic; note a chosen mic that disappears is reset to Default (`persist_default_microphone_after_fallback`) — `src/pages/settings/groups.tsx`, `src-tauri/src/managers/audio.rs` ~767
- [x] When the lid is closed (select, e.g. AirPods) — built (macOS only) — `src/pages/settings/groups.tsx` `lid`, `settings.rs` `clamshell_microphone`
- [x] Keep the microphone ready (off); "Starts faster, but the orange mic light stays on." — built — `src/pages/settings/groups.tsx` `ready`, `settings.rs` `always_on_microphone`
- [x] AirPods mode (on); "Avoids the low-quality call mode while you talk." — built (macOS only; on for new installs) — `src/pages/settings/groups.tsx` `airpods`, `settings.rs` `airpods_mode`
- [ ] Pause other sound while I talk (on); "Music and videos pause, then carry on." — partly: row reads "Quiet other sound while I talk" / "go silent" because `mute_while_recording` still mutes output instead of pausing media; default on — `src/pages/settings/groups.tsx` `mute`, `src/i18n/locales/en/settings.json`, `src-tauri/src/managers/audio.rs` `set_mute`
- [ ] Keep a little more at the end slider, 0.2 s; "Stops your last word being cut off." — partly: slider built, but the Rust default is 80 ms (shows 0.1 s, off the 100 ms step), not 200 — `src/pages/settings/groups.tsx` `buffer`, `src-tauri/src/settings.rs` `extra_recording_buffer_ms: 80`

### Bar

- [x] Show the bar (on); "The small pill that listens." — built (switch over `overlay_style`; off by default on Linux) — `src/pages/settings/groups.tsx` `bar`, `settings.rs` `default_overlay_style`
- [x] Where it sits: pictures Bottom / Top / Near the text — built (Near the text follows the caret, falls back when no caret) — `src/pages/settings/groups.tsx` `pos`, `src-tauri/src/overlay.rs` ~295, `src-tauri/src/caret.rs`
- [ ] Show words as I talk (off); "Only with models that can stream, like Parakeet Unified." — partly: switch built, but default is on (`OverlayStyle::Live`), and it shows for every model — `src/pages/settings/groups.tsx` `live`, `src-tauri/src/settings.rs` `default_overlay_style`
- [x] Show the app and style (on); "Two small chips beside the bar." — built — `src/pages/settings/groups.tsx` `chips`, `src/overlay/RecordingOverlay.tsx` `overlay_show_chips`
- [x] Keep the bar on screen (off); "Off: it hides 2 seconds after you finish talking." — built (exact 2 s hide delay not checked) — `src/pages/settings/groups.tsx` `handle`, `src-tauri/src/overlay.rs` `keeps_rest`

### Sound

- [x] Start and stop sounds (on); "So you know it heard you without looking." — built (on for new installs) — `src/pages/settings/groups.tsx` `sounds`, `settings.rs` `audio_feedback`
- [x] Sound: Soft / Click / Pop segmented — built (Soft = marimba; click/pop wavs in resources) — `src/pages/settings/groups.tsx` `SOUNDS`, `src-tauri/resources/click_*.wav`
- [x] Volume slider, 60% — built — `src/pages/settings/groups.tsx` `volume`, `settings.rs` `audio_feedback_volume: 0.6`
- [x] Play through: "Same as the Mac" select — built — `src/pages/settings/groups.tsx` `out`

### Pasting

- [x] How the text goes in: Paste / Type it / Copy only; "Type it works in apps that block pasting." — built — `src/pages/settings/groups.tsx` `paste`
- [x] Put my clipboard back (on); "What you copied before stays copied." — built (switch over `clipboard_handling`, default DontModify = on) — `src/pages/settings/groups.tsx` `restore`
- [ ] Press Return after pasting (on); "Sends the message in chat apps." — partly: switch built, but Rust default `auto_submit` is false (a test pins it off), so it starts off — `src/pages/settings/groups.tsx` `enter`, `src-tauri/src/settings.rs` `default_auto_submit`
- [x] Add a space after (on); "So the next sentence does not stick to this one." — built (on for new installs) — `src/pages/settings/groups.tsx` `space`, `settings.rs` `append_trailing_space`
- [x] Paste where I started (on); "If you switch apps while Kalima works, the text still goes to the first one." — built — `src/pages/settings/groups.tsx` `wait`, `src-tauri/src/actions.rs` ~809/1004, `src-tauri/src/frontmost.rs`

### Privacy

- [x] What leaves this Mac: "Nothing" (value row; changes only if a cloud provider is picked in Styles) — built — `src/pages/settings/groups.tsx` `leaves`
- [x] Keep history: "Last 500" select — built (500 for new installs) — `src/pages/settings/groups.tsx` `keepHistory`, `settings.rs` `history_limit: 500`
- [x] Keep recordings: "14 days" select; "So a dictation that failed can be tried again." — built (Weeks2 for new installs) — `src/pages/settings/groups.tsx` `keepRecordings`
- [x] Count words for Home (on); "Only totals, kept on this Mac." — built — `src/pages/settings/groups.tsx` `countWords`, `src-tauri/src/managers/history.rs`
- [x] Delete everything: red text link "Delete all history" — built — `src/pages/home/privacy/DeleteAllHistory.tsx`
- [x] Delete confirm state: "Delete 1,284 dictations and their recordings? This cannot be undone." with a "Delete everything" button and cancel — built (live count; Esc cancels) — `src/pages/home/privacy/DeleteAllHistory.tsx`

### App

- [x] Kalima's language: Main language / English / العربية segmented; "Menus follow the first language you speak…" — built (follows main by default; store re-applies it when spoken languages change) — `src/pages/settings/groups.tsx` `uilang`, `src/stores/settingsStore.ts` ~392
- [x] Appearance: pictures System / Light / Dark — built — `src/pages/settings/groups.tsx` `appearance`
- [x] Text size: Default / Large / Larger — built — `src/pages/settings/groups.tsx` `textsize`, `src/components/shell/MainWindow.tsx` `textSizeStyle`
- [x] Start at login (on) — built (on for new installs) — `src/pages/settings/groups.tsx` `login`, `settings.rs` `autostart_enabled: true`
- [ ] Open this window at start (off) — partly: switch built (inverse of `start_hidden`), but `start_hidden` defaults to false, so it starts on — `src/pages/settings/groups.tsx` `window`, `src-tauri/src/settings.rs` `default_start_hidden`
- [x] Show in the menu bar (on); "When off, reopen Kalima from the Dock, Applications, or Spotlight." — built — `src/pages/settings/groups.tsx` `menubar`
- [x] Check for updates (on); "Once a day. Asks before installing." — built (feed set in `src-tauri/tauri.conf.json`; locked only by env) — `src/pages/settings/groups.tsx` `updates`

### Advanced

- [x] Acceleration: "Automatic (Metal)" select — built — `src/pages/settings/groups.tsx` `accel`
- [x] Skip silence (on); "Faster, and stops made-up words in pauses." — built — `src/pages/settings/groups.tsx` `vad`
- [x] Long recordings in parts (on); "Past 30 seconds, Kalima starts working while you talk." — built (live chunked decode) — `src/pages/settings/groups.tsx` `chunks`, `src-tauri/src/managers/transcription/policy.rs`
- [x] Free model memory: "After 15 minutes"; "Your Mac gets memory back; the next dictation takes a second longer." — built (Min15 for new installs) — `src/pages/settings/groups.tsx` `unload`
- [x] Experimental features (off) — built — `src/pages/settings/groups.tsx` `exp`
- [x] Data folder: path shown as detail, "Open" link with folder icon — built — `src/pages/settings/groups.tsx` `data`
- [x] Logs: "Open logs" link with file icon; "For bug reports. Nothing is sent." — built — `src/pages/settings/groups.tsx` `logs`

### About

- [x] Version: "Kalima 0.1.0" value — built (shows the running version, now 0.1.2) — `src/pages/settings/groups.tsx` `version`, `src-tauri/tauri.conf.json`
- [x] Updates: "Check now" button; "You have the latest version." — built (installs an update when one is found) — `src/pages/settings/groups.tsx` `updatesNow`
- [x] Licence: "MIT · Free and open source." — built — `src/pages/settings/groups.tsx` `licence`
- [x] Built on: "Handy by CJ Pais" link; "Kalima is a fork of Handy. It is not made or endorsed by the Handy project." — built — `src/pages/settings/groups.tsx` `builtOn`
- [x] Source code: "View source" link with code icon — built (github.com/yeegz/kalima) — `src/pages/settings/groups.tsx` `source`
- [x] Help: "Report a problem" link; "Opens a form with your macOS and Kalima versions filled in." — built — `src/pages/settings/groups.tsx` `reportProblem`

## Notices

- [x] Home notice when a language's model isn't on the Mac: "German needs its speech model", model · size, Download button with icon — built — `src/pages/home/ModelNotice.tsx`, `src/components/shell/MainWindow.tsx`
- [x] Home notice while downloading: "Getting German ready", "46% · 528 MB", bar, Pause button — built (sub line starts with the model name, as on the board) — `ModelNotice.tsx`, en `models.json` `models.notice`
- [x] Home notice paused: "paused at N%", grey bar, Resume — built — `ModelNotice.tsx`, `src/components/shell/board.css` `.model-note.paused`
- [x] Home notice when done: check, "German is ready" / "Dictating with <model>", then folds its height away (340 ms, about 4.7 s after finishing) so the list slides up — built — `ModelNotice.tsx` `READY_MS`, `board.css` `.fold.out`
- [x] Clicking the Home notice opens Models on that model — built — `ModelNotice.tsx`, `MainWindow.tsx`
- [x] Home notice drops in (noteIn 320 ms), plain fade under reduced motion — built — `board.css` `kb-noteIn`, reduced-motion `kb-fadein` 120 ms
- [x] Sidebar download card 100% with check, then fade — built — `src/components/shell/DownloadCard.tsx`, `shell.css` `.dl-card.done`, `.dl-card.out`
- [ ] Background error notices (transcription, paste, microphone, model load, post-process): toast drops in 320 ms, list panel, closes after 8 s or Escape — partly: the toast drops in (320 ms) and closes after 8 s, but the list panel can't be opened (its only opener, the footer `NoticeChip`, is no longer mounted, and the tray's notice line only shows the window), so Escape never applies; no board yet — `src/components/notices/NoticePanel.tsx`, `src/components/footer/NoticeChip.tsx`, `src-tauri/src/lib.rs` `"notice"`
- [x] Notices use status words, not coloured badges or traffic-light colours — built: toast rows and the pill use a muted grey glyph and the title; the red/yellow badge lives only in the unmounted footer `NoticeChip` — `NoticePanel.tsx`, `src/components/icons/NoticeBadgeIcon.tsx`

## Windows-specific

No board is Windows-specific; the plan (step 10) says Windows comes only after the macOS pass is clean and approved. Items below are what the plan and the boards imply for Windows.

- [ ] Build Kalima on a Windows machine (not on this Mac) — partly: `release.yml` builds Windows x64 and ARM64 NSIS installers on GitHub runners for a `v*` tag; whether a run passed is unverified, and no real Windows machine was used — `.github/workflows/release.yml`, `build.yml`
- [x] Installer says Kalima: NSIS template still says "Handy" (comment, "Handy Portable Mode" marker, `Desktop\Handy` portable folder) — built (portable folder is `$DESKTOP\${PRODUCTNAME}` = Kalima; only comments and the marker string, which the plan keeps, say Handy) — `src-tauri/nsis/installer.nsi`
- [ ] Windows code-signing certificate for Kalima — partly: `build.yml` signs with Azure Trusted Signing when `AZURE_CLIENT_ID` is set; whether the certificate and secrets exist is unverified — `.github/workflows/build.yml`
- [ ] Default shortcut on Windows (the board's fn / fn + Space are Mac-only) — partly: Handy's `ctrl+space` default is kept (extra shortcuts default to `ctrl+alt+…`); no Windows choice made on the boards — `src-tauri/src/settings.rs` ~1159
- [ ] Shortcut capture, paste (Paste / Type it / Copy only) and Return-after-paste checked on Windows — unverified: needs the running app on Windows — check capture, each paste mode and Return-after-paste — `src-tauri/src/kalima_shortcuts.rs`, `src-tauri/src/clipboard.rs`
- [ ] Pill on Windows: transparent, always on top, never takes focus, chips and glass look right — unverified: needs the running app on Windows — check transparency, focus and the glass chips — `src-tauri/src/overlay.rs`, `src/overlay/RecordingOverlay.css`
- [x] Tray icons for light and dark taskbars (Windows uses the colour pairs; macOS ignores them) — built — `src-tauri/resources/tray_*_dark.png`, `tray.rs` `windows_taskbar_theme`
- [x] Wording "Show in the menu bar" becomes "Show in the system tray" on Windows; tray off means closing quits — built — `src/pages/settings/groups.tsx` (`tray` name, `detailTray`), `src/i18n/locales/en/settings.json`
- [x] Acceleration row says "Automatic (Vulkan)" on Windows where the board says "Automatic (Metal)" — built — `src/pages/settings/groups.tsx` (`autoVulkan`), `src/i18n/locales/en/settings.json`
- [ ] Fonts fall back to Segoe UI Variable — partly: `--font-ui` (onboarding) names Segoe UI Variable; the main window's stack is `-apple-system, system-ui`, which gives plain Segoe UI on Windows — `src/App.css`, `src/components/shell/shell.css`, `board.css`
- [ ] Onboarding on Windows (no Accessibility or Input Monitoring step; microphone only) — unverified: needs the running app on Windows — check Permissions shows only the microphone row (`isMac` branch exists) — `src/components/onboarding/screens/Permissions.tsx`
- [ ] Arabic right to left, light and dark, on Windows — unverified: needs the running app on Windows — check RTL layout in both themes — plan step 9-10

## Release items

- [x] Kalima's own updater key: `bun run tauri signer generate`, private key kept out of git, public key in `tauri.conf.json` — built (pubkey differs from `upstream/main`; private key read from the `TAURI_SIGNING_PRIVATE_KEY` secret, none in git) — `src-tauri/tauri.conf.json`, `.github/workflows/build.yml`
- [x] Turn on update checks: set `KALIMA_UPDATE_FEED_READY` to `true` once the key and feed exist — built (`true`) — `src-tauri/src/settings.rs` ~1704
- [x] Updater feed points at Kalima's releases (`yeegz/kalima/releases/latest/download/latest.json`) — built — `tauri.conf.json`
- [x] GitHub repo `yeegz/kalima` created and pushed (needs Yousof's explicit yes) — built (`origin` is `github.com/yeegz/kalima`, `origin/main` exists) — `git remote -v`
- [x] About and README links point to `yeegz/kalima` — built — `src/pages/settings/groups.tsx` (`KALIMA_REPO`), `src/components/update-checker/portableInstaller.ts`, `README.md`
- [x] First Kalima version (board's About shows "Kalima 0.1.0") — built (now 0.1.2 in `tauri.conf.json`, `Cargo.toml`, `package.json`; note local tags v0.1.1-v0.1.6 are Handy's 2025 tags) — `src-tauri/tauri.conf.json`
- [ ] Upgrade path tested after the version change (settings migrations compare versions) — unverified: needs the running app — install 0.1.x, update to the next build, check settings and What's New carry over — `src-tauri/src/settings.rs`
- [x] Kalima's own release notes / What's New — built (Kalima 0.1.0, 0.1.1, 0.1.2 notes; Handy's are gone) — `src/content/release-notes/`, `src/components/whats-new/releaseNotes.ts`
- [x] App renamed: name Kalima, id `com.yeegz.kalima`, binary `kalima`, all 28 locales — built (commit ffa91dae) — `tauri.conf.json`, `src/i18n/locales/*`
- [x] README says Kalima is a fork of Handy, keeps the MIT licence and credit — built — `README.md`
- [ ] macOS Developer ID signing and notarization (today `signingIdentity` is "-", ad hoc) — partly: CI signs and notarizes with Developer ID (hardened runtime on) when `APPLE_CERTIFICATE` is set (commit 1efb5690); local config is still ad hoc with `hardenedRuntime: false`; whether the secrets exist is unverified — `.github/workflows/build.yml`, `src-tauri/tauri.conf.json`
- [ ] Name trademark and domain checks for "Kalima" — not built — memory `project-handy-fork-dictation-app.md`
- [ ] macOS end-to-end pass, three times: clean data folder, onboarding, dictation in Notes, Mail, Terminal and a browser, downloads with pause and resume, every language, light and dark, English and Arabic — not built — `KALIMA-BUILD-PLAN.md` step 9
- [ ] Model ratings updated with the Mac benchmark and stress results — partly: speed uses the Mac benchmark (`macSpeed.json`); accuracy ratings still come from the package's published scores, not the 8 Dec local run — `src/lib/models/catalog.ts` (`errorFor`), `src/lib/models/kalimaModels.ts`, `docs/study/08-local-model-benchmarks.md`

## Counts

| Surface                       | Built   | Partly | Not built | Unverified |
| ----------------------------- | ------- | ------ | --------- | ---------- |
| Design system and motion      | 27      | 14     | 1         | 0          |
| Onboarding                    | 110     | 13     | 1         | 1          |
| Pill / recording overlay      | 13      | 5      | 0         | 4          |
| Menu bar (tray) and its panel | 12      | 0      | 1         | 1          |
| Main window: sidebar and Home | 49      | 1      | 0         | 1          |
| Models                        | 25      | 1      | 0         | 0          |
| Languages / How you speak     | 17      | 1      | 0         | 0          |
| Styles                        | 12      | 0      | 0         | 0          |
| Dictionary                    | 12      | 0      | 0         | 0          |
| Settings                      | 67      | 5      | 0         | 1          |
| Notices                       | 8       | 1      | 0         | 0          |
| Windows-specific              | 4       | 4      | 0         | 4          |
| Release items                 | 9       | 2      | 2         | 1          |
| **Total**                     | **365** | **47** | **5**     | **13**     |

Before this audit: 62 built, 165 partly, 175 not built, 26 in progress, 2 unverified.

## Design rules (apply to every item above)

From `~/Documents/YOUSOF-DESIGN-LAW.md` and the Kalima notes (`feedback-kalima-no-clutter`, `project-handy-fork-dictation-app`):

- Black and white, calm, like Wispr Flow and Spokenly. The only colour is the Mac's accent, for focus, caret and checkmarks; selection is a grey tint; red only for delete links. Deep dark mode around #0B0C0F, never plain grey. No cream, no blue-grey.
- SF Pro (SF Arabic) for the interface; Alexandria only for the name and big moments. No mono, no tracked caps, no generic web fonts.
- No clutter: the page title says what the page is, with no lead sentence under it. A row gets a detail line only when its name could mislead. Never say anything twice. No design notes inside the window.
- Status is words in context. No dots, no pills, no traffic-light colours.
- Every concept has exactly one home: no second door to the same page.
- Icons on action buttons where they fit, drawn to match (not a generic icon set, no emoji or text glyphs). Buttons in one row are matched. Real app icons, never coloured plates.
- Destructive actions are a small red text link plus a confirm.
- Arrows stay consistent: › opens, ‹ back, ↗ leaves the app.
- Never stack two floating bars. Glass only for things floating over other apps.
- Motion is small (about 6-10 px), short (90-240 ms), answers an action or a real change, and settles. Nothing loops. Reduce Motion turns every move into a short fade.
- One hover, one press (scale 0.97), one focus ring, the same timings everywhere.
- Depth: soft wide shadows, raised panels, never a hard edge; never a dead flat screen.
- Cover every state: loading, empty, downloading, paused, failed, retry, disabled, selected.
- Plain words a non-technical person understands; one question at a time in onboarding; less typing.
- International: full Arabic right to left; menus follow the main language.
- Real product, not a demo: honest status, and judge by whether a real person can finish the journey in the running app.
