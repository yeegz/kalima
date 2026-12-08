# Spokenly and peers: how the best Mac dictation apps feel

Research date: 7 Dec 2026. Method: WebSearch and WebFetch only, over official sites, docs, changelogs, App Store pages, Product Hunt, reviews and blog posts. No app was installed, downloaded or signed into. VoiceInk's GPL source on GitHub was read to describe behaviour and measure constants. No code was copied.

**How to read the tags**

- **OBSERVED** means a source states it. The URL is given inline or in the source list (S-numbers).
- **INFERRED** means my reading of the evidence. Treat it as a hypothesis to check against the running app.
- **PROJECT NOTE** means an earlier frame-by-frame study in this repo. These are first-hand observations of official videos: `docs/study/frame-notes-spokenly-video.md`, `frame-notes-wispr-app.md`, `frame-notes-wispr-site.md` and `raycast-and-mac-craft.md`. This file does not repeat them. It builds on them.

**Coverage, honestly**

- **Deep:** Spokenly (docs, release notes, an earlier frame study of its demo video), Superwhisper (docs, changelog), VoiceInk (source code, so real numbers).
- **Medium:** Monologue (docs, changelog, Every's design essay), Aqua Voice (docs, changelog).
- **Thin:** Willow, MacWhisper, Apple Dictation. Little public material describes their indicators.
- **Not covered by text sources:** exact pixel sizes and easing for the closed-source apps. Verifying those means installing the apps and recording the screen, which this pass did not do.

---

## 1. Spokenly (spokenly.app), the primary reference

Spokenly is made by a solo developer, Vadim Akhmerov. It runs on Mac, Windows, Linux, iPhone and Android. Local models are free and unlimited. Local+ costs $39 once, Pro is a subscription, and you can also bring your own API keys. (OBSERVED, S1, S7)

### 1.1 Recording indicator

There are three styles, chosen in **Settings > Recording Display**. (OBSERVED, S2)

| Style       | Where                                                          | What it shows                                                                                                   | Interaction                                              | Plan         |
| ----------- | -------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------- | ------------ |
| **Panel**   | "A card at the bottom of the screen"                           | Waveform plus live text                                                                                         | On Mac, hover the mode to pick another one               | Free         |
| **Notch**   | Mac only, "a strip at the top of the screen, around the notch" | Waveform on the right. Text on one line under the notch. Mode name on the left when you have more than one mode | Not documented                                           | Local+ / Pro |
| **Capsule** | "A small capsule at the bottom of the screen"                  | "The text replaces the waveform while you speak"                                                                | Hover the capsule to finish or cancel, or to pick a mode | Local+ / Pro |

**Rules and exceptions (OBSERVED, S2)**

- Meeting notices always appear in Panel.
- Voice answers for AI agents (MCP) also always appear in Panel.
- Live text shows only with live-transcription models. With other models, the text lands in your app after you stop.
- On Mac, the switch **"Show live transcript preview"** hides live text. It appears only when the model or mode streams.

**Frame study of the official demo video (PROJECT NOTE, `frame-notes-spokenly-video.md`, from youtube.com/watch?v=TMw81sYg6sg)**

This shows an older Panel build. It is the only frame-level evidence we have.

- **Card:** light frosted material, about 300×56pt, about 12–14px radius, bottom centre.
- **Header row:** the target app's icon and name on the left, so you see where the words will go before you speak. The Spokenly mark sits on the right.
- **Level row:** a scrolling history of about 40 marks. They are dots in silence and short rounded bars when you speak. New samples enter from the right.
- **Enter:** about 100ms, rising about 8px with a small spring overshoot. There is no fade from nothing.
- **Listening colour:** a thin warm-red rim fades in about 100ms after the card lands.
- **Live text:** grey while tentative and black once committed. The card grows taller line by line.
- **Exit:** the card is gone within one frame of key release, and the paste happens at the same moment. Plain dictation has no "processing" or "done" state.
- **AI prompt step:**
  - The live text dims to about 40%.
  - A small spinner and "Transcribing…" appear.
  - The rim turns from red to blue.
  - A chevron above the card opens a prompt list with numbered shortcuts ("⌘0 Main Prompt", "⌘1 Write as email"). The chosen prompt sits as a chip above the card.

**Release-note evidence of how the indicator has been tuned (OBSERVED, S3)**

- **2.17.9:** "Escape key now properly dismisses the recording overlay"
- **2.18.2:** "Recording popup stays above all windows on every space"
- **2.18.6:** "Faster recording start and finish with improved animations"
- **2.30.4:** "The recording overlay now appears in screen shares"
- **2.30.8:**
  - "New Capsule recording display: a compact pill with live text"
  - "Panel and Notch recording displays now use far less CPU"
- **2.33.1:** "Recording indicator appears once the microphone is live." It no longer appears before audio is actually captured, so the indicator never lies.
- **2.34.5:** "Overlay panel text now stays readable on bright pages." INFERRED: the Panel uses a translucent material that needed a contrast fix over white content.
- **2.26.0 / 2.27.5 / 2.27.13:** a floating **insertion fallback panel** appears when no text field is focused. It can be hidden, and it also appears when a dictation ends in another app.
- **2.35.1:** "Smoother audio waveform" when dictating from iPhone or Apple Watch.

**What this tells us (INFERRED)**

- Spokenly treats the indicator as a set of styles over one state model, not one fixed design.
- Panel is the rich, text-forward default. Capsule is the calm minimum. Notch is the hardware-native option.
- The maker has spent many releases on details users never name: CPU cost, screen-share visibility, contrast, and appearing only when the mic is live.

### 1.2 Sounds

- Mac sound settings are not documented in the public docs (S4). The demo video frame study did not record audio.
- On iPhone, **Sound Effects** under Settings > Sound & Microphone controls the dictation start and stop sounds. It is on by default. (OBSERVED, S4)
- Treat Mac sounds as unknown until checked hands-on.

### 1.3 Onboarding

- **2.26.0:** "Improved Getting Started flow." (OBSERVED, S3) The flow itself is not documented.
- A third-party walkthrough of Local Only setup (OBSERVED, S8; written by a competitor):
  - Grant microphone and Accessibility on first launch.
  - Local models download on first use.
  - The default hotkey is a tap-and-hold modifier.
  - About 5 minutes in total, with no account or API key.
- **Default interaction is hold-to-talk:** "Press and hold your shortcut," then release to insert. (OBSERVED, S4)
- The Mac App Store build can't auto-paste, because it has no Accessibility access. The user presses ⌘V. (OBSERVED, S4)
- **Shortcut setup:** **Settings > Shortcuts > Recording Shortcut > "Record shortcut…"**, press the key, then **Save**. (OBSERVED, S4)
- **Other triggers:** MacBook Taps (2, 3 or 4 taps), trackpad and mouse triggers, and shortcuts made of modifier keys alone with left and right variants. (OBSERVED, S3, S4)
- **Other shortcuts:**
  - Cancel is Esc and can be rebound (2.28.3).
  - "Paste Last Transcription" (2.34.3).
  - Modes can have several activation shortcuts (2.31.3).
- A reviewer says setup "doesn't have to be overwhelming": you can start on defaults and add keys later. (OBSERVED, S10)

### 1.4 Main window and settings

- **Sidebar:** Home, Settings, Transcribe File, History, Modes, Contact Us, AI Models. (OBSERVED, S4)
- **Home:** dictation stats and share cards (2.30.0). (OBSERVED, S3)
- **Settings:** "now grouped into clear sections" (2.31.2), then "Cleaner settings dialogs" (2.35.12). The interface was refreshed for macOS 27 (2.29.5). (OBSERVED, S3)
- **History** is unusually rich:
  - Every stage of the processing pipeline is shown, with diffs (2.23.0).
  - It shows where each dictation was pasted, and you can search by app (2.25.0).
  - It shows the AI model used and its speed (2.28.5).
  - It has a sortable table (2.36.0).
  - Failed dictations keep their audio and offer "Retry Transcription". (OBSERVED, S3, S4)
- **Modes:**
  - Created with "New Mode".
  - Fields: Dictation Model, Text Model, Fallback Text Model, AI Instructions (with an Actions button and a "Test" / "Stop testing" control), and Output mode.
  - Output modes: "Paste at Cursor", "Paste and Send", "Copy to Clipboard", "Save to History Only". (OBSERVED, S4)
- **AI Models tabs:** "Spokenly Cloud", "Local Models", "Your API Keys", plus a "Test & Save" button. (OBSERVED, S4)
- Typography, palette and density are not documented. INFERRED from the demo video: a native macOS look with system type, light material and colour used only for state.

### 1.5 Menu bar

- The menu bar icon gives access to Word Replacements (⌘R) and "Disconnect Phone". (OBSERVED, S4)
- Recent transcriptions are available from the menu bar (2.25.0). A Quit bug was fixed in 2.27.16. (OBSERVED, S3)

### 1.6 Brand

- **Tagline:** "Type 4x faster with your voice". (OBSERVED, S6)
- **Maker's principle:** "Spokenly is built on the principle of simplicity first, with powerful features available when you need them." Also: "Zero friction - One hotkey and you're talking." (OBSERVED, S6b)
- **Site copy:** plain and factual, led by price and capability ("no fee", "unlimited") rather than flourish. (OBSERVED, S1)

### 1.7 What people say

- **Praise:**
  - "The UI is super polished, easy to use, does not require technical expertise." (App Store review, OBSERVED, S5)
  - About 40 MB of RAM. One user switched from Superwhisper for that reason. (OBSERVED, S6)
  - Per-mode control of advanced options is called a clear strength. (OBSERVED, S10)
- **Criticism:**
  - Vocabulary "isn't quite there yet". (OBSERVED, S10)
  - Sandboxing in the Mac App Store build limits it. (OBSERVED, S10, S8)
  - The iOS keyboard has reliability complaints. (OBSERVED, S5, S8)
  - Bring-your-own-key setup is friction for non-developers. (OBSERVED, S8)

---

## 2. Superwhisper

### 2.1 Recording indicator

**Main (Classic) recording window: five controls (OBSERVED, S11)**

1. Resize toggle (main ↔ mini).
2. **Waveform:** "a moving waveform means your microphone is working".
3. **Mode display:** click it or hold ⌥⇧K to switch. In Super Mode it shows the current app or website context.
4. **Stop:** click it or press the start shortcut again. This begins processing.
5. **Cancel:** click it or press Esc. Recordings under 30 s cancel immediately. Longer ones ask "Discard recording?".

**Other window behaviour (OBSERVED, S11)**

- A context indicator lights up when clipboard or selected text is captured.
- Realtime models show words as you speak.

**Mini window (OBSERVED, S11)**

- A compact pill with the same core controls.
- It can stay visible when idle.
- **Hover while idle:** change mode, start recording, or expand.
- **Hover while recording:** reveals a stop button.
- **Right-click:** "Expand Window", "Open Settings", "Open History".

**Closing (OBSERVED, S12)**

- "Close after transcription" is on by default.
- When a paste can't be confirmed, a "Copied to clipboard" notification appears and the text stays on the clipboard.

**Motion history from the changelog (OBSERVED, S13)**

- 1.42.0: "Animated recording window with fade effects"
- 1.40.0: the window remembers its position and its mini state
- 1.46.0: Mini mode added
- 2.7.0: classic window and mini mode selector redesigned
- 2.16.2: "Polished mini-mode pill with refined animations and tooltips"
- 3.2.0: "Mini mode pill now drags more smoothly and snaps into place"
- 2.16.1: the window is clamped to the screen edge
- 2.14.0: "dynamic normalization and live waveform gating"
- 3.0.2: "The realtime waveform cursor now is more responsive to your voice"
- 3.5.2: "Fixed the processing animation showing briefly when a recording starts"

**Levels (INFERRED from 2.14.0)**

- Gating means silence reads as flat, with no noise jitter.
- Normalisation means quiet and loud speakers both fill the meter.

### 2.2 Menu bar is a state light (OBSERVED, S14)

The icon carries a status dot:

- **Yellow:** starting up or loading a model
- **Red:** recording
- **Blue:** processing
- **Green:** done. It returns to normal "after a few seconds".

**Menu items (OBSERVED, S14):** "Toggle Recording", "Transcribe File...", "History...", "Settings...", input device, active mode, update, Quit.

**Other settings (OBSERVED, S12, S13)**

- **"Start Recording on Menubar Click":** left click records, right click opens the menu.
- **3.3.1:** the app lives in the menu bar and hides its Dock icon by default.
- **2.16.5:** "Tightened the menu bar icon for a cleaner, narrower appearance".

### 2.3 Sounds (OBSERVED, S15, S13)

- **Themes:** "Simple", "Classic", "Mechanical" (new in 3.3.1), or Off, plus a volume control.
- **2.16.3:** cleaner sound effects that "sound good even at high volume on studio monitor headphones".
- **"Sound while recording"** controls other audio while you speak:
  - Pause (default)
  - Keep Playing
  - Mute
  - Lower (to 30% of current volume, per 2.19.0)
  - Muffle (keeps bass under your voice)

### 2.4 Onboarding (OBSERVED, S16, S13)

1. Grant Microphone and Accessibility. System audio is optional.
2. **Mic check:** "speak briefly and confirm the waveform moves".
3. **Shortcut:** the default key is Right ⌘, with a "Change shortcut" option.
4. A first Message mode is created automatically.
5. **Practice message:** hold, speak, release, and the text is pasted.

**Changelog history:**

- 2.8.0: "Brand new, simplified, onboarding flow"
- 2.13.0: "onboarding toasts"
- 2.16.5: "smoother toast animations"

### 2.5 Main window (OBSERVED, S13, S10)

- 3.5.0: "A new Home: simpler setup, new design & scroll down right into your History"
- 3.0.x: glass toolbar, native window controls, new top bar
- 3.3.0: recording cards with copy on hover
- 2.16.0: light / dark / system theme
- **A long-time user's criticism (S10):**
  - The sidebar is crowded.
  - Vocabulary and replacements were merged into one tab.
  - A notification fires on every mode switch and can't be turned off.
  - The window disappears when you click elsewhere.
  - The author calls it an "identity crisis".

### 2.6 Brand (OBSERVED, S17)

- **Headline:** "Just speak. Write faster."
- **Tone:** playful fragments ("Beep boop", "Duh, yes online too").
- **Accent:** INFERRED as yellow, from asset names such as `sliders-yellow.svg`.

### 2.7 What people say

- **Praise:**
  - "fast enough to use constantly" (OBSERVED, S18)
  - Mode switching "lets me think about content, not controls" (OBSERVED, S10)
- **Criticism:**
  - The overlay is "intrusive for some workflows". (OBSERVED, S19, from Spokenly's own blog, so biased.)
  - A feature request, "Minimal small recording indicator next to cursor", has 28 votes. One commenter: "I really like what VoiceInk does with UI in the MacBook webcam notch". (OBSERVED, S20)

---

## 3. VoiceInk (open source, GPL; behaviour described from source, no code copied)

VoiceInk has two styles: **Mini** (the default) and **Notch**. (OBSERVED, S21) This is the only app here with exact numbers.

### 3.1 Mini recorder, bottom centre (OBSERVED, S22, S23, S24, S25)

**Window**

- Centred horizontally, 24pt above the bottom of the usable screen area (above the Dock).
- Floating level, on all Spaces, over full-screen apps.
- A non-activating panel: it does not steal focus.
- Clear background, no window shadow.
- It appears instantly. The window itself has no enter animation.

**Size and shape**

- Width: **184pt** compact, **300pt** with live transcript, **520pt** with the assistant panel.
- Control bar: **40pt** tall.
- Width and corner changes animate **0.3 s ease-in-out**.
- Continuous (squircle) corners: radius **20pt** compact, **14pt** expanded.

**Colour**

- HUD background: pure black, with a 92% translucent variant.
- On-dark fills: white at **9 / 14 / 20%**.
- Text: white at 100 / 85 / 66 / 35%.

**Layout**

- Left: the record button, a **21pt** circle.
  - Idle: light grey with an 8pt rounded square.
  - Recording: red at about 92%, with a white rounded square.
  - Processing: a 12pt arc (1.5pt stroke, 80% of a circle) spinning once per second, linear.
  - State changes ease out over 0.16 s.
- Centre: the status display.
- Right: the mode button, **22–28pt**. Hovering opens a popover, which closes **0.25 s** after the pointer leaves.

**Level visualisation**

- **Bars:** 15 bars, **3pt** wide, **2pt** gap, 1.5pt radius (fully round ends), height **4–28pt**.
- **Mapping:**
  - Audio power (0–1) is raised to the power **0.7**, which lifts quiet speech.
  - Each bar follows a sine wave at 8 rad/s, offset 0.4 rad per bar, so a soft wave travels across the row.
  - The amplitude is weighted by distance from the centre: **1.0** in the middle, falling to **0.6** at the edges.
- **Drawing:** redrawn at about 60 fps, at 85% opacity.
- **Idle:** all bars sit flat at 4pt and 50% opacity. Silence is a calm flat line, not noise.

**Processing**

- The label "Transcribing" or "Enhancing" replaces the bars in the **same 28pt height**, so nothing shifts.
- Views cross-fade over **0.2 s**.

### 3.2 Notch recorder, top centre (OBSERVED, S26, S27)

**Shape and size**

- A black shape that grows out of the hardware notch, anchored to the top edge.
- Left of the notch: record and mode buttons. Right of the notch: the level display.
- **Collapsed:** the notch's own width W, with zero height. It is invisible.
- **Active:** width **W + 180** (90pt per side), height **notch height + 6**.
- **With live text:** W + 220 wide, plus a 57pt text strip.
- **With assistant:** W + 460 wide, plus 320pt.
- **Corners:** top 8pt (12 with live text), bottom 16pt (22 with live text).

**Motion**

- **Expand:** spring with response **0.42 s**, damping **0.80** (a slight bounce). Side content fades in after a **0.09 s** delay.
- **Collapse:** spring with response **0.45 s**, damping **1.0** (no overshoot). Content fades out with no delay.

**Placement**

- Window level is the status bar plus 3, which puts it above the menu bar.
- Macs without a notch use a virtual 180×37pt notch.
- There is no hover behaviour.

### 3.3 Sounds (OBSERVED, S28, S29)

- 7 bundled sounds.
- Separate on/off and volume settings for start and stop.
- Custom start and stop files are allowed.
- Escape plays its own sound.
- **Default gains:** built-in sounds **0.3**, custom sounds **1.0**, escape **0.2**. The volume slider is squared, so equal steps sound even.
- The start sound plays as the panel appears and recording begins.
- INFERRED: the quiet defaults (0.3 and 0.2) are deliberate. Sounds confirm the action without startling.

### 3.4 Onboarding (OBSERVED, S30)

**Steps, in order**

1. Permissions
2. Microphone choice
3. Model (with optional download)
4. AI provider and key (can be skipped after a warning)
5. **Experience:** a practice step per starter mode, in a locked text editor
6. Context Awareness (optional)
7. Trust
8. License or trial

**Details**

- Intro-to-practice transitions animate 0.28 s ease-in-out.
- Each practice step installs its mode and teaches its shortcut in place.

### 3.5 Menu bar (OBSERVED, S31)

- "Toggle Recorder"
- Mode submenu, with a sparkles icon and the "Mode: <name>" label
- Audio Input submenu
- Retry Last Transcription
- Copy Last Transcription (⇧⌘C)
- Quick History (⇧⌘H)
- Show/Hide Dock Icon (⇧⌘D)
- Launch at Login
- Settings (⌘,)
- Check for Updates
- Quit
- Before onboarding is complete, the menu shows only "Complete Onboarding" and Quit.

### 3.6 Brand and reception

- **Site (OBSERVED, S32):** "Write at the speed of thought.", "Buy once. Own forever.", "What you say / What you get" example pairs, and a minimal layout.
- **Reception:**
  - The notch UI is liked (S20).
  - The app is "Powerful, but it takes some getting used to".
  - "'AI enhancements' and 'power modes' overlap".
  - Some features feel "half-baked". (OBSERVED, S10)

---

## 4. Monologue (by Every)

### 4.1 Recording indicator (OBSERVED, S33, S34, S35)

- **Setting:** Settings → Dictation → Indicator, with three choices:
  - **"Classic":** "The full indicator at the screen edge".
  - **"Dot":** the default. "A compact indicator near the current text."
  - **"None"**
- **"Show indicator when idle":** off means the indicator appears only while recording and processing.
- Dot can be hidden in selected apps.
- **Dot behaviour:**
  - It "stays close to where you're writing and moves with you".
  - If you switch apps mid-dictation, it follows the pointer.
  - Monologue remembers where you started and pastes there.
  - Click Dot and choose "Report" if it is mis-placed.
- **History:**
  - Following Cursor mode first shipped in 1.2.0, and a Mini indicator in 1.4.2.
  - 1.5.1: the menu bar recording indicator is easier to see at different display scales.
  - 1.6.0: Notes record in "a small pill at the top of your screen".
- **Classic, per a reviewer (OBSERVED, S36):**
  - A small "monophone" window with a "lovely teal waveform and grey speaker".
  - Colour themes: white, blue, green, red, brown.
  - It "hides at the edge of the desktop, peeking in from the right", and slides out when you press the shortcut.
  - The active mode name shows on its mini screen (for example "Coding" in Cursor).
- The changelog image caption mentions a "circular idle indicator and waveform recorder". (OBSERVED, S34)

### 4.2 Sounds and haptics

- **"Sound effects":** start and stop sounds. Separately, other audio can be paused or muted per output device. (OBSERVED, S33)
- **Every's design essay (OBSERVED, S37):**
  - "Every sound is custom-performed by a musician," including start and stop.
  - Sound was prioritised in onboarding, because users are often multitasking.
  - On iOS, haptics are paired with sound.

### 4.3 Onboarding (OBSERVED, S33, S35)

1. Sign in inside the app.
2. Microphone.
3. Accessibility.
4. Screen Recording, which is optional and offers "Not now".
5. Restart after granting permissions.

**Changelog history:**

- 1.0.39: a ground-up redesign
- 1.0.45: "contextual onboarding help with animations and live shortcut hints"
- 1.5.1: the Dot is visible during onboarding, and the hints follow the user's own shortcuts

**Default shortcuts (OBSERVED, S33)**

- Hold Right Option to talk.
- Right Option + Space for hands-free.
- Esc to cancel.
- Tap Right Shift while dictating for the mode picker.
- ⌃⌘V to paste the last transcript.

### 4.4 Main window (OBSERVED, S33, S35)

- **Sidebar:**
  - "Dictations": stats, "Recent dictations", "View all"
  - "Instructions": modes
  - "Dictionary"
- **Settings sections:** Account, Plan & billing, Dictation, Mic & audio (with a live level meter), System, Notes, Data & privacy.
- **History cards:** play and pause, copy, retry, delete, feedback. Audio is kept 14 days.
- 1.0.69 was "A redesigned Mac app" with a cleaner sidebar.
- **Error and fallback state:** "Copied" means the paste wasn't safe, so the text is on the clipboard.

### 4.5 Menu bar (OBSERVED, S33, S35)

- "Paste last transcript".
- A popover switches between Dictation and Notes without closing.

### 4.6 Brand and design philosophy (OBSERVED, S37, S38)

- **Every's essay "How to Design Software With Weight"** (Daniel Rodrigues and Lucas Fischer):
  - "a love letter to how using tech devices used to feel".
  - References: Braun radios and calculators, and Teenage Engineering, studied for how a button's shadow shifts when pressed.
  - A **black-and-white palette** with restrained colour.
  - Controls built natively in SwiftUI as "a living, programmable object".
  - Every state is designed: idle, recording, cancel mid-dictation, error.
  - About 20 keyboard concepts were narrowed to 5, then combined into one.
- **Tagline:** "Type at the speed of talk." (OBSERVED, S38)

### 4.7 What people say (OBSERVED, S39, S40, S41)

- **Praise:**
  - "Monologue's visuals reminds me of" Winamp (Chris Messina).
  - "the UI, movement, and clever settings".
  - "so clean, so smooth".
  - One commenter says it deserves an Apple Design Award.
  - "refined, native-feeling".
- **Criticism:**
  - Requires an account.
  - A small free allowance.
  - The gamified rank and stats are not to every taste. (INFERRED)

---

## 5. Aqua Voice

### 5.1 Recording indicator (OBSERVED, S42, S43, S44)

- **Floating Bar** at the bottom of the screen.
  - The setting "Show floating bar" keeps it visible. Turning it on ends a snooze.
  - "Keep pill at screen bottom" pins it bottom centre.
- **0.20.0** (Sep 2026):
  - "A new Liquid Glass floating bar brings a translucent finish."
  - An **orb and audio waveform** show while Aqua is listening, in a compact design.
- **Realtime Mode:** words appear in an "Aqua panel" as you speak.
- **Display setting:** "Instant always" or "Realtime when hands-free".
- **Aqua Pet** (0.21.0) can replace the bar:
  - A character ("Droplet") that "listens while you talk, and throws your words into the text field".
  - It dozes after 2 minutes of quiet and sleeps after 10.
  - Reactions play at most once every 30 s.
  - It makes no sound of its own.
- An earlier review called the floating box "clean" but said it "can feel discordant" compared with typing into the app directly. (OBSERVED, S45; this was the 2025 version.)

### 5.2 Controls and onboarding (OBSERVED, S43, S44)

- **Activation key:** Fn by default.
  - Hold to talk.
  - Double-press, or hold and press Space, for hands-free.
- **Setup:**
  1. Sign in.
  2. Microphone and Accessibility.
  3. A check that the "microphone and shortcut work before you start dictating" (0.19.3).
  4. A guided first dictation in another app.
- **Appearance:** "Match system", "Light", "Dark".

### 5.3 Brand (OBSERVED, S42)

- **Headlines:** "Speak into your apps.", "Think out loud.", "Change it by saying so."
- **Visuals:** a liquid-glass orb as the mark, wallpaper scenes, and app mockups.
- **Proof:** benchmark charts ("#1 of 14 dictation apps").
- **Sounds:** none documented for dictation.

### 5.4 Reception

- "Aqua, in contrast, just works" and "Sometimes, it feels almost magical". (OBSERVED, S46)
- Output "feels edited as you speak". (OBSERVED, S18)

---

## 6. Willow Voice (thin public detail)

- **The "Bar":**
  - A floating Willow bar (app icon) you can drag to any corner or side.
  - "Hide dictation bar when not recording" is a setting.
  - **Settings → General → "Enable Notch View"** replaces the bar with a notch presentation. (OBSERVED, S47, S48)
- **Onboarding (OBSERVED, S49, S18):**
  - Create an account, then grant "Microphone access" and "Accessibility access".
  - Willow helps turn off macOS features that conflict with the Fn key.
  - Reviewers say "no setup" and "it just works".
- **Brand (OBSERVED, S50):**
  - "Speak naturally, Willow writes it", "Your keyboard is optional now".
  - The copy leans heavily on numbers: 4x, 200 ms, 150,000+ users.
- **Criticism:** "an annoying inactivity notification that cannot be disabled", and occasional slow responses. (OBSERVED, S51)

## 7. MacWhisper (thin public detail)

- Dictation is only in the direct-sale build, not the App Store build. (OBSERVED, S52)
- **The "Global" overlay (OBSERVED, S53):**
  - Appears on the shortcut.
  - Options: "Always on Top", "Auto Start", "Auto copy".
- **Menu bar (OBSERVED, S54):**
  - A utility that works without the Dock app.
  - Copy the 10 most recent dictations (14.1).
  - A microphone picker (14.2).
- **Reception:** "Minimal UI", "simple to use", "reliable". (OBSERVED, S18) Its live dictation is "more basic" than dedicated apps. (OBSERVED, S10)
- A Superwhisper feature request cites MacWhisper as an example of a small indicator near the cursor. (OBSERVED, S20; secondhand.)

## 8. Apple macOS Dictation

- **Current macOS (OBSERVED, S55):**
  - The indicator is **the text cursor itself**, "highlighted and pulsing".
  - On Apple silicon, the pulse pauses while you type and resumes after.
  - A language label (an abbreviation) sits next to the cursor. Click it to switch languages.
  - A tone signals ready.
  - Stop with Esc, the Microphone key or the shortcut.
  - It auto-stops after 30 s without speech.
  - Ambiguous words are underlined in blue.
- **macOS 14 (OBSERVED, S56):** a **blue microphone icon directly above the cursor**. Clicking it stops dictation.
- **Older versions:** a feedback window with a microphone and a loudness indicator. (OBSERVED, S55 search summary)
- **Default shortcuts (OBSERVED, S57):** the Microphone key (F5), fn fn, or Control Control.
- INFERRED: the system's orange microphone privacy dot in the menu bar also appears whenever any app records. Our indicator never needs to replace it.

## 9. Wispr Flow (not in scope; one line for context)

Wispr Flow is the archetype of the docked bottom-centre bar. See `frame-notes-wispr-app.md` and `frame-notes-wispr-site.md` for measured values.

The bar:

- Rests as a tiny handle.
- Expands into a black pill whose dots grow into bars.
- Shows purple dots only while thinking.
- Collapses faster than it opens.

Docs confirm (OBSERVED, S58):

- Bottom is the default edge, with drag-to-dock on the bottom, left or right.
- "Hide for 1 hour".
- Clicks pass through while hidden.
- It follows the cursor's display.

---

## 10. Comparison

### 10.1 Recording indicator across apps

| App              | Placement                                                                                      | Shape                                                                           | Level visualisation                                                                                            | States shown                                                                                                                                               | Motion (what we know)                                                                                  |
| ---------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| **Spokenly**     | Panel: bottom centre. Capsule: bottom centre. Notch: around the notch                          | Frosted card, compact capsule, or notch strip                                   | Scrolling level history: dots in silence, bars with voice (PROJECT NOTE). Capsule swaps the wave for live text | Listening (red rim), AI processing (blue rim, spinner, "Transcribing…"), live text grey → black. Plain dictation has no done state: it vanishes on release | About 100ms rise with small overshoot. Exit within 1 frame on release (PROJECT NOTE)                   |
| **Superwhisper** | Floating window (draggable, remembers position) or mini pill (snaps)                           | Classic window with 5 controls; mini pill                                       | Live waveform, gated and normalised (2.14.0)                                                                   | Recording, processing animation, context light, realtime text, "Discard recording?" for cancels over 30 s, "Copied to clipboard" fallback                  | Fade in and out (1.42.0). Mini pill "refined animations" and snapping. Durations unknown               |
| **VoiceInk**     | Mini: bottom centre, 24pt above the Dock. Notch: grows out of the notch                        | Black squircle pill (184×40pt, r = 20). Black notch extension (W + 180 × H + 6) | 15 bars, 3pt / 2pt, 4–28pt, centre-weighted, travelling sine × level^0.7                                       | Idle flat bars, recording (red button), Transcribing / Enhancing label in the same 28pt height, live text strip                                            | Mini: instant show, 0.3 s width morph, 0.2 s cross-fades. Notch: spring 0.42 / 0.80 out, 0.45 / 1.0 in |
| **Monologue**    | Dot near the text cursor (default), Classic at the screen edge, or none. Notes pill at the top | Small dot; retro "monophone" window with themes                                 | Teal waveform on Classic (reviewer)                                                                            | Listening, converting. Hidden when idle (optional). "Copied" fallback                                                                                      | Classic slides out from the right edge. Dot follows the pointer across apps                            |
| **Aqua Voice**   | Floating bar at the bottom (pinnable bottom centre), or a pet                                  | Liquid Glass translucent bar with orb                                           | Orb plus audio waveform while listening                                                                        | Listening, realtime text panel                                                                                                                             | Pet has idle, doze and sleep states. Bar timings unknown                                               |
| **Willow**       | Floating bar in any corner or side, or a Notch View                                            | Bar / app icon                                                                  | Not documented                                                                                                 | Can hide when not recording                                                                                                                                | Not documented                                                                                         |
| **MacWhisper**   | "Global" floating window                                                                       | Window                                                                          | Not documented                                                                                                 | Auto start, auto copy                                                                                                                                      | Not documented                                                                                         |
| **Apple**        | At the text cursor                                                                             | Pulsing cursor plus language label (older: blue mic above the cursor)           | Older: loudness indicator. Current: none                                                                       | Ready tone, auto-stop after 30 s silence                                                                                                                   | Cursor pulse                                                                                           |

### 10.2 Patterns the best apps share

1. **One quiet surface, many states, zero layout shift.**
   - VoiceInk keeps the level row and the "Transcribing" label at the same 28pt height.
   - Spokenly grows only vertically as text arrives.
   - Wispr keeps the pill width fixed while levels move.
   - Nothing jumps.
2. **Silence looks calm.** Flat bars or dots at rest (VoiceInk idle at 4pt and 50% opacity; Spokenly and Wispr dots), with gating so room noise doesn't twitch (Superwhisper 2.14.0).
3. **Organic, centre-weighted levels instead of raw meters.** VoiceInk applies an exponent of 0.7 for quiet voices, a centre weight from 1.0 to 0.6, and a travelling sine. Wispr uses a fixed bell envelope with a travelling wave. Both avoid random jitter.
4. **Colour only means something.** Neutral black, white or material everywhere, with one accent per state:
   - Spokenly: red rim while listening, blue while thinking.
   - Wispr: purple dots while thinking.
   - Superwhisper menu dot: yellow, red, blue, green.
   - VoiceInk: a red record button and nothing else.
5. **Fast, honest exits.** Spokenly disappears on release and pastes at the same moment. Speed is the feedback. Collapse is faster than expand (Wispr), or has no bounce (VoiceInk's damping of 1.0).
6. **Indicator truthfulness.**
   - Spokenly shows the indicator only once the mic is live (2.33.1).
   - Superwhisper fixed a processing animation that flashed at start (3.5.2).
   - Never show "listening" before you are.
7. **A graceful fallback when paste fails.** "Copied to clipboard" (Superwhisper), "Copied" (Monologue), the insertion fallback panel (Spokenly), Paste Last Transcription (Spokenly, Monologue, VoiceInk).
8. **Choice of presence.** Every serious app now offers a minimum mode:
   - Capsule (Spokenly)
   - Mini (Superwhisper, VoiceInk)
   - Dot (Monologue)
   - Hide-when-idle (Willow, Monologue, Wispr)
   - Notch (Spokenly, VoiceInk, Willow)
9. **Hover reveals, rest hides.** Capsule and mini show finish, cancel and mode only on hover. Right-click gives the secondary menu.
10. **Onboarding ends in a real dictation.**
    - Superwhisper: a practice message.
    - VoiceInk: practice steps in a locked editor.
    - Aqua: checks that mic and shortcut work, then a first dictation in another app.
    - Monologue: live shortcut hints that follow your own keys.
    - Wispr: a "Try It Yourself" sandbox.
11. **Restrained sounds.** VoiceInk defaults to 30% gain and escape to 20%. Superwhisper tuned its sounds for studio headphones and offers themes. Monologue's were performed by a musician. Pausing other audio while recording is now standard.
12. **The menu bar is a state light plus "last result".** Superwhisper's coloured dot. Recent or last transcription in Spokenly, VoiceInk, MacWhisper and Monologue.

### 10.3 What makes weaker ones feel cheap

- **Windows that behave like apps, not HUDs.** They take focus, vanish when you click elsewhere, or sit large over content. (Superwhisper complaints, S10 and S19; the 28-vote request for a smaller indicator, S20.)
- **Notifications you can't turn off.** Superwhisper on every mode switch (S10). Willow on inactivity (S51).
- **Overlapping concepts.** "AI enhancements" vs "power modes" (VoiceInk, S10). Vocabulary and replacements merged into one tab (Superwhisper).
- **Settings sprawl and a crowded sidebar,** with no progressive disclosure (S10).
- **A floating editor that sits apart from where you write.** Aqua's 2025 floating box was called "discordant" (S45).
- **Indicator lies.** Showing listening before the mic is live, or flashing a processing state at start. Both were fixed by the leaders, which tells you users notice.
- **Raw, jittery meters and hard cuts** with no motion (INFERRED; contrast with the leaders' gated and weighted levels).
- **Novelty over calm.** Pets and gamified ranks delight some users but fight a "black-and-white simple" brief. (INFERRED)

---

## Key takeaways for our design

1. **Ship one state model with three presentations.**
   - **Pill** (default): bottom centre.
   - **Mini**: hover reveals controls.
   - **Notch**: on notched Macs.
   - Every style shows the same states: idle (optional), listening, processing, inserted, copied fallback, error, cancelled.
2. **Size the pill like the leaders.**
   - About 184×40pt compact, which matches VoiceInk and our current `--ov-pill-w: 184px` / `--ov-base-h: 40px`.
   - Fully round ends, sitting about 24pt above the Dock or visible bottom edge.
   - Grow only vertically when live text appears, up to about 300pt wide.
   - Never change width while the levels move.
3. **Make silence flat.**
   - About 12–15 marks, 3pt wide with 2–3pt gaps, at 4pt and about 50% opacity when idle.
   - Gate below a noise floor so a quiet room doesn't twitch.
4. **Drive the bars with level^0.7 × a centre-weighted envelope (1.0 → about 0.6) × a slow travelling wave.**
   - About 60 fps rendering, with about 30 fps level updates smoothed in between.
   - No random jitter.
5. **Spend colour on one meaning per state.**
   - Black or white surface, white or black marks.
   - A single accent only for "recording" (a small red mark or rim) and one other for "thinking".
   - Everything else stays neutral. Check contrast over bright pages (Spokenly 2.34.5).
6. **Enter with a short spring, leave faster.**
   - In: about 200–300ms, rising 6–8pt with a small overshoot. Opacity finishes before scale settles.
   - Out: about 130–200ms with no bounce, at the same moment as the paste.
   - On release in plain dictation, disappear and paste. Don't show a "done" celebration.
7. **Processing replaces the bars in the same footprint.**
   - Use a short label or 3 pulsing dots at the same height, so the layout never shifts.
   - Show it only when processing is long enough to notice (over about 300ms), so fast local runs feel instant.
8. **Never lie.**
   - Show "listening" only once the mic stream is live.
   - Never flash processing at start.
   - Hide the overlay from screen capture only if the user asks.
9. **Paste failure has a calm, specific fallback.**
   - A small "Copied, press ⌘V" state in the pill.
   - A global "Paste last transcript" shortcut and menu item.
10. **Hover reveals controls; right-click holds the rest.**
    - Hover shows Stop and Cancel (Esc), and the mode picker if more than one mode exists.
    - Right-click: History, Settings, Hide for 1 hour.
    - When hidden, clicks pass through, and the pill never takes focus.
11. **Keep sounds quiet and optional.**
    - Two short, soft, distinct tones (start up, stop down), plus an even softer cancel tone.
    - Default gain about 0.3, with a squared volume slider.
    - Offer "pause / lower / keep" for other audio while recording.
12. **The menu bar icon is a state light.**
    - A neutral template icon with a small state mark: recording, processing, needs attention.
    - The menu: Toggle recording, mode, input device, Paste last transcript, recent items, Settings, Quit.
    - Hide the Dock icon by default.
13. **Onboarding is four screens and a real dictation.**
    1. Welcome.
    2. Permissions, one card each, with live status that ticks when granted and no restart surprises.
    3. Mic check, with the actual pill and level bars moving.
    4. Shortcut, taught by pressing it. Its key glyph lights up when pressed.
    - Then a "try it" text field where the user dictates a real sentence and sees it paste.
    - Optional extras (model choice, modes) come after the first success.
14. **The main window stays progressive and quiet.**
    - Sidebar: Home (recent and stats, light), History, Modes, Dictionary, Settings.
    - History rows: copy on hover, play audio, retry.
    - Settings grouped into a few clear sections, with defaults that work and advanced options folded away.
    - Avoid duplicate concepts. One word for "mode".
15. **Brand: calm product, confident copy.**
    - Black-and-white UI with system type and SF Symbols-weight icons.
    - Let the website carry the personality (one display face, one motion idea).
    - Write plain, short, factual copy, Spokenly-style ("Hold a key. Speak. It's typed."). No marketing flourish inside the app.

---

## Sources

**Spokenly**

- S1 https://spokenly.app
- S2 https://spokenly.app/docs/macos/recording-styles
- S3 https://spokenly.app/releases/macos
- S4 https://spokenly.app/llms-full.txt
- S5 https://apps.apple.com/us/app/spokenly-voice-to-text-ai/id6740315592
- S6 https://www.producthunt.com/products/spokenly
- S6b https://www.producthunt.com/p/spokenly/spokenly-2
- S7 https://spokenly.app/docs
- S8 https://www.getvoibe.com/resources/spokenly-review/ (competitor-authored)
- S8b https://usevoicy.com/blog/spokenly-review/ (competitor-authored)
- Official demo video, studied in PROJECT NOTE: https://www.youtube.com/watch?v=TMw81sYg6sg
- https://spokenly.app/blog/how-to-use-dictation-on-mac

**Cross-app**

- S10 https://afadingthought.substack.com/p/best-ai-dictation-tools-for-mac
- S18 https://www.producthunt.com/p/general/the-best-ai-dictation-apps-fall-2025-orbit-awards
- https://techcrunch.com/2026/05/02/the-best-ai-powered-dictation-apps-of-2025

**Superwhisper**

- S11 https://superwhisper.com/docs/get-started/interface-rec-window.md
- S12 https://superwhisper.com/docs/get-started/settings-advanced.md
- S13 https://superwhisper.com/changelog
- S14 https://superwhisper.com/docs/get-started/interface-menu-bar.md
- S15 https://superwhisper.com/docs/get-started/essential-settings.md
- S16 https://superwhisper.com/docs/get-started/quickstart.md
- S17 https://superwhisper.com
- S19 https://spokenly.app/blog/superwhisper-review (competitor-authored)
- S20 https://feedback.superwhisper.com/feedback/p/minimal-small-recording-indicator-next-to-cursor
- https://superwhisper.com/docs/llms.txt
- https://macsources.com/superwhisper-app-review/
- https://tldv.io/blog/superwhisper-review/

**VoiceInk** (GPL source; behaviour only)

- S21 https://raw.githubusercontent.com/Beingpax/VoiceInk/main/VoiceInk/Features/Recording/Presentation/RecorderUIManager.swift
- S22 https://raw.githubusercontent.com/Beingpax/VoiceInk/main/VoiceInk/Features/Recording/Presentation/MiniRecorderPanel.swift
- S23 https://raw.githubusercontent.com/Beingpax/VoiceInk/main/VoiceInk/Features/Recording/Views/MiniRecorderView.swift
- S24 https://raw.githubusercontent.com/Beingpax/VoiceInk/main/VoiceInk/Features/Recording/Components/AudioVisualizerView.swift
- S25 https://raw.githubusercontent.com/Beingpax/VoiceInk/main/VoiceInk/Features/Recording/Components/RecorderComponents.swift and https://raw.githubusercontent.com/Beingpax/VoiceInk/main/VoiceInk/DesignSystem/Theme/AppTheme.swift
- S26 https://raw.githubusercontent.com/Beingpax/VoiceInk/main/VoiceInk/Features/Recording/Views/NotchRecorderView.swift
- S27 https://raw.githubusercontent.com/Beingpax/VoiceInk/main/VoiceInk/Features/Recording/Presentation/NotchRecorderPanel.swift
- S28 https://raw.githubusercontent.com/Beingpax/VoiceInk/main/VoiceInk/Infrastructure/Audio/SoundManager.swift
- S29 https://raw.githubusercontent.com/Beingpax/VoiceInk/main/VoiceInk/Infrastructure/Audio/SoundPlaybackEngine.swift
- S30 https://raw.githubusercontent.com/Beingpax/VoiceInk/main/VoiceInk/Features/Onboarding/State/OnboardingFlowController.swift
- S31 https://raw.githubusercontent.com/Beingpax/VoiceInk/main/VoiceInk/App/MenuBar/MenuBarView.swift
- S32 https://tryvoiceink.com and https://tryvoiceink.com/docs/introduction
- Repo: https://github.com/Beingpax/VoiceInk

**Monologue**

- S33 https://www.monologue.to/docs/llms-full.txt
- S34 https://www.monologue.to/changelog/2026-08-24-meet-the-dot
- S35 https://www.monologue.to/changelog
- S36 https://matthewcassinelli.com/recommended-apps-monologue-mac-ios/
- S37 https://every.to/source-code/how-to-design-software-with-weight
- S38 https://every.to/on-every/introducing-monologue-effortless-voice-dictation
- S39 https://www.producthunt.com/p/monologue-2/monologue-3
- S40 https://www.producthunt.com/posts/monologue-for-ios
- S41 https://www.getvoibe.com/resources/monologue-review/ (competitor-authored)
- https://www.monologue.to/docs/getting-started/first-dictation.md

**Aqua Voice**

- S42 https://aquavoice.com
- S43 https://aquavoice.com/changelog
- S44 https://aquavoice.com/guide/getting-started-mac and https://aquavoice.com/pet and https://aquavoice.com/guide
- S45 https://www.aestumanda.com/reviews/2025/08/aqua-voice-delivers-what-apples-dictation-still-lacks/
- S46 https://9to5mac.com/2025/08/15/aqua-voice-shows-just-how-good-mac-dictation-could-be-if-apple-just-tried/

**Willow**

- S47 https://help.willowvoice.com/en/articles/13706888-how-do-i-get-rid-of-the-floating-app-icon-or-the-bar
- S48 https://help.willowvoice.com/en/articles/10878591-how-do-i-hide-the-floating-bar-when-not-dictating
- S49 https://help.willowvoice.com/en/articles/10876111-setting-up-permissions-microphone-accessibility-etc
- S50 https://willowvoice.com
- S51 https://www.producthunt.com/products/willow-voice (roundup summary via search) and https://www.getvoibe.com/resources/willow-voice-review/ (competitor-authored)

**MacWhisper**

- S52 https://docs.macwhisper.com/article/14-how-to-use-the-dictation-feature
- S53 https://docs.macwhisper.com/article/16-global
- S54 https://tidbits.com/watchlist/macwhisper-14-2/ (via search summary) and https://macwhisper.com

**Apple**

- S55 https://support.apple.com/en-ie/guide/mac-help/mh40584/26/mac and https://support.apple.com/guide/mac-help/use-dictation-mh40584/mac
- S56 https://mcmw.abilitynet.org.uk/how-to-dictate-text-in-macos-14-sonoma
- S57 https://spokenly.app/blog/how-to-use-dictation-on-mac

**Wispr Flow (context)**

- S58 https://docs.wisprflow.ai/articles/1790396454-move-and-dock-the-flow-bar-on-desktop and https://docs.wisprflow.ai/articles/5002934560-why-is-the-wispr-bar-is-not-appearing-or-disappearing

## Gaps and next steps

- **Exact sizes and easing for Spokenly's current Panel, Capsule and Notch:** record the screen of the free Panel style, and the paid styles if licensed. Step through frame by frame, as in the earlier study.
- **Spokenly's Mac start and stop sounds:** undocumented, so listen to them.
- **The look of Aqua's Liquid Glass bar and Monologue's Dot:** no stills were described in text sources.
- **Willow's and MacWhisper's indicators:** essentially undocumented.
