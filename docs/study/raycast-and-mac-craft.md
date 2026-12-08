# Raycast and Mac-utility craft: a design study

Researched 7 Dec 2026 with web search and fetch only (no app install, no sign-ins). Purpose: learn the principles behind "a Mac utility that feels crafted" for our own dictation app (Handy fork). This is not a spec to copy. Do not reuse Raycast assets, icon shapes, colours or copy.

**Labels used throughout**

- **OBSERVED**: stated in a primary or named source (URL given).
- **THIRD-PARTY**: someone else's extraction or review. Useful, but not verified against the product.
- **INFERRED**: our reading or recollection of the shipped app, not confirmed by a source. Check these against the real app before relying on them.

**Context that matters (OBSERVED)**

- Raycast 2.0 shipped on 25 Aug 2026 after a public beta announced 14 May 2026.
- It is a rewrite: a native shell (AppKit on Mac) around a React UI in a system WebView, with one codebase for Mac and Windows. Sources: https://www.raycast.com/blog/the-new-raycast.md, https://www.raycast.com/blog/a-technical-deep-dive-into-the-new-raycast.md, https://www.raycast.com/changelog/macos/2-0
- Raycast now ships a **Dictation** feature with a floating **Dictation Pill**. That makes it a direct reference for us, not just a mood board (section 8). Source: https://manual.raycast.com/ai/dictation.md

---

## 1. Window and material

### Size and shape

- **OBSERVED: Interface Size.** Users pick Default, Large or Larger, and "all UI elements scale with it". Every Raycast window resizes to match. Source: https://www.raycast.com/changelog/macos/0-66.md
- **OBSERVED: Window Mode.** Users pick Compact or Expanded.
  - Compact "collapses to show only the search bar when the search term is empty".
  - It expands as soon as you type or open the Action Panel.
  - Source: https://manual.raycast.com/llms-full.txt, Settings → General → Appearance.
- **INFERRED: dimensions.** The expanded launcher is roughly 750 × 475 pt and sits centred, a little above the middle of the screen. Corners are continuous (squircle) at about 10–12 pt. No source gives these numbers. One third-party guide uses "12pt continuous" only as illustrative code: https://blakecrosley.com/guides/design/raycast

### Material

- **OBSERVED: Liquid Glass in v2.** On macOS Tahoe, v2 adopts Liquid Glass "in tasteful ways to enhance the functional nature of a launcher". Source: https://www.raycast.com/blog/the-new-raycast.md
- **OBSERVED: translucency matters.** "Even small details like translucency of the inner panels matter a great deal to us."
  - The WebViews are transparent and blend with the native window background.
  - On Windows, acrylic blur-behind is used with a custom title bar.
  - Source: https://www.raycast.com/blog/a-technical-deep-dive-into-the-new-raycast.md
- **OBSERVED: contrast safety.** v2.6 added "automatic color contrast adjustments throughout to ensure the UI remains legible". This guards against glass making text unreadable over busy wallpapers. Source: https://www.raycast.com/changelog/macos/2-6
- **INFERRED: border and shadow (v1 and v2).** A hairline inner border, light at low opacity, separates the glass from what is behind it. A soft, wide, low-opacity drop shadow follows. There are no heavy outlines.

### Light and dark

- **OBSERVED:** "Raycast adopts your system's light or dark mode by default." A curated set of built-in themes ships, and community themes are in the Store. Source: https://manual.raycast.com/llms-full.txt

### Appearing and disappearing

- **OBSERVED: no flash of stale content.** This is the most transferable engineering fact in the study. Source: https://www.raycast.com/blog/a-technical-deep-dive-into-the-new-raycast.md
  - The launcher is kept "visually hidden" (`alphaValue = 0`) and ordered front, so rendering is never throttled.
  - It renders in a `requestAnimationFrame` just before showing.
  - It waits for the WebView's next presentation update, so the window never shows a stale or empty frame.
  - The WebView stays at expanded size during compact-to-full transitions, so no blank frame appears.
  - Animated resizes use implicit Core Animation to avoid stutter.
  - On Windows, startup avoids the white-rectangle flash.
  - The emoji font is prewarmed at launch.
