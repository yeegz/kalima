# Kalima: everything designed, item by item

Written 8 Dec 2026 from the design boards (`docs/design-drafts/`), `docs/KALIMA-BUILD-PLAN.md`, `docs/HANDOFF.md`, the owner's notes and `docs/study/`, checked against the code on branch `kalima/rebrand` (including uncommitted work).

> **Update (8 Dec 2026 — all board screens implemented):**
> Since this baseline audit was written, the full macOS board implementation has been completed on `kalima/rebrand`:
>
> - **Design system & tray:** tokens (`kalima-tokens.css`, `theme.css`), shared `Button` lip & press scale, `Switch` knob, notices without red/yellow badges, Alexandria font, 36 px menu bar icons including the 4-step downloading icon, and reworded menu bar menu.
> - **5-step Onboarding (`src/components/onboarding/`):** Welcome ("Talk. Kalima writes.", 17-language + EN/AR Notion preview, Languages + How you speak sheet, Speech model sheet with 4-bar meter & More options), Permissions ("Let Kalima listen and type"), Shortcut (Hold to talk + Hands-free, presets, Spotlight warning, macOS fn/Globe note), Try it (waiting view with Pause/Resume/Retry, real Mail preview, manual language picker, AirPods help, compare), You're set (real Finder/Notes/Mail/Terminal Dock art, Keep the bar on screen, Start at login).
> - **Pill / recording overlay:** Board D with 40×6 rest handle, Near the text, live per-app style chip (reflecting current take), live words card, Paste where I started, and "Couldn't paste here. It's copied." notice.
> - **Main window & pages:** Sidebar + download card, Home (week line, 7-day strip, First day, history list with You said / Kalima wrote, Paste again, Fix a word), Models (Compare/List, 4-bar meter, per-language routing), Languages & How you speak (7,038-language registry + 101-language varieties), Styles (per-app styles), Dictionary (language-aware filler removal preserving Arabic "يعني" when meaningful), Settings (all 10 groups + search + Arabic RTL).
> - **Translations & checks:** All 28 locales translated and passing `check:translations`, 410 Rust tests passing, `tsc && vite build`, `eslint`, `check:color-fallbacks`, `check:model-languages`, `check:catalog`, and `check:cjk-font` all green.
> - **Still open (post-implementation):** Windows build/QA (step 10), release items (updater key, GitHub repo, 0.1.0 version & migration test, release notes, Developer ID signing/notarization, Icon Composer `.icon`), menu bar popover panel (undesigned), and manual end-to-end macOS QA pass.

How to read the baseline list below: one line per item, `- [ ] item — status — where`. `[x]` means built and matching the board. "partly" says what is missing or different. "not built" means nothing in the app does it yet. "in progress" is used only for the pill, which was being rebuilt at the time of the baseline. "unverified" says why it could not be checked.

## Design system and motion

Boards: `ds_css.txt`, `canvas-project/System.dc.html` (Colour, Type, Shape and depth, Motion, Controls), `canvas-project/Kalima.dc.html` (the mark), `canvas-project/Names.dc.html` (name chosen: Kalima). Boards A (Main), B (Words) and C (Card) are bar directions that lost to D, so they are not listed as items.

### Colour

