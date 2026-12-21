# 15 · Styles and the pill: what competitors do, and what Kalima should do

Date: 21 Dec 2026. Scope: how ten dictation products define and choose writing styles (or "modes"), how they show which one applied, how you override it, how their settings pages are laid out, and how their recording indicator ("pill", "bar", "bubble", "recorder") looks and behaves, including what sits above it. Then three concrete recommendations for Kalima.

Method: public sources only (official docs, help centres, changelogs, product pages, one blog post, two reviews). Every claim carries a URL. Nothing here comes from hands-on use of the competitors. Anything a source did not say is marked **not documented**; anything secondhand or conflicting is marked **unverified**. No YouTube walkthroughs were used: the written docs answered the questions with more precision, and I could not watch video in this session.

Related: `08-styles-consistency-audit.md` (Kalima's own style inventory and naming), `01-wispr-flow-deep-inventory.md`, `11-design-language-and-motion-spec.md`.

---

## 0. The short version

1. **Nobody shows a true before and after.** Wispr's style picker shows four preview cards that describe each tone ("no capitals, less punctuation"), not a sample sentence ([Wispr blog](https://wisprflow.ai/post/personalized-style)). Willow describes tones in words only ([Willow help](https://help.willowvoice.com/en/articles/12864746-personalization-and-style-matching-on-ios)). Kalima's existing samples are already ahead; a spoken-input-versus-output pair would put it further ahead.
2. **Wispr's Styles are deliberately small.** They "only adjust capitalization, punctuation, and spacing" and do not change wording ([Wispr blog](https://wisprflow.ai/post/personalized-style)). Rewriting lives in a separate control, Auto Cleanup (None, Light, Medium, High), which sits on the same Style tab ([Wispr what's new, 24 Apr 2026](https://wisprflow.ai/whats-new)). Tone and amount of rewriting are two separate dials.
3. **Everyone who auto-switches publishes a priority ladder.** Spokenly: trigger word, then mode shortcut, then website, then app, then main mode ([Spokenly modes](https://spokenly.app/docs/modes)). VoiceInk: mode shortcut, then app or website, then default ([VoiceInk modes](https://tryvoiceink.com/docs/power-mode)). A rule can belong to only one mode ([VoiceInk triggers](https://tryvoiceink.com/docs/mode-triggers)). Predictability comes from that ladder, not from cleverness.
4. **A style is fixed when the take starts.** Wispr: "A dictation keeps the style it started with, even if you change the default mid-dictation" ([Wispr Styles setup](https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles)).
5. **Manual picks are either scoped or sticky, and the good ones say which.** Monologue: a mode chosen from the recorder "now stay[s] assigned to the current app or website" ([Monologue changelog, v1.5.1](https://www.monologue.to/changelog)). Superwhisper: "switches back from app activation mode to last manually selected mode" ([Superwhisper changelog, 2.7.0](https://superwhisper.com/changelog)). Wispr iOS: a keyboard pick lasts 15 minutes after the last dictation, then reverts ([Wispr Styles setup](https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles)).
6. **The active mode is shown in the recorder by name, and only in the bigger view.** Superwhisper shows the mode in the large window only ([Superwhisper switching](https://superwhisper.com/docs/modes/switching-modes)); in Super mode it shows the app or website context instead ([Superwhisper rec window](https://superwhisper.com/docs/get-started/interface-rec-window)). Spokenly's Notch shows the mode name on the left only when you have more than one mode ([Spokenly recording styles](https://spokenly.app/docs/macos/recording-styles)). Wispr's desktop docs describe **no** visible style indicator at all; you confirm by looking at the output ([Wispr Styles setup](https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles)).
7. **The pill shows sound, not words, by default.** Live words appear only with realtime models (Superwhisper, Spokenly, VoiceInk, Aqua). Wispr's bar is a status bubble: resting, recording, processing ([Wispr move and dock](https://docs.wisprflow.ai/articles/1790396454-move-and-dock-the-flow-bar-on-desktop)).
8. **What sits above or beside the pill is mostly notices with one or two actions.** Wispr: "Taking longer than usual…", "Something's not right" with Retry and Open History, "Transcript cancelled" with Undo ([Wispr slow or failed](https://docs.wisprflow.ai/articles/4984532368-fix-taking-longer-than-usual-and-transcription-errors)). Hover reveals a language picker ([Wispr what's new, 31 Mar 2026](https://wisprflow.ai/whats-new)) and a Transform wand when text is selected (same page, 1 May 2026). Willow: hover before dictating to switch microphone or languages ([Willow changelog, 19 Dec 2026](https://willowvoice.com/changelog)).

---

## 1. Product by product

### 1.1 Wispr Flow

**How styles are defined.** Four tones: Formal (capitals and punctuation), Casual (capitals, less punctuation), Very casual (no capitals, less punctuation; Personal only), Excited (more exclamation marks; Work, Email and Other) ([Wispr Styles setup](https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles)). Scope is formatting only, not wording ([Wispr blog](https://wisprflow.ai/post/personalized-style)). English only ([Wispr Styles setup](https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles); [Wispr features](https://wisprflow.ai/features)).

**Categories and how one is chosen.** Automatic, by the app you dictate into: Personal (consumer messengers), Work (workplace messengers, including Teams and Google Chat on the web), Email (including Outlook on the web), Other (everything else, including AI assistants and terminals). Google Chat inside Gmail uses Email ([Wispr Styles setup](https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles)). Context Awareness ranks six internal categories when they overlap: AI, Email, Work messaging, Personal messaging, Document, Other. In browsers the website decides the category; unrecognised sites fall back to the browser name; on Mac a change "may not register immediately" ([Wispr Context Awareness](https://docs.wisprflow.ai/articles/4678293671-feature-context-awareness)). The app list grows by changelog: Instagram, Discord and Signal added as personal, LinkedIn as work ([Wispr what's new, 31 Mar 2026](https://wisprflow.ai/whats-new)).

**Defaults.** Mac and Windows: every category Formal. Android and the iOS category layout: Personal Casual, the rest Formal ([Wispr Styles setup](https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles)).

**Small rule worth copying.** In messaging apps the style decides whether the final full stop survives: Formal keeps it, Casual and Very casual drop it ([Wispr Styles setup](https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles)).

**How you see which style applied.** No indicator is documented on desktop. The help article says to dictate a short phrase in a matching app and check the capitalisation and punctuation ([Wispr Styles setup](https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles)). Context Awareness has no visible indicator either ([Wispr Context Awareness](https://docs.wisprflow.ai/articles/4678293671-feature-context-awareness)).

**Override.** Desktop: not documented beyond changing the category's tone. iOS keyboard: a style switcher whose pick lasts 15 minutes after the last dictation, does not change the default, and is not cancelled by changing the default ([Wispr Styles setup](https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles); [Wispr what's new, iOS v1.46](https://wisprflow.ai/whats-new)). A take keeps the style it started with (same article).

**Rewriting is a separate dial.** Auto Cleanup has four levels (None, Light, Medium, High) on the Style tab, and the original is kept, with "Undo AI edit" in History ([Wispr what's new, 24 Apr 2026](https://wisprflow.ai/whats-new)). The default level is **unverified**: one docs page says Medium, another source says Light (search summary of [Wispr Auto Cleanup](https://wispr-knowledge-base.help.usepylon.com/articles/4136931124-how-to-use-auto-cleanup-beta), which returned 404 when fetched directly).

**Settings layout.** "Style" in the left sidebar; guided setup asks Personal, Work, Email, Other in that order; selections save immediately with no Save button; category tabs, each with a style card that opens a picker sheet; before personalisation is done, a "Make Flow sound like you" prompt replaces the cards while the tabs stay ([Wispr Styles setup](https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles)). Four preview cards, one per tone, with a one-line description, no sample text ([Wispr blog](https://wisprflow.ai/post/personalized-style)).

**The Flow Bar.**

- What it is: "a small floating bubble" showing resting, recording or processing ([Wispr move and dock](https://docs.wisprflow.ai/articles/1790396454-move-and-dock-the-flow-bar-on-desktop)).
- Look: a review describes a small dark pill at the bottom of the screen, condensing to a lozenge with a dotted waveform (search summary of [podfeet](https://www.podfeet.com/blog/?p=35585); the page returned 403, so **unverified**). A third-party design reference says the bar expands into white vertical bars that move with volume, stops animating when processing, and has no separate thinking indicator ([third-party Wispr UX reference](https://cdn.jsdelivr.net/npm/@agent-native/core@0.124.6/corpus/templates/clips/desktop/design-refs/wispr-ux.md); secondhand, **unverified**).
- Controls on the bar: cancel (X) and confirm/stop (■) in hands-free, a language picker ([Wispr move and dock](https://docs.wisprflow.ai/articles/1790396454-move-and-dock-the-flow-bar-on-desktop); [Wispr hands-free](https://docs.wisprflow.ai/articles/6391241694-use-flow-hands-free)). Plain push-to-talk "has no stop or cancel button on the Flow Bar" ([Wispr first dictation](https://docs.wisprflow.ai/articles/6409258247-starting-your-first-dictation)).
- Hover: language options pop up ([what's new, 31 Mar 2026](https://wisprflow.ai/whats-new)); with text selected, a wand icon applies a Transform (1 May 2026, same page).
- Position: drag to the left or right edge with drop zones shown; remembered; follows the cursor's display, not the focused window ([Wispr move and dock](https://docs.wisprflow.ai/articles/1790396454-move-and-dock-the-flow-bar-on-desktop)).
- Right-click: "Hide for 1 hour", available only when the bar is at rest, not during dictation, processing or an error (same article). Settings toggle "Show Flow Bar at all times" ([Wispr bar troubleshooting](https://docs.wisprflow.ai/articles/5002934560-why-is-the-wispr-bar-is-not-appearing-or-disappearing)).
- Shortcuts are ignored while stopping, processing, retrying or testing the mic; two presses within half a second cancel instead of pasting ([Wispr hands-free](https://docs.wisprflow.ai/articles/6391241694-use-flow-hands-free)).
- Time limit: warns at 19 minutes, stops at 20, "Transcription session ended." with Recover text (same article; [Wispr first dictation](https://docs.wisprflow.ai/articles/6409258247-starting-your-first-dictation)).

**Notices (Wispr's version of "what goes above the pill").** From [Wispr slow or failed](https://docs.wisprflow.ai/articles/4984532368-fix-taking-longer-than-usual-and-transcription-errors), [Wispr retry](https://docs.wisprflow.ai/articles/2503460374-retry-failed-transcriptions) and [Wispr first dictation](https://docs.wisprflow.ai/articles/6409258247-starting-your-first-dictation):

| Situation              | Text                                       | Actions                          |
| ---------------------- | ------------------------------------------ | -------------------------------- |
| Slow                   | "Taking longer than usual…"                | none documented                  |
| Failure or stall       | "Something's not right"                    | Retry, Open History              |
| New take while busy    | "Flow was processing your last transcript" | Cancel, Esc                      |
| Cancelled              | "Transcript cancelled"                     | Undo (re-transcribes and pastes) |
| Unclear audio          | "We couldn't hear you"                     | Select microphone, Troubleshoot  |
| Offline                | "Is your internet connected?"              | none                             |
| Mic unplugged mid-take | (notice)                                   | Insert (text so far)             |
| No text field          | "Select a textbox first, then dictate"     | (Copy)                           |
| Formatting failed      | "Formatting may be missing. Tap to retry"  | opens History                    |
| Wrong language         | "Speaking a different language?" card      | link to settings; Undo or Got it |

Paste failure copies the transcript, offers Paste or Copy, and saves to History; the Copy action disappears after five seconds ([Wispr text not pasting](https://docs.wisprflow.ai/articles/7971211038-fix-text-not-pasting-after-dictation), via search summary). Mic errors name the cause (unplugged, in use, blocked) and Flow warns at once when the mic hears nothing ([what's new, 1 May and 9 Oct 2026](https://wisprflow.ai/whats-new)). Notification categories can be muted one by one (31 Mar 2026, same page).

**Language.** One language per dictation, not per word; choosing languages limits the pool; one choice forces it; 23 languages can be identified from speech, others need explicit selection ([Wispr multiple languages](https://docs.wisprflow.ai/articles/3191899797-use-flow-with-multiple-languages)).

**Command mode.** Hold a separate shortcut, speak an instruction, release; with a selection it rewrites, reformats or translates; with none it writes at the cursor; results go in directly, or to a notification if no field is focused; no preview or undo is documented ([Wispr command mode](https://docs.wisprflow.ai/articles/4816967992-how-to-use-command-mode)).

### 1.2 Superwhisper

**Modes.** Presets: Default, Mail, Message, Note (AI processing with a Casual to Formal tone slider), Super (context aware), Voice to text (no AI), Code prompt, Custom (your own instructions plus Application, Copied text and Selected text context) ([Superwhisper modes](https://superwhisper.com/docs/modes)).

**Choosing.** Per-mode shortcut, a Change mode shortcut that cycles while the window is open, the menu bar, auto-activation by app and website, and deep links ([Superwhisper switching](https://superwhisper.com/docs/modes/switching-modes)). Browser auto-activation uses the focused tab of the frontmost browser ([changelog 1.31.3](https://superwhisper.com/changelog)). Priority between competing rules is **not documented**. After an app-triggered mode, it returns to the last manually selected mode ([changelog 2.7.0](https://superwhisper.com/changelog)). Picking a mode no longer starts a recording (1.41.2, same page).

**Indication.** Mode name in the large recording window; in Super mode, the current app or website instead; a context indicator lights when clipboard or selected text is captured ([Superwhisper rec window](https://superwhisper.com/docs/get-started/interface-rec-window)). Menu bar shows a checkmark on the active mode ([Superwhisper switching](https://superwhisper.com/docs/modes/switching-modes)). A blue check marks the mode chosen ([changelog 1.42.0](https://superwhisper.com/changelog)). Early versions showed model type, language and app state in the status text (1.16.4, same page).

**Settings layout.** Dictate page lists modes with name, linked apps and models; a green dot marks the active one; drag to reorder; right-click to Set Active, Duplicate, Delete. The editor runs Preset, Tone, Polish, Language, Voice model, Language model, Activate for apps, Shortcut, Advanced ([Superwhisper modes](https://superwhisper.com/docs/modes)). The newest release redesigned this: "modes as tabs, with one setup you can tune per app" ([changelog 3.9.0, 16 Dec 2026](https://superwhisper.com/changelog)).

**Recording window.** Classic, Mini or None ([essential settings](https://superwhisper.com/docs/get-started/essential-settings)). Main window: resize toggle, live waveform, mode display (click or hold ⌥⇧K to switch), Stop, Cancel; cancels under 30 seconds are immediate, longer ones ask to confirm; realtime transcript only with realtime models. Mini: can stay as an idle indicator; hover to change mode, start, or expand; while recording it shows the waveform and hover reveals Stop; right-click for Expand, Settings, History ([Superwhisper rec window](https://superwhisper.com/docs/get-started/interface-rec-window)). The system-audio waveform stays still by design (same page).

**State and error details from the changelog** ([Superwhisper changelog](https://superwhisper.com/changelog)): show the window immediately with an initialising state (1.45.1); a wave placeholder in Ready to "avoid UI popping" (1.19.17); processing progress (1.33.0); fixed "the processing animation showing briefly when a recording starts" (3.5.2); API errors shown in the window (1.30.1); no-audio warning (2.15.0); slow-connection warning (3.4.0); Mini pill drags smoothly and snaps (3.2.0).

### 1.3 Aqua Voice

**Styles.** No preset tone system documented. Custom Instructions in plain language under Style → Instructions, best written as separate rules with good and bad examples ([Aqua custom instructions](https://aquavoice.com/guide/custom-intructions)). One app-aware switch: Casual Messaging, which forces lowercase in Slack, iMessage and Discord ([same page](https://aquavoice.com/guide/custom-intructions); [Aqua changelog, 0.10.4](https://aquavoice.com/changelog)). Output matches the casing and spacing at the cursor ([changelog 0.10.0](https://aquavoice.com/changelog)). No indicator of what applied is documented.

**Indicator.** A Floating Bar; from 0.20.0 (22 Sep 2026) a Liquid Glass bar shows an orb and an audio waveform when listening; an optional Aqua Pet lives where the bar sits, sizes Small or Normal, can fade after 30 seconds, 5 or 10 minutes; "Keep pill at screen bottom" option ([Aqua changelog](https://aquavoice.com/changelog)). Realtime Mode shows words live and inserts them into the field ([Aqua realtime](https://aquavoice.com/guide/realtime-and-send-it)). States beyond listening are **not documented**.

**Language.** Auto-Detect in the language picker, not available in Realtime Mode ([changelog 0.3.0](https://aquavoice.com/changelog)).

### 1.4 Willow Voice

**Styles.** Per context: Casual messaging (Formal, Casual, Extremely casual), Work messaging and Email (Formal, Excited, Casual, each separate), Other as user-made app groups ([Willow help](https://help.willowvoice.com/en/articles/12864746-personalization-and-style-matching-on-ios)). Mac path: Style → Your writing (same page). "Pick a writing tone for each group of apps" and the Knowledge tab renamed Style ([Willow changelog, Nov and Dec 2026](https://willowvoice.com/changelog)). No sample output and no active-tone indicator documented ([Willow help](https://help.willowvoice.com/en/articles/12864746-personalization-and-style-matching-on-ios)).

**The Willow bar.** Option "Hide dictation bar when not recording" ([Willow help, hide bar](https://help.willowvoice.com/en/articles/10878591-how-do-i-hide-the-floating-bar-when-not-dictating)). From [Willow changelog](https://willowvoice.com/changelog): hover before dictating to switch microphone or languages (19 Dec 2026, Mac); countdown of the final 30 seconds (3 Dec 2026, Windows); click-through when a notification appears (3 Dec 2026, Mac); copy last transcript from the bar (Oct to Nov 2026, Mac); edge placement (early 2026); recover cancelled recordings (Jul 2026).

### 1.5 VoiceInk

**Modes ("Power Mode").** Each mode sets the transcription model, whether AI cleans up, and where output goes ([VoiceInk modes](https://tryvoiceink.com/docs/power-mode)). Triggers: apps, websites (Safari, Arc, Dia, Chrome, Comet, Edge, Brave, Opera, Vivaldi, Orion, Yandex; not Firefox), trigger words at the start or end, and per-mode shortcuts. Suggested groups (AI, Email, Messaging, Writing) add common apps in one click. Each app, website or word belongs to only one mode ([VoiceInk triggers](https://tryvoiceink.com/docs/mode-triggers)). Priority: mode shortcut, then app or website, then default ([VoiceInk modes](https://tryvoiceink.com/docs/power-mode)). Option+1 to 9 switches while recording ([VoiceInk switching](https://tryvoiceink.com/docs/switching-power-modes)).

**Recorder.** Notch (top of screen) or Mini (floating, movable); live text with realtime models ([VoiceInk general settings](https://tryvoiceink.com/docs/settings-general)). A search summary said the expanded Mini recorder shows the active mode's icon on a button at the right, and that an Auto-Restore option returns to previous settings after recording; I could not confirm either on the fetched pages, so both are **unverified**.

### 1.6 MacWhisper (dictation)

App Specific Prompts under Settings → Dictation: add running apps with +, pick a prompt per app ([MacWhisper app prompts](https://docs.macwhisper.com/article/31-app-specific-dictation-prompts)). Fallback, website rules and any indicator of which prompt applied are **not documented** (same page). The recording indicator is **not documented** ([MacWhisper dictation](https://docs.macwhisper.com/article/14-how-to-use-the-dictation-feature)). Dictation is only in the direct-download version (same page).

### 1.7 Monologue (by Every)

**Modes.** Default and Blazing Fast are named; custom modes take app and website (domain) activation lists; "Override default" makes a mode's instructions replace rather than add to the global instructions; advice to keep activation lists focused so modes do not compete ([Monologue modes](https://www.monologue.to/docs/personalize/modes-and-instructions)). Writing advice: describe the desired output, start with one instruction, put names in the dictionary (same page).

**Switching.** Tap right Shift while dictating to open the mode picker; arrow keys or 1 to 9 to choose ([Monologue modes](https://www.monologue.to/docs/personalize/modes-and-instructions); [changelog v1.0.66](https://www.monologue.to/changelog)). A pick from the Dot or recording controls stays assigned to the current app or website ([changelog v1.5.1](https://www.monologue.to/changelog)). How the active mode is displayed is **not documented**.

**Indicator.** Classic, Mini, and Dot, a recorder that "stays close to where you're writing", which can be hidden or turned off per app; idle indicator can be hidden; Dot hides during Apple Pay and App Store purchases; notes record in "a small pill at the top of your screen" that expands on hover ([Monologue changelog](https://www.monologue.to/changelog)). Errors: unreadable server responses now show the real error rather than "check your internet" (v1.5.3, same page). A user review reports it "sometimes … bugs out by switching the mode but then going to a default app" (search summary of the [App Store listing](https://apps.apple.com/app/id6755956193); **unverified** wording).

### 1.8 Spokenly

**Modes.** A mode bundles AI Instructions, dictation model, text model with fallback, output (Paste at cursor, Paste and send, Copy, History only) and context (clipboard, app name, window text, browser URL on some platforms). Activation: shortcut, trigger word, app, website (Mac only), or the mode picker in the recording window. Priority: trigger word, mode shortcut, website, app, main mode ([Spokenly modes](https://spokenly.app/docs/modes)).

**Recording display.** Panel (card at the bottom with waveform and live text; point at the mode to change it), Notch (strip around the notch, waveform right, one line of text under the notch, mode name on the left when there is more than one mode), Capsule (small capsule at the bottom; text replaces the waveform while you speak; hover to finish, cancel or choose a mode). Meeting notices always use Panel ([Spokenly recording styles](https://spokenly.app/docs/macos/recording-styles)).

### 1.9 Apple Dictation (baseline)

No floating pill. The text cursor itself is the indicator: "When the cursor is highlighted and pulsing" the Mac is ready; an abbreviated language label sits next to the cursor and can be clicked to switch; ambiguous words are underlined in blue with alternatives; stops after 30 seconds of silence; on Apple silicon you can type while dictating and the cursor stops pulsing while you type ([Apple: dictate on Mac](https://support.apple.com/guide/mac-help/mh40584/mac)).

### 1.10 Windows Voice Access (baseline)

A horizontal bar docked at the top of the screen. Mic states: Listening (button highlighted, "Listening…"), Sleep (not highlighted; only the wake command works), Off (crossed out). Recognised speech appears on the left in real time; command status in the centre; feedback confirms an action or explains an error, such as asking which direction to scroll; a mode label shows in commands or dictation mode ([Microsoft: get started with voice access](https://support.microsoft.com/en-us/topic/get-started-with-voice-access-bd2aa2dc-46c2-486c-93ae-3d75f7d053a4)).

---

## 2. Patterns side by side

| Product      | Style model                                                          | Auto by app        | Auto by website   | Priority published  | Manual pick scope                     | Shows active style                              | Before/after preview | Pill shows words           |
| ------------ | -------------------------------------------------------------------- | ------------------ | ----------------- | ------------------- | ------------------------------------- | ----------------------------------------------- | -------------------- | -------------------------- |
| Wispr Flow   | 4 tones × 4 categories, formatting only; Auto Cleanup level separate | yes                | yes (category)    | category order only | iOS: 15 min; desktop: not documented  | not documented                                  | descriptive cards    | no (status only)           |
| Superwhisper | modes (preset + prompt + models)                                     | yes                | yes               | not documented      | reverts to last manual after app mode | mode name in large window; app context in Super | not documented       | realtime models only       |
| Aqua Voice   | free-text instructions + Casual Messaging switch                     | casual switch only | not documented    | n/a                 | n/a                                   | not documented                                  | n/a                  | Realtime Mode (into field) |
| Willow       | tones per context and app groups                                     | yes                | not documented    | not documented      | not documented                        | not documented                                  | descriptions only    | not documented             |
| VoiceInk     | modes                                                                | yes                | yes (11 browsers) | yes                 | Option+1–9                            | icon on recorder (**unverified**)               | not documented       | realtime models only       |
| MacWhisper   | prompt per app                                                       | yes                | not documented    | n/a                 | not documented                        | not documented                                  | not documented       | not documented             |
| Monologue    | modes with instructions                                              | yes                | yes (domains)     | not documented      | sticks to app or site                 | not documented                                  | not documented       | not documented             |
| Spokenly     | modes                                                                | yes                | yes (Mac)         | yes                 | picker in window                      | mode name (Notch, if more than one mode)        | not documented       | live models only           |
| Apple        | none                                                                 | n/a                | n/a               | n/a                 | n/a                                   | language label at cursor                        | n/a                  | inserts directly           |
| Voice Access | dictation vs commands mode                                           | n/a                | n/a               | n/a                 | n/a                                   | mode label on bar                               | n/a                  | yes, on the bar            |

---

## 3. What this means for Kalima

Kalima today (from code, see `08-styles-consistency-audit.md`): five category tabs with three styles each on the Styles page; a separate pill row of five styles (Just my words, Email, Message, Notes, Prompt) switched with ⌘0 to ⌘4; chips above the pill (destination app, style) that appear as you start talking and leave when work starts; a status chip that replaces them while processing ("Polishing", "Completed", "Original kept", language switched, "quiet"). Two style vocabularies, one on the page and one on the pill, is the most likely cause of "sometimes it switches and I don't know why": the user can be in a Work messages app with "Casual" chosen on the page and see "Message" on the pill.

Competitors that feel predictable share four traits: one vocabulary everywhere, a published ladder, a style frozen at key-down, and a visible name for the result. Kalima can have all four and add the one thing nobody ships: a real before and after.

### 3a. The Styles page

One page, three bands, top to bottom. No tabs that wrap (the audit measured "Personal messages" wrapping at 980 px).

**Band 1: "How much should Kalima change your words?"** A three-step segmented control, separate from tone, as Wispr separates Auto Cleanup from Styles:

| Step | Label          | What it does                                                                   |
| ---- | -------------- | ------------------------------------------------------------------------------ |
| 1    | Just my words  | Transcript only: no rewording, only spoken punctuation and capitalisation      |
| 2    | Tidy (default) | Remove fillers, repeats and false starts; keep wording; apply tone             |
| 3    | Rewrite        | Tidy, then reshape for the destination (email layout, prompt structure, lists) |

Under it, one live pair, updating as the step changes: **You said** (a fixed raw sample with "um", a false start and a self-correction) and **Kalima writes**. This is the before and after no competitor shows.

**Band 2: "Where you write".** One row per category, stacked vertically, each row the same shape:

```
[icon] Work messages        Slack, Teams, Google Chat +4     [ Formal | Casual | Just my words ]
       "Hi team, the build is ready for review. Could you take a look before 3?"
```

- Left: category name (short: Personal, Work, Email, AI and code, Notes) and the first three detected app icons plus a count, clickable to open the app list.
- Right: the tone control for that category, as a segmented control, not a dropdown, so the current choice is always visible.
- Below: the sample sentence for that category in the chosen tone. Changing tone animates only the sample.
- No Save button; changes apply at once, as Wispr's do ([Wispr Styles setup](https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles)). A small "Applies to your next dictation" line confirms scope.

**Band 3: "App and website rules".** A table, empty until the user adds a rule or pins a style from the pill:

| App or website | Uses                       | Set by                    |
| -------------- | -------------------------- | ------------------------- |
| Slack          | Work · Casual              | You, from the pill, 3 Dec |
| chatgpt.com    | AI and code · Clear prompt | You                       |
| Linear         | Work · Formal              | Kalima (category)         |

- Each app or site belongs to exactly one rule, as VoiceInk enforces ([VoiceInk triggers](https://tryvoiceink.com/docs/mode-triggers)).
- "Set by" makes the source visible, which is the core of predictability.
- An "Add app" button lists running apps, as MacWhisper does ([MacWhisper app prompts](https://docs.macwhisper.com/article/31-app-specific-dictation-prompts)), plus a domain field for browsers.

**Footer: "Try it".** A text field where the user picks an app from a menu, presses the dictation key, and sees what Kalima would write there and which rule decided it. This replaces Wispr's "dictate a short phrase and check" advice with a direct answer.

### 3b. A predictable selection model

**The ladder.** Resolve once, at key-down, and never again during the take:

1. **This take only:** a style picked on the pill during this take.
2. **Your rule for this website** (browser domain).
3. **Your rule for this app.**
4. **The category's tone** (Kalima's app-to-category map).
5. **Everything else** tone.

Field-level adjustments (email subject line, single-line search boxes) refine the layout inside the chosen style; they never pick a different style.

**Rules that make the ladder trustworthy:**

- **Freeze at key-down.** Store the resolved `{app, domain, category, style, source}` on the take. Paste uses the stored value even if focus moved. Wispr documents the same rule ([Wispr Styles setup](https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles)).
- **One vocabulary.** The pill menu lists the same three styles the Styles page shows for the resolved category, plus "Just my words". Retire the separate ⌘0 to ⌘4 pill row, or map ⌘1 to ⌘3 to "this category's first, second and third style". The name on the pill, the page, and History must be the same string.
- **Mid-take picks apply to this take only** and then offer one follow-up chip after paste: "Always use Casual in Slack". That makes a pick sticky only when the user asks, avoiding Monologue's silent assignment and Superwhisper's silent revert. Changing the page never cancels an in-flight take.
- **Show the source on every surface.** Pill chip: app icon + "Work · Casual". History row: "Casual · from Slack (Work)" or "Casual · your rule for Slack" or "Casual · picked for this take". If a site was not recognised, say so: "Chrome (site not recognised) · Everything else".
- **Language.** Detect once per take, as Wispr does ([Wispr multiple languages](https://docs.wisprflow.ai/articles/3191899797-use-flow-with-multiple-languages)). Tone rules that are English-specific (dropping capitals, trailing full stop) must be marked as such on the page; for other languages, show "Tone applies to punctuation only" under the sample. When the detected language is not in the user's list, show the language chip with Undo (Wispr's card offers Undo or Got it, same article).
- **Trailing full stop rule.** Copy Wispr's: in chat apps Formal keeps the last full stop, Casual and Very casual drop it ([Wispr Styles setup](https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles)). It is the single most visible tone difference and cheap to do in code rather than in the prompt.
- **Undo the rewrite.** Keep the raw transcript on every take and offer "Paste what I said" (pill, after paste) and "Show original" (History), as Wispr's "Undo AI edit" does ([Wispr what's new, 24 Apr 2026](https://wisprflow.ai/whats-new)).

### 3c. The pill: states and what sits above it

**Structure.** Two layers, never more:

- **The pill:** fixed width per state family, bottom centre (or remembered edge). Contains only the sound visual, the cancel and stop controls (hands-free only), and a small state glyph.
- **The line above:** a single slot, one row high, holding at most one item at a time: either the context chips or one status chip or one notice. Never two rows, never a status chip and context chips together.

This single-slot rule is the structural fix for the "bar above the pill" glitch the owner reports: a second visual appearing above the pill after speaking. In the current code the status layer is held on its last value while it fades out (`lastStatusRef`) and the context chips, the enhancement chip and the language toast each have their own timers (`RecordingOverlay.tsx`, around lines 237 to 260 and 830 to 850). A slot driven by one state value, with one exit timer, cannot show an empty or stale chip. This diagnosis is from reading the code only; I did not reproduce the glitch.

**State by state.** Times are suggestions to be checked against the motion ratchet in `11-design-language-and-motion-spec.md`.

| #   | State             | When                                                          | Pill                                                                                                                                                       | Line above                                                                                                                                                                                                    | Actions                                                                                                                                                 | Leaves                                                  |
| --- | ----------------- | ------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------- |
| 0   | Resting           | idle, "keep on screen" on                                     | small dot or short capsule, no sound visual                                                                                                                | nothing; on hover: language and mic (as Willow, [changelog 19 Dec 2026](https://willowvoice.com/changelog), and Wispr's language picker, [what's new 31 Mar 2026](https://wisprflow.ai/whats-new))            | click starts hands-free                                                                                                                                 | on key-down                                             |
| 1   | Starting          | key-down until the mic delivers audio                         | full pill with a flat placeholder line (Superwhisper avoids "UI popping" with a wave placeholder, [changelog 1.19.17](https://superwhisper.com/changelog)) | nothing yet                                                                                                                                                                                                   | Esc cancels                                                                                                                                             | on first audio frame                                    |
| 2   | Listening         | audio flowing                                                 | live level bars                                                                                                                                            | context chips: `[app icon] Slack` and `Work · Casual`. If language is fixed to one non-default, add `العربية`. Max two chips                                                                                  | Esc cancels; style key opens menu; hands-free shows ■ and ×                                                                                             | on key-up or ■                                          |
| 2a  | Listening, quiet  | no sound above threshold for 3 s                              | bars flat, dimmed                                                                                                                                          | status: "Can't hear you. Check your mic"                                                                                                                                                                      | "Choose mic"                                                                                                                                            | when sound returns                                      |
| 2b  | Switching style   | style key pressed                                             | unchanged                                                                                                                                                  | menu replaces chips: this category's styles plus "Just my words", current one ticked, numbers 1 to 4                                                                                                          | number or arrows, Enter, Esc                                                                                                                            | on pick; chip then reads the new style with "This take" |
| 2c  | Near time limit   | final 30 s of the cap                                         | unchanged                                                                                                                                                  | status: "30 seconds left", counting down (Willow counts the last 30 s, [changelog 3 Dec 2026](https://willowvoice.com/changelog))                                                                             | none                                                                                                                                                    | at limit, goes to 3                                     |
| 3   | Working           | key-up until text is ready                                    | bars settle into a slow sweep, no spinner                                                                                                                  | status: "Writing it as Casual" (or "Writing your email", "Shaping your prompt", "Tidying up"). Plain transcripts with "Just my words" show nothing                                                            | Esc cancels                                                                                                                                             | on result                                               |
| 3a  | Slow              | working longer than 4 s                                       | unchanged                                                                                                                                                  | status: "Taking a little longer…" (Wispr uses "Taking longer than usual…", [Wispr slow or failed](https://docs.wisprflow.ai/articles/4984532368-fix-taking-longer-than-usual-and-transcription-errors))       | Esc cancels                                                                                                                                             | on result or failure                                    |
| 4   | Done              | text pasted                                                   | short tick, then folds                                                                                                                                     | status for 1.2 s: "Casual · Slack". If the rewrite changed the text: add "Undo" that pastes the raw words instead                                                                                             | Undo                                                                                                                                                    | fade; or to 4a                                          |
| 4a  | Done, pin offer   | a style was picked mid-take                                   | folded                                                                                                                                                     | status for 4 s: "Always use Casual in Slack?"                                                                                                                                                                 | "Yes"                                                                                                                                                   | timeout or click                                        |
| 4b  | Done, words kept  | rewrite skipped, failed or timed out                          | short tick                                                                                                                                                 | status for 1.6 s: "Pasted as you said it" with a quiet reason on hover ("The rewrite took too long")                                                                                                          | none                                                                                                                                                    | fade                                                    |
| 5   | Paste failed      | no focused field or paste blocked                             | small pill holds                                                                                                                                           | notice: "Copied. Press ⌘V to paste" (Windows: Ctrl+V). Wispr copies and offers Paste on failure, [Wispr text not pasting](https://docs.wisprflow.ai/articles/7971211038-fix-text-not-pasting-after-dictation) | "Paste"                                                                                                                                                 | 6 s, or on paste                                        |
| 6   | Cancelled         | Esc during listening or working                               | folds                                                                                                                                                      | notice for 4 s: "Cancelled"                                                                                                                                                                                   | "Undo" (re-runs the take from saved audio, as Wispr's Undo does, [Wispr hands-free](https://docs.wisprflow.ai/articles/6391241694-use-flow-hands-free)) | timeout                                                 |
| 7   | Error             | mic, model or engine failure                                  | pill in a muted error tint, no shake                                                                                                                       | notice naming the cause and the fix: "Mic unplugged. Using MacBook mic", "Model still loading. Try again in a moment", "Couldn't finish. Your audio is saved"                                                 | one action: "Retry", "Choose mic" or "Open History"                                                                                                     | 8 s, or on action                                       |
| 8   | Busy              | key pressed while a take is still working                     | unchanged                                                                                                                                                  | notice: "Still writing your last one" (Wispr: "Flow was processing your last transcript")                                                                                                                     | "Cancel it"                                                                                                                                             | on finish                                               |
| 9   | Language switched | language cycled with the shortcut, or a new language detected | unchanged                                                                                                                                                  | status for 1.4 s: the language name; for detected languages add "Undo"                                                                                                                                        | Undo                                                                                                                                                    | fade                                                    |

**Copy rules for the line above.**

- Two to four words for status, one short sentence for notices. One action at most. British English, no em dashes, Sentence case.
- The style name is always the same string as on the Styles page and in History.
- Never show a status that the user cannot act on for longer than 2 s, except "Taking a little longer…".
- Success is quiet: the paste itself is the main signal (the third-party Wispr reference describes the paste as the success signal, [secondhand](https://cdn.jsdelivr.net/npm/@agent-native/core@0.124.6/corpus/templates/clips/desktop/design-refs/wispr-ux.md)); the "Casual · Slack" confirmation exists to answer "which style did that use?", which no competitor answers on screen.

**Behaviour rules borrowed from competitors.**

- Ignore the dictation shortcut while working, and treat a second press within 0.5 s as cancel ([Wispr hands-free](https://docs.wisprflow.ai/articles/6391241694-use-flow-hands-free)).
- No right-click menu while listening, working or in error ([Wispr move and dock](https://docs.wisprflow.ai/articles/1790396454-move-and-dock-the-flow-bar-on-desktop)).
- Drag to an edge with visible drop zones; remember the edge; follow the cursor's display (same article).
- Let clicks pass through the line above while a notice shows ([Willow changelog, 3 Dec 2026](https://willowvoice.com/changelog)).
- Hide the pill in secure fields and during payment sheets (Monologue hides Dot during Apple Pay, [changelog v1.5.3](https://www.monologue.to/changelog)).
- Show the window immediately with a starting state rather than waiting for the mic ([Superwhisper changelog 1.45.1](https://superwhisper.com/changelog)), and never flash the working animation at the start of a take (fixed by Superwhisper in 3.5.2, same page).
- Live words in the pill only when the engine streams; otherwise show sound, not a fake transcript (Spokenly, [recording styles](https://spokenly.app/docs/macos/recording-styles); Superwhisper, [rec window](https://superwhisper.com/docs/get-started/interface-rec-window)).

---

## 4. Not verified, or not found

- Wispr Flow Bar visuals (dark pill, white bars, dotted waveform): from a blog I could not open (403) and a third-party compilation. Not in Wispr's own docs.
- Wispr's desktop override for a style mid-dictation: not documented anywhere I found.
- Wispr Auto Cleanup default level: sources conflict (Light or Medium); the source page returned 404.
- VoiceInk mode icon on the Mini recorder and Auto-Restore: from a search summary only.
- Monologue's active-mode display and the full built-in mode list: not documented.
- MacWhisper's recording indicator and prompt fallback: not documented.
- Aqua Voice states beyond listening, and any style indicator: not documented.
- Willow's desktop style indicator and defaults: not documented.
- Superwhisper's rule priority when two modes match: not documented.
- The Kalima "bar above the pill" diagnosis in 3c is from reading code, not from reproducing it.
- No competitor was used hands on; no video walkthrough was watched.