- **OBSERVED: the cost.** Inactive secondary windows are torn down more aggressively in v2, so opening them cold has "a short delay". The team plans grace periods to keep recently used windows warm. Speed of showing is treated as a design problem.
- **OBSERVED: a bug class worth avoiding.** "Fixed the Raycast window position shifting after bounce animations" (v2.4). Window-management features do use bounce animations. Source: https://www.raycast.com/changelog/macos/2-4
- **INFERRED: show and hide motion.**
  - The launcher appears essentially instantly, with no scale-up and at most a very short fade.
  - It hides instantly on Esc, on losing focus, or after an action runs.
  - The perceived speed comes from having no entrance animation, not from a fast one.

### Keyboard-first interaction

- **OBSERVED:** AppKit's stock components were not "keyboard first", so the team built custom UI. Source: https://console.dev/qa/raycast-petr-nikolaev/
- **OBSERVED:** Popovers and tooltips are real native windows that "can extend beyond the window bounds, just like native popovers do". Custom panels float above other apps without taking focus. Source: the technical deep dive.
- **OBSERVED: no web tells.**
  - No `cursor: pointer` on controls.
  - No hover highlights on most controls, to match macOS conventions.
  - The test they apply: "if someone used Raycast without knowing what it's built with, would they think it's a regular Mac app?"
  - Source: the technical deep dive.
- **OBSERVED: the hotkey recorder (v2).**
  - Supports single-tap modifiers (for example `fn`/Globe or Right ⌘) and separate left and right modifiers.
  - Handles international keyboards.
  - You can set a hotkey directly from the Action Panel.
  - Sources: https://www.raycast.com/blog/the-new-raycast.md, https://manual.raycast.com/new-in-v2
- **OBSERVED: core keys.** ↵ runs the primary action, ⌘K opens the Action Panel, Esc goes back one level and then closes. Sources: https://manual.raycast.com/quickstart.md, https://www.raycast.com/blog/a-fresh-look-and-feel.md

## 2. Typography and layout

- **OBSERVED: the 2022 redesign set today's structure.** Source: https://www.raycast.com/blog/a-fresh-look-and-feel.md
  - The search bar was made larger to reflect its importance and to separate it from the results.
  - Leading icons in results were made bigger so results scan faster.
  - A new bottom **action bar** combines three things that used to live in different places: navigation title, toasts and actions.
    - Left side: the current command's title, or a toast.
    - Right side: the primary action and "Actions ⌘K", each showing its shortcut, "so users learn shortcuts over time".
  - Compact Mode was introduced in the same release.
- **OBSERVED: copy rules from the extension guidelines** (Apple Style Guide based). Source: https://developers.raycast.com/basics/prepare-an-extension-for-store
  - Title Case for titles and actions.
  - Nouns for extension names; `<verb> <noun>` for commands; no articles.
  - Subtitles add context and are not descriptions.
  - An ellipsis marks actions that open a submenu.
  - "Don't leave the search bar without a placeholder."
  - Never show an empty list before data arrives (it flickers "No results"). Show loading instead.
  - Store screenshots are 2000 × 1250 px, 16:10, on one consistent wallpaper.
- **INFERRED: in-app type.**
  - SF Pro (system font) throughout.
  - The search field is about 16–17 pt regular.
  - Row titles are about 13–14 pt medium.
  - Subtitles and accessories are about 12–13 pt in secondary grey.
  - Section headers are about 11–12 pt semibold in tertiary grey.
  - Shortcut hints are drawn as small keycap glyphs.
  - Rows are about 40 pt tall with an icon of about 20 pt.