- [x] Ground: #F5F6F8 light, #0B0C10 dark (deep near-black, not grey) — built — `src/styles/theme.css` (`--light/dark-color-background`)
- [x] Ink (text and primary button fill): #141416 / #F3F3F5 — built — `theme.css` (`--color-text`, `--color-background-ui`, `--color-on-ui`)
- [x] Surface, Sunken, Selected tint, Ring, Glass and Raised shadow tokens, light and dark — built (tokens exist, used only by the onboarding CSS so far) — `theme.css` lines ~290-345
- [ ] Float shadow token for things over other apps (`--float`) — not built: no `--float` anywhere in `src` — `ds_css.txt`
- [ ] Ink 2 #5C5C63 / #A3A3AC and Ink 3 #8A8A92 / #6E6E77 — partly: ink-2 is text at 60%, ink-3 is a fixed #808080 in both modes — `theme.css` (`--color-ink-2`, `--color-ink-3`)
- [ ] Line for inset dividers (#E7E8EC / #1F2025) — partly: `--color-line` is grey at 20%, not the board value — `theme.css`
- [ ] Mac accent follows the user's System Settings accent (focus ring, caret, checkmarks) — partly: fixed #007AFF / #0A84FF; nothing reads the system accent (`AccentColor` not used) — `theme.css` (`--color-logo-primary`)
- [ ] No colour beyond the accent; red only for delete links — partly: red is `--color-error`, but amber warning and green "moss" status colours are still in the palette and used for notices — `theme.css`, `src/components/notices/NoticePanel.tsx`
- [x] No pink, no brand colour in the app — built — `theme.css`
- [ ] Primary button: ink fill with a lip (`--btnEdge`), brightens on hover — partly: `--btn-edge` token exists and onboarding uses it; the shared `ui/Button.tsx` is Handy's (border, 80% hover, no lip) — `src/components/ui/Button.tsx`
- [ ] Main window and Settings use the new tokens (surface, sunk, select) — not built: Settings components are Handy's Tailwind classes (`bg-wash`, `border-line-strong`) — `src/components/ui/*`, `src/components/settings/*`

### Type

- [x] UI type is the system font (SF Pro; SF Arabic for Arabic; Segoe on Windows) — built (not visually checked in Arabic) — `src/App.css` (`--font-ui`)
- [ ] Alexandria for the name and big moments (display 34/40, Arabic display 30/40, numbers 30) — not built: no Alexandria font in `src/assets/fonts`; `--font-display` is SF Pro Rounded — `src/App.css`, `System.dc.html` Type
- [ ] Wordmark "Kalima" / "كلمة" set in Alexandria next to the mark — partly: `HandyTextLogo.tsx` draws the mark plus "Kalima" in the inherited font; no Arabic wordmark — `src/components/icons/HandyTextLogo.tsx`, `Kalima.dc.html`
- [ ] Type scale: Title 22/28 semibold, Headline 15/20, Body 13/19, Secondary 12/16 — partly: onboarding has its own px scale; the main window still uses Handy's 15 px / 24 px root — `src/App.css`

### Shape and depth

- [ ] Corner radii: keys 6, controls 9, cards 14, panels 20, pill fully round — partly: app has chip 6, control 10, card 12, panel 16 — `src/App.css` (`--radius-*`)
- [ ] Depth: rows flat, panels raised (soft wide shadow), glass only for things floating over other apps (chips, style menu, live words card) — partly: tokens exist; main window panels are still flat Handy boxes — `theme.css`, `System.dc.html` Shape and depth

### The mark and icons

- [x] Mark B1: four bars plus two nuqtas (ة), warm white #F7F6F2 on near-black — built — `src/components/icons/KalimaMark.tsx`, `src-tauri/icons/*`
- [x] App icon drawn from the mark — built (PNG/ICNS set) — `src-tauri/icons/`
- [ ] App icon as an Icon Composer `.icon` (Liquid Glass looks: Default, Dark, Clear, Tinted), mark at ~60% width — not built: needs `@tauri-apps/cli` 2.12.6+ — `docs/study/05-icons.md` summary 1-2
- [x] Menu bar mark as a template image — built (`set_icon_with_as_template(…, true)`; PNGs are 64 px, study says 36 px for the forced 18 pt height) — `src-tauri/src/tray.rs`, `docs/design-drafts/tray-icons.swift`
- [ ] Own in-app icon set (16 px grid, 1.25 px round stroke, outline at rest, filled when selected), drop `lucide-react` — not built: 21 files still import `lucide-react` — `docs/study/05-icons.md` §D, `package.json`
- [ ] Icons on action buttons (copy, paste, download and so on) — partly: onboarding uses some; Settings and History use lucide or none — `feedback-kalima-no-clutter`, `05-icons.md`

### Motion

- [x] Onboarding step enters as one piece from the direction of travel: 240 ms, 10 px, (.2,.8,.2,1), mirrored in Arabic — built — `src/App.css` (`--animate-step-in`), `src/components/onboarding/stepMotion.ts`
- [x] Main-window page rises in, 210 ms — built — `src/App.css` (`--animate-page-in`)
- [x] Notice drops in (320 ms spring) — built — `src/App.css` (`--animate-note-in`)
- [x] Finish screen plays the Kalima mark once — built — `src/App.css` (`.mark-play`), `screens/finish.css`
- [ ] Enter: 180 ms spring with a 6 pt rise (bar, chips, menus) — partly: onboarding sheets open in 180 ms (`kalima-open`); the pill's entrance is in progress — `kalimaUi.css`, `System.dc.html` Motion
- [ ] Exit: 120 ms ease-in, no bounce (bar leaving as text pastes) — in progress (pill rebuild) — `src/overlay/RecordingOverlay.css`
- [ ] Press: 90 ms, scale to 0.97 on every button, chip and card — partly: only the Practice screen buttons have it; `ui/Button.tsx` has no press scale — `screens/practice.css`, `src/components/ui/Button.tsx`
- [ ] Move: 240 ms (.2,.8,.2,1) for segment thumbs, sheets and panes — partly: the easing token exists; Settings has no segmented controls or panes that use it — `src/App.css` (`--ease-move`)
- [ ] Switch knob: 180 ms with a small overshoot — partly: the Finish screen's switch has it; the shared `ui/Switch.tsx` uses Tailwind's default `transition-all` — `screens/finish.css`, `src/components/ui/Switch.tsx`
- [ ] Bar level: rise τ 70 ms, fall τ 140 ms, 60 fps — in progress (already built in the shared demo bar) — `src/components/shared/KalimaBar.tsx`, `src/overlay/RecordingOverlay.tsx`
- [ ] Reduce Motion: every move becomes a 120 ms fade — partly: page-in becomes a 120 ms fade; onboarding cuts every animation to 1 ms (no fade); pill has its own rule — `src/App.css`, `RecordingOverlay.css`
- [ ] Nothing loops; motion only answers an action or a real change — partly: the onboarding Shortcut step's laptop demo and caret loop forever — `src/components/onboarding/screens/demo.css`
- [ ] One focus ring everywhere (3 px accent ring) — partly: onboarding has it; Handy components mix `ring-1`, `ring-4` and different colours — `src/components/ui/*`

### Controls

- [ ] Buttons are Mac-sized (32 pt) in the window and 40 pt in onboarding; primary, secondary, text link, small red delete link — partly: onboarding buttons match; the window's buttons are Handy's — `src/components/ui/Button.tsx`, `ds_css.txt` `.btn`, `.link`
- [ ] Fields: filled sunken box, turns surface with a focus ring — not built in the window: `ui/Input.tsx` is a bordered Handy field — `src/components/ui/Input.tsx`, `ds_css.txt` `.field`
- [x] Keycaps (one cap per key, small lip) — built — `src/components/shared/Keycaps.tsx`
- [ ] Segmented control with a sliding thumb — partly: only on the Finish screen; none in Settings — `screens/Finish.tsx`
- [ ] Glass chip (blur 24, saturate 1.6, hairline ring) — in progress (pill chips) — `RecordingOverlay.css`
- [x] Light and dark follow the Mac, or are forced by the Appearance setting — built — `theme.css` (`data-theme`)

## Onboarding

Board: `docs/design-drafts/onb_markup.html`, `onb_css.txt`, `onb_script.js` (renderVals), `onb_ui_strings.json`, `onb_varieties.json`, `onb_modeldata.json`. Code: `src/components/onboarding/`. The board has five steps (Welcome, Permissions, Shortcut, Try it, You're set), and the model and languages are sheets over Welcome. The app has six steps (`welcome, permissions, model, demo, try, done` in `onboardingStore.ts`), and the model is its own screen.

### Window frame and chrome

- [ ] Fixed window, 720 × 620, the same size on every step and never resizing — partly: the shell is 720 × 600 and the main window is resizable (`.resizable(true)`, `MAIN_WINDOW_SIZE` 720 × 600) — `OnboardingShell.tsx`, `src-tauri/src/utils.rs`, `src-tauri/src/lib.rs`; board `.onboarding-window` (onb_css l.353)
- [ ] Five steps in the board's order: Welcome, Permissions, Shortcut, Try it, You're set — partly: six steps, the model is a separate step, and Shortcut is the animated "Demo" laptop screen — `onboardingStore.ts` STEP_ORDER, `OnboardingFlow.tsx`
- [ ] Progress dashes centred in the top bar, one per step: done and current steps solid, later steps faded, read as "Step n of m" — partly: dashes sit top left, the current dash widens to 28 px, and the aria label is there — `OnboardingShell.tsx`
- [x] Dashes slide over to the new step on a step change — built — `OnboardingShell.tsx` (dashIndex, 300 ms)
- [ ] Back is an icon button at the top left, hidden on the first step — partly: Back is a text button at the bottom left of the footer — `OnboardingShell.tsx`
- [x] Footer: status on the left, main button at the bottom right — built — `OnboardingShell.tsx`
- [ ] Main button stays disabled until the step is done (a language picked, both permissions allowed, not capturing keys, model ready and one take done) — partly: Welcome, Permissions and Demo are gated, but Practice offers Skip instead — `screens/*.tsx`
- [x] Globe button at the top right shows the interface language's name and opens a menu — built — `AppLanguageMenu.tsx`
- [ ] Interface menu offers English, العربية, Français and Español, with a check on the current one — partly: it lists all 28 app locales (`SUPPORTED_LANGUAGES`) and adds keyboard navigation — `AppLanguageMenu.tsx`
- [ ] Picking an interface language makes it the main (first) spoken language — not built: it only changes the i18n language and `app_language` — `Welcome.tsx` changeUiLanguage
- [ ] Kalima's menus follow the main (first) spoken language, so Arabic as main switches onboarding to Arabic, right to left — not built — `Welcome.tsx`, `onboardingStore.ts`
- [x] Right to left for Arabic: page direction and the step motion are mirrored — built — `src/i18n/index.ts`, `OnboardingShell.tsx` (rtl flips `--step-dx`)

### Welcome

- [ ] Large title "Talk. Kalima writes." with no subtitle — not built: the title is "Speak instead of typing, in any app", with a subtitle and the text logo above — `screens/Welcome.tsx`, en `onboarding.welcome`
- [ ] Preview card: app icon and name, the dictated text with a caret, and the 10-bar pill with a light sweep docked below — not built on Welcome (`shared/KalimaBar.tsx` exists but is only used on Demo and Practice) — board `.welcome-preview`
- [ ] Examples in your languages: the first two languages' samples, then the mixed English–Arabic line in Notion when both are picked; the cycle plays once, then rests — not built — board onb_script EXAMPLES/SAMPLES
- [ ] Sample sentences for 17 languages (en, ar, fr, es, de, pt, it, nl, tr, ru, hi, ur, id, ms, zh, ja, ko) — partly: `data/samples.ts` has 11, with no ar, nl, tr, hi, ur, id or ms, and only Demo and Practice use it — `data/samples.ts`
- [ ] Example timing: press at 380 ms, talk until 2150 ms, paste at 2700 ms, words land over 545 ms, the note lifts 4 px, then a 2.3 s gap — not built — board onb_script PRESS/RELEASE/PASTE/END
- [ ] Chinese and Japanese examples type in 1–3 character chunks — not built
- [ ] Reduced motion shows the resting example with no cycle — not built
- [ ] Languages summary row: "Main: X", the first four native names, "+N more", and an Edit button that opens the Languages sheet — not built: languages are an inline search and grid on the page — `Welcome.tsx`
- [ ] "None yet" in the row when no language is picked — partly: the footer hint says "Pick at least one language" — `Welcome.tsx`
- [ ] Speech model summary row: plan name · size · speed, and Change opens the Speech model sheet — not built: the model is its own step — `screens/Model.tsx`
- [ ] Note "No published test for {langs} with this model." when the model lacks a language — partly: Welcome warns "{languages}: no model hears it well yet", and Model lists a "missing language" section — `Welcome.tsx`, `Model.tsx`
- [ ] Main button "Download 1.6 GB" with a download icon starts the download and moves on; it reads Continue once the download has started — partly: on the Model step it reads "Download {size}", Continue or "Download {size} instead", with no icon — `Model.tsx`
- [ ] Footer note "You can keep setting up while it downloads." — partly: the Model step says "Downloads while you finish setup" — `Model.tsx`
- [x] Continue saves the spoken languages — built — `OnboardingFlow.tsx` saveLanguages (`spoken_languages`)
- [ ] Chinese script picked as part of How you speak ("Write in" chips) — partly: asked as a separate question on Welcome (Simplified, Taiwan, Hong Kong) — `Welcome.tsx`

### Languages sheet

- [ ] Centred sheet over a dimmed backdrop, titled "Languages", with a Done button — not built: inline on Welcome — `Welcome.tsx`
- [ ] Search field "Add a language" — partly: inline search field — `shared/LanguagePicker.tsx`
- [ ] Matches English name, native name or code, with prefix matches first, up to 40 — partly: search exists; the ranking was not checked (`searchLanguages`) — `shared/LanguagePicker.tsx`
- [x] A click or Return adds the first match and clears the field, ready for the next — built — `LanguagePicker.tsx` (Enter adds, setQuery(""))
- [ ] Result rows show a code tile, the native name, the English name and "Add" — partly: grid options without the code tile or "Add" label (details not checked) — `LanguagePicker.tsx`
- [x] "No languages match." when nothing matches — built (longer copy) — en `onboarding.welcome.noMatch`
- [ ] "Your languages" list in the order picked — partly: shown as chips inside the search field — `LanguagePicker.tsx`
- [ ] Main tag on the first language — not built
- [ ] "Make main" action on the other rows (appears on hover) — not built
- [x] Remove button (×) on each language — built — `LanguagePicker.tsx` chip onRemove
- [ ] Empty list says "Search above to add a language." — not built
- [ ] Sheet motion: backdrop fades in over 180 ms, the sheet scales from .98, content rises over 220 ms, rows press to .98 — not built

### How you speak (per language)

- [ ] "How you speak" line under each language showing the choice, or "Any accent", and opening a panel — not built
- [ ] Dialect chips (Standard or Modern Standard, then dialects), each with a 4-bar rating meter and word from `onb_varieties.json` — not built: the app has no varieties data — grep src
- [ ] Accent chips: Any, Apple's regions first, then "{n} more" shows the rest — not built
- [ ] "Write in" script chips: Usual, then the language's scripts — partly: only Chinese, via `chinese_script` — `Welcome.tsx`, `OnboardingFlow.tsx` SCRIPT_SETTING
- [ ] Dialect, accent and script saved per language — not built: no setting in `src-tauri/src/settings.rs`
- [ ] Panel opens over 220 ms, chevron turns over 200 ms, chips press to .96 — not built

### Speech model sheet

- [ ] Sheet over Welcome titled "Speech model", with Done — partly: a full step with a title and subtitle — `screens/Model.tsx`
- [ ] Three plain choices: Recommended, Fastest, Most accurate — partly: Recommended, Faster and More accurate, in uppercase tracked labels (the design law bans tracked caps) — `Model.tsx` roleBase, `src/lib/models/catalog.ts`
- [ ] Coloured icon tile on each choice: ink star, amber bolt, blue target — not built: a radio only — `Model.tsx`
- [ ] "Kalima's pick" tag on Recommended — not built
- [ ] Size and a speed word on each choice — partly: size plus a SpeedBars glyph — `Model.tsx`
- [ ] Selected choice lists each language with a 4-bar coloured meter and a word (Excellent, Very good, Good, Fair, Not tested) — partly: letter-grade chips per language (`GradeChip`), but the board says no letter grades — `Model.tsx`
- [ ] Unselected choices collapse to "Great for X of Y languages", or "{quality} for {language}" with one language — not built: compact cards show an overall grade — `Model.tsx`
- [ ] Legend of the five meter levels under the choices — not built
- [ ] One model when it keeps the same grade in every language, otherwise a set ("2 speech models") — partly: picks are single models; multi-model sets are not built (unverified how picks are chosen per language) — `src/hooks/useModelCatalog`, `catalog.ts`
- [ ] Choice motion: radio pops in over 240 ms, press to .985 — partly: a view-transition morph between cards instead — `screens/modelTransitions.ts`
- [ ] "More options" disclosure — not built
- [ ] By language: each language row shows its model, meter and word, and opens that language's model list — not built: one model for all languages, and no per-language routing in the backend
- [ ] Per-language model list: back, the language as title, "Search models", rows with name, size · speed, meter, word and check, recommended first, "Hide/Show untested models", "No models match." — partly: a global Show all table with search, filters and a missing-language section — `Model.tsx`, `shared/modelTable/`
- [ ] Language detection: Automatic or Manual, with a one-line hint for each — not built in onboarding; the backend setting is `language_detection` when_needed or always — `settings.rs` LanguageDetectionMode

### Download

- [ ] Download starts from Welcome's button and runs while setup continues — partly: starts from the Model step — `Model.tsx`, `downloadPick.ts`
- [ ] Footer status on Permissions and Shortcut: "{model} · 42% · 12 s left" with a progress bar — partly: shown on Demo, Practice and Finish (ring plus "x of y, time left"); not on Permissions — `DownloadStatus.tsx`, `screens/Permissions.tsx`
- [ ] Pause and Resume button for the download — not built in onboarding (switching models pauses the old one) — `DownloadStatus.tsx`, `Model.tsx`
- [ ] Paused line "{model} paused at {p}%" — partly: only "{name} pauses at {percent}%" when switching models — `Model.tsx`
- [x] Failed: "Download stopped" and a Retry that picks up where it stopped — built — `DownloadStatus.tsx`, `Demo.tsx` ("Retry download")
- [ ] Installing: "Installing {model}…" after 100% — partly: "Checking {name}, making sure the download is complete" — `DownloadStatus.tsx`
- [x] Ready: "{model} is ready" — built — `DownloadStatus.tsx`
- [x] Only state changes are announced to screen readers, not every percent — built — `DownloadStatus.tsx`

### Permissions

- [ ] Title "Let Kalima listen and type", with no subtitle — partly: "Two permissions, then you're set" plus a subtitle — `screens/Permissions.tsx`, en `onboarding.permissions`
- [ ] Two cards side by side, each with an icon plate, name, one reason and a button — partly: stacked rows — `Permissions.tsx`
- [ ] Microphone reason: "Hear your voice while you dictate." — partly: different, longer copy — en `permissions.microphone.why`
- [ ] Second permission named "Control other apps": "Use your shortcut and type at the cursor." — partly: named "Accessibility", with a longer reason — en `permissions.accessibility`
- [ ] Allow button with an icon, then "Waiting…", then "Allowed" with a check — partly: Allow has no icon; waiting shows a spinner, then Allowed — `Permissions.tsx`
- [ ] Help line while waiting: "Click Allow in the box macOS shows." for the microphone; "Turn on Kalima in System Settings › Privacy & Security, then come back…" for the other — partly: the instruction replaces the reason inside the row, and the microphone becomes "Open settings" after the first ask — `Permissions.tsx`
- [x] Status updates by itself once granted — built — `usePermissions.ts` (polling)
- [x] Continue only when both are allowed — built — `Permissions.tsx`
- [x] Relaunch path: "Relaunch Kalima" link, the relaunch returns here, then "Welcome back" — built (kept from Handy, as the plan says) — `Permissions.tsx`

### Shortcut

- [ ] Title "Your shortcuts" over two shortcut cards — partly: "Talk in any app, with one shortcut" over an animated laptop demo — `screens/Demo.tsx`
- [ ] Hold to talk card: icon, name, "Hold the key to speak. Release it to paste.", large keycaps, Change — partly: a single "Your shortcut is [keys] Change" button — `Demo.tsx`
- [ ] Hands-free card: fn Space, "Tap to start. Tap again to stop.", with its own Change — not built: no separate binding; a tap on the same key toggles (`hold_or_toggle`) — `settings.rs` bindings
- [ ] Defaults are fn for Hold to talk and fn + Space for Hands-free — not built: the default is option+space — `settings.rs` (default_shortcut)
- [ ] Change: keys show "…" with a ring, the button becomes Cancel, new keys go in, Esc cancels — partly: capture happens in place, with Cancel and Esc — `Demo.tsx`, `src/hooks/useShortcutCapture.ts`
- [ ] fn alone, Right ⌘ alone, or modifiers only (⌃⌥) can be a shortcut — unverified: modifier-only capture asks "Now add a key" (`Keycaps.tsx` captureHintKey); fn is handled in `src/lib/utils/keyboard.ts`
- [ ] "Hold-to-talk presets": Fn / Globe, Right ⌘, Control + Option — not built
- [x] Hint while capturing: "Press the new keys" — built ("Press the new keys" or "Now add a key") — `Keycaps.tsx`
- [ ] Warning when ⌘ Space clashes with Spotlight, with the fix — not built: no Spotlight string in `src`
- [ ] Continue disabled while capturing keys — partly: the button ("Try it yourself") is gated on the model being ready instead — `Demo.tsx`
- [ ] No endless loop: the board's Shortcut step is still — partly: Demo's laptop animation reschedules itself forever, and its caret blinks forever (`demo.css` infinite), against the no-ambient-motion rule — `Demo.tsx`, `screens/demo.css`

### Try it (Practice)

- [ ] Waiting view until the model is ready: title "Getting dictation ready", "Installing your speech model", "Download paused" or "Download interrupted", plus a download card (model, status, Pause/Resume/Retry, bar) — partly: Practice shows with the hold button disabled and the download status in the footer; no waiting view and no Pause — `screens/Practice.tsx`
- [ ] "Choose a speech model" button when nothing is downloading — not built
- [x] Title "Try it" — built — `Practice.tsx`
- [x] Microphone row: icon, "Microphone", device name, "Change mic" / "Done" — built — `Practice.tsx`
- [x] Microphone list as radio rows with a check, opening over 180 ms — built — `Practice.tsx`, `kalimaUi.css` .disclosure
- [x] Live microphone level drives the bar — built — `Practice.tsx` useMicLevel, `src-tauri/src/overlay.rs` watch_mic_levels
- [ ] Practice-language buttons when detection is Manual and several languages have samples — not built
- [ ] Mail preview with the real Mail app icon and the label "Mail preview" — partly: line-drawn mail icon, labelled "New message" — `Practice.tsx`
- [ ] Prompt sentence in quotes in the practice language (en, ar, fr, es on the board) — partly: from `data/samples.ts`, which has no Arabic sample, so Arabic falls back to English — `data/samples.ts` practiceLine
- [x] Hold button: "Hold to talk" with its keycap, then "Release to insert", then "Hold to try again"; works by pointer or by the real shortcut — built — `Practice.tsx`, `src-tauri/src/commands/transcription.rs` practice_hold
- [ ] A real spoken take lands in the message — partly: wired through history events, but a real take is untested (no model on disk, per the build plan) — `Practice.tsx`
- [ ] Status line: "Listening. Release to insert the text.", then "Writing…", then "Sample inserted." — partly: "Writing…" and "Inserted." only; no listening line — `Practice.tsx`
- [ ] Too-short hold hint: "Hold a little longer before releasing." — not built — `useTryEngine.ts`
- [ ] Result line "{language} · {model}" after a take — not built
- [ ] "Microphone help" toggle with a hint, plus an AirPods-specific hint — partly: Mac and other-OS hints, no AirPods variant — `Practice.tsx`
- [ ] Compare "What Kalima wrote" / "What you said" after a take, swapping the text — partly: only shown when the two texts differ — `Practice.tsx`
- [ ] Bar on this step: 10 bars that rise and fall smoothly, a sweep while writing, hidden 2 s after the paste — in progress / partly: `KalimaBar` is a port of the board model; the 2 s hide was not checked — `shared/KalimaBar.tsx`
- [ ] Skip in the top bar; Continue appears only after a take — partly: Skip and Continue swap in the footer — `Practice.tsx`

### You're set

- [x] Kalima mark plays once (scales .76 → 1.065 → 1) — built — `screens/Finish.tsx` KalimaMark play, `finish.css` kalima-ready
- [x] Title "You're set." — built — `Finish.tsx`
- [ ] Languages row: first four native names, then "+N more" — partly: first two, then "+N"; the row opens Welcome and comes back here (an addition) — `Finish.tsx` SHOWN = 2
- [ ] Speech model row: plan name with a check — partly: shows the model name with a check, or the live download; opens Model and comes back — `Finish.tsx`
- [x] To talk row: Hold [keys] — built — `Finish.tsx`
- [x] Open Kalima from: Menu bar or Dock, with a sliding highlight (250 ms) and a hint line; saved as `show_tray_icon` — built — `Finish.tsx`, `finish.css`
- [ ] Choosing Dock reveals a shelf with real Finder, Notes, Mail and Terminal icons, and the mark shrinks into it — partly: blank placeholder tiles — `finish.css` .ready-dock-app
- [ ] "Keep the bar on screen" switch, with hint (on: "It stays as a small line you can click."; off: "Off: it hides 2 s after you talk.") — not built: no such setting — `Finish.tsx`, `settings.rs`
- [ ] Main button "Start using Kalima", which then reads "Kalima is ready" — partly: "Done", which closes onboarding — en `onboarding.done.finish`
- [x] Start at login switch, saved when onboarding finishes — built (the board's finish step doesn't show it; Settings › App has it) — `Finish.tsx`, `OnboardingFlow.tsx` finish
- [ ] You're set can't be reached until the model is ready — partly: reachable, with the download shown in the model row — `OnboardingFlow.tsx`

### Motion and strings (onboarding-wide)

- [x] Step entrance: the content moves as one piece, 240 ms, 10 px from the direction of travel, opacity .5 → 1, mirrored in Arabic — built — `src/App.css` step-in, `OnboardingShell.tsx`, `stepMotion.ts`
- [x] Disclosures open over 180 ms (opacity .45, 4 px rise) — built — `kalimaUi.css`
- [ ] Sheet entrances (180 ms backdrop, sheet scale, 220 ms content) and "More options" over 200 ms — not built (there are no sheets)
- [x] Interface menu drops in (4 px, .97 scale, 160 ms) — built — `AppLanguageMenu.tsx` animate-drop
- [ ] Press feedback: buttons scale to .97 on press — not built: `ui/Button.tsx` changes colour only
- [x] Switch knob springs over 180 ms — built — `finish.css`
- [x] Reduced motion: onboarding animations off or instant — built — `src/App.css` `[data-onboarding]` rule
- [ ] Arabic strings for every onboarding screen — partly: present for the screens that exist (Practice, Finish and the rest); the board-only screens (Welcome hero, sheets, How you speak, presets, waiting titles) have no strings yet — `src/i18n/locales/ar/translation.json`
- [ ] French and Spanish strings (`onb_ui_strings.json`) — partly: the same gap as Arabic — `src/i18n/locales/fr|es/translation.json`

## Pill / recording overlay

Board: `canvas-project/Pill.dc.html` (direction D, chosen), `Kalima.dc.html` ("the bar becomes the mark"), `System.dc.html` ("Things that float over other apps"), Settings › Bar in `app_script.js`. The pill is being rebuilt now (`src/overlay/RecordingOverlay.tsx`, `src-tauri/src/overlay.rs`, `src-tauri/src/frontmost.rs`), so every item is marked "in progress" rather than judged.

- [ ] Rest: a 40 × 6 handle stays docked at the bottom centre — in progress — `Pill.dc.html`
- [ ] Hover or press: handle grows to a 96 × 28 pill in 200 ms with a small overshoot — in progress — `Pill.dc.html`
- [ ] Hover hint "Hold fn to dictate" — in progress — `Pill.dc.html` labels
- [ ] Pill colour #131315 in both modes, warm-white bars, light ring in dark mode — in progress — `System.dc.html` Colour
- [ ] Listening: 10 bars wake left to right 30 ms apart, then follow loudness (3-21 px) with a ripple travelling left to right — in progress — `Pill.dc.html`, `shared/KalimaBar.tsx`
- [ ] Bars smooth, not jittery (rise τ 70 ms, fall τ 140 ms, ~4 Hz syllable modulation) — in progress — `KalimaBar.tsx`
- [ ] No dots anywhere in the live bar (not inside, not the two nuqtas above) — in progress — `Kalima.dc.html`
- [ ] Release: bars fade in 90 ms while the pill shrinks to a 64 × 10 capsule in 200 ms — in progress — `Pill.dc.html`
- [ ] Working: a band of light sweeps across the capsule (620 ms cycle) until the text is ready — in progress — `Pill.dc.html`, `KalimaBar.tsx`
- [ ] Pasting: tucks back to the handle in 130 ms as the text lands — in progress — `Pill.dc.html`
- [ ] Bar hides 2 s after you finish unless "Keep the bar on screen" is on — in progress; the setting itself does not exist yet (see Settings › Bar) — `HANDOFF.md`, `src-tauri/src/settings.rs`
- [ ] Destination chip: the frontmost app's real icon and name (for example Mail) — in progress (`frontmost.rs` sends name and a 64 px icon) — `src-tauri/src/frontmost.rs`
- [ ] Style chip with ⌄ opens the style menu: ⌘0 Just my words, ⌘1 Email, ⌘2 Message, ⌘3 Notes, check on the current one — in progress (`apply_style_key`, `writing_style`, `overlay-style` event) — `src-tauri/src/shortcut/mod.rs`, `RecordingOverlay.tsx`
- [ ] ⌘0-⌘3 switch the style while recording; the pasted text changes with it — in progress — `shortcut/mod.rs`
- [ ] Chips fade in 120 ms after listening starts and fade out 120 ms after release — in progress — `Pill.dc.html` chipK
- [ ] Style menu is glass — in progress — `System.dc.html`
- [ ] Optional live words card above the pill: sure words in ink, unsure words muted (streaming models only) — in progress (`kp-card`, `streamText.tentative`) — `Pill.dc.html`, `RecordingOverlay.tsx`
- [ ] Notice in the same pill: "Couldn't paste here. It's copied." with ⌘V keycap — in progress (overlay notice state exists; wording and keycap not checked) — `System.dc.html`, `RecordingOverlay.tsx`
- [ ] Pill notice uses no traffic-light colours or dots — in progress (overlay uses `level-*` classes and `NoticeBadgeIcon`) — `RecordingOverlay.tsx`
- [ ] Position: Bottom, Top, or Near the text — in progress; Bottom and Top exist, Near the text does not — `src-tauri/src/settings.rs` (`OverlayPosition`)
- [ ] Enter 180 ms spring / exit 120 ms ease-in; reduced motion turns them into fades — in progress — `RecordingOverlay.css`
- [ ] Pill window never takes focus and never shows foggy glass (non-key window) — in progress — `docs/study/05-depth-motion-polish.md`

## Menu bar (tray) and its panel

Board: `Kalima.dc.html` (menu bar mark), `docs/study/05-icons.md` §2 (menu bar states), Settings › App "Show in the menu bar", onboarding Finish "Menu bar or Dock". There is no menu bar panel board yet: the memory note lists "the menu bar panel and notices board" as the next design step, so the panel itself is undesigned.

- [x] Idle icon: the mark as a template image — built — `src-tauri/src/tray.rs`, `resources/tray_idle*.png`
- [x] Recording icon: bars stand tall, no nuqtas — built — `resources/tray_recording*.png`, `tray-icons.swift`
- [x] Working icon: the pill outline with short bars — built — `resources/tray_transcribing*.png`
- [x] Needs attention: "!" replaces the last bar (no colour dot) — built — `resources/tray_idle_warning*.png`, `tray.rs` `get_icon_path`
- [ ] Downloading icon: bars fill in four steps while a model downloads — not built: no downloading tray state — `05-icons.md` summary 5, `tray.rs` `TrayIconState`
- [ ] Icons drawn for 18 pt (36 × 36 px template) — partly: PNGs are 64 px and scaled down — `05-icons.md` summary 4
- [x] Nothing in the menu bar animates — built — `tray.rs`
- [x] Menu items have no icons — built — `tray.rs` `build_menu`
- [ ] Menu wording in Kalima's terms and the main language (Settings, Paste the last dictation, Check for updates, Quit Kalima) — partly: menu is translated, but items are Handy's ("Copy last transcript", version line, model and language submenus, "Unload model") — `tray.rs`, `src-tauri/src/tray_i18n.rs`
- [ ] Check for updates in the menu works — not built: greyed out while Kalima has no update feed (`KALIMA_UPDATE_FEED_READY = false`) — `tray.rs`, `settings.rs`
- [x] Notice line in the menu opens the window — built — `tray.rs` (`notice` item)
- [x] Cancel item while recording or working — built — `tray.rs`
- [x] Show in the menu bar off: Dock icon instead, reopen from Dock, Applications or Spotlight — built — `src/components/settings/ShowTrayIcon.tsx`, `src-tauri/src/lib.rs`
- [ ] Menu bar panel (a popover with recent dictations, model status and so on) — not built, and no board exists yet — memory `project-handy-fork-dictation-app.md`

## Main window: sidebar and Home

- [ ] Window frame: 980 × 680, traffic lights sit inside the sidebar (hidden title bar), no window title text — not built: standard title bar, 720 × 600 minimum — src-tauri/src/lib.rs (main WebviewWindowBuilder), src-tauri/src/utils.rs MAIN_WINDOW_SIZE; app_css.txt .win/.side
- [ ] Sidebar 208 px on its own sidebar tint, no divider lines — partly: 160 px sidebar with a border and a rule under the logo — src/components/Sidebar.tsx; app_css.txt .side
- [ ] Sidebar top: Kalima mark (B1) and "Kalima" wordmark side by side, Alexandria 17 px, theme ink — partly: HandyTextLogo draws the mark and name as one centred 120 px SVG — src/components/icons/HandyTextLogo.tsx, Sidebar.tsx; app_markup.html .sidebar-brand
- [ ] Nav items Home, Styles, Dictionary, Models, each with its own 16 px stroke icon — not built: nav is General, History, Models, Advanced, Post Process, Debug, About with lucide icons — src/components/Sidebar.tsx SECTIONS_CONFIG; app_script.js NAV
- [ ] Selected nav item: grey select fill, ink text, weight 600; others ink-2 — not built: selected uses accent fill (bg-logo-primary/80) — Sidebar.tsx; app_script.js navStyle
- [ ] Nav hover fill and 90 ms press scale, focus ring — partly: hover colour only, no press scale, clickable divs not buttons — Sidebar.tsx; app_css.txt .navbtn
- [ ] Settings button pinned at the bottom of the sidebar — not built: settings are spread over sidebar sections — Sidebar.tsx; app_markup.html goSettings
- [ ] Opening Settings swaps the sidebar to "‹ Kalima" back, "Search settings" field with ⌘F hint and the 10 group list — not built — Sidebar.tsx; app_markup.html inSettings block
- [ ] No footer bar (board has none) — not built: Handy footer still shows model selector, status, update checker, version and notice chip — src/components/footer/Footer.tsx
- [ ] Download card at the bottom of the sidebar on every page, Settings too: model name, "Downloading · 46%", progress bar — not built — app_markup.html dl-card, app_script.js dlCard
- [ ] Download card paused state: "Paused · 46%", grey bar — not built — app_script.js dlCard, app_css.txt .dl-card.paused
- [ ] Download card Pause / Resume icon button (24 px, labelled) — not built — app_markup.html dl-card-btn
- [ ] Download card shows "· +N" when more than one model is downloading — not built — app_script.js dlCard.line
- [ ] Download card finish: "On your Mac", bar turns green, check pops in (380 ms), holds about 1.4 s, then slides out and fades (320 ms) — not built — app_script.js componentDidMount (doneOut 1400 ms, 1750 ms), app_css.txt .dl-card-done/.dl-card.out
- [ ] Download card enters with noteIn 320 ms; plain fade under reduced motion — not built — app_css.txt .dl-card
- [ ] Clicking the download card opens Models with that model selected — not built — app_script.js dlCard.open
- [x] Page change: content rises in 210 ms (5 px, from 0.56 opacity); plain fade under reduced motion — built — src/App.tsx animate-page-in, src/App.css page-in; app_css.txt .page
- [ ] Main window right-to-left when Kalima's language is Arabic (sidebar on the right, arrows and back chevron flipped) — partly: dir follows the app language and an Arabic locale exists, but the board's layout and flipped arrows are not built — src/App.tsx dir={direction}, src/lib/utils/rtl.ts, src/i18n/locales/ar
- [ ] Home page with "Home" title as the default page — not built: no Home page, app opens on General — src/App.tsx, Sidebar.tsx
- [ ] Week line beside the title: "4,812 words this week" over "in 34 minutes of talking" — not built: no word counts or talking time are stored (history has no duration column) — src-tauri/src/managers/history.rs; app_script.js week
- [ ] 7-day strip: one small bar per day with weekday letters, today marked, empty days as stubs; bars grow in (420 ms) — not built — app_script.js week.days, app_css.txt .week-day
- [ ] Week line rotates once: words → "About 1 h 26 min saved / compared with typing" → "142 words a minute / your pace this week" → back to words, 3.2 s apart, 6 px roll with blur, then rests; no rotation under reduced motion — not built — app_script.js weekRound, app_css.txt .week-text
- [ ] Hover or focus on the week line holds the rotation — not built — app_script.js week.hold/release
- [ ] Rotation restarts when you come back to Home — not built — app_script.js goHome / nav go
- [ ] Clicking the week line opens a "This week" popover: Last week, Talking, Your pace, Time saved, each with an icon; outside click closes — not built — app_markup.html week-pop
- [ ] Backend for week stats: words and talking time per entry, summed per day, totals only — not built — KALIMA-BUILD-PLAN.md step 5
- [ ] History search field "Search what you said" with ⌘F hint — not built — src/components/settings/history/HistorySettings.tsx; app_markup.html
- [ ] App filter chip with a menu (Any plus each app with its real icon) — not built: the app is not saved with an entry — HistorySettings.tsx, bindings.ts HistoryEntry
- [ ] Language filter chip: Any, English, Arabic, Both in one — not built: entry.language is stored but not filterable — HistorySettings.tsx
- [ ] "Transcribe a file" button with icon above the list — partly: "Transcribe File" exists, plus an extra "Open Recordings Folder" button not on the board — HistorySettings.tsx HeaderButton, history/transcribeFiles.ts
- [ ] History grouped by day under sticky "Today" / "Yesterday" headers — not built: one flat list — HistorySettings.tsx
- [ ] Row: real app icon, tidied text on one line, app name, then recording time (clock icon) and clip length (wave icon) with tooltips — not built: row shows date and time only — HistorySettings.tsx HistoryEntryComponent
- [ ] Copy icon appears on row hover — partly: copy, star, retry and delete icons are always shown — HistorySettings.tsx
- [ ] Row opens in place and lifts one layer (260 ms); one open at a time — not built — app_css.txt .hitem/.expand
- [ ] Open row: Copy (button with icon) and Paste again — partly: copy works; Paste again not built — HistorySettings.tsx
- [ ] "More" / "Less" toggle reveals details (180 ms) — partly: "Show more/less" only unclamps long text — HistorySettings.tsx
- [ ] Row text is what Kalima wrote (tidied) — not built: UI shows transcription_text; post_processed_text is stored but unused — HistorySettings.tsx, bindings.ts HistoryEntry
- [ ] Details: "You said" well with your exact words — not built — app_markup.html history-details
- [x] Details action Play — built — HistorySettings.tsx AudioPlayer
- [ ] Details action "Use what I said" (swap to the raw words) — not built — app_markup.html
- [ ] Details action "Fix a word" (adds it to Dictionary) — not built — app_markup.html
- [ ] Details facts: Processing time, Style, which model heard it, "What left your Mac" — not built — app_markup.html history-technical
- [ ] Delete as a small red text link with icon — partly: trash icon button deletes at once — HistorySettings.tsx
- [ ] Failed row: plain reason, "Try again" (primary) and "Try another model" — partly: generic failed text and a retry icon; no "Try another model" — HistorySettings.tsx
- [ ] Search with no hits: "Nothing matches. Try fewer words." — not built — app_script.js noResults
- [ ] First day: app icons arrive staggered (40 ms apart, 520 ms pop) in the Home card — not built — app_markup.html homeFirst, app_css.txt .arrive
- [ ] First day text: "Say your first words" / "Dictate in any app. Your recent dictations appear here." — not built: empty history says "No transcriptions yet…" — HistorySettings.tsx, i18n settings.history.empty
- [ ] First day button "Hold [keys] to try" showing the Hold to talk shortcut as keycaps (fn shows a globe icon) — not built — app_markup.html first-try-button
- [ ] Holding the real Hold shortcut (or the button) listens; release under 300 ms shows "Hold a little longer, then release."; while held "Listening… release to insert." with wave motion; then "Writing your sample…" — not built — app_script.js beginHomePractice/finishHomePractice
- [ ] After the sample, the first history row appears and Home switches to the list — not built — app_script.js firstHistory
- [ ] Week stats hidden on the first day — not built — app_script.js showStats

## Models

- [ ] Page header: "Models" title, quiet "How grades work" link, Compare / List toggle button with icon — partly: title and a legend popover; no Compare toggle; extra "Change languages" link — src/components/settings/models/ModelsSettings.tsx, Legend.tsx
- [ ] "How grades work" popover with close button — partly: Legend popover explains letter grades — models/Legend.tsx; app_markup.html grading
- [ ] List view: model list on the left, detail panel on the right — not built: one table — ModelsSettings.tsx, shared/modelTable/ModelTable.tsx
- [ ] "Kalima's pick for English and Arabic" row at the top of the list — not built — app_script.js pickRow
- [ ] Filter chips with icons: All, On Mac, Fastest, Most accurate — partly: search plus Live preview / Translate capability filters — shared/modelTable/capabilities.ts, ModelTable.tsx useModelFilters
- [ ] Ratings as a word plus a four-step coloured meter per language (Excellent, Very good, Good, Fair, Poor, Not covered) — not built: letter grade chips A–F — shared/GradeChip.tsx, modelTable/columns.tsx; app_css.txt .meter
- [ ] Row second line is its state: In use / Downloading N% / Paused · N% / On this Mac / Needs download · size / size — partly: sections "On this computer" and "For your languages", download % in the row; no Paused or Needs download wording — ModelRow.tsx, ModelTableRow.tsx
- [ ] Downloading row: percent and Pause; paused row: Resume — partly: "Stop downloading" (X) keeps the partial file and picking it again resumes, but it is not shown as Pause/Paused — ModelRow.tsx, src-tauri/src/managers/model.rs cancel_download/partial_size
- [ ] Detail header: model icon, name, maker · licence — not built — app_markup.html model-detail-heading
- [ ] Detail "In use for English and Arabic" line with check icon — not built — app_script.js det.useLine
- [ ] Detail "Chosen for X · download it to start" / "· ready when the download finishes" — not built — app_script.js det.chosenLine
- [ ] Detail while downloading: "Downloading · 46% of 528 MB", bar, Pause / Resume button — not built — app_markup.html det.isDl
- [ ] Detail "Download · 528 MB" primary button with icon — partly: clicking a remote row downloads it — ModelRow.tsx
- [ ] "Use for all my languages" button — not built: one selected_model for everything — src-tauri/src/settings.rs selected_model
- [x] Remove a model that's on the Mac and not in use, red, with a confirm — built (as "Delete", confirm says what it frees) — ModelRow.tsx, i18n settings.models.deleteAsk
- [ ] "Best for" one-line purpose per model ("English and Arabic, even in one sentence") — partly: rows show the catalog description instead — ModelTableRow.tsx; app_script.js BEST
- [ ] Detail "Your languages": meter, word and "4.9 wrong words in 100" or "Does not know this language" per language — not built — app_script.js det.grades
- [ ] Detail "Use it for" language chips (assign this model to a language; greyed if it can't) — not built — app_script.js det.useFor
- [ ] "Assigned models" box: each language → its model, detection mode, "Language settings" link to Settings › Languages — not built — app_markup.html model-routing
- [ ] On this Mac: speed bars plus "0.48 s for 10 s of speech", note "Measured on this MacBook Pro (M1 Pro), median of 5 runs" or "Not measured on this Mac yet" — partly: speed bars column only — shared/SpeedBars.tsx; app_script.js fmtSpeed
- [ ] Detail facts: download size, number of languages, licence — partly: size column only; language count and licence not shown — modelTable/columns.tsx
- [ ] Detail panel fades in on change (160 ms) — not built — app_css.txt .detail
- [ ] Compare view: table Model / Accuracy / Speed / Size, only models that cover all your languages — not built — app_markup.html isCompare
- [ ] Compare sort by clicking a head (↓ marks the active one) — not built — app_script.js heads
- [ ] Compare row: Download button with icon for models not on the Mac, state text for the rest; name opens it in List — not built — app_script.js cmp
- [ ] Ratings from docs/study (FLEURS now; Mac benchmark and stress results when merged) — partly: grades come from the bundled catalog; Mac benchmark not merged — package.json @handy-computer/models 0.2.3, docs/study/08-local-model-benchmarks.md

## Languages / How you speak

- [ ] Settings › Languages is its own group with a globe icon — not built: languages sit in General — src/components/settings/general/GeneralSettings.tsx; app_script.js G[1]
- [ ] "Languages you speak" row: your languages as text, "Change" button, detail "Kalima picks a model for each one." — partly: inline chips with a search field — src/components/settings/PreferredLanguages.tsx
- [ ] Languages sheet: title, close button, scrim, sheet rises in (340 ms) — not built — app_markup.html picker, app_css.txt .sheet
- [ ] Sheet search "Search 7,038 languages" over the full registry — not built: the list is only languages some catalog model supports — src/lib/constants/languages.ts, docs/study/06-language-registry.json
- [ ] Sheet sections "On your keyboards" then "All languages" — not built — app_script.js kb/rest
- [ ] Sheet row: checkbox, native name with English name under it — partly: picker shows names, no keyboard section or native-first layout — src/components/shared/LanguagePicker.tsx
- [ ] Sheet row status: assigned model name / "downloading N%" / "paused N%" / "needs download" / "No model yet · closest: X" / "Omnilingual · not graded on Mac yet" — partly: a "no model hears it well yet" hint under the field — PreferredLanguages.tsx
- [ ] Sheet row rating: meter and word for the assigned model — not built — app_markup.html lrow
- [ ] Sheet footer: "N chosen" and Done — not built — app_markup.html
- [ ] "How you speak <language>" row for every language you speak (e.g. "Egyptian · Egypt", else "Any accent") — not built — app_script.js G[1]
- [ ] Per-language dialect, accent and script choices from onb_varieties.json (101 languages, tested rating or "Not tested", Apple regions first) — not built: no data in src and no setting — docs/design-drafts/onb_varieties.json, src-tauri/src/settings.rs
- [ ] Script choice — partly: only Chinese script (Simplified / Taiwan / Hong Kong), shown in General when Chinese is spoken — src/components/settings/ChineseScript.tsx
- [ ] Dialect and accent sent as a prompt hint and custom words — not built — KALIMA-BUILD-PLAN.md step 7
- [ ] "Learn from my fixes" switch (corrected words go to Dictionary) — not built — app_script.js learnFix
- [ ] "Language detection" Automatic / Manual segmented control with a detail line that changes — partly: When needed / Always detection under Advanced › Experimental, and auto vs a fixed language in the model card — src/components/settings/LanguageDetection.tsx, LanguageSelector.tsx
- [ ] Manual: "Dictation language" segmented control of your languages — partly: LanguageSelector dropdown of the current model's languages — src/components/settings/LanguageSelector.tsx, general/ModelSettingsCard.tsx
- [ ] Automatic: detect one language per recording and use that language's assigned model — not built: no per-language model routing — src-tauri/src/settings.rs selected_model, KALIMA-BUILD-PLAN.md step 7
- [ ] "Translate to English" switch, "Speak any language, get English text." — partly: exists only in the model card when the model can translate — src/components/settings/TranslateToEnglish.tsx, general/ModelSettingsCard.tsx

## Styles

- [ ] Styles page in the sidebar with "Styles" title — not built: Post Process page appears only when post-processing is switched on — src/components/Sidebar.tsx postprocessing, settings/post-processing/PostProcessingSettings.tsx
- [ ] "Tidy up my words" switch beside the title, on by default — partly: Post Process toggle under Advanced › Experimental, off by default — src/components/settings/PostProcessingToggle.tsx, src-tauri/src/settings.rs default_post_process_enabled
- [ ] Styles dim (40%) when tidy-up is off — not built — app_script.js styleDim
- [ ] Four category choices with icons: Personal messages, Work messages, Email, Everything else — not built — app_script.js CATS, styleIcons
- [ ] Three style cards per category showing the same sample in each style (Formal / Casual / Very casual; Formal / Casual / Just my words; Formal / Friendly / Short; Clean / As a list / Just my words); ring and check on the picked one, saved on click — not built: backend seeds only Email, Message and Notes prompts for the pill; Handy's prompt editor remains — src-tauri/src/settings.rs kalima_style_prompts, PostProcessingSettings.tsx
- [ ] "For each app" card: real app icon, app name, style select per app — not built — app_script.js appStyles
- [ ] "Add an app" action with icon — not built — app_markup.html
- [ ] Per-app style applied from the frontmost app at paste time — not built: frontmost.rs only feeds the pill's destination chip; writing_style is one global value — src-tauri/src/frontmost.rs, actions.rs process_transcription_output
- [ ] "Who tidies it up": Apple Intelligence, "On this Mac. Free, no key, nothing leaves." as the default — partly: Apple Intelligence provider exists; default provider is OpenAI — src-tauri/src/settings.rs default_post_process_provider_id
- [ ] "A model on this Mac" (Ollama or LM Studio at 127.0.0.1) — partly: "Custom" provider with editable base URL (localhost:11434) — src-tauri/src/settings.rs custom provider
- [ ] "A cloud provider": Provider select and "Your key" field open under it — partly: provider, API key and model fields exist on the Post Process page — settings/PostProcessingSettingsApi/\*
- [ ] Cloud note: "Your text (never the audio) is sent to this provider. Each item in Home shows when that happened." — not built — app_script.js cloudNote

## Dictionary

- [ ] Dictionary page in the sidebar with "Dictionary" title — not built: Custom Words is a row in Advanced › Transcription — src/components/settings/advanced/AdvancedSettings.tsx
- [ ] Header buttons: Import (secondary) and Add word / Add snippet (primary), both with icons — not built — app_markup.html isDict
- [ ] Words / Snippets segmented tabs with a sliding thumb (380 ms spring) — not built — app_markup.html seg2, app_css.txt .segthumb
- [ ] Words table "Kalima hears → It writes" (arrow flips in Arabic), edit icon on row hover — partly: custom_words is a flat list of words with no heard → written pair — src/components/settings/CustomWords.tsx, src-tauri/src/settings.rs custom_words
- [ ] Add a word — partly: text field and Add button in the Custom Words row — CustomWords.tsx
- [ ] Edit a word — not built — CustomWords.tsx
- [ ] Import words — not built — app_markup.html
- [ ] Snippets "When I say → It writes", expanded after transcription and before paste — not built: no snippet setting or hook — src-tauri/src/settings.rs, transcription_hook.rs; KALIMA-BUILD-PLAN.md step 8
- [ ] Words empty state: icon tile, "No words yet", "Add names and words Kalima should always spell right.", Add word button — not built — app_script.js emptyWords
- [ ] Snippets empty state: "No snippets yet", "Say a short phrase, get a longer text.", Add snippet button — not built — app_script.js emptySnips
- [ ] Filler words card on the Words tab: "Remove filler words" switch with "um, uh, er, يعني, اممم" — partly: switch exists in Advanced; list not shown — src/components/settings/FillerWordRemoval.tsx
- [ ] Filler words "Edit list" action — not built: custom_filler_words setting exists but has no editor — src-tauri/src/settings.rs custom_filler_words

## Settings

Board: `docs/design-drafts/app_script.js` settings array `G` (lines ~2547-3160) and `app_markup.html` lines ~210-260 (settings sidebar) and ~1843-2160 (settings page). The Languages group is listed in its own section.

### Settings page

- [ ] Settings is one page opened from the sidebar's Settings button; the sidebar turns into the group list with "‹ Kalima" at the top to go back — not built: today Settings is Handy's flat sidebar (General, History, Models, Advanced, Post-processing, Debug, About) with no back row — `src/components/Sidebar.tsx`; board `app_markup.html` ~210
- [ ] Ten groups in the board's order with their own drawn icons (Shortcuts, Languages, Microphone, Bar, Sound, Pasting, Privacy, App, Advanced, About), selected group shown with a fill — not built: Handy's groups and lucide icons (Mic, Cog, Info…) — `Sidebar.tsx`, `settings/general|advanced|about`; board `groupsNav`
- [ ] "Search settings" field at the top of the group list, with a ⌘F hint — not built (no settings search anywhere) — board `app_markup.html` ~220
- [ ] Search results: matching rows from every group, listed under their group names, matching on row name and detail — not built — board `results` in `app_script.js` ~3300
- [ ] Search empty state: "Nothing matches. Try fewer words." — not built — board `t.noResults`
- [ ] Group page title is the group name, large, with no lead sentence under it — partly: `SettingsGroup` titles exist but use Handy's group names (General, App, Output, Transcription…) — `src/components/ui/SettingsGroup.tsx`
- [ ] Row layout: name, at most one grey detail line shown inline, control on the trailing edge, divider between rows only — partly: rows exist but detail text is hidden behind a tooltip icon (`descriptionMode="tooltip"`) and every row has a description, not only rows that need one — `src/components/ui/SettingContainer.tsx`
- [ ] Switch control (track + sliding knob) — partly: `ToggleSwitch` exists, not checked against board styling — `src/components/ui/ToggleSwitch.tsx`
- [ ] Segmented control for short choices (Paste / Type it / Copy only, Soft / Click / Pop, Text size, Kalima's language) — not built: those settings use dropdowns — `src/components/ui/Dropdown.tsx`
- [ ] Picture picker: small window pictures with the pill drawn in place, ring on the selected one (used for bar position and appearance) — not built — board `PIC` in `app_script.js` ~3195
- [ ] Select row: current value plus a down chevron — partly: `Dropdown` exists with Handy styling — `src/components/ui/Dropdown.tsx`
- [ ] Shortcut row shows one keycap per key plus a "Change" button with a keys icon — partly: `ShortcutInput` shows one combined text chip you click, plus a reset button; shared `Keycaps.tsx` exists but is not used here — `src/components/settings/ShortcutInput.tsx`, `src/components/shared/Keycaps.tsx`
- [ ] Shortcut row with no keys shows "+ Add shortcut" — not built (only "No shortcuts configured" text) — `ShortcutInput.tsx`
- [ ] Recording state: large "Press the new keys" box plus a "Cancel" button; Esc cancels; keys appear as you press them — partly: capture shows "Press keys..." and the partial combo; no Cancel button, wording differs — `ShortcutInput.tsx`
- [ ] Slider row with value shown at the end (Hold threshold, Keep a little more at the end, Volume) — partly: `Slider` exists; only Volume uses it in the main groups — `src/components/ui/Slider.tsx`
- [ ] Value row (read-only text, e.g. Version, Licence, What leaves this Mac) — partly: Version row exists in About; no other value rows — `settings/about/AboutSettings.tsx`
- [ ] Link rows with an icon (folder, file, code, flag) — partly: Data folder and Log folder have Open buttons, Source code is a button; no icons, no matched link style — `AppDataDirectory.tsx`, `debug/LogDirectory.tsx`, `AboutSettings.tsx`
- [ ] Group footnote line under a group (Advanced: "Debug tools: ⌘⇧D") — partly: ⌘⇧D toggles debug mode in `src/App.tsx`, but the note is not shown — board `NOTES`
- [ ] Handy rows that the board does not have, to be removed, hidden or moved: Input channel, Show What's New, Support Handy button, ggml acknowledgments group, Typing tool, auto-submit key choice, paste method extras (Ctrl+Shift+V, Shift+Insert, external script), post-processing shortcut — not built (no decision applied) — `GeneralSettings.tsx`, `AdvancedSettings.tsx`, `AboutSettings.tsx`

### Shortcuts

- [ ] Hold to talk — default fn (Globe); "Talk while you hold it. Let go and the text is pasted." — partly: one `transcribe` binding (default ⌥Space) plus a Shortcut Behavior dropdown (Auto/Hold/Toggle); fn is supported by handy-keys; wording is Handy's ("Transcribe Shortcut"); sits under General — `ShortcutInput.tsx`, `ShortcutActivation.tsx`, `src-tauri/src/settings.rs` (bindings ~1023)
- [ ] Hands-free — its own shortcut, default fn Space; "Press once to start and again to stop." — partly: no separate binding; hands-free only by tapping the same key in Auto mode or switching the whole shortcut to Toggle — `settings.rs` `ShortcutActivation::HoldOrToggle`
- [ ] Paste the last dictation — default ⌃⌘V; "For when the text landed in the wrong place." — not built as a shortcut (only the tray's "Copy last transcript") — `src-tauri/src/actions.rs` ACTION_MAP, `tray.rs` ~852
- [ ] Swap to what I said — default ⌃⌥Z; replaces the tidied text with your exact words — not built — `actions.rs` ACTION_MAP has only transcribe, transcribe_with_post_process, cancel, test
- [ ] Switch language — default ⌃⌥L; cycles your dictation languages — not built — `actions.rs`
- [ ] Translate to English — shortcut row, empty by default ("+ Add shortcut") — not built (translate exists only as a setting) — `actions.rs`, `TranslateToEnglish.tsx`
- [ ] Cancel — esc; "Throws away the recording in progress." — partly: `cancel` binding exists (escape, hidden on Linux); Handy wording "Cancel Shortcut" — `GeneralSettings.tsx`, `settings.rs` ~1054
- [ ] Hold threshold slider, 250 ms; "A tap shorter than this starts hands-free instead." — partly: `hold_threshold_ms` exists but is a Debug-only number field, Auto mode only — `settings/debug/HoldThreshold.tsx`, `settings.rs` ~416

### Microphone

- [ ] Microphone select; "Kalima comes back to this one when AirPods disconnect." — partly: `MicrophoneSelector` exists (in General › Sound, Handy wording); fallback keeps the preference (`persist_default_microphone_after_fallback`), return-to-this-mic behaviour unverified — `MicrophoneSelector.tsx`, `src-tauri/src/managers/audio.rs` ~767
- [ ] When the lid is closed (select, e.g. AirPods) — partly: `ClamshellMicrophoneSelector` exists but only in Debug — `ClamshellMicrophoneSelector.tsx`, `debug/DebugSettings.tsx`
- [ ] Keep the microphone ready (off); "Starts faster, but the orange mic light stays on." — partly: `always_on_microphone` exists, Debug only, Handy wording — `AlwaysOnMicrophone.tsx`
- [ ] AirPods mode (on); "Avoids the low-quality call mode while you talk." — partly: exists, only under Experimental, default off, different description — `AirPodsMode.tsx`, `AdvancedSettings.tsx`
- [ ] Pause other sound while I talk (on); "Music and videos pause, then carry on." — partly: `mute_while_recording` mutes system output instead of pausing media; default off; in General › Sound — `MuteWhileRecording.tsx`, `managers/audio.rs` `set_mute`
- [ ] Keep a little more at the end slider, 0.2 s; "Stops your last word being cut off." — partly: `extra_recording_buffer` exists, Debug only, in milliseconds — `debug/RecordingBuffer.tsx`

### Bar

- [ ] Show the bar (on); "The small pill that listens." — partly: overlay on/off is the None/Minimal/Live dropdown "Overlay" under Advanced › App — `ShowOverlay.tsx`, `settings.rs` `OverlayStyle`
- [ ] Where it sits: pictures Bottom / Top / Near the text — partly: Top and Bottom exist as a dropdown; "Near the text" not built — `ShowOverlay.tsx`, `settings.rs` `OverlayPosition`
- [ ] Show words as I talk (off); "Only with models that can stream, like Parakeet Unified." — partly: covered by overlay style "Live" (default Live, not off), not a separate switch — `ShowOverlay.tsx`
- [ ] Show the app and style (on); "Two small chips beside the bar." — not built as a setting (frontmost app is now sent to the overlay for a destination chip; pill itself is in progress) — `src-tauri/src/frontmost.rs`, `overlay.rs` ~645
- [ ] Keep the bar on screen (off); "Off: it hides 2 seconds after you finish talking." — not built (no setting; grep for keep-bar/hide-after finds nothing) — `settings.rs`

### Sound

- [ ] Start and stop sounds (on); "So you know it heard you without looking." — partly: `audio_feedback` exists as "Audio Feedback", default off — `AudioFeedback.tsx`, `settings.rs` ~1069
- [ ] Sound: Soft / Click / Pop segmented — partly: `sound_theme` exists with Marimba / Pop / Custom, Debug only — `SoundPicker.tsx`, `settings.rs` `SoundTheme`, `audio_feedback.rs`
- [ ] Volume slider, 60% — partly: `VolumeSlider` exists (default 100%) — `VolumeSlider.tsx`
- [ ] Play through: "Same as the Mac" select — partly: `OutputDeviceSelector` exists ("Output Device") — `OutputDeviceSelector.tsx`

### Pasting

- [ ] How the text goes in: Paste / Type it / Copy only; "Type it works in apps that block pasting." — partly: `paste_method` dropdown with Handy's options (Clipboard ⌘V, Direct, None, external script…) under Advanced › Output — `PasteMethod.tsx`
- [ ] Put my clipboard back (on); "What you copied before stays copied." — partly: `clipboard_handling` dropdown (Don't modify / Copy to clipboard), not a switch — `ClipboardHandling.tsx`
- [ ] Press Return after pasting (on); "Sends the message in chat apps." — partly: `auto_submit` exists with a key choice, default off — `AutoSubmit.tsx`
- [ ] Add a space after (on); "So the next sentence does not stick to this one." — partly: `append_trailing_space` exists, default off, under Advanced › Transcription — `AppendTrailingSpace.tsx`
- [ ] Paste where I started (on); "If you switch apps while Kalima works, the text still goes to the first one." — not built (frontmost app is captured only for the overlay chip; paste does not re-target it) — `frontmost.rs`, `clipboard.rs`

### Privacy

- [ ] What leaves this Mac: "Nothing" (value row; changes only if a cloud provider is picked in Styles) — not built — board `app_script.js` ~2925
- [ ] Keep history: "Last 500" select — partly: `history_limit` is a number field "History Limit", default 5, under Advanced › History — `HistoryLimit.tsx`, `settings.rs` ~701
- [ ] Keep recordings: "14 days" select; "So a dictation that failed can be tried again." — partly: `recording_retention_period` exists with 3 days / 2 weeks / 3 months / never / keep latest, default keep latest — `RecordingRetentionPeriod.tsx`
- [ ] Count words for Home (on); "Only totals, kept on this Mac." — not built (no word-count setting or stats store) — `settings.rs`
- [ ] Delete everything: red text link "Delete all history" — not built (only per-entry delete) — `settings/history/HistorySettings.tsx`
- [ ] Delete confirm state: "Delete 1,284 dictations and their recordings? This cannot be undone." with a "Delete everything" button and cancel — not built — board `t.confirmLine`

### App

- [ ] Kalima's language: Main language / English / العربية segmented; "Menus follow the first language you speak…" — partly: `AppLanguageSelector` is a dropdown of all 28 locales; no "follow main language" option — `AppLanguageSelector.tsx`
- [ ] Appearance: pictures System / Light / Dark — partly: `ThemeSelector` is a dropdown — `ThemeSelector.tsx`
- [ ] Text size: Default / Large / Larger — not built (no text-size setting) — `settings.rs`
- [ ] Start at login (on) — partly: `autostart_enabled` exists as "Launch on Startup", default off (Finish step has a login switch) — `AutostartToggle.tsx`, `onboarding/screens/Finish.tsx`
- [ ] Open this window at start (off) — partly: inverse of `start_hidden` ("Start Hidden"), Handy wording — `StartHidden.tsx`
- [ ] Show in the menu bar (on); "When off, reopen Kalima from the Dock, Applications, or Spotlight." — partly: `show_tray_icon` exists with close wording ("Show Tray Icon"; macOS line says it stays in the Dock) — `ShowTrayIcon.tsx`
- [ ] Check for updates (on); "Once a day. Asks before installing." — partly: `UpdateChecksToggle` exists in Debug only and is locked off by `KALIMA_UPDATE_FEED_READY = false` — `UpdateChecksToggle.tsx`, `settings.rs` ~1527

### Advanced

- [ ] Acceleration: "Automatic (Metal)" select — partly: `AccelerationSelector` exists, only under Experimental, labels Auto/CPU — `AccelerationSelector.tsx`
- [ ] Skip silence (on); "Faster, and stops made-up words in pauses." — partly: `vad_enabled` exists as "Voice Activity Detection" under Advanced › Transcription — `VoiceActivityDetection.tsx`
- [ ] Long recordings in parts (on); "Past 30 seconds, Kalima starts working while you talk." — partly: `long_form_chunking` exists as "Long Audio Chunking"; whether it starts while you talk is unverified — `LongFormChunking.tsx`
- [ ] Free model memory: "After 15 minutes"; "Your Mac gets memory back; the next dictation takes a second longer." — partly: `ModelUnloadTimeout` exists as "Unload Model" (default unverified), under Advanced › App — `ModelUnloadTimeout.tsx`
- [ ] Experimental features (off) — partly: `ExperimentalToggle` exists, under Advanced › App, Handy wording — `ExperimentalToggle.tsx`
- [ ] Data folder: path shown as detail, "Open" link with folder icon — partly: `AppDataDirectory` exists under About ("App Data Directory") — `AppDataDirectory.tsx`
- [ ] Logs: "Open logs" link with file icon; "For bug reports. Nothing is sent." — partly: `LogDirectory` exists under About ("Log Directory") — `debug/LogDirectory.tsx`

### About

- [ ] Version: "Kalima 0.1.0" value — partly: row exists but shows Handy's version (0.10.2) in mono, fallback "0.1.2" — `AboutSettings.tsx`
- [ ] Updates: "Check now" button; "You have the latest version." — not built in About (the footer `UpdateChecker` has a check link, and checks are off until Kalima has its own feed) — `src/components/update-checker/UpdateChecker.tsx`
- [ ] Licence: "MIT · Free and open source." — not built (no licence row) — `AboutSettings.tsx`
- [ ] Built on: "Handy by CJ Pais" link; "Kalima is a fork of Handy. It is not made or endorsed by the Handy project." — partly: a "Handy" row says it is a fork under MIT with a "Support Handy" donate button; not the board's link and wording — `AboutSettings.tsx`, `translation.json` `about.supportDevelopment`
- [ ] Source code: "View source" link with code icon — partly: row exists as "View on GitHub" button to github.com/yeegz/kalima (repo not created yet) — `AboutSettings.tsx`
- [ ] Help: "Report a problem" link; "Opens a form with your macOS and Kalima versions filled in." — not built — `AboutSettings.tsx`

## Notices

- [ ] Home notice when a language's model isn't on the Mac: "German needs its speech model", model · size, Download button with icon — not built — app_script.js modelNote
- [ ] Home notice while downloading: "Getting German ready", "46% · 528 MB", bar, Pause button — not built — app_script.js modelNote.going
- [ ] Home notice paused: "paused at N%", grey bar, Resume — not built — app_css.txt .model-note.paused
- [ ] Home notice when done: check, "German is ready" / "Dictating with <model>", then folds its height away (340 ms, about 4.7 s after finishing) so the list slides up — not built — app_script.js readyOut 4700 ms, app_css.txt .fold.out
- [ ] Clicking the Home notice opens Models on that model — not built — app_script.js modelNote.open
- [ ] Home notice drops in (noteIn 320 ms), plain fade under reduced motion — partly: the note-in animation exists, nothing uses it for this notice — src/App.css note-in
- [ ] Sidebar download card 100% with check, then fade — not built (see Main window items) — app_script.js dlCard
- [ ] Background error notices (transcription, paste, microphone, model load, post-process): toast drops in 320 ms, list panel, closes after 8 s or Escape — partly: built as Handy's notices; no board covers them yet (menu bar / notices board not drawn) — src/components/notices/NoticePanel.tsx, src-tauri/src/notices.rs
- [ ] Notices use status words, not coloured badges or traffic-light colours — partly: rows and footer chip use a yellow/red badge icon — NoticePanel.tsx, footer/NoticeChip.tsx, icons/NoticeBadgeIcon.tsx

## Windows-specific

No board is Windows-specific; the plan (step 10) says Windows comes only after the macOS pass is clean and approved. Items below are what the plan and the boards imply for Windows.

- [ ] Build Kalima on a Windows machine (not on this Mac) — not built — `docs/KALIMA-BUILD-PLAN.md` step 10
- [ ] Installer says Kalima: NSIS template still says "Handy" (comment, "Handy Portable Mode" marker, `Desktop\Handy` portable folder) — partly: installer icon is Kalima's; template text is Handy's (the marker string is on the plan's "left as Handy" list, the visible folder name is not) — `src-tauri/nsis/installer.nsi`, `src-tauri/tauri.conf.json`
- [ ] Windows code-signing certificate for Kalima — not built — `KALIMA-BUILD-PLAN.md` step 10
- [ ] Default shortcut on Windows (the board's fn / fn + Space are Mac-only) — partly: Handy's `ctrl+space` default is kept; no Windows choice made on the boards — `src-tauri/src/settings.rs` ~1014
- [ ] Shortcut capture, paste (Paste / Type it / Copy only) and Return-after-paste checked on Windows — not built (unverified on Windows) — plan step 10
- [ ] Pill on Windows: transparent, always on top, never takes focus, chips and glass look right — not built (unverified; pill is still in progress on macOS) — `src-tauri/src/overlay.rs`
- [x] Tray icons for light and dark taskbars (Windows uses the colour pairs; macOS ignores them) — built — `src-tauri/resources/tray_*_dark.png`, `tray.rs` `windows_taskbar_theme`
- [ ] Wording "Show in the menu bar" becomes "Show in the system tray" on Windows; tray off means closing quits — partly: the setting has a Windows description, label is Handy's "Show Tray Icon" — `src/i18n/locales/en/translation.json` `showTrayIcon`
- [ ] Acceleration row says "Automatic (Vulkan)" on Windows where the board says "Automatic (Metal)" — partly: Handy's selector exists; board only shows Metal — `src/components/settings/AccelerationSelector.tsx`
- [x] Fonts fall back to Segoe UI Variable — built — `src/App.css` (`--font-ui`)
- [ ] Onboarding on Windows (no Accessibility or Input Monitoring step; microphone only) — unverified: Handy's Windows permission path exists, not checked against the new screens — `src/components/onboarding/screens/Permissions.tsx`
- [ ] Arabic right to left, light and dark, on Windows — not built (unverified) — plan step 9-10

## Release items

- [ ] Kalima's own updater key: `bun run tauri signer generate`, private key kept out of git, public key in `tauri.conf.json` — not built: `plugins.updater.pubkey` is still Handy's key (identical to `upstream/main`) — `src-tauri/tauri.conf.json`
- [ ] Turn on update checks: set `KALIMA_UPDATE_FEED_READY` to `true` once the key and feed exist — not built (`false`) — `src-tauri/src/settings.rs` ~1527
- [x] Updater feed points at Kalima's releases (`yeegz/kalima/releases/latest/download/latest.json`) — built — `tauri.conf.json`
- [ ] GitHub repo `yeegz/kalima` created and pushed (needs Yousof's explicit yes) — not built: only the `upstream` remote (cjpais/Handy) exists — `git remote -v`
- [x] About and README links point to `yeegz/kalima` — built — `src/components/settings/about/AboutSettings.tsx`, `src/components/update-checker/portableInstaller.ts`
- [ ] First Kalima version (board's About shows "Kalima 0.1.0") — not built: still Handy's `0.10.2` in `tauri.conf.json`, `Cargo.toml` and `package.json` — `KALIMA-BUILD-PLAN.md`
- [ ] Upgrade path tested after the version change (settings migrations compare versions) — not built — `KALIMA-BUILD-PLAN.md`
- [ ] Kalima's own release notes / What's New — not built: `src/content/release-notes` holds Handy's 0.9.0, 0.9.7, 0.10.0, 0.10.1 notes (they link to cjpais/Handy and contact@handy.computer) — `src/content/release-notes/`, `src/components/whats-new/releaseNotes.ts`
- [x] App renamed: name Kalima, id `com.yeegz.kalima`, binary `kalima`, all 28 locales — built (commit ffa91dae) — `tauri.conf.json`, `src/i18n/locales/*`
- [x] README says Kalima is a fork of Handy, keeps the MIT licence and credit — built — `README.md`
- [ ] macOS Developer ID signing and notarization (today `signingIdentity` is "-", ad hoc) — not built; not in the build plan, but Gatekeeper blocks an ad-hoc build for other people — `src-tauri/tauri.conf.json`
- [ ] Name trademark and domain checks for "Kalima" — not built — memory `project-handy-fork-dictation-app.md`
- [ ] macOS end-to-end pass, three times: clean data folder, onboarding, dictation in Notes, Mail, Terminal and a browser, downloads with pause and resume, every language, light and dark, English and Arabic — not built — `KALIMA-BUILD-PLAN.md` step 9
- [ ] Model ratings updated with the Mac benchmark and stress results — not built (still the published FLEURS scores) — `docs/study/08-local-model-benchmarks.md`, `HANDOFF.md`

## Counts

| Surface                       | Built  | Partly  | Not built | In progress | Unverified |
| ----------------------------- | ------ | ------- | --------- | ----------- | ---------- |
| Design system and motion      | 14     | 19      | 6         | 3           | 0          |
| Onboarding                    | 30     | 54      | 39        | 1           | 1          |
| Pill / recording overlay      | 0      | 0       | 0         | 22          | 0          |
| Menu bar (tray) and its panel | 9      | 2       | 3         | 0           | 0          |
| Main window: sidebar and Home | 2      | 10      | 39        | 0           | 0          |
| Models                        | 1      | 10      | 15        | 0           | 0          |
| Languages / How you speak     | 0      | 7       | 11        | 0           | 0          |
| Styles                        | 0      | 4       | 8         | 0           | 0          |
| Dictionary                    | 0      | 3       | 9         | 0           | 0          |
| Settings                      | 0      | 49      | 24        | 0           | 0          |
| Notices                       | 0      | 3       | 6         | 0           | 0          |
| Windows-specific              | 2      | 4       | 5         | 0           | 1          |
| Release items                 | 4      | 0       | 10        | 0           | 0          |
| **Total**                     | **62** | **165** | **175**   | **26**      | **2**      |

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
