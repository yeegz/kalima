# Wispr Flow: design study

Researched 7 Dec 2026 with web search, web fetch and `curl` of public pages only. No app was installed, nothing was downloaded to run, and nothing was signed into.
Purpose: learn _why_ Wispr Flow feels calm, fast, modern and trustworthy, so our Handy fork can reach that standard with its own design.
This is not a spec to copy. Do not reuse Wispr's assets, logo, colours, gradients, copy or code.

Related notes in this folder:

- `frame-notes-wispr-app.md`: frame-by-frame notes from a YouTube review of the app (Hub, Insights, Style screens).
- `frame-notes-wispr-site.md`: the website's pill values. Section 1.3 below checks them against the site's own script.
- `frame-notes-spokenly-video.md` and `raycast-and-mac-craft.md`: competitor and craft references.

**Labels**

- **OBSERVED**: stated in Wispr's own docs, changelog, site code or blog (URL given).
- **OBSERVED (3rd-party)**: a named third party saw or measured it (reviewer, clone author, design gallery). Useful, but not verified against the shipping app.
- **INFERRED**: our reading or recommendation. No source states it. Check these against the real app before relying on them.

**Version context (OBSERVED)**

- "New Flow bar" shipped 24 Sep 2024. Left-click starts hands-free; right-click opens common settings such as language and microphone. Source: https://roadmap.wisprflow.ai/changelog/pointup2-new-flow-bar-flow-pro (now redirects to https://wisprflow.ai/whats-new)
- "Flow Home 2.0" Hub redesign: 9 May 2025. https://roadmap.wisprflow.ai/changelog/sparkles-introducing-flow-home-20-sparkles
- Brand rebrand published 15 Sep 2025. https://wisprflow.ai/rebrand
- 2026 changes, all from https://wisprflow.ai/whats-new:
  - 31 Mar: language picker appears when you hover the bar.
  - 1 May: Transforms wand on hover.
  - 9 Jul: bar can dock to the left or right edge.
  - 21 Aug: new login slides.
  - 19 Oct: dark mode.
- The desktop app is Electron on Windows and, per a third-party scan, on Mac too, with a Swift helper for the keyboard tap. OBSERVED (3rd-party): https://desktopinsights.com/apps/wispr-flow
  - Reviewers complain about RAM use, around 800 MB. OBSERVED (3rd-party): https://www.producthunt.com/products/wisprflow/reviews
  - So Wispr's polish comes from craft, not from being native.

---

## 1. The dictation indicator ("Flow Bar")

### 1.1 Placement and presence

- **OBSERVED: default edge is the bottom, centred.** It is a small floating bubble that shows whether dictation is resting, recording or processing. https://docs.wisprflow.ai/articles/1790396454-move-and-dock-the-flow-bar-on-desktop
- **OBSERVED: the team calls it a quiet, always-there signal.** It is small, persistent and low-noise, there to show availability. The team put responsiveness ahead of visible feedback. https://wisprflow.ai/post/designing-a-natural-and-useful-voice-interface (Aditya Mankare, 18 Jul 2025)
- **OBSERVED: docking.** It can now be dragged to the bottom, left or right edge.
  - Drag needs "Show Flow Bar at all times" to be on.
  - A full-screen overlay shows the three drop zones, and the bar snaps to the one you release over. Esc cancels the drag.
  - It remembers its edge.
  - On Mac it avoids the menu bar and the Dock on any edge, and it stays put across Spaces and Cmd+Tab.
  - With several displays it follows the cursor's display, not the focused window.
  - Source: https://docs.wisprflow.ai/articles/1790396454-move-and-dock-the-flow-bar-on-desktop
- **OBSERVED: why it became movable.** Users said the fixed bottom bar covered things like Gmail's Send button and the Dock. Wispr gathered 700+ critic responses and shipped docking (Jul 2026). https://www.digitaltrends.com/computing/wispr-flow-asked-its-haters-what-was-wrong-and-more-than-700-people-answered/
  - A third-party app, PillFloat, existed only to move the pill, which shows how much people wanted this. https://www.producthunt.com/products/pillfloat/reviews
- **OBSERVED: hiding.**
  - Settings → System → "Show Flow Bar at all times" (off = hidden until dictation).
  - Right-click → "Hide for 1 hour". A notification confirms the snooze and offers Undo, and the setting reads "Hidden for one hour".
  - While hidden at rest, clicks pass through to the app below, but tooltips still show.
  - Source: https://docs.wisprflow.ai/articles/5002934560-why-is-the-wispr-bar-is-not-appearing-or-disappearing
- **OBSERVED: privacy option.** During a Notetaker meeting the bar and notepad can be kept out of screen shares and screenshots. https://docs.wisprflow.ai/articles/1790396454-move-and-dock-the-flow-bar-on-desktop
- **OBSERVED: on the Mac login window**, dictation, toasts and reminders show at full size. After unlock the bar returns to its small resting size. (same source)

### 1.2 Shape, size, colour, material

- **OBSERVED (3rd-party), field capture on one Mac** (screenshots every 150 ms during a synthetic 3.5 s Fn hold):
  - At rest: a thin white "handle", roughly 50×8 pt.
  - When you press: it grows into a taller dark rounded chip with about 11 dense white bars driven by live audio.
  - On release: it collapses back to the handle.
  - The change is _growth, not recolouring_: no red, no glow.
  - Source: https://github.com/elizaOS/eliza/issues/20483
- **OBSERVED (3rd-party), reviewers:**
  - A podcast reviewer saw a tiny lozenge in the bottom middle of the screen that gets bigger on hover. https://www.podfeet.com/blog/?p=35585
  - Zapier calls it the recorder animation at the bottom of your screen. https://zapier.com/blog/wispr-flow.md