- **INFERRED: selection.**
  - The selected row is a rounded rectangle (about 8 pt radius) inset from the window edge.
  - It is filled with a low-opacity neutral: white at about 10% in dark mode, black at about 6% in light mode.
  - It is never an accent colour.
  - It moves instantly from row to row, with no slide animation.
- **THIRD-PARTY: marketing-site tokens.** Source: https://www.webdesignhot.com/design.md/raycast/ (has known internal inconsistencies)
  - Inter for UI text and JetBrains Mono for keycaps and labels.
  - Hero text 64 px/600, body 16 px/1.55.
  - Radii: 6 px for command rows, 8 px for buttons, 10 px for cards.
  - Keycap shadow: `inset 0 1px 0 rgba(255,255,255,.08), inset 0 -1px 0 rgba(0,0,0,.4)`.

## 3. Colour

- **OBSERVED: press kit.** Source: https://raycast.com/press
  - Brand red is #FF6363.
  - Preferred backgrounds are #151515 and #202123.
  - "Dark backgrounds preferred."
  - "Do not alter its colors" (the app icon).
- **THIRD-PARTY: website palette.**
  - Near-black canvas around #07080a, with elevated greys #101111, #18191a and #313133.
  - Text #f4f5f7, with secondary greys down to #5e6366.
  - Hairline borders at `rgba(255,255,255,0.08)`.
  - Status colours (red, green, yellow) appear only as soft 15% tints.
  - The primary CTA is off-white at 81.5% opacity on dark.
  - Source: https://www.webdesignhot.com/design.md/raycast/
- **INFERRED: the pattern.**
  - The app chrome is entirely neutral, so the glass takes its tone from the wallpaper.
  - Colour comes almost only from content: app icons, extension icons, tags, colour swatches.
  - Brand red appears on the icon and in marketing, almost never inside the launcher.
  - In dark mode, depth comes from lighter greys, not shadows.

## 4. Motion and feedback

- **OBSERVED: toasts.**
  - There are three styles: Animated (stays "until a process is completed"), Success and Failure.
  - A toast can carry primary and secondary actions with shortcuts (Undo, Cancel, Copy error).
  - If the window is closed, a toast falls back to a HUD.
  - Source: https://developers.raycast.com/api-reference/feedback/toast
  - Toasts live inside the window, in the action bar, with a shortcut to expand details. Source: https://www.raycast.com/blog/a-fresh-look-and-feel.md
- **OBSERVED: HUD.**
  - A "compact message at the bottom of the screen", shown when an action closes Raycast (for example, after copying).
  - It confirms the action worked, then goes away.
  - Source: https://developers.raycast.com/api-reference/feedback/hud
- **OBSERVED: confetti.** `raycast://confetti` is a built-in, user-triggered delight that people wire to long-running scripts, commits and finished compressions. Delight is opt-in, not imposed. Sources: https://manual.raycast.com/deeplinks, https://www.stefanjudis.com/notes/a-raycast-confetti-shell-command/
- **OBSERVED: polish in changelogs.**
  - "Fixed flashing/jumping issues in search view when navigating entries" (v2.6).
  - "Improved performance of hover state in list views" (0.66).
  - "Improved scrolling performance across the app" (2.0).
  - Error messages "suggest a recovery step" (2.0).
  - Sources: https://www.raycast.com/changelog/macos/2-6, https://www.raycast.com/changelog/macos/0-66.md, https://www.raycast.com/changelog/macos/2-0
- **INFERRED: restraint.**
  - Motion is almost entirely functional.
  - The loading state is a thin indeterminate line under the search bar, or a spinner in the toast. There are no skeleton shimmers.
  - Pushing into a command swaps the view instantly or crossfades very briefly.
  - The only showy moment is confetti, and the user triggers it.

## 5. Onboarding

### v1 macOS first run

THIRD-PARTY walkthrough: https://mvolkmann.github.io/blog/raycast

1. Welcome window, with a **Begin setup** button.
2. A list of built-in extensions with toggles, so you choose what you want before you start. Then **Continue**.
3. **Raycast Hotkey** recorder.
   - Suggests a default; the current default is ⌥Space: https://manual.raycast.com/settings.md
   - Explains how to free ⌘Space from Spotlight if you want to replace it.
   - Then **Continue**.
4. Optional email subscription.
5. **Launch Raycast**. The real launcher opens, with a built-in walkthrough item ("Start supercharging your productivity") that teaches inside the product itself.

### v2 onboarding

- **OBSERVED:**
  - "A brand new onboarding flow" for new users, with a separate migration flow for v1 users: https://www.raycast.com/changelog/macos/0-59.md
  - The v1-to-v2 update is guided in-app and can import data: https://www.raycast.com/changelog/macos/2-0
  - The Windows manual says onboarding is "a few quick steps that introduce our core features and let you select your global hotkey": https://manual.raycast.com/windows/getting-started
  - THIRD-PARTY: screen libraries show v2 and iOS starting with Log in / Create Account, then Raycast AI, then a "Dozens of Models" step. The full flow is behind sign-up: https://design.lazyweb.com/flow/raycast/onboarding
- **Not verified:** exact screens, transitions and timing. We did not install the app.

### Dictation setup (most relevant to us)

OBSERVED: https://manual.raycast.com/ai/dictation.md

1. Grant Microphone. On Mac, also grant Accessibility so text can be pasted into the focused app.
   - On macOS 27, Accessibility is renamed "Device Control and Data Access". Our copy must use the new name.
2. Pick an input device. The built-in or a wired mic is recommended for lowest latency.
3. Set a hotkey.

Raycast prompts again later if a permission goes missing. Screen Recording is requested only when App Context is turned on, which is the "ask when needed" pattern.

### Permissions in general

- **THIRD-PARTY:** Raycast asks for Accessibility the first time you run a window-management command, not up front. Source: https://mvolkmann.github.io/blog/raycast

### Teaching shortcuts

- **OBSERVED:** Shortcuts are taught passively. The footer always shows them, and the manual suggests a simple naming system (⌥ plus the first letter of the app). Sources: https://www.raycast.com/blog/a-fresh-look-and-feel.md, https://manual.raycast.com/quickstart.md
- **THIRD-PARTY criticism:** non-power users can find the first run "slightly overwhelming". Source: https://iconpolls.com/blogs/raycast-review-2026-login-download-free-plan-ai-window-wallpaper-user-experience-and-faqs

## 6. Icons and brand

- **OBSERVED: app icon (2022).** Source: https://www.raycast.com/blog/a-fresh-look-and-feel.md
  - The old round, flat icon felt outdated next to Big Sur's front-facing rounded-rectangle style.
  - Explorations included glass cubes and magnifier glasses.
  - They chose a **keycap**, which "represents our focus on the app's keyboard accessibility". Its look was inspired by Apple's Magic Keyboard.
  - Internal and debug builds have alternative icons.
- **OBSERVED: no Liquid Glass icon yet.** We found no source for a new v2 icon. Apple's Icon Composer is the route for light, dark, tinted and clear variants: https://developer.apple.com/videos/play/wwdc2025/220
- **OBSERVED: glyph set.** Redrawn with designer James McDonald, using simple outlines with a slightly bolder stroke and shared rules for stroke width and corner radii. Source: https://www.raycast.com/blog/a-fresh-look-and-feel.md
- **OBSERVED: a figure, not a fill.** Raycast publishes a Figma template so others can make icons "in a similar style". The brand is a recognisable figure (the keycap) rather than a colour fill. Sources: https://raycast.com/press, https://developers.raycast.com/basics/prepare-an-extension-for-store
- **OBSERVED: wallpapers.**
  - Made in Figma at 5K from a few adjacent hues.
  - Uses angular or radial gradients with an off-centre focal point, softened by an 800 px layer blur.
  - Grew out of the placeholder backgrounds behind app screens.
  - Source: https://www.raycast.com/blog/making-a-raycast-wallpaper