- **OBSERVED: the docs call the listening cue "white bars".** You can start talking once you hear Flow's ping or see the white bars move. (Help-centre first-dictation text, quoted in search results; the page now 404s. Also summarised at https://cdn.jsdelivr.net/npm/@agent-native/core@0.124.6/corpus/templates/clips/desktop/design-refs/wispr-ux.md)
- **OBSERVED: the brand mark is the same object as the bar.** The logo is five rounded vertical bars of different heights (tall, short, mid, short, tall) that form a "W". The app icon is the same white bars on a #1A1A1A square.
  - Wordmark: https://cdn.prod.website-files.com/682f84b3838c89f8ff7667db/6a969571376525e3e58ab7c5_Flow_Logo-black.svg
  - App icon: https://cdn.prod.website-files.com/682f84b3838c89f8ff7667db/68d27d1a8a10f417b5644527_flow-wc-v2.png
  - So the indicator, the icon and the logo are one visual idea.
- **INFERRED: material.**
  - The chip looks like a flat near-black (#1A1A1A-ish) capsule with a faint light outline so it reads on dark wallpapers, plus a small soft shadow. No frosted blur.
  - This matches the website's replica (next section) and the "dark chip" in the field capture.
  - No source gives a shadow or blur value for the app.

### 1.3 Measured: the website's re-creation of the bar

Wispr's homepage animates a faithful marketing version of the pill. Its CSS and script (`flow-stack.js`) are public, so these are the only exact numbers available. **OBSERVED** in https://wisprflow.ai (CSS `flowsite-dev.webflow.shared.*.min.css` and https://cdn.jsdelivr.net/gh/aquaNeon/wispr@beb8130cca3dd9d229bad1c7d66b11413b187232/flow-stack.js), read 7 Dec 2026:

**Capsule**

- Background #1A1A1A. Fully round (`border-radius: 52px` / `100vw`).
- 2.29 px light border #EEEBE3 so it separates from any background.
- 6 px padding. Max width 170 px.
- Wave area fixed at **72 px** wide, so the capsule never changes width with loudness.

**Bars**

- **10 bars, each 3 px wide with a 3 px gap.** Height runs from 3 px to 14 px. Colour is warm white #FFFFEB. Fully rounded caps.
- A fixed envelope keeps the middle tallest: `[0.16, 0.42, 0.70, 0.92, 1.00, 0.88, 0.66, 0.46, 0.28, 0.14]`. It is slightly skewed left, which reads as organic rather than mechanical.
- Simulated audio: each bar mixes two sines (random phase, 0.8–2.3 Hz and 2–5 Hz). This is blended 72/28 with a _travelling wave_ across the row.
- Bars never drop below 24% of their ceiling. The row breathes as a wave and never jitters randomly or goes fully flat while "voiced".

**Idle and processing dots**

- 10 dots, 2.25 px, 2 px gap, white at 40% opacity.
- They grow into bars with a 30 ms left-to-right stagger.
- Timing: opacity .22 s ease; transform .38 s and height .45 s on `cubic-bezier(.34,1.56,.64,1)` (an overshoot spring).

**Controls**

- Cancel ✕ on the left and confirm ✓ on the right of the bars.
- Each is an 18 px circle, mid-grey #9D9C98, with a 12 px stroke icon (1.5 px stroke, round caps).

**Entering and leaving**

- Enter: `scaleX(0→1)` .3 s on the same overshoot spring, while opacity takes only .18 s. It never looks like a fade; it _unfolds_ sideways.
- Label characters stagger in 18 ms apart, starting 160 ms after the pill.
- Exit: 240 ms.

**Processing ("Cleaning up...")**

- A dark pill shows the text with a 16 px spinner (grey #71716E, 1.6 s linear spin).
- A 2 px conic-gradient ring travels around the pill edge in a 2.2 s loop.
- When done, the ring turns pale cream, the content scales down and fades in .24 s, and the dots return.

**Reduced motion**

- Ring animation is turned off and the dot transitions go to about 0 ms.

**What it shows about intent (INFERRED)**

- The app's real bar probably follows the same grammar: dots at rest, a bell-shaped row of rounded bars when live, a sideways spring unfold, and a fixed width.
- The colour ring is a marketing flourish. The app is described as monochrome.

### 1.4 Every state

| State                          | What happens                                                                                                                                                                                                                                                | Label and source                                                                                                                                                                                                                                                                             |
| ------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Hidden**                     | "Show Flow Bar at all times" is off, or snoozed for 1 h. The bar still appears during dictation. Clicks pass through at rest.                                                                                                                               | OBSERVED: https://docs.wisprflow.ai/articles/5002934560-why-is-the-wispr-bar-is-not-appearing-or-disappearing                                                                                                                                                                                |
| **Resting / idle**             | Small thin handle or lozenge, about 50×8 pt, bottom centre.                                                                                                                                                                                                 | OBSERVED (3rd-party): https://github.com/elizaOS/eliza/issues/20483                                                                                                                                                                                                                          |
| **Hover (at rest)**            | It grows. A hint suggests click, or hold the shortcut. The language picker pops up if you have several languages. A Transforms wand appears (beta). Right-click menu only works at rest.                                                                    | OBSERVED: https://wisprflow.ai/whats-new/march-2026 and https://docs.wisprflow.ai/articles/1790396454-move-and-dock-the-flow-bar-on-desktop. Hint text via the FAQ search snippet (https://docs.wisprflow.ai/faqs/curious-questions, now 404). Grows on hover: OBSERVED (3rd-party), podfeet |
| **Right-click menu**           | Hide for 1 hour, language, microphone. No menu during dictation, processing, errors, or while hidden.                                                                                                                                                       | OBSERVED: same docs as above, plus the 2024 changelog                                                                                                                                                                                                                                        |
| **Hotkey down (push-to-talk)** | The handle grows into a dark chip within about one frame. The start sound plays _once the mic is actually recording_. Bars move about one frame after the sound.                                                                                            | Sound timing: OBSERVED, https://docs.wisprflow.ai/articles/6391241694-use-flow-hands-free. Growth: OBSERVED (3rd-party), elizaOS                                                                                                                                                             |
| **Listening**                  | About 10–11 white rounded bars driven by live input level. They are flat in silence. No live words are shown; text is pasted once, at the end.                                                                                                              | OBSERVED: https://docs.wisprflow.ai/articles/6409258247-starting-your-first-dictation. Bar count: OBSERVED (3rd-party)                                                                                                                                                                       |
| **Push-to-talk controls**      | None. Plain push-to-talk has no stop or cancel button on the bar.                                                                                                                                                                                           | OBSERVED: https://docs.wisprflow.ai/articles/6409258247-starting-your-first-dictation                                                                                                                                                                                                        |
| **Hands-free / locked**        | Started by the hands-free shortcut (Fn+Space / Ctrl+Win+Space), a double-tap of push-to-talk within 0.5 s, or clicking the resting bar. The bar shows **✕ cancel** and **■ stop**. A "hands-free lock" sound exists.                                        | OBSERVED: https://docs.wisprflow.ai/articles/6391241694-use-flow-hands-free and https://docs.wisprflow.ai/articles/9192039587-using-wispr-flow-discreetly-microphone-guide                                                                                                                   |
| **Too-short tap**              | Release in under 0.5 s → cancels about 0.5 s later. A reminder card says not to tap but to hold the shortcut (max twice a day; stops after 50,000 lifetime words).                                                                                          | OBSERVED: https://docs.wisprflow.ai/articles/2012729330-why-your-dictation-was-cancelled-tap-vs-hold-and-interrupted-starts                                                                                                                                                                  |
| **Processing**                 | Brief and understated. Shortcuts are ignored while it processes. A new press shows "Flow was processing your last transcript" for 6 s with a Cancel action.                                                                                                 | Brief: OBSERVED (3rd-party), elizaOS. Messages: OBSERVED, cancellation article above                                                                                                                                                                                                         |
| **Pasting / success**          | Text appears in the focused field, the bar collapses, and a paste sound plays. No celebration in the bar itself.                                                                                                                                            | Paste sound: OBSERVED, discreet-mic guide. Collapse: OBSERVED (3rd-party), elizaOS                                                                                                                                                                                                           |
| **No text field**              | "Select a textbox first, then dictate". The transcript is copied to the clipboard instead.                                                                                                                                                                  | OBSERVED: cancellation article                                                                                                                                                                                                                                                               |
| **Cancelled**                  | Esc or ✕ → "Transcript cancelled" with Undo for 3 s, or "You can recover your cancelled transcript" with Undo and Open History for 8 s (limited to once a day, three times total). Cancel before the mic opens is silent.                                   | OBSERVED: cancellation article and hands-free article                                                                                                                                                                                                                                        |
| **Interrupted start**          | Another key pressed in the first second → a "Dictation cancelled" card beside the bar for 6 s, silent, no buttons, max once per 60 s.                                                                                                                       | OBSERVED: cancellation article                                                                                                                                                                                                                                                               |
| **Errors**                     | Cards beside the bar include: "Is your internet connected?" (silent, 6 s, audio is saved for retry); "No audio received"; "We couldn't hear you"; "Paste failed" (clipboard kept); "Microphone disconnected"; "Your laptop lid is closed".                  | OBSERVED: cancellation article, first-dictation article, discreet-mic guide                                                                                                                                                                                                                  |
| **No mic / muted**             | "Is your microphone muted?" with Select microphone and Troubleshoot. It shows only while no sound arrives and clears itself when sound returns. Since Oct 2026 Flow warns right away when the mic hears nothing. Permission denied → opens System Settings. | OBSERVED: cancellation article and https://wisprflow.ai/whats-new                                                                                                                                                                                                                            |
| **Session limit**              | At 19 min: a "<1 minute left" warning with a sound. At 20 min: it stops _and transcribes_ (no audio lost).                                                                                                                                                  | OBSERVED: hands-free article                                                                                                                                                                                                                                                                 |

### 1.5 Click and hover behaviour (OBSERVED)

- Click the resting bar → hands-free dictation starts. Click again within 0.5 s → cancel. Click during a held dictation → stop.
- Before setup finishes, only cancel and confirm respond to clicks. Language picker and dragging are disabled.
- Source: https://docs.wisprflow.ai/articles/2012729330-why-your-dictation-was-cancelled-tap-vs-hold-and-interrupted-starts and https://docs.wisprflow.ai/articles/1790396454-move-and-dock-the-flow-bar-on-desktop

### 1.6 Enter, exit and morph motion

- **OBSERVED (3rd-party):** press → the chip grows from the handle within about one frame; release → it collapses back. Not a fade-in from nothing. (elizaOS field capture)
- **OBSERVED:** the job post for a senior visual designer describes animating how the pill opens into the loading state and then into a chat box. So the bar is one shape-shifting container, not separate windows. https://builtin.com/job/senior-visual-designer/9656693
- **OBSERVED:** notifications were redesigned (Mar 2026) with smoother animations, and action buttons now flip to a checkmark after a click. https://wisprflow.ai/whats-new/march-2026
- **INFERRED: values for our build,** taken from the site replica and the field capture:
  - Grow: 180–250 ms on a gentle overshoot spring, roughly `cubic-bezier(.34,1.56,.64,1)` or a spring with damping about 0.7.
  - Opacity should finish in under 120 ms so the growth carries the motion.
  - Collapse: about 200–240 ms ease-out with no overshoot.
  - Bars should start moving within one frame of the start sound.

---

## 2. Sound and haptics

- **OBSERVED: desktop sound set.** Setting: Settings → System → Sound → "Dictation and notification sounds", on by default. It covers start, stop, paste, hands-free lock, achievement, success, error and alert sounds.
  - Turning the setting on plays the start sound straight away as a preview.
  - Source: https://docs.wisprflow.ai/articles/9192039587-using-wispr-flow-discreetly-microphone-guide
- **OBSERVED: the start sound is truthful.** It plays _once your microphone is recording_, so it means "the mic is live", not "key pressed". https://docs.wisprflow.ai/articles/6391241694-use-flow-hands-free
- **OBSERVED: no orphan stop sound.**
  - A dictation cancelled before the mic opens plays no sound.
  - The stop sound only plays if the start sound played (Mac).
  - On iOS the stop sound does not delay the text, and cancelling is silent.
  - Sources: search summary of Wispr help docs; https://docs.wisprflow.ai/articles/9192039587-using-wispr-flow-discreetly-microphone-guide
- **OBSERVED: Flow ignores its own sounds** when deciding whether to auto-mute music (macOS 14.2+).
  - Auto-mute is off by default on Mac and on by default on Windows. An experimental option pauses media instead.
  - Source: https://docs.wisprflow.ai/articles/7231650589-auto-mute-music-while-dictating-on-macos-how-audio-detection-works
- **OBSERVED: platform notes.**
  - iOS keyboard start and stop sounds arrived in Nov 2026 and follow the "Interaction sounds" setting. Device haptics stay on.
  - Android dictation sounds cannot be turned off. Android vibrates for the session-limit warning.
  - Sources: https://wisprflow.ai/whats-new and https://docs.wisprflow.ai/articles/6409258247-starting-your-first-dictation
- **OBSERVED:** a "sonic brand exploration" was under way at the 2025 rebrand. https://wisprflow.ai/rebrand
- **INFERRED: the character of the sounds.** No source describes timbre. Docs and third parties call the start cue a "ping". From that and the calm brand, expect a short, soft, pitched ping (under 150 ms) with a lower or softer stop tick. Verify by ear before copying the _idea_ (not the sound).

---

## 3. Onboarding

### 3.1 Desktop steps, in order (OBSERVED unless marked)

Sources:

- Setup guide: https://docs.wisprflow.ai/articles/3152211871-setup-guide
- Product-aware onboarding: https://docs.wisprflow.ai/articles/5926242953-product-aware-onboarding-choosing-dictation-notetaker-or-both-macos
- Mic test: https://docs.wisprflow.ai/articles/7711491495-microphone-not-working-during-flow-setup

Steps: 0. **Install.** Mac: drag to Applications. Windows: run the installer. A menu-bar or tray icon appears.

1. **Login screen.** Since Aug 2026 it plays "full-motion slides" of Flow's features (https://wisprflow.ai/whats-new).
   - The button is "Sign in via browser" (Google, Apple, Microsoft, SSO, email).
   - The browser page shows "Open Wispr Flow", plus "Copy sign-in link" for another browser.
2. **Welcome.** How you heard about Flow.
3. **"How can Flow help you?"** Dictation, Notetaker, or both. Continue, or press Enter.
4. **About you.** Typing questions such as where you type most. Meeting questions only on the Notetaker path.
5. **Privacy.** Two clear choices: "Improve the model for everyone" or "Don't use my data for training".
6. **Permissions.**
   - Mac: cards with an **Allow** button each, for Accessibility and Microphone. Meeting audio is added only for Notetaker. The page shows even when access is already granted, so you see the green state.
   - Windows: "Open settings" button. The page is skipped if the mic is already allowed.
   - **Continue** appears when everything is granted.
7. **"Test your microphone."**
   - Starts by itself and picks the built-in mic.
   - The meter is a row of **purple bars**. Speak, then answer **Yes** if they move. "Change microphone" opens the picker.
   - It warns against AirPods and Bluetooth.
   - The error screens can't be dismissed. Flow rechecks every 2 s and closes the screen once the mic works.
8. **Shortcut test.**
   - It shows the default shortcut. You press it with all keys together.
   - "Edit shortcut" / "No" opens the Shortcuts dialog with two rows: Push to talk (records while held) and Hands-free mode (starts and stops).
   - Defaults: Mac fn / fn+Space. Mac without fn: Ctrl+Opt. Windows: Ctrl+Win / Ctrl+Win+Space.
9. **Languages.** Multi-select. You can mix languages in one sentence. This step may come before the shortcut test.
10. **Practice: the "try it" moment.**
    - Hold the shortcut, speak, release, inside **simulated apps** such as Gmail and Notion.
    - Each demo has Skip. The Gmail exercise has "Try again", which clears the field.
    - A before/after "transform" demo shows the cleanup. (Sandbox detail: OBSERVED (3rd-party), https://cdn.jsdelivr.net/npm/@agent-native/core@0.124.6/corpus/templates/clips/desktop/design-refs/wispr-ux.md)
11. **Time-savings screen.** Then the **Flow Hub opens**. That is the end; there is no closing screen.
12. **Style personalization** (may run during onboarding or from the Hub):
    - "Make Flow sound like you".
    - Per category (Personal messages, Work messages, Email, Other), pick one of three or four preview cards. Each card shows the _same_ message written Formal / Casual / very casual / Excited!
    - Next after each, then "You're all set!" → Done.
    - Source: https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles. Card visuals: `frame-notes-wispr-app.md`.

### 3.2 Length, tone, transitions

- **OBSERVED (3rd-party), length:** Lazyweb lists a 21-step onboarding flow and 27–42 captured screens, depending on version. https://www.lazyweb.com/flow/wisper-flow/onboarding
  - So the flow is long, but every step is one question or one action.
- **OBSERVED (3rd-party), progress UI:** short progress dashes at the top, Back / Next at the bottom right. (`frame-notes-wispr-app.md`, from a YouTube review)
- **OBSERVED (3rd-party), complaints:** Product Hunt reviewers mention a few hoops to jump through, and permissions taking longer than expected. Others say it then faded into the background. https://www.producthunt.com/products/wisprflow/reviews
- **OBSERVED, origin:** in the early days the founder onboarded about 500 users one by one on Google Meet. Today's flow looks like that call turned into product steps: ask, test the mic, test the key, practise, celebrate. https://www.frontlines.io/podcasts/tanay-kothari/
- **OBSERVED, iOS** (for contrast): about 19 screens, with value first.
  - Order: "220 wpm" stat → languages → dictionary → sign up → keyboard Full Access with a video overlay → "Try Flow" guided dictation (waveform with ✕ / ✓) → privacy cards → trial unlocked → Home.
  - Source: https://screensdesign.com/apps/wispr-flow-ai-voice-keyboard/
- **INFERRED, transitions:** no source gives timings for the step transitions. The rebrand describes slow fades and subtle microinteractions as the pacing tool, so expect short crossfades and slides, not big moves. https://wisprflow.ai/rebrand
- **Copy tone, OBSERVED:**
  - Plain, second person, verbs first. Examples: "Test your microphone", "Make Flow sound like you", "You're all set!", "Yes, delete it".
  - No jargon. A style is shown as a sample message, not as a setting.

---

## 4. Main window ("Hub") and settings

- **Layout, OBSERVED:**
  - Left sidebar. Settings and Help sit bottom-left (since Home 2.0).
  - The window can be resized and made full-screen.
  - History moved onto Home, and stats sit in a collapsible widget at the top.
  - Sources: https://roadmap.wisprflow.ai/changelog/sparkles-introducing-flow-home-20-sparkles and https://docs.wisprflow.ai/articles/5096240724-navigating-the-wispr-flow-app-desktop-ios-and-android
- **Sidebar items, OBSERVED (3rd-party):** Home, Insights, Dictionary, Snippets, Style, Notes, with Settings and a small Flow Pro card at the bottom. (`frame-notes-wispr-app.md`)
  - Each item is confirmed separately in the official docs: Dictionary, Snippets and Style "in the left sidebar"; Insights rolled out Apr 2026.
- **Home, OBSERVED:**
  - Search box and transcript history grouped by date.
  - Hover a row to copy, flag or play its audio (audio kept 14 days, since Aug 2026).
  - Word count, your shortcut, and a weekly-words card linking to billing.
  - Source: https://docs.wisprflow.ai/articles/5096240724-navigating-the-wispr-flow-app-desktop-ios-and-android
- **Insights, OBSERVED (3rd-party):**
  - Tabs: Your Usage / Your Voice / Leaderboard.
  - A WPM semicircle gauge with a percentile (for example "top 1%").
  - A per-app usage list with real app icons.
  - A green GitHub-style **streak heatmap**.
  - "Your Voice": an AI-written portrait of how you speak, with your phrases in serif italics and a small hand-drawn character.
  - Sources: `frame-notes-wispr-app.md`, https://www.thetoolnerd.com/p/wispr-flow-review-one-year, https://docs.wisprflow.ai/articles/4035125515-voice-profile-your-personalized-dictation-insights
- **Dictionary, OBSERVED:**
  - Entries show as `misspelling → correct spelling`.
  - Add new → "Add word". Import CSV with a preview and "Import N items".
  - Hover a row for the pencil; trash asks "Yes, delete it".
  - Cmd-click several rows for bulk delete.
  - Source: https://docs.wisprflow.ai/articles/4052411709-teach-flow-your-words-with-the-dictionary
  - Header copy "Flow spells the way you do" with a photo banner: OBSERVED (3rd-party), `frame-notes-wispr-app.md`.
- **Snippets, OBSERVED:** Fields are "Snippet" (the trigger) and "Expansion". "Add new", "Share with team" toggle. https://docs.wisprflow.ai/articles/5784437944-create-and-use-snippets
- **Style, OBSERVED:** category tabs with style cards. Choices **save immediately**, with no Save button. https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles
- **Settings sections, OBSERVED:**
  - General: Shortcuts, Microphone, My languages.
  - System: launch at login, Flow Bar visibility, notifications, Show app in dock (Mac), Sound.
  - Account.
  - Plans and Billing.
  - Data & Privacy: storage, export, training opt-out, context awareness.
  - Source: https://docs.wisprflow.ai/articles/5096240724-navigating-the-wispr-flow-app-desktop-ios-and-android
- **Notifications, OBSERVED:** per-category settings, with "Suggestions" on by default. Reminders have frequency caps (see 1.4). https://docs.wisprflow.ai/articles/2250194357-customize-notification-preferences-by-category
- **Typography and colour in the app:**
  - OBSERVED (3rd-party): warm off-white page, large serif display headings in an EB Garamond style, sans body. (`frame-notes-wispr-app.md`)
  - INFERRED: the app uses the brand's Figtree + serif pair (section 6). No source names the app fonts.
  - OBSERVED: Light is the default theme. Dark and System were added 19 Oct 2026. https://wisprflow.ai/whats-new
  - OBSERVED: the team "systematized" product visuals onto a cleaner, more neutral base and wants to move off generic library icons. https://builtin.com/job/senior-visual-designer/9656693
- **Density, INFERRED:** airy. One main column, generous padding, list rows with actions revealed on hover rather than always visible. This matches the "hover to copy / flag / play / edit" behaviour in the docs.
- **Localisation, OBSERVED:** the Hub is in English, German, Spanish, Italian and Portuguese (Jun 2026). https://wisprflow.ai/whats-new

---

## 5. Menu bar / tray

- **OBSERVED:** Flow lives in the menu bar (Mac) and the system tray (Windows). Tooltip: "Wispr Flow".
  - Menu items: "Open Wispr Flow", "Help center", "Talk to support", "Quit Wispr Flow".
  - The menus have **no** show, hide or move controls for the Flow Bar. Those live only on the bar and in Settings.
  - Source: https://docs.wisprflow.ai/articles/5002934560-why-is-the-wispr-bar-is-not-appearing-or-disappearing
- **OBSERVED:** the Mac setting "Show app in dock" exists, and a third-party guide says Flow is menu-bar-only by default. https://docs.wisprflow.ai/articles/5096240724-navigating-the-wispr-flow-app-desktop-ios-and-android and https://github.com/vkorost/wispr-flow-field-guide/blob/main/book/chapters/04-macos.md
- **OBSERVED, with Notetaker:** the menu-bar title can show the next meeting ("Standup • in 10 min", about 30 characters max, truncated with "…" but the countdown is kept).
  - The menu groups Now / Today / Tomorrow (max 3 meetings) with a "Join meeting" row on top.
  - Source: https://docs.wisprflow.ai/articles/4995380154-see-your-next-meeting-and-free-time-in-the-macos-menu-bar
- **OBSERVED, Windows:** starts quietly at login instead of opening the Hub (Aug 2026). https://wisprflow.ai/whats-new

---

## 6. Brand

- **Rebrand, OBSERVED.** "Voice in Motion", 15 Sep 2025, written by Daniel McCallum. https://wisprflow.ai/rebrand
  - Team: Kim (design lead), Olivia (illustration), Hunter (web design), Dee (build). No agency.
  - Aims: human over technical; purposefully editorial; between machine and muse; "brand through rhythm, not noise".
  - It rejects the clinical blues common in AI startups. References are quiet luxury, lifestyle magazines and street posters.
  - Imagery shows real lived-in settings, not UI grids. Illustrations are fluid, organic people caught mid-gesture.
- **Logo, OBSERVED.** Five rounded vertical bars forming a "W" (also a waveform), plus a heavy geometric-sans "Flow" wordmark in #1A1A1A. App icon: white bars on #1A1A1A. Files linked in 1.2.
- **Type, OBSERVED** (site CSS):
  - **Figtree** (Medium/SemiBold) for body.
  - **EB Garamond** Regular and _Italic_ for display. Italic is used for the emphasised half of a headline: "Don't type, _just speak._" "4x faster _than typing_".
  - Headline tracking −0.03em. H1 3.5–7.5rem.
- **Colour tokens, OBSERVED** (site CSS `--base-color--*`):

  | Token    | Hex                                            | Use                                       |
  | -------- | ---------------------------------------------- | ----------------------------------------- |
  | Lumen    | #FFFFEB                                        | warm cream page background                |
  | Vast     | #1A1A1A                                        | text and dark surfaces (never pure black) |
  | Dawn     | #F0D7FF                                        | lavender button fill and links            |
  | Fathom   | #034F46                                        | deep green band                           |
  | Flare    | #FF6C4C                                        | warm accent                               |
  | Glow     | #FFA946                                        | warm accent                               |
  | Signal   | #FFBCF2                                        | warm accent                               |
  | Pulse    | #7F1C34                                        | maroon, error text                        |
  | Focus    | #2D62FF                                        | focus ring                                |
  | Neutrals | #111 / #222 / #444 / #666 / #AAA / #CCC / #EEE | greys                                     |
  - Status fills are pastel (success #CEF5CA, warning #FCF8D8, error #F8E4E4) with dark text in the same hue.
  - Note: https://ai2.design/inspiration/wisprflow claims a dark site with #FFFF00 yellow. That colour does not appear in today's CSS, so it was probably an older capture. Treat it as wrong for the current brand.

- **Shape, OBSERVED:**
  - Buttons: 8 px radius, 2 px #1A1A1A border, lavender fill, 1rem × 1.5rem padding, weight 600.
  - Cards: 16 px radius. Big sections: 2.5–5 rem radii.
  - A script animates the section corner radius with scroll position (up to 80 px).
  - Shadows are rare. A few hard offset shadows such as `2px 2px 0 #1A1A1A` give a print or sticker feel.
- **Website motion, OBSERVED** (inline scripts on https://wisprflow.ai):
  - Built on GSAP 3.15 (ScrollTrigger, SplitText, DrawSVG, MotionPath) plus Lottie headers.
  - Buttons and nav links: on hover the **letters ripple like a sound wave**. Each character moves ±20% and ±5° over 1 s, with a 0.06 s stagger. Mouse-out settles in 0.2 s.
  - Mobile nav hides on scroll down (0.5 s `power2.inOut`).
  - The headline underline draws itself as you scroll.
  - 100 dots flow along a curve in the closing CTA (20 s loop).
  - CSS transitions are short: .2 s background, .2–.35 s transform and opacity.
  - Reduced motion is handled.
- **Copy tone, OBSERVED:**
  - Short, confident, benefit-first: "Don't type, just speak." "Your voice stays yours." "Speak at the speed you think".
  - Proof is in numbers: 4x, 220 vs 45 wpm, SOC 2 / HIPAA / ISO 27001.
  - In-app strings are calm, practical, second person.
  - Source: https://wisprflow.ai
- **INFERRED, the split that makes it premium:** the _brand_ is warm, editorial and colourful; the _product chrome_ (the bar) is monochrome and almost invisible. The colour stays in marketing and personality moments (Insights, Your Voice). The tool itself stays quiet.

---

## 7. Psychology: why it feels fast, effortless, trustworthy and premium

### Fast

- **OBSERVED:** latency was the founding non-negotiable; no off-the-shelf model met the bar, so Wispr built its own. https://www.frontlines.io/podcasts/tanay-kothari/
  - Founder claim: about 0.5 s on average between Flow inserting text and the user pressing Send. Users trust the output enough not to reread it. https://pmfevals.substack.com/p/mindshare-data-tech
- **OBSERVED:** the team prioritised responsiveness over visible feedback. https://wisprflow.ai/post/designing-a-natural-and-useful-voice-interface
- **INFERRED:**
  - The bar's instant growth (about one frame), plus a sound tied to "mic is live", removes the "did it hear me?" gap.
  - Pasting the text once means you never watch it struggle.
  - Showing no words while you talk keeps your eyes on your thoughts, not the transcript.

### Effortless

- **OBSERVED:** one key, hold to talk. It works in every app without plugins.
- **OBSERVED:** the design goal is to disappear into muscle memory, not to make you learn a new app. https://wisprflow.ai/post/designing-a-natural-and-useful-voice-interface
- **OBSERVED:** the docs push one built-in mic and warn against Bluetooth. Lower setup choice means fewer failures.
- **OBSERVED:** settings apply instantly with no Save buttons (Style, Android bubble size).

### Trustworthy

- **OBSERVED: honest signals.**
  - The start sound only plays when recording really starts.
  - There is no stop sound without a start sound.
  - The mic-muted card only shows while there's no sound, and clears itself when sound returns.
- **OBSERVED: nothing is lost.**
  - Audio is saved for retry when the network fails.
  - Cancels can be undone. History keeps audio for 14 days.
  - At the 20-minute limit Flow transcribes instead of dropping the audio.
  - With no text field, the transcript goes to the clipboard.
  - Paste failures keep your clipboard.
- **OBSERVED: polite nagging.**
  - The "don't tap" reminder shows at most twice a day and stops after 50k lifetime words.
  - Cancel cards show at most once a minute.
  - Suggestions can be turned off.
- **OBSERVED:** the privacy choice is asked in onboarding in plain words, and certifications are on the homepage.
- **OBSERVED, against trust:** reviewers raised the screenshot and context features, broad access, and wanted clearer data language. https://www.producthunt.com/products/wisprflow/reviews and https://zapier.com/blog/wispr-flow.md

### Premium

- **OBSERVED:** a craft-first design culture: "every state you can think of", dev-ready motion, Lottie handoff. https://builtin.com/job/senior-visual-designer/9656693
- **OBSERVED:** one visual idea runs across logo, icon, Flow Bar and website pill: rounded bars.
- **OBSERVED (3rd-party):** a YouTube reviewer said it has by far the best UI (https://tldv.io/blog/wisprflow/). A Product Hunt reviewer called the macOS app perfection (Product Hunt reviews above).

### What reviewers complain about (UI and feel)

- **The bar blocked controls** at the fixed bottom position. This was fixed with docking, after 700+ responses. Some users just turned it off. (Digital Trends; PillFloat)
- **Onboarding** permission hoops (Product Hunt).
- **Resource use and freezes**: Electron, around 800 MB RAM; reports of Windows freezing target apps. (Product Hunt; https://www.getvoibe.com/resources/wispr-flow-review/)
- **Occasional lag** before text appears, more noticeable since heavier cleanup features. (https://tldv.io/blog/wisprflow/, https://www.thetoolnerd.com/p/wispr-flow-review-one-year)
- **Cleanup too aggressive** ("takes things a little too literally"; changes words). (G2: https://www.g2.com/products/wispr-ai/reviews; Digital Trends)

---

## 8. Open questions (check on a real install before copying any idea)

- Exact pixel size of the resting handle and of the listening chip; real bar count (the site shows 10, the field capture about 11).
- Whether the app's chip has blur, shadow or an outline; the exact colour of its bars.
- Real enter and exit timings and easing of the app bar (only the website's are measured).
- Timbre and length of the start, stop and paste sounds.
- Whether there is a distinct visual processing state in the app (the field capture says brief and understated).

---

## Key takeaways for our design

1. **One shape, many states.** Build the indicator as a single capsule that _grows_ from a tiny resting handle (about 48×6–8 pt) into the listening chip and _morphs_ into processing and error cards. Change size and content, not colour.
2. **Monochrome chrome.** Near-black capsule (about #1A1A1A, not pure black), warm-white bars, a 1–2 px light outline for dark wallpapers. Keep colour for our brand moments, not the tool.
3. **Bars that breathe, never jitter.** About 9–11 rounded bars, 3 px wide with 3 px gaps, 3–14 pt tall. Use a bell envelope so the centre leads, smoothed real input level plus a gentle travelling wave, and a floor (about 20–25%) while voice is present. Flat dots in true silence is the "mic is dead" signal.
4. **Fixed width while listening.** Don't let the capsule resize with loudness or text. Only the bars move.
5. **Motion budget.** Grow about 200 ms on a light overshoot spring, opacity done in under 120 ms (it should unfold, not fade). Collapse about 200–240 ms ease-out. Stagger dot→bar about 30 ms. Respect Reduce Motion (opacity only).
6. **Sound means truth.** Play the start sound only when the mic stream is live, and the stop sound only if the start played. Cancel before the mic opens is silent. One toggle for all sounds, default on, and turning it on previews the sound. Write our own soft, short cues.
7. **No live transcript in the bar.** Show level only, paste once. The paste is the success state. No toast for success.
8. **Hands-free gets controls, push-to-talk doesn't.** Show ✕ and ■ (or ✓) only in locked mode. Push-to-talk stays a pure meter. Support double-tap to lock with a 0.5 s window and Esc to cancel.
9. **Hover reveals, rest stays tiny.** On hover, grow slightly and show a one-line hint ("Click or hold Fn to talk"). Right-click gives Hide for 1 hour / language / microphone, only at rest. When hidden, clicks pass through.
10. **Make it movable from day one.** Dock to bottom, left or right; avoid the Dock and menu bar; remember the edge; follow the cursor's display. Their biggest UI complaint was a bar covering Send buttons.
11. **Nothing is ever lost.** Keep audio for retry. Undo on cancel (3–8 s). Clipboard fallback when there's no text field. At a time limit, transcribe rather than discard. Self-clearing "mic muted?" cards.
12. **Polite notices.** Small cards beside the bar, auto-dismiss in about 6 s, rate-limited (once a minute, twice a day), and coaching that stops once the user is fluent.
13. **Onboarding as a guided first session.** One question per screen: sign-in → privacy choice in plain words → permission cards with Allow and live granted state → mic test with a live meter and "Yes, it moves" → press-your-hotkey test → languages → practise in a fake app with Try again / Skip → land in the Hub. No Save buttons; apply choices instantly.
14. **Show outcomes, not settings.** Present styles as the same message rendered several ways. Present the dictionary as "wrong → right". Hide row actions until hover.
15. **Warm brand, quiet tool, one motif.** Pick one simple mark that _is_ our indicator (as their bars are their "W"). Pair a calm sans for UI with a characterful display face for headings. Stay out of clinical AI-blue. Keep the Hub light, airy and menu-bar-first.

---

## Sources

**Wispr official**

- https://wisprflow.ai
- https://wisprflow.ai/rebrand
- https://wisprflow.ai/whats-new
- https://wisprflow.ai/whats-new/march-2026
- https://wisprflow.ai/post/designing-a-natural-and-useful-voice-interface
- https://roadmap.wisprflow.ai/changelog/pointup2-new-flow-bar-flow-pro
- https://roadmap.wisprflow.ai/changelog/sparkles-introducing-flow-home-20-sparkles
- https://docs.wisprflow.ai/llms.txt
- https://docs.wisprflow.ai/articles/1790396454-move-and-dock-the-flow-bar-on-desktop
- https://docs.wisprflow.ai/articles/5002934560-why-is-the-wispr-bar-is-not-appearing-or-disappearing
- https://docs.wisprflow.ai/articles/6391241694-use-flow-hands-free
- https://docs.wisprflow.ai/articles/2012729330-why-your-dictation-was-cancelled-tap-vs-hold-and-interrupted-starts
- https://docs.wisprflow.ai/articles/6409258247-starting-your-first-dictation
- https://docs.wisprflow.ai/articles/3152211871-setup-guide
- https://docs.wisprflow.ai/articles/5926242953-product-aware-onboarding-choosing-dictation-notetaker-or-both-macos
- https://docs.wisprflow.ai/articles/7711491495-microphone-not-working-during-flow-setup
- https://docs.wisprflow.ai/articles/9192039587-using-wispr-flow-discreetly-microphone-guide
- https://docs.wisprflow.ai/articles/7231650589-auto-mute-music-while-dictating-on-macos-how-audio-detection-works
- https://docs.wisprflow.ai/articles/5096240724-navigating-the-wispr-flow-app-desktop-ios-and-android
- https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles
- https://docs.wisprflow.ai/articles/4052411709-teach-flow-your-words-with-the-dictionary
- https://docs.wisprflow.ai/articles/5784437944-create-and-use-snippets
- https://docs.wisprflow.ai/articles/4035125515-voice-profile-your-personalized-dictation-insights
- https://docs.wisprflow.ai/articles/2250194357-customize-notification-preferences-by-category
- https://docs.wisprflow.ai/articles/4995380154-see-your-next-meeting-and-free-time-in-the-macos-menu-bar
- https://docs.wisprflow.ai/articles/2807859589-customize-flow-bubble-size-and-shrink-behavior-on-android
- Site assets: https://cdn.jsdelivr.net/gh/aquaNeon/wispr@beb8130cca3dd9d229bad1c7d66b11413b187232/flow-stack.js, https://cdn.prod.website-files.com/682f84b3838c89f8ff7667db/css/flowsite-dev.webflow.shared.7a97cc350.min.css, https://cdn.prod.website-files.com/682f84b3838c89f8ff7667db/6a969571376525e3e58ab7c5_Flow_Logo-black.svg
- Job posts: https://builtin.com/job/senior-visual-designer/9656693, https://jobs.menlovc.com/companies/wispr-flow-2-6fe53922-de8d-4957-b9c1-5947be3ff563/jobs/55872781-design-engineer

**Third-party**

- https://github.com/elizaOS/eliza/issues/20483 (field capture of the bar)
- https://cdn.jsdelivr.net/npm/@agent-native/core@0.124.6/corpus/templates/clips/desktop/design-refs/wispr-ux.md
- https://github.com/vkorost/wispr-flow-field-guide/blob/main/book/chapters/04-macos.md
- https://www.digitaltrends.com/computing/wispr-flow-asked-its-haters-what-was-wrong-and-more-than-700-people-answered/
- https://www.podfeet.com/blog/?p=35585
- https://zapier.com/blog/wispr-flow.md
- https://tldv.io/blog/wisprflow/
- https://zackproser.com/blog/wisprflow-review
- https://www.thetoolnerd.com/p/wispr-flow-review-one-year
- https://www.producthunt.com/products/wisprflow/reviews
- https://www.producthunt.com/products/pillfloat/reviews
- https://www.g2.com/products/wispr-ai/reviews
- https://www.getvoibe.com/resources/wispr-flow-review/
- https://screensdesign.com/apps/wispr-flow-ai-voice-keyboard/
- https://www.lazyweb.com/flow/wisper-flow/onboarding
- https://ai2.design/inspiration/wisprflow (palette claim contradicted by live CSS)
- https://desktopinsights.com/apps/wispr-flow
- https://www.frontlines.io/podcasts/tanay-kothari/
- https://pmfevals.substack.com/p/mindshare-data-tech
- Our own frame notes: `docs/study/frame-notes-wispr-app.md`, `docs/study/frame-notes-wispr-site.md`