- **OBSERVED: website copy and structure.**
  - Hero line "Your shortcut to everything."
  - Bold one-word leads (for example "Fast." followed by a short elaboration).
  - Rendered keycaps throughout, real product screenshots as the main imagery, and glass and ribbon backdrops.
  - Source: https://www.raycast.com/
- **THIRD-PARTY: website motion.**
  - A red diagonal-stripe band in the hero, a looping product demo, and "simple shapes, elegant motion" rather than scroll-jacked 3D.
  - Scroll fade-ins of about 8 px rise over about 320 ms.
  - With reduced motion, everything becomes opacity-only.
  - Sources: https://www.saasframe.io/examples/raycast-landing-page, https://bolt.new/blog/how-to-make-interactive-background-landing-pages, https://www.webdesignhot.com/design.md/raycast/
- **OBSERVED: tone (Hype Team).**
  - "The good type of hype", "candid and honest".
  - "Intentional about what we share, what we promise, and when we deliver".
  - Designer Inga Hampton is credited for her understanding of "shadows, light, reflections".
  - Source: https://raycast.com/blog/hype-team

## 7. Principles, in their words (OBSERVED)

- **The three design principles:** "fast, simple, and delightful". Source: https://www.raycast.com/blog/a-fresh-look-and-feel.md
- **Design is central:** "Design is at the heart of the product and team. Every pixel and every detail matters."
- **Quality first:** "We don't settle on mediocrity and choose quality over quantity."
- **How the team works:** weekly demos, hacking Fridays, and "Work on something you use". Source for these three points: https://raycast.com/careers
- **Feel is the product:** "people enjoy Raycast because of how it feels, not because of what's under the hood". Source: the technical deep dive.
- **On v2:** "It just feels great." / "The best thing to do is open it and use it for a day or two." They rebuilt the foundation so the app "is faster on every aspect we care about". Source: https://www.raycast.com/blog/the-new-raycast.md
- **Constraint drives design:** the founders call design and UX the hardest part because the window is small, which forces trade-offs. The goal is to be "as close to the system as possible". They cite Linear for "Beautiful design, fast interactions". Source: https://console.dev/qa/raycast-petr-nikolaev/
- **Process (Dive Club, Config London, June 2025):** designers now ship more code and collaborate differently with engineers. The episode has three weekly remote rituals. No transcript was reachable, so this is summary only. Sources: https://dive-club.beehiiv.com/p/new-post-064f04aa41c8aed9, https://podwise.ai/episodes/6521540
- **Credited designers:** Inga Hampton, Nichlas Wærnes Andersen, Roy van Rooijen, Jordan Amblin and Alexander Antonov (product design); Samuel Kraft (design engineer). Source: https://raycast.com/careers
- **Not reviewed:** their X posts. X was not fetchable without signing in.

## 8. Raycast's own Dictation Pill (direct precedent)

OBSERVED unless marked. Sources: https://manual.raycast.com/ai/dictation.md, https://www.raycast.com/changelog/macos/0-57.md

**The pill**

- It "floats above your active app with a live waveform" and a timer.
- AI Chat reuses the same pill inside its composer, and words appear as you speak.

**Hotkey**

- Tap to start, then tap again to accept.
- Hold for push-to-talk; release to finish.
- Esc cancels.
- Finish and Cancel keys can be remapped to ⌘↵ and ⌘Esc.
- Allowed hotkeys: `fn`/Globe, a multi-modifier combo, or a single-tap modifier such as Right ⌘.

**Output**

- Paste to Active App (default), Copy, or both.
- Paste actions show the receiving app's name and icon, so you know where text will land.
- Context-Aware Paste adds a leading space mid-sentence and matches capitalisation.
- Auto Submit can press the submit key after pasting.

**Sound and audio**

- Optional Sound Effects at start and stop.
- Audio While Recording: Pause (default), Lower Volume, Mute or Keep Playing.

**Reliability and trust**

- Keep Microphone Warm: Off, 90 s or Always. This trades privacy for start latency.
- Dictation History offers Retry when a transcription fails.
- Statistics (WPM, time saved) are computed locally.
- A changelog fix addressed the pill not following you to the active Space. Make sure ours does.

**Not documented**

- The pill's size, exact position, or animation between states.
- INFERRED: it sits bottom-centre, above the Dock, as a dark glass capsule.

## 9. Other crafted Mac utilities (only what transfers)

### Wispr Flow

The closest competitor to a voice pill.

- **OBSERVED: principles** (https://wisprflow.ai/post/designing-a-natural-and-useful-voice-interface)
  - "Voice is invisible, and that's its superpower."
  - The persistent bar "signals availability without noise".
  - Responsiveness was prioritised over visible status indicators.
  - They wait, then write what was meant, rather than streaming wrong words ("more noise than signal").
  - It "should disappear into your muscle memory".
  - "Magic isn't flashy, it's frictionless."
- **OBSERVED: help docs.** You can right-click the bar to snooze it during movies or presentations, or hide it entirely: https://docs.wisprflow.ai/articles/3400534884-snooze-the-dictation-bubble
- **THIRD-PARTY.** Source: https://cdn.jsdelivr.net/npm/@agent-native/core@0.124.6/corpus/templates/clips/desktop/design-refs/wispr-ux.md
  - A small dark capsule sits bottom-centre and expands while listening.
  - White vertical bars react to input level and stay low in silence.
  - There is no separate spinner: the pasted text is the success state.
  - A start chime plays.
  - The same meter is reused in the onboarding mic test.
- **THIRD-PARTY: pinning is a pain point.** Users wanted to move it. A third-party tool (PillFloat) exists only to move the pill, and Wispr later allowed moving it. Sources: https://github.com/orangeaka/pillfloat, https://www.digitaltrends.com/?p=5993993

### Alcove and NotchNook (notch apps)

- **THIRD-PARTY:** Alcove is praised as "probably the most native-looking" notch app "due to its design and animations". It offers fluid transitions, live activities and customisable HUDs. Sources: https://alternativeto.net/software/alcove/about, https://www.macstories.net/reviews/alcove-an-excellent-notch-utility-with-beautiful-animations/ (paywalled)
- **OBSERVED:** NotchNook frames the notch as glanceable ("one glance up") and is rebuilt with Liquid Glass and Live Activities: https://lo.cafe/notchnook
- **OBSERVED: Apple's guidance.** Apple DTS says the closest macOS equivalent of the Dynamic Island is a **Menu Bar Extra**, and warns against forcing a literal Dynamic Island onto the Mac: https://developer.apple.com/forums/thread/834361
- **INFERRED: what transfers.**
  - The notch-black body merges with the hardware.
  - Expansion springs out from the notch with slight overshoot and settles quickly.
  - Content fades in after the shape has grown.
  - Our pill could optionally grow out of the notch on notched Macs, with the bottom-centre capsule as the default.

### CleanShot X

- **OBSERVED:** the Quick Access Overlay is "a small pop-up in the corner of your screen". You can save, copy or drag it into other apps.
  - Position, size and auto-close are configurable.
  - Swipe to dismiss.
  - A recently closed overlay can be restored.
  - Source: https://cleanshot.com/features
- **THIRD-PARTY:** buttons appear on hover. Keys: ⌘C copy, ⌘S save, ⌘W close, ⌘E annotate. Source: https://www.imore.com/cleanshot-x-gains-new-keyboard-shortcuts-quick-access-overlay-more
- **What transfers:** a transient result card after an action, with keyboard shortcuts, drag-out, configurable auto-close and "restore last". This maps to our "last transcript" card.

### Linear (March 2026 refresh)

- **OBSERVED:**
  - "Don't compete for attention you haven't earned."
  - "Structure should be felt not seen."
  - Dim the navigation chrome; use fewer and smaller icons; soften borders; remove separators.
  - Going too warm made neutrals look muddy.
  - "Most of what makes software feel good is what you aren't likely to see."
  - Source: https://linear.app/now/behind-the-latest-design-refresh.md

---

## Key takeaways for our design

1. **Zero-lag show.** Keep the pill window pre-created and hidden at alpha 0. Render before showing, and never show an empty or stale frame. Start-up speed is part of the design, not just engineering.
2. **No entrance theatre for the main surface.** The pill should appear within one frame of the hotkey, with at most a short fade of about 100 ms or a tiny scale (0.96 → 1) on a critically damped spring. Hide faster than you show.
3. **One neutral glass capsule.** Use native vibrancy or Liquid Glass with a hairline inner border at about 8% white and a soft wide shadow. Don't use brand colour in the chrome. The only "colour" is a live waveform in white (dark) or black (light). Add an automatic contrast guard for busy wallpapers.
4. **Feedback in fixed places.**
   - Recording: the pill shows a waveform and timer.
   - Processing: the same pill shows a quiet indeterminate state, not a new window.
   - Done: the pasted text is the success state, plus an optional HUD-style "Pasted into ‹App›" with that app's icon.
   - Failure: an inline message with a recovery action (Retry, Copy audio) that is also kept in History.
5. **Learn shortcuts from the UI.** Wherever the user can act, show the keys next to the label: ↵ to accept, Esc to cancel, and the hotkey itself in settings. Use proper keycap glyphs in a quiet tertiary grey.
6. **Tap and hold on one key.** Tap to start and tap again to accept; hold for push-to-talk. Support `fn`/Globe, single-tap modifiers, and left versus right modifiers. Build a recorder that understands international layouts.
7. **Three-step onboarding.**
   - Step 1, Microphone (and Accessibility, labelled "Device Control and Data Access" on macOS 27): explain why in one sentence.
   - Step 2, the mic test: let the user see the real waveform move. Reuse the production pill here.
   - Step 3, the hotkey: record it, then ask the user to try it immediately in a practice field.
   - End by dropping them into real use, not a feature tour.
8. **Ask for permissions only when needed.** Request anything beyond mic and paste the first time a feature needs it, and re-prompt gracefully if a permission is revoked.
9. **Respect the user's audio.** Offer Pause, Lower or Mute for other audio while recording, and make start and stop sounds optional. If we ship sounds, use short, soft, low-mid ticks (about 80–150 ms) with no musical jingle.
10. **Let the pill move, snooze and follow.** It should follow the active Space and full-screen apps, be draggable and snoozable, and remember its position. Wispr's pinned pill caused a third-party workaround app.
11. **Neutral system type.** Use SF Pro at a few sizes:
    - 13 pt medium for primary labels and 11–12 pt for secondary.
    - Monospaced digits for the timer.
    - Title Case for actions, sentence case for descriptions.
    - Every field gets a placeholder.
12. **No web tells in a Tauri app.** We are a WebView app like Raycast v2, so:
    - No pointer cursors and no hover highlights on rows.
    - Native-feeling popovers and context menus.
    - System font, and respect for reduced motion and transparency.
    - Run Raycast's test: would someone think it is a regular Mac app?
13. **Opt-in delight only.** If we add a celebration (for example, a milestone in local words-dictated stats), keep it rare and dismissable, and never put it in the core loop. Calm is the default.
14. **A figure, not a fill, for the brand.** Build the app icon around one physical metaphor that ties to what the app does (Raycast's keycap ties to the keyboard; ours should tie to voice), drawn in Apple's current icon grammar. Ship light, dark, tinted and clear variants through Icon Composer, plus distinct debug and beta icons.
15. **Polish is a habit, not a pass.** Keep a "flash, jump, flicker" bug list and fix those first, the way Raycast's changelogs do. Dogfood daily, and measure hotkey-to-pill and release-to-paste latency as product metrics.

---

## Gaps and not verified

- We did not install or run Raycast, Alcove, NotchNook, CleanShot or Wispr Flow. All window sizes, radii, row heights and animation timings marked INFERRED need checking against the live apps before we rely on them.
- No Raycast designer talk transcript or X posts were accessible. The Dive Club episode is summary-only. The MacStories Alcove review is paywalled.
- Raycast's v2 onboarding screens were not visible: the screen library is gated, and we did not install the app.

## Source list

- https://www.raycast.com/blog/the-new-raycast.md
- https://www.raycast.com/blog/a-technical-deep-dive-into-the-new-raycast.md
- https://www.raycast.com/blog/a-fresh-look-and-feel.md
- https://www.raycast.com/blog/raycast-for-windows.md
- https://www.raycast.com/blog/making-a-raycast-wallpaper
- https://raycast.com/blog/hype-team
- https://raycast.com/press
- https://raycast.com/careers
- https://www.raycast.com/
- https://manual.raycast.com/new-in-v2
- https://manual.raycast.com/ai/dictation.md
- https://manual.raycast.com/llms-full.txt
- https://manual.raycast.com/settings.md
- https://manual.raycast.com/quickstart.md
- https://manual.raycast.com/windows/getting-started
- https://manual.raycast.com/deeplinks
- https://www.raycast.com/changelog/macos/0-57.md
- https://www.raycast.com/changelog/macos/0-59.md
- https://www.raycast.com/changelog/macos/0-66.md
- https://www.raycast.com/changelog/macos/2-0
- https://www.raycast.com/changelog/macos/2-4
- https://www.raycast.com/changelog/macos/2-6
- https://developers.raycast.com/api-reference/feedback/toast
- https://developers.raycast.com/api-reference/feedback/hud
- https://developers.raycast.com/basics/prepare-an-extension-for-store
- https://console.dev/qa/raycast-petr-nikolaev/
- https://dive-club.beehiiv.com/p/new-post-064f04aa41c8aed9
- https://podwise.ai/episodes/6521540
- https://mvolkmann.github.io/blog/raycast
- https://design.lazyweb.com/flow/raycast/onboarding
- https://iconpolls.com/blogs/raycast-review-2026-login-download-free-plan-ai-window-wallpaper-user-experience-and-faqs
- https://www.webdesignhot.com/design.md/raycast/
- https://blakecrosley.com/guides/design/raycast
- https://www.saasframe.io/examples/raycast-landing-page
- https://bolt.new/blog/how-to-make-interactive-background-landing-pages
- https://www.stefanjudis.com/notes/a-raycast-confetti-shell-command/
- https://developer.apple.com/videos/play/wwdc2025/220
- https://wisprflow.ai/post/designing-a-natural-and-useful-voice-interface
- https://docs.wisprflow.ai/articles/3400534884-snooze-the-dictation-bubble
- https://cdn.jsdelivr.net/npm/@agent-native/core@0.124.6/corpus/templates/clips/desktop/design-refs/wispr-ux.md
- https://github.com/orangeaka/pillfloat
- https://www.digitaltrends.com/?p=5993993
- https://alternativeto.net/software/alcove/about
- https://www.macstories.net/reviews/alcove-an-excellent-notch-utility-with-beautiful-animations/
- https://lo.cafe/notchnook
- https://developer.apple.com/forums/thread/834361
- https://cleanshot.com/features
- https://www.imore.com/cleanshot-x-gains-new-keyboard-shortcuts-quick-access-overlay-more
- https://linear.app/now/behind-the-latest-design-refresh.md
