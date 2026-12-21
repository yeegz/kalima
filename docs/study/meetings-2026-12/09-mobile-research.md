# Kalima on mobile: research input for a later plan

Study date: 21 December 2026. This is research input only. It gathers facts and options for a future Kalima mobile plan and does not make the plan. Nothing was built, installed or run on a phone.

How to read the tags:

- **[official]**: from the vendor's own site, help centre, changelog, store listing or developer documentation, with the URL next to it.
- **[third-party]**: press, review aggregators or community write-ups.
- **[code]**: read in this repository or in a crate under `~/.cargo/registry`.
- **[unverified]**: an inference, a figure from forums, or something no official page confirmed. Each one needs a device test or a document check before anyone relies on it.

Store ratings are from the US App Store listings as seen in mid-December 2026. Google Play pages did not render in the fetch tool, so **no Play Store rating in this document is confirmed**.

---

## 0. The ten things that matter most

1. **Every serious competitor is now on the phone, and most shipped in 2025 or 2026.** Wispr Flow iPhone (June 2025) and Android (February 2026), Monologue iPhone (February 2026), Aqua iOS (April 2026) and Android (October 2026), Willow Android (December 2026), Typeless Android (January 2026). Kalima is the only one in its group with no mobile app.
2. **On iOS, the keyboard is the product.** Every dictation competitor ships a custom keyboard. Most keyboards now try to record **inside the keyboard**, so the user stays in the app they are typing in. The old "jump to our app, then swipe back" flow survives as a fallback. iOS 26.4 broke automatic return to the previous app, and vendors now show "swipe right along the bottom edge" instructions.
3. **Apple has never documented microphone access for keyboards.** Its own guide still says custom keyboards "have no access to the device microphone". Developers report that in-keyboard recording uses a hidden WKWebView calling `getUserMedia`, and that it needs Full Access [unverified]. That is a review and stability risk, and a poor fit for a privacy-first brand.
4. **Local models cannot run inside an iOS keyboard.** Keyboard extensions have a small, undocumented memory ceiling. Superwhisper and Spokenly say plainly that in-keyboard recording works only with **cloud** models, and on-device dictation hands off to the main app. Kalima is local-only by principle, so its keyboard would have to hand off to the containing app, unless Apple's system speech service (which runs outside the extension) is good enough.
5. **Apple's on-device speech API does not do Arabic, with one possible exception.** An Apple engineer confirmed in January 2026 that `SpeechTranscriber` "erroneously listed Arabic as supported". `DictationTranscriber` uses the system dictation models, and Apple lists on-device Arabic dictation, so it may cover Arabic [unverified, test first]. Apple Intelligence (Foundation Models) still has **no Arabic** as of the iOS 27 launch.
6. **Kalima's best Arabic model fits in a phone app, but not in a keyboard.** `cohere-transcribe-2.0-nano` is about 528 MB with 9.34% Arabic WER (from `docs/study/03-languages-and-models.md`). Moonshine Arabic tiny (27 M parameters, about 110 MB F32) and base (62 M) are small enough to try anywhere [code].
7. **Android splits two ways.** Wispr, Aqua and Willow use a **floating bubble** over the user's existing keyboard, inserting text through an Accessibility service. Typeless and Gboard are a **full IME**. The bubble needs "Display over other apps" plus Accessibility, and Google Play treats non-accessibility use of that API as a declared, policed case.
8. **Phones cannot record other apps' calls.** Granola says it outright. So phone "meetings" mean in-person capture, plus Apple's own Phone-app call recording and Granola's built-in dialler. Wispr Notetaker on iPhone (November 2026) is in-person only.
9. **Nobody syncs phone and desktop without a server.** Wispr, Aqua and Monologue sync dictionary, notes and settings through their own cloud. Spokenly's "phone as a microphone for your computer" streams audio **through the Spokenly server**. A serverless, end-to-end encrypted, LAN-first link would be a real difference for Kalima.
10. **iOS process rules break Kalima's worker design.** Kalima runs every model in a child `--transcribe-worker` process [code]. App Store iOS apps cannot spawn child processes [unverified as a quoted rule, standard platform behaviour], so on iOS the engine must run in-process or in an extension. Model downloads (data, not code) are normal on the App Store, but they have to respect guideline 2.5.2 on executable code.

---

# Part A: competitor mobile apps

## A1. Snapshot

| Product           | iPhone form                                         | Android form                               | Watch                                   | Transcription                                                           | Phone meetings / notes                                 | Syncs with desktop                                   | Price (mobile)                                 | App Store rating |
| ----------------- | --------------------------------------------------- | ------------------------------------------ | --------------------------------------- | ----------------------------------------------------------------------- | ------------------------------------------------------ | ---------------------------------------------------- | ---------------------------------------------- | ---------------- |
| Wispr Flow        | Keyboard, records in place; app-jump fallback       | Floating "Flow Bubble" + Accessibility     | No                                      | Cloud                                                                   | Notetaker for iPhone (Nov 2026), in-person only        | Yes: account, dictionary, notes, Scratchpad          | Free weekly word cap; Pro $15/mo or $143.99/yr | 4.8 (about 22K)  |
| Superwhisper      | Keyboard + app; in-keyboard only with cloud models  | None                                       | No                                      | On-device or cloud, BYOK                                                | Not found                                              | **No**: "Modes and vocabulary are stored per device" | Pro $8.49/mo, $84.99/yr, $249.99 lifetime      | 4.4 (875)        |
| Aqua Voice        | Full keyboard with swipe; records in place          | Floating button + Accessibility (Oct 2026) | No                                      | Cloud                                                                   | Notetaker (3 free meetings)                            | Dictionary, replacements, instructions               | 2,000 free words; Pro $12.99/mo                | 4.5 (132)        |
| Spokenly          | Keyboard + "Background Dictation" with any keyboard | Yes                                        | **Yes**                                 | On-device (Parakeet, Cohere Q4, Whisper, Apple SpeechAnalyzer) or cloud | History                                                | Phone-as-mic via Spokenly server                     | Free local; Pro $15/mo                         | 4.4 (106)        |
| Willow            | Keyboard, in-keyboard since iOS 2.0 (24 Nov 2026)   | Floating mic (2 Dec 2026)                  | No                                      | Cloud                                                                   | Not found                                              | Pro includes Mac sync                                | Pro $15/mo                                     | 4.6 (about 1.1K) |
| Monologue (Every) | Keyboard, "native keyboard" since 1.3               | None found                                 | **Yes**                                 | Cloud                                                                   | Voice notes and meetings, speaker labels, Ask          | Dictionary, modes, settings; history optional        | 1,000 free words; Pro $14.99/mo                | 4.8 (316)        |
| VoiceInk          | Keyboard + app (app-jump implied by reviews)        | None                                       | No                                      | Local (Parakeet) or BYOK cloud                                          | Audio import via share sheet                           | Not documented                                       | Free in beta, one-time purchase later          | 4.3 (44)         |
| Typeless          | Keyboard (Hold to speak, translate)                 | **Full IME**                               | No                                      | Cloud, "zero cloud data retention"                                      | Not found                                              | Optional Cloud Sync                                  | Pro $30/mo or $12/mo yearly                    | 4.5 (905)        |
| Granola           | App (iPhone, iPad)                                  | App + Quick Settings tile                  | **Yes** (Jul 2026)                      | Cloud                                                                   | In-person + outbound calls via built-in dialler (iOS)  | Notes sync                                           | Mobile free on all plans                       | 5.0 (about 15K)  |
| Otter             | App                                                 | App                                        | No                                      | Cloud                                                                   | In-person, live transcript, Live Activity              | Account                                              | Pro $16.99/mo                                  | 4.8 (about 93K)  |
| Plaud             | App for the Plaud Note device                       | App                                        | No                                      | Cloud                                                                   | Hardware recorder, calls via vibration pickup          | Account, Plaud Desktop                               | Device $159; 300 min/mo free                   | 4.9 (about 25K)  |
| Apple (iOS 26/27) | System dictation                                    | n/a                                        | Live Rewind, Siri Recap (beta, English) | On-device for many languages, **Arabic included**                       | Voice Memos transcripts; Phone call recording to Notes | iCloud                                               | Free                                           | n/a              |
| Gboard            | n/a                                                 | System IME                                 | n/a                                     | On-device on Pixel 6+; Rambler (Gemini)                                 | n/a                                                    | Google account                                       | Free                                           | n/a              |

Sources: each row is expanded in A2 with URLs. All figures are [official] unless A2 says otherwise.

## A2. Per-product notes

### Wispr Flow

- **Launch dates.** iPhone on 2 June 2025 ([blog](https://wisprflow.ai/post/flow-on-iphone)). Android on 23 February 2026 ([TechCrunch](https://techcrunch.com/2026/02/23/wispr-flow-launches-an-android-app-for-ai-powered-dictation), [third-party]). iOS 18.3+, iPad and Vision Pro, no Watch ([App Store](https://apps.apple.com/us/app/wispr-flow-ai-voice-keyboard/id6497229487)).
- **Keyboard behaviour.** The docs say "The Flow keyboard records in place". It falls back to opening the app when in-keyboard dictation is off, when Lockdown Mode is on, or when Flow is already running in the background ([docs: iOS 26.4](https://docs.wisprflow.ai/articles/6269634092-adapting-to-ios-26-4)).
- **Changelog** ([whats-new](https://wisprflow.ai/whats-new)):
  - 31 March 2026: manual swipe-back for iOS 26.4.
  - 2 July 2026: auto-switchback restored, "including the iOS 27 beta".
  - 17 June 2026: Live Activity and Dynamic Island timer for every dictation.
  - 10 December 2026: "Continuous Dictation" lets you start in one app and finish in another.
- **Limits.** Recording auto-submits after 5 minutes. It continues for 3 seconds after the keyboard hides. Calls stop recording ([setup doc](https://docs.wisprflow.ai/articles/7453988911-set-up-the-flow-keyboard-on-iphone)).
- **Permissions.** Full Access is required. Microphone permission is granted inside the main app, because "keyboards can't show iOS permission dialogs".
- **Quick-launch surfaces** ([shortcuts doc](https://docs.wisprflow.ai/articles/1986921789-how-to-set-up-flow-shortcuts-for-iphone)):
  - Action Button and Back Tap.
  - A Control Centre toggle that works while locked.
  - A circular Lock Screen widget.
  - Shortcuts actions "Quick Dictation to Clipboard" and "Start or stop recording".
  - A Siri phrase.
- **Android** ([setup](https://docs.wisprflow.ai/articles/8858845757-setup-wispr-flow-on-android-android-settings)):
  - A Flow Bubble that needs "Display over other apps", which cannot be skipped, plus an Accessibility service to insert text.
  - A battery-optimisation exemption is recommended.
  - Hidden in password, banking and numeric fields. Falls back to the clipboard.
- **Notetaker for iPhone** (18 to 19 November 2026, free) ([blog](https://wisprflow.ai/post/notetaker-on-iphone)):
  - In-person only: "it doesn't record phone or video calls".
  - Runs while locked, with Lock Screen and Dynamic Island presence.
  - Can be started from a widget, Control Centre or the Action Button (3 December 2026).
- **Complaints** (App Store):
  - Having to reopen the app and swipe back.
  - iPad external-keyboard conflicts.
  - Lost voice notes.
  - Slow support.
  - Android bubble killed by battery optimisation (G2 reviews) [third-party, unverified].

### Superwhisper

- **Platforms.** iOS 26+ on iPhone and iPad, no Watch ([App Store](https://apps.apple.com/us/app/superwhisper/id6471464415)).
- **Keyboard behaviour** ([docs](https://superwhisper.com/docs/get-started/ios)):
  - With cloud models, the keyboard records without opening the app.
  - Otherwise "Superwhisper may open when you tap record", and recording continues in the main app.
  - "Recording inside the keyboard ends when you leave the app or hide the keyboard."
- **Sync.** None yet. Action Button and Siri shortcut are supported.
- **Complaints:**
  - Older phones cut off at about 2 minutes.
  - No pause button.
  - Fewer models than on macOS.
- **Demo.** An official Shortcuts video with chapters is listed in A8.

### Aqua Voice

- **iOS** ([App Store](https://apps.apple.com/us/app/aqua-voice-ai-voice-keyboard/id6759074969)):
  - iPhone only, iOS 26+. A full keyboard with swipe typing: "never leave the app you are in".
  - Quick Dictation on the Action Button.
  - Notetaker for in-person meetings, which keeps running when locked.
- **Android** ([aquavoice.com/android](https://aquavoice.com/android)). A floating button that inserts text through Accessibility. Android 10+, with no Android Go.
- **Sync.** "Your custom dictionary, replacements, and instructions sync between your phone and desktop."

### Spokenly

- **Platforms.** iPhone, iPad, Apple Watch (watchOS 10+), Android, Mac, Windows and Linux ([App Store](https://apps.apple.com/us/app/spokenly-voice-to-text-ai/id6740315592)).
- **iOS keyboard** ([spokenly.app/iphone](https://spokenly.app/iphone)). A keyboard plus **Background Dictation** that works with any keyboard.
  - Background Dictation starts from the Action Button, Back Tap or AssistiveTouch.
  - With Full Access, "the keyboard records by itself for supported cloud models and hands other dictations to the Spokenly app".
  - Without Full Access, a Live Activity and Background Dictation copy the result to the clipboard.
- **On-device models.** Parakeet, Cohere Transcribe Q4, Nemotron, Whisper and Apple SpeechAnalyzer. Free, no account. This is the closest competitor to Kalima's local-model stance on a phone.
- **Phone as microphone** ([docs](https://spokenly.app/docs/mobile-dictation)). The phone, Watch or a browser page streams audio "through the Spokenly server", which passes it on without storing it. The **computer's** model transcribes.
  - A 5-second timeout falls back to the computer's microphone.
  - One phone at a time. Idle disconnect after 1 hour by default.
  - When the computer is offline, the iPhone transcribes and saves to History.
- **Complaints:**
  - The keyboard jumps to the app unexpectedly.
  - The record button freezes until a restart.
  - Local models are slow on old devices.

### Willow

- **iOS.** Launched 12 November 2025 ([TechCrunch](https://techcrunch.com/2025/11/12/willows-voice-keyboard-lets-you-type-across-all-your-ios-apps-and-actually-edit-what-you-said), [third-party]). iOS 2.0 on 24 November 2026 added in-keyboard dictation and swipe typing ([video](https://www.youtube.com/watch?v=xPjZJJxF-44)).
- **Android.** A floating mic, launched 2 December 2026 ([video](https://www.youtube.com/watch?v=OPH1ZaMxhTg)).
- **Complaints** ([App Store](https://apps.apple.com/us/app/willow-dictation-ai-keyboard/id6753057525)):
  - Crashes.
  - Long dictations lost.
  - Return-to-app always going to Messages.
  - Battery drain from constant background audio (MakeTechEasier) [third-party].

### Monologue (Every)

- **Platforms.** iPhone, iPad and Apple Watch. v1.0 shipped on 16 February 2026 ([changelog](https://www.monologue.to/changelog/2026-02-16-monologue-comes-to-iphone)).
- **Keyboard** ([App Store](https://apps.apple.com/us/app/monologue-smart-dictation/id6755956193)). v1.3 brought a native keyboard that dictates without opening the app, plus Lock Screen and Dynamic Island controls.
- **Notes.** Voice notes and meetings from iPhone or Watch, with speaker labels and Ask. Watch notes upload without opening the iPhone app. Notes are exposed through an API, a CLI and MCP. Audio stays on the recording device.

### VoiceInk

- **Platforms.** iOS 17+ ([App Store](https://apps.apple.com/us/app/voiceink-ai-dictation/id6751431158)), free during the beta ([tryvoiceink.com/ios](https://tryvoiceink.com/ios)).
- **Features.** Local Parakeet, BYOK cloud, Shortcuts, and audio import from the share sheet.
- **Complaints.** Reviews mention "several swipes" to get back to the messaging app, which means an app-jump flow.

### Typeless

- **iOS.** A keyboard on iOS 16.1+, iPad from 2.14 ([App Store](https://apps.apple.com/us/app/typeless-ai-voice-keyboard/id6749257650)).
- **Android.** A full IME, launched 20 January 2026 ([video](https://www.youtube.com/watch?v=0Zb8AieP7I4)).
- **Processing.** Cloud with "zero cloud data retention". History stays on the device ([typeless.com](https://www.typeless.com/)).
- **Complaints:**
  - Over-rewriting and paraphrasing.
  - Swapping jargon.
  - Long recordings stopping early.

  These complaints map directly onto Kalima's "verbatim vs enhanced" indicator.

### Granola

- **Platforms.** iPhone, iPad, Watch (28 July 2026, [TechCrunch](https://techcrunch.com/2026/07/28/granola-launches-an-apple-watch-app/)) and Android ([blog](https://www.granola.ai/blog/introducing-granola-for-android)).
- **Calls.** "Phones don't let apps capture audio from other apps, so Granola can't transcribe virtual meeting calls on mobile." Outbound calls go through its own dialler on iOS ([docs](https://docs.granola.ai/help-center/ios/getting-started)).
- **Capture surfaces.** Live Activity on iOS. An ongoing notification and a Quick Settings tile on Android.
- **Price.** Mobile is free on all plans ([pricing](https://www.granola.ai/pricing)).

### Otter

- **Platforms** ([App Store](https://apps.apple.com/us/app/otter-transcribe-voice-notes/id1276437113)):
  - One-tap in-person recording with a live transcript.
  - Bluetooth and AirPods input.
  - A Siri Shortcut and a widget.
  - A Live Activity with pause, resume and stop on the Lock Screen.
- **Complaints:**
  - Features moved to the Business plan.
  - Cannot record calls on iOS.

### Plaud

- **Hardware.** Plaud Note is $159 ([product](https://www.plaud.ai/products/plaud-note-your-professional-ai-note-taking-solution)).
- **App** ([App Store](https://apps.apple.com/us/app/plaud-ai-notetaker/id6450364080), [release notes](https://plaud.ai/pages/plaud-release-notes)):
  - AutoFlow transcribes automatically.
  - Plaud Desktop records meetings without a bot.
  - Whether the app records with the phone alone is [unverified].

### Apple (system)

- **Dictation.** Processed on the iPhone in many languages with no internet needed, except in search fields. Auto-punctuation. Stops after 30 seconds of silence ([support](https://support.apple.com/guide/iphone/dictate-text-iph2c0651d2/ios)).
- **Arabic** ([feature availability](https://www.apple.com/ios/feature-availability/)):
  - Dictation and on-device dictation: **yes**.
  - Auto-punctuation, Apple Intelligence and Call Transcription: **not listed**.
  - Call Recording: yes.
- **Call recording.** Recordings go to Notes, and Apple Intelligence adds summaries in supported languages ([support 121583](https://support.apple.com/121583)).
- **Watch Series 12 / Ultra 4.** "Live Rewind" (the last 15 seconds as text) and "Siri Recap" (an ambient conversation summary). Both are beta and English-only [third-party, unverified].

### Gboard and Google

- **Voice typing** ([support](https://support.google.com/gboard/answer/11197787)). On Pixel 6+, "The text you speak stays on your device", except for Fix it and detailed edits. It has voice commands and language auto-switching.
- **Rambler** ([support](https://support.google.com/gboard/answer/17468539)). Gemini dictation that removes fillers and takes voice rewrites.
  - Pixel 11, then Pixel 10 from about November 2026.
  - Languages **include Arabic**, with mid-sentence switching.
  - Offline gives basic cleanup only.
  - This is the strongest on-device Arabic dictation competitor on Android.
- **Google AI Edge Eloquent.** A free, offline-first iOS dictation app, April 2026 [third-party, unverified].

## A3. How competitors work around the iOS keyboard rules

Apple's archived extension guide says custom keyboards "have no access to the device microphone, so dictation input is not possible" ([Apple](https://developer.apple.com/library/archive/documentation/General/Conceptual/ExtensibilityPG/CustomKeyboard.html)). The table below lists the patterns competitors use instead.

| Pattern                            | How it works                                                                                                                                                                                                  | Who                                                                                               | Cost                                                                                                                                                                                                                                                                                                                                      |
| ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| P1. Jump to the app and back       | The keyboard opens the containing app (URL scheme), which records with the `audio` background mode. The user swipes back, and the result returns through an App Group.                                        | VoiceInk; fallback for Wispr, Superwhisper, Spokenly, Monologue                                   | iOS 26 blocks `open()` from a keyboard without Full Access. An Apple DTS engineer said "the change is intentional" ([forum 812091](https://developer.apple.com/forums/thread/812091)). iOS 26.4 broke automatic return, so vendors show swipe instructions. Guideline 4.4.1 says keyboards must not "Launch other apps besides Settings". |
| P2. Keep the mic warm              | After one jump, the containing app keeps an `AVAudioSession` alive in the background. Later dictations are started by the keyboard through Darwin notifications and App Group flags.                          | Older Wispr "Flow session" with a timeout choice [unverified]; Willow                             | Battery drain complaints. Critics say it leaves the mic available between dictations (FB24570791 in [forum 843118](https://developer.apple.com/forums/thread/843118)). Apps are reportedly killed within seconds in some cases ([forum 800500](https://developer.apple.com/forums/thread/800500)).                                        |
| P3. Record inside the keyboard     | A hidden 1x1 WKWebView calls `getUserMedia`; requires Full Access [unverified].                                                                                                                               | Wispr, Aqua, Willow 2.0, Monologue 1.3, Raycast; Superwhisper and Spokenly with cloud models only | Undocumented. Apple may close it. The keyboard memory ceiling rules out local models.                                                                                                                                                                                                                                                     |
| P4. Dictation without the keyboard | Action Button, Back Tap, AssistiveTouch or Control Centre start an `AudioRecordingIntent`. A Live Activity shows the state. The text goes to the clipboard, or is inserted when the keyboard is also present. | Spokenly "Background Dictation", Wispr "Quick Dictation to Clipboard"                             | One extra paste step. The Live Activity is mandatory (see B2).                                                                                                                                                                                                                                                                            |
| P5. Full keyboard with typing      | The keyboard is a complete QWERTY with swipe, so it remains useful without Full Access.                                                                                                                       | Aqua, Willow 2.0, Spokenly "Full" layout                                                          | Large engineering surface (autocorrect, 29 locales, RTL). Guideline 4.4.1 requires keyboards to "Provide keyboard input functionality" and "Remain functional without full network access and without requiring full access".                                                                                                             |

**Memory ceiling.** Apple does not publish the number. A December 2023 forum post calls it "an open secret" ([forum 743534](https://developer.apple.com/forums/thread/743534)). Folklore figures range from about 30 MB (2015) through about 48 to 70 MB to about 120 MB on iOS 17+ [unverified]. Flutter's docs advise against putting UI in an extension unless it has "at least 100MB of memory" ([Flutter](https://docs.flutter.dev/platform-integration/ios/app-extensions)). The only safe plan is to measure with jetsam reports on real devices.

## A4. Android approaches

| Approach                                   | Examples                        | Needs                                                                                                         | Pros                                                                                                            | Cons                                                                                                                                                                                                            |
| ------------------------------------------ | ------------------------------- | ------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Floating bubble over any keyboard          | Wispr Flow Bubble, Aqua, Willow | `SYSTEM_ALERT_WINDOW` (display over other apps), an Accessibility service to insert text, a battery exemption | Keeps the user's keyboard (Gboard, Samsung). One small surface to build.                                        | Play's Accessibility declaration and prominent-disclosure rules ([Play policy](https://support.google.com/googleplay/android-developer/answer/10964491)). OEM battery killers. Can't insert in password fields. |
| Full IME (`InputMethodService`)            | Typeless, Gboard                | Be the selected keyboard. `RECORD_AUDIO` granted to the app.                                                  | A first-class place for the mic, no Accessibility needed. An IME window counts as visible UI for audio capture. | Must be a good typing keyboard in every locale, or users switch back. Large surface.                                                                                                                            |
| Quick Settings tile + ongoing notification | Granola                         | `TileService`; a `microphone` foreground service started from a visible UI                                    | Good for meetings and voice notes                                                                               | Not a dictation surface by itself                                                                                                                                                                               |

Android audio rules that matter ([sharing audio input](https://developer.android.com/media/platform/sharing-audio-input)):

- Since Android 9, only apps "running in the foreground (or a foreground service)" can capture. Others receive silence.
- "Two ordinary apps can never capture audio at the same time." Accessibility services are privileged and can share input when their UI is on top.

## A5. Meetings and voice notes on the phone

- **Capture is in-person only.** Phones do not let apps capture audio from other apps (Granola docs, above). The workarounds are:
  - Granola's built-in dialler, which records outbound calls on iOS.
  - Apple's Phone-app call recording, saved to Notes.
  - Hardware: Plaud's vibration pickup.
- **Common surfaces:**
  - A Live Activity on the Lock Screen and Dynamic Island with a timer and stop button (Wispr Notetaker, Otter, Granola).
  - Starts from the Action Button, Control Centre and widgets.
  - "Keeps recording when locked."
  - Offline capture that processes once back online (Wispr).
- **All competitors process meetings in the cloud.** Monologue keeps audio on the recording device but sends text to its service. Nobody offers fully on-device phone meeting minutes in Arabic.

## A6. Apple Watch

- **Who ships it.** Spokenly, Monologue and Granola. Wispr, Aqua, Willow, Otter and Superwhisper do not.
- **What the Watch does.** It works as a remote start for voice notes, with the phone in a pocket. Spokenly routes Watch audio through the paired iPhone and can send it on to the Mac. Monologue uploads Watch notes without opening the iPhone app.

## A7. What reviews say, and what that means for Kalima

| Complaint seen across apps                                                                                             | Opportunity for Kalima                                                                                                                                  |
| ---------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Reopen the app and swipe back every time (Wispr, VoiceInk, Willow)                                                     | Make the handoff as short as possible. Offer a keyboard-free route (Action Button + Live Activity + clipboard) as a first-class option, not a fallback. |
| Long dictations lost, recordings cut at 2 to 10 minutes (Superwhisper, Willow, Typeless, Wispr's 5-minute auto-submit) | Write audio to disk first (the desktop study's rule, `05-technical-architecture.md`). No hard cap. Recovery of an unfinished take.                      |
| Over-rewriting, swapped jargon (Typeless)                                                                              | Kalima's verbatim/enhanced indicator and per-style rules carry straight over.                                                                           |
| Battery drain from a warm mic (Willow)                                                                                 | Never hold the mic between dictations. Show an honest status.                                                                                           |
| Android bubble killed by battery optimisation (Wispr)                                                                  | IME-first on Android, or a bubble with clear OEM-specific guidance (see B3).                                                                            |
| Subscription creep (Otter Business moves, word caps)                                                                   | Free, no account, no caps.                                                                                                                              |

## A8. Official demo videos worth frame-by-frame study

| Video                                                                                                                                        | Date, length        | Moments to study                                                                                                         |
| -------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| [Superwhisper: How to Use Shortcuts with the iOS App](https://www.youtube.com/watch?v=lvVqLbUkdsA)                                           | 23 Apr 2026, 5:34   | 0:00 keyboard dictation; 1:58 Shortcut and Action Button; 3:44 combining methods; 4:15 configuration (official chapters) |
| [Willow: Voice Typing on iPhone Without Switching Apps, iOS 2.0](https://www.youtube.com/watch?v=xPjZJJxF-44)                                | 24 Nov 2026, 0:22   | Whole clip: mic press, listening state, checkmark, text landing, swipe typing. Step through every frame.                 |
| [Wispr Flow: Introducing Notetaker for iPhone](https://www.youtube.com/watch?v=gYpp2JzC1iM)                                                  | 18 Nov 2026, 1:19   | Start of in-person capture, Lock Screen and Dynamic Island states, the summary reveal                                    |
| [Wispr Flow for iPhone](https://www.youtube.com/watch?v=0bB8_-wOmLs)                                                                         | 3 Jun 2025, 1:23    | The original app-jump flow, useful as the "before" picture                                                               |
| [Aqua Voice is live on iOS](https://www.youtube.com/watch?v=qDCdHsm8YMc)                                                                     | 9 Apr 2026, 1:54    | Voice-edit commands ("Translate to Spanish", "Condense this") inside the keyboard                                        |
| [Monologue: Introducing Monologue Notes](https://www.youtube.com/watch?v=qeYtwxjP3tg)                                                        | 21 Apr 2026, 0:58   | Apple Watch start with the phone in a pocket                                                                             |
| [Willow for Android](https://www.youtube.com/watch?v=OPH1ZaMxhTg) and [Typeless Android launch](https://www.youtube.com/watch?v=0Zb8AieP7I4) | Dec 2026 / Jan 2026 | Floating mic against a full IME, side by side                                                                            |

Only the Superwhisper video has official chapters. The others are short enough to step through. The ScreenCastsONLINE preview of Superwhisper ([video](https://www.youtube.com/watch?v=oLuXTokAkc4), [third-party]) shows the iOS 26.4 swipe-back and the Dynamic Island state.

---

# Part B: technical options for Kalima mobile

## B1. Framework choice

### What must be native whatever the framework

These surfaces have no web or cross-platform runtime. Apple and Google only offer them as native targets.

| Surface                                                            | Native target                                   | Why                                                                                                                                                           |
| ------------------------------------------------------------------ | ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| iOS keyboard                                                       | Keyboard extension (Swift, UIKit or SwiftUI)    | Separate process with a tight memory ceiling. No WebView-based UI framework belongs there.                                                                    |
| Live Activity, Dynamic Island, Lock Screen and Home Screen widgets | WidgetKit/ActivityKit extension (SwiftUI)       | A webview cannot run in a widget (Tauri [issue 9766](https://github.com/tauri-apps/tauri/issues/9766))                                                        |
| Control Centre control, Action Button, Shortcuts, Siri             | App Intents (Swift) inside the app              | `AudioRecordingIntent` lives in Swift                                                                                                                         |
| Share extension (import audio)                                     | Share extension                                 | Flutter can host UI there; Tauri needs a third-party plugin ([tauri-plugin-mobile-sharetarget](https://docs.rs/crate/tauri-plugin-mobile-sharetarget/latest)) |
| Watch app                                                          | watchOS app (SwiftUI)                           | No cross-platform option worth considering                                                                                                                    |
| Android keyboard                                                   | `InputMethodService` (Kotlin, Views or Compose) | System-bound service                                                                                                                                          |
| Android bubble, Quick Settings tile, foreground service            | Kotlin                                          | Services and overlays                                                                                                                                         |

So every option is really "shared core + native shells". The question is what the main app UI is written in.

### Main-app options

| Option                                                              | Status in late 2026                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | Reuse of Kalima                                                                                                                                                                                  | Fit                                                                                                                                                                                                                                                |
| ------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Tauri 2 mobile** (same Rust + React)                              | Stable since 2 October 2024. At release the team was "not completely happy about the developer experience", and "On mobile not all of the official plugins are supported" ([Tauri 2.0 blog](https://v2.tauri.app/blog/tauri-20/)). Native code goes in Swift and Kotlin mobile plugins ([docs](https://v2.tauri.app/develop/plugins/develop-mobile/)); "native commands are scheduled on the main thread" on Android. One 2026 developer report is positive about workflow and calls Rust compile times the pain point ([newsletter](https://jlw-newsletter.pages.dev/jlw-2026-01-26-tauri.html), [third-party]). | Highest. React pages, i18n (29 locales, RTL), Zustand stores and Rust managers. Desktop already gates autostart, global-shortcut, single-instance and updater off mobile in `Cargo.toml` [code]. | Good for the main app (History, Dictionary, Styles, Models, Meetings). The keyboard, widgets and intents are still separate native targets linked to a shared Rust static library, and Tauri's generated Xcode project has to be extended by hand. |
| **Native Swift/SwiftUI + Kotlin/Compose over a Rust core (UniFFI)** | UniFFI v0.32.0 (30 June 2026). Mozilla uses it in Firefox mobile. Still "a long way from a 1.0 release" but "ready for production use" ([changelog](https://raw.githubusercontent.com/mozilla/uniffi-rs/main/CHANGELOG.md), [repo](https://github.com/mozilla/uniffi-rs)).                                                                                                                                                                                                                                                                                                                                        | Rust core reused. UI rewritten twice. The i18n strings can be exported from the existing JSON.                                                                                                   | Best platform feel (Liquid Glass, Live Activities, keyboard). Highest UI cost.                                                                                                                                                                     |
| **Flutter + Rust core** (flutter_rust_bridge)                       | Mature. Extensions must be native. Flutter UI only in roomy extensions such as Share ([docs](https://docs.flutter.dev/platform-integration/ios/app-extensions)).                                                                                                                                                                                                                                                                                                                                                                                                                                                  | Rust core reused. UI rewritten once.                                                                                                                                                             | One UI codebase. A third language in the project. The owner already ships Flutter (Bupples), which lowers the learning cost.                                                                                                                       |
| **React Native + Rust core** (UniFFI via a JSI wrapper)             | Mature. sherpa-onnx has an RN SDK rated production-ready on iOS and Android ([react-native-sherpa-onnx](https://github.com/XDcobra/react-native-sherpa-onnx), [third-party])                                                                                                                                                                                                                                                                                                                                                                                                                                      | Some React component knowledge carries over. Tauri-specific code does not.                                                                                                                       | Middle ground. Less natural than Tauri for reusing Kalima's React code verbatim.                                                                                                                                                                   |

### Which Kalima code survives on a phone

Read from `src-tauri/src` and `Cargo.toml` [code]:

| Module                                                                                                                 | On mobile                   | Notes                                                                                                                                                                                                                                                                                                                                                                                    |
| ---------------------------------------------------------------------------------------------------------------------- | --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `transcribe-cpp` engine                                                                                                | Likely, needs a build spike | `transcribe-cpp-sys` treats `ios` as Apple, so Metal can apply (`bindings/rust/sys/build.rs` line 126). The upstream README lists Swift/ObjC bindings but documents no iOS or Android build ([repo](https://github.com/handy-computer/transcribe.cpp)). ggml itself runs on Android CPU. [unverified until `cargo build --target aarch64-apple-ios` and `aarch64-linux-android` succeed] |
| `engine_supervisor` (child `--transcribe-worker`)                                                                      | **No** on iOS               | iOS apps cannot spawn worker executables. Needs an in-process engine with careful memory release, or a separate Android `:engine` service process.                                                                                                                                                                                                                                       |
| `handy-recorder` / `handy-cpal`                                                                                        | Partly                      | cpal supports CoreAudio on iOS and AAudio on Android in principle. The iOS audio session (category, interruptions, routes) has to be native Swift anyway. [unverified]                                                                                                                                                                                                                   |
| Silero VAD, chunker (`audio_toolkit/chunking.rs`)                                                                      | Yes                         | Pure Rust plus the model file                                                                                                                                                                                                                                                                                                                                                            |
| Dictionary with Arabic variant folding (`dictionary.rs`), snippets, filler rules                                       | Yes                         | Portable logic. The core of "same words on every device".                                                                                                                                                                                                                                                                                                                                |
| Styles (`kalima_styles.rs`), language routing (`language_routing.rs`)                                                  | Yes, logic only             | Per-app rules need a new signal: the host app's bundle ID is not given to keyboards in general [unverified]. The keyboard sees only the text field traits.                                                                                                                                                                                                                               |
| History (`rusqlite`, `history.db`)                                                                                     | Yes                         | SQLite works on both. Add-only migrations help sync.                                                                                                                                                                                                                                                                                                                                     |
| `llm_client.rs`, `local_llm.rs`                                                                                        | Partly                      | BYOK cloud works. Loopback discovery of Ollama is meaningless on a phone. LAN discovery of the user's desktop LLM is a possible new feature.                                                                                                                                                                                                                                             |
| `apple_intelligence.rs` + Swift bridge                                                                                 | Port                        | FoundationModels exists on iOS 26+. The same 4,096-token limit applies.                                                                                                                                                                                                                                                                                                                  |
| Hotkeys (`handy-keys`, `rdev`), paste transactions (`enigo`), caret overlay, tray, `frontmost.rs`, `screen_context.rs` | No                          | Desktop only. Replaced by the keyboard, intents and the Live Activity.                                                                                                                                                                                                                                                                                                                   |
| Model downloads (`hf-hub`)                                                                                             | Yes, with changes           | Use background `URLSession` and Android `WorkManager`. Exclude models from iCloud backup.                                                                                                                                                                                                                                                                                                |

## B2. iOS details

### Keyboard extension

- **Info.plist.** `RequestsOpenAccess` is off by default. Turning it on (Full Access) grants network, the shared App Group container and the pasteboard. Secure fields and phone pads always fall back to the system keyboard, and host apps can refuse custom keyboards ([Apple archive guide](https://developer.apple.com/library/archive/documentation/General/Conceptual/ExtensibilityPG/CustomKeyboard.html)).
- **App Groups.** Needed for the keyboard and the app to share settings, dictionary and results. The iOS 26 change that blocks opening the containing app without Full Access is tied to the App Group container ([forum 812091](https://developer.apple.com/forums/thread/812091)). In practice Full Access is required for any voice keyboard. The App Store rule that the keyboard must still work without it ([guideline 4.4.1](https://developer.apple.com/app-store/review/guidelines/)) means typing must work with Full Access off.
- **Microphone.** Not documented for keyboards. In-keyboard recording relies on the WKWebView trick [unverified]. A local-first Kalima keyboard would do one of these:
  - (a) Hand off to the containing app for recording and transcription (pattern P1).
  - (b) Use `DictationTranscriber` if it can be fed audio from the keyboard. The model runs in a system process, so memory is not the issue, but mic access still is [unverified].
  - (c) Use the hidden-WebView capture plus a tiny on-device model (Moonshine tiny 27 M, whisper-tiny), accepting the review risk.
- **Memory.** Undocumented (see A3). Even Moonshine tiny Arabic F32 (about 110 MB on disk [code]) is probably too large. Q8 or Q4 quantisation would be needed, and it should be measured.

### Recording in the containing app

- **Background audio.** `UIBackgroundModes` `audio` lets recording continue after the app is backgrounded or locked, as long as recording started while the app was in the foreground. App Review limits background modes to "their intended purposes" ([guideline 2.5.4](https://developer.apple.com/app-store/review/guidelines/)). iOS shows the orange microphone indicator.
- **`AudioRecordingIntent`** (iOS 18+). Apple's documentation says: "you must start a Live Activity when you begin the audio recording and keep it active as long as you record audio. If you don't start a Live Activity, the audio recording stops" ([Apple](https://developer.apple.com/documentation/appintents/audiorecordingintent)).
  - This is the official route for the Action Button, Control Centre and Shortcuts.
  - Forum reports say the intent can manage but not cold-start a session from the background in some states. Lock Screen `setActive()` failures are also reported ([forum 815725](https://developer.apple.com/forums/thread/815725), [forum 836958](https://developer.apple.com/forums/thread/836958), [unverified]).
- **Live Activity limits.** A Live Activity is commonly documented as active for up to 8 hours, then visible on the Lock Screen for up to 4 more [unverified: the fetch tool could not read Apple's ActivityKit page body]. A meeting longer than 8 hours needs a plan for that.

### Apple speech and language APIs (iOS 26+)

| API                                    | What it is                                                                                                                                                                                         | Arabic                                                                                                                                                                                 | Notes                                                                                                                                                                                                                                                                                                                               |
| -------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `SpeechTranscriber` + `SpeechAnalyzer` | New general-purpose on-device model, long-form                                                                                                                                                     | **No.** Apple: "erroneously listed Arabic as 'supported'. It actually wasn't" (January 2026, [forum 797835](https://developer.apple.com/forums/thread/797835))                         | iOS 26+. Check `isAvailable`. `supportedLocales` has been unreliable across betas ([docs](https://developer.apple.com/documentation/speech/speechtranscriber)).                                                                                                                                                                     |
| `DictationTranscriber`                 | "uses the same speech-to-text machine learning models as system dictation", on-device only, works on older devices ([docs](https://developer.apple.com/documentation/speech/dictationtranscriber)) | **Probably**, since on-device Arabic dictation is listed by Apple [unverified, test `supportedLocales` on a device]                                                                    | Supports custom vocabulary (`SFSpeechLanguageModel`) and `contextualStrings`. That is a natural fit for Kalima's dictionary.                                                                                                                                                                                                        |
| Foundation Models (on-device LLM)      | System model for rewriting and summarising                                                                                                                                                         | **No.** Apple Intelligence still lacks Arabic at the iOS 27 launch (14 September 2026) ([tbreak](https://tbreak.com/apple-intelligence-arabic-uae-watch-hypertension/), [third-party]) | 4,096-token context per session. No model pinning. Background requests "may be throttled or canceled" (Apple engineer, [forum 833642](https://developer.apple.com/forums/thread/833642)). A Private Cloud Compute option with a larger window is mentioned in forums [unverified], and it would be Apple's servers, not the device. |

### Local ASR engines on iPhone

| Engine                       | Format                          | Evidence                                                                                                                                                                                                                                                                                 | Kalima fit                                                                                                     |
| ---------------------------- | ------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| transcribe.cpp (ggml, Metal) | GGUF, the same files as desktop | Swift/ObjC bindings exist upstream. No published iOS numbers.                                                                                                                                                                                                                            | One engine, one catalogue, one benchmark method across desktop and phone. Best for consistency. Needs a spike. |
| FluidAudio (Core ML / ANE)   | Core ML bundles                 | Parakeet v3 bundle about 480 MB. Encoder cold compile 3.4 s on iPhone 16 Pro Max, 4.4 s on iPhone 13. The int8 Unified encoder fails on A16, so fp16 is recommended on iOS ([benchmarks](https://raw.githubusercontent.com/FluidInference/FluidAudio/main/Documentation/Benchmarks.md)). | Fast on the Neural Engine, but **Parakeet v3 has no Arabic** (24 European languages in its list).              |
| WhisperKit (Argmax)          | Core ML                         | large-v3-turbo compressed to 954 MB (WER 2.47 against 2.03 at full size) ([model card](https://huggingface.co/argmaxinc/whisperkit-coreml)). Paper reports 0.46 s latency ([arXiv 2507.10860](https://arxiv.org/html/2507.10860v1)).                                                     | Multilingual including Arabic, but Whisper Arabic quality trails Cohere.                                       |
| sherpa-onnx                  | ONNX                            | Whisper, Moonshine, Parakeet, Cohere Transcribe, Qwen3 ASR. iOS and Android builds ([repo](https://github.com/k2-fsa/sherpa-onnx)).                                                                                                                                                      | A good fallback if ggml on Android is slow. A second model format to maintain.                                 |
| Apple `DictationTranscriber` | System                          | See above                                                                                                                                                                                                                                                                                | Zero download. Arabic likely. Quality unknown against Cohere.                                                  |

Candidate models already in Kalima's catalogue [code]:

| Model                                          | Params       | Size                          | Arabic                               | Phone role                               |
| ---------------------------------------------- | ------------ | ----------------------------- | ------------------------------------ | ---------------------------------------- |
| `cohere-transcribe-2.0-nano` (catalogue 0.5.0) | n/a          | about 528 MB                  | 9.34% WER; 14.91% on code-switch set | Main Arabic and English model in the app |
| `moonshine-tiny-ar`                            | 27 M         | 110 MB F32 (Q8 smaller)       | Arabic only                          | Keyboard-side or low-end fallback        |
| `moonshine-base-ar`                            | 62 M         | 248 MB F32                    | Arabic only                          | Low-end fallback                         |
| `parakeet-unified-en-0.6b`                     | 618 M        | Q8 about 0.6 GB [unverified]  | No                                   | English streaming                        |
| `whisper-base` / `whisper-small`               | 73 M / 242 M | 292 MB / 969 MB F32           | Yes, weaker                          | Broad language coverage                  |
| `cohere-transcribe-arabic-07-2026`             | 2.0 B        | 4.1 GB BF16 (Q8 about 2.4 GB) | 11.06%                               | Too heavy for most phones                |

iPhone RAM is roughly 8 GB on iPhone 15 Pro and the 16 family, and 12 GB on the 17 Pro [third-party, unverified]. A 528 MB model plus app overhead is realistic. A 2 B model is not, for most users.

## B3. Android details

- **IME.** An `InputMethodService` in the Kalima app can capture with `RECORD_AUDIO` while its window is shown. The audio-sharing rules give visible UI priority ([docs](https://developer.android.com/media/platform/sharing-audio-input)).
- **Long recordings** need a `microphone` foreground service ([docs](https://developer.android.com/develop/background-work/services/fgs/service-types)):
  - Declare `FOREGROUND_SERVICE_MICROPHONE` and hold `RECORD_AUDIO`.
  - "RECORD_AUDIO ... is subject to while-in-use restrictions ... you cannot create a microphone foreground service while your app is in the background."
  - Apps targeting Android 14+ must declare foreground service types in the Play Console.
  - Start it from the activity, IME or tile tap, never from a broadcast.
- **On-device ASR options:**

| Option                                                       | Arabic                          | Devices                                                                                                                        | Notes                                                                                                                                                                                        |
| ------------------------------------------------------------ | ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| transcribe.cpp / ggml (Kalima's engine)                      | Yes (Cohere nano, Moonshine-ar) | Any arm64                                                                                                                      | CPU, perhaps Vulkan [unverified]. Same GGUF files as desktop.                                                                                                                                |
| sherpa-onnx                                                  | Via Whisper or Moonshine        | Any                                                                                                                            | Recent Qualcomm NPU (QNN) work for Moonshine ([releases](https://github.com/k2-fsa/sherpa-onnx/releases), [third-party])                                                                     |
| `SpeechRecognizer.createOnDeviceSpeechRecognizer` (API 31+)  | Device-dependent                | Varies by OEM                                                                                                                  | Query `RecognitionSupport.getSupportedOnDeviceLanguages()`; `triggerModelDownload` for missing ones ([reference](https://developer.android.com/reference/android/speech/RecognitionSupport)) |
| ML Kit GenAI Speech Recognition, Advanced mode (Gemini Nano) | **ar-SA (beta)**                | Pixel 10 and 11, Galaxy S26, Z Flip8, Z Fold8, listed Snapdragon, Dimensity and Exynos 2600 chips; not on unlocked bootloaders | Beta, "no SLA". Word timing for streaming only ([docs](https://developers.google.com/ml-kit/genai/speech-recognition/android)).                                                              |
| ML Kit GenAI Basic mode                                      | No Arabic listed                | API 31+                                                                                                                        | Similar to platform SpeechRecognizer                                                                                                                                                         |

- **Rewriting and summaries on device.** ML Kit GenAI exposes Rewriting, Proofreading, Summarisation and a Prompt API on Gemini Nano ([overview](https://developers.google.com/ml-kit/genai)).
  - Devices: Nano 4 on Pixel 10/11 and Galaxy S25/S26; Nano 3 on Pixel 9.
  - These APIs are **foreground only**. Background calls, "including from a foreground service while the UI is backgrounded", may fail with `BACKGROUND_USE_BLOCKED`.
  - There is a per-app battery quota.
  - Language support "may vary". Meeting summaries must therefore run when the user opens the result, not silently after recording.
- **Samsung.** dontkillmyapp rates Samsung at its worst level for killing background apps. Since One UI 6.0, foreground services in apps targeting Android 14 are said to "be guaranteed to work as intended" ([dontkillmyapp](https://dontkillmyapp.com/samsung), [third-party]). Expect support questions about "Sleeping apps". Gemini Nano GenAI is available on recent Galaxy flagships.
- **Pixel.** Gboard Rambler is the local Arabic competitor (A2).
- **Bubble with Accessibility.** Allowed for non-accessibility apps only with a Play Console declaration, prominent in-app disclosure and affirmative consent. "Deceptive and non-declared uses ... may result in a suspension" ([Play policy](https://support.google.com/googleplay/android-developer/answer/10964491)).

## B4. Sync without Kalima servers

| Option                                                                                                          | Platforms                                                    | Encryption                                                                             | Setup                                         | Fit                                                                                                                                                                                                                                                                   |
| --------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------ | -------------------------------------------------------------------------------------- | --------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| iCloud: CloudKit private database or iCloud Drive file                                                          | Apple only (Windows desktop has no native CloudKit)          | Apple-managed; CloudKit encrypted fields; Advanced Data Protection makes it end-to-end | None for Apple users                          | Good Mac and iPhone story. Leaves out Windows and Android. Apple's servers, not Kalima's.                                                                                                                                                                             |
| User-chosen folder (Files, Storage Access Framework) synced by iCloud Drive, Dropbox, Syncthing or Google Drive | All                                                          | Whatever the provider gives; Kalima can encrypt files itself                           | The user picks a folder on each device        | Most "Kalima-like" (user owns it). Conflicts must be handled with an append-only change log per device rather than one shared SQLite file.                                                                                                                            |
| LAN pairing: Bonjour/mDNS discovery + QR-code key exchange + Noise or TLS with pinned keys                      | All                                                          | End-to-end by design                                                                   | Scan a QR on the desktop once                 | No third party at all. Works only when both are on the same network. iOS needs `NSLocalNetworkUsageDescription` and `NSBonjourServices` with a Local Network prompt [unverified detail].                                                                              |
| Wi-Fi Aware (iOS 26+)                                                                                           | iPhone 12+; Android interoperability reported as problematic | Network framework                                                                      | AccessorySetupKit / DeviceDiscoveryUI pairing | Peer-to-peer without a router ([Apple docs](https://developer.apple.com/documentation/wifiaware), [forum 790195](https://developer.apple.com/forums/thread/790195)). Too new and Apple-centric to lead with.                                                          |
| iroh (Rust QUIC peer-to-peer, hole punching, relay fallback)                                                    | iOS and Android Rust targets; `iroh-ffi` for Swift/Kotlin    | End-to-end TLS; "Relays can't read traffic"                                            | Pair by key                                   | Works across networks. Uses n0's public relays unless self-hosted, which is a third-party server even if blind ([docs](https://docs.iroh.computer/what-is-iroh)). Public relays for the 0.35 line end on 31 December 2026; 1.x has no end date [third-party summary]. |

What to sync, in order of value:

1. Dictionary and snippets (small, high value).
2. Styles and settings.
3. History text.
4. Meeting notes and cards.
5. Audio (large; Monologue keeps audio on the recording device, which is a sensible default).

## B5. "Phone as a wireless mic for the desktop"

| Route                       | How                                                                                                                                                                  | Notes                                                                                                                                                                                                                      |
| --------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Apple Continuity microphone | Pick the iPhone as a Mac input device (macOS 13+, iOS 16+, same Apple Account)                                                                                       | Zero code. Apple says it is for a Mac with no built-in or external mic, with the iPhone in landscape, stationary, screen off ([Apple](https://support.apple.com/guide/mac-help/mchl77879b8a/mac)). Not a general solution. |
| Spokenly's model            | The phone streams to the desktop through the vendor's relay; the desktop model transcribes                                                                           | Breaks "no Kalima servers"                                                                                                                                                                                                 |
| Kalima LAN link             | The phone app (or a Watch) streams Opus or PCM over the paired LAN channel (B4). The desktop's existing `TranscriptionManager` transcribes and pastes at the cursor. | Reuses desktop models and styles; the phone needs only capture. Also gives "walk around the room" meeting capture into the desktop session.                                                                                |
| Browser page as mic         | Desktop serves a page; the phone opens it                                                                                                                            | `getUserMedia` needs a secure context, and self-signed LAN certificates are painful [unverified]. Not recommended.                                                                                                         |

## B6. Store review, privacy labels, consent

**Apple** ([guidelines](https://developer.apple.com/app-store/review/guidelines/)):

| Guideline     | What it says                                                                                                                                                        | Kalima impact                                                                                                  |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| 4.4.1         | Keyboards must provide typing, "Remain functional without full network access and without requiring full access", and must not "Launch other apps besides Settings" | Must ship real typing. The app-jump pattern is tolerated in practice but conflicts with the text; review risk. |
| 2.5.14        | "explicit user consent and ... a clear visual and/or audible indication when recording"                                                                             | Live Activity, recording indicator, consent screen for meetings                                                |
| 2.5.4         | Background services only for intended purposes                                                                                                                      | Background audio only while really recording                                                                   |
| 2.5.2         | No downloading code that changes functionality                                                                                                                      | Models are data. Keep any scripting out.                                                                       |
| 5.1.1 / 5.1.2 | Consent, data minimisation; disclose sharing "with third-party AI"                                                                                                  | BYOK cloud LLM needs an explicit disclosure and opt-in                                                         |

**Privacy nutrition label.** Apple says "Data that is processed only on device is not 'collected' and does not need to be disclosed" ([Apple](https://developer.apple.com/app-store/app-privacy-details/)). A local-only Kalima can honestly declare "Data Not Collected". Optional BYOK cloud LLM traffic goes from the user's device to the user's chosen provider. How to label that needs a careful reading, because Kalima does not receive it [unverified]. A `PrivacyInfo.xcprivacy` already exists at `src-tauri/gen/apple/` [code].

**Google Play:**

- A Data safety form.
- The foreground service type declaration.
- An Accessibility declaration if Kalima uses a bubble.
- A prominent in-app disclosure for any sensitive permission.

**Recording consent:**

- US federal law needs one party's consent, but about a dozen states (California, Florida, Illinois, Maryland, Massachusetts, Montana, Nevada, New Hampshire, Pennsylvania, Washington and others) need all parties ([Justia 50-state survey](https://justia.com/50-state-surveys/recording-phone-calls-and-conversations), [third-party]).
- In the EU, voice is personal data under GDPR, and some member states criminalise secret recording, for example Germany's Criminal Code section 201 [unverified].
- Gulf states also criminalise recording private conversations without consent [unverified, needs legal review given Kalima's Arabic audience].
- Product response: a one-time explainer, an optional spoken or on-screen "this is being recorded" cue, and per-meeting consent notes.

---

# Part C: options and decisions

## C1. Options

| #   | Approach                                                                                                                                                                           | Reuse of existing code                                            | Effort                              | Main risks                                                                                                                                | Prototype first                                                                                                                                                   |
| --- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- | ----------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | **iOS companion app in Tauri 2 + native Swift keyboard, Live Activity and intents, transcribe.cpp in-process**                                                                     | High: React UI, i18n, Rust dictionary, styles, history, catalogue | L                                   | Tauri mobile developer experience; adding extension targets to the generated Xcode project; in-process engine memory; no worker isolation | `cargo build --target aarch64-apple-ios` of `transcribe-cpp` with Metal; transcribe 60 s of Arabic with Cohere 2.0 nano on an iPhone; measure peak memory and RTF |
| 2   | **Native SwiftUI iPhone app over a UniFFI Rust core** (Android later in Compose)                                                                                                   | Medium: Rust core only, UI rebuilt                                | XL (both platforms)                 | Two UIs to keep at Kalima's polish level; i18n duplication                                                                                | A UniFFI crate exposing dictionary + `transcribe(pcm)`; one SwiftUI screen                                                                                        |
| 3   | **Flutter app over a Rust core**, native extensions                                                                                                                                | Medium                                                            | L                                   | A third UI stack; owner familiarity helps                                                                                                 | flutter_rust_bridge calling transcribe-cpp on both platforms                                                                                                      |
| 4   | **Keyboard-free MVP**: Action Button, Control Centre, Back Tap and Shortcuts start `AudioRecordingIntent` + Live Activity; text goes to the clipboard and History; no keyboard yet | Same as the chosen app stack                                      | M                                   | One extra paste step; `AudioRecordingIntent` edge cases on the Lock Screen                                                                | Action Button → record → transcribe locally → clipboard, timed end to end                                                                                         |
| 5   | **Kalima keyboard with app handoff** (pattern P1) plus full typing                                                                                                                 | Rust dictionary and styles inside the keyboard; engine in the app | L to XL (typing in 29 locales, RTL) | 4.4.1 text against practice; iOS 26.4 return problem; Full Access friction                                                                | A minimal keyboard that opens the app, records, and returns text through the App Group on iOS 27                                                                  |
| 6   | **In-keyboard capture with a tiny model or `DictationTranscriber`**                                                                                                                | Small                                                             | M                                   | Undocumented mic access (WebView trick) may be rejected or closed; memory ceiling                                                         | Spike only: measure whether Moonshine-tiny-ar Q8 fits, and whether `DictationTranscriber` lists Arabic                                                            |
| 7   | **Android IME** in Kotlin, ggml engine via JNI or UniFFI, microphone foreground service for notes                                                                                  | Rust core                                                         | L                                   | Must be a decent keyboard; OEM battery killers                                                                                            | IME with a mic key that transcribes a 10-second Arabic and English sentence offline on a mid-range phone                                                          |
| 8   | **Android floating bubble + Accessibility**                                                                                                                                        | Rust core                                                         | M                                   | Play Accessibility declaration; insertion failures; battery killers                                                                       | Bubble inserting into WhatsApp and Gmail on Pixel and Samsung                                                                                                     |
| 9   | **Phone as wireless mic + LAN pairing to desktop** (no full phone transcription at first)                                                                                          | Desktop engine and styles; new pairing module                     | M                                   | Local Network permission UX; reconnects; latency                                                                                          | QR pairing, then stream 16 kHz PCM from iPhone to the Mac over mDNS, and paste                                                                                    |
| 10  | **Phone meeting capture (in-person) with on-device minutes**                                                                                                                       | Desktop meetings pipeline (chunking, map-reduce prompts, cards)   | L                                   | No Arabic Foundation Models; Gemini Nano is foreground-only; 4K context; 8-hour Live Activity                                             | A 30-minute in-person recording, transcribed on-device, then summarised with the user's desktop LLM over the LAN link or BYOK                                     |

## C2. Suggested order of spikes (cheap first, riskiest first)

1. **Engine on the phone.** Build `transcribe-cpp` for iOS and Android, then run Cohere 2.0 nano and Moonshine-ar. This decides whether "one engine everywhere" holds.
2. **Apple system speech for Arabic.** On a real iPhone, print `DictationTranscriber.supportedLocales` and `SpeechTranscriber.supportedLocales`, then compare Arabic and English output with Kalima's models.
3. **Action Button → Live Activity → clipboard** (option 4). This is the smallest shippable iOS surface, and it carries no keyboard review risk.
4. **LAN pairing and phone-as-mic** (option 9). It proves the serverless sync channel that everything else needs.
5. **Keyboard handoff on iOS 27** (option 5), then decide whether in-keyboard capture (option 6) is worth the risk.
6. **Android IME against bubble**, as a 1-day prototype each, on a Pixel and a Galaxy.

## C3. Open questions the owner must decide

1. **Scope of v1.** Dictation only, voice notes and meetings, phone-as-mic, or a mix? Which comes first?
2. **iPhone first, or Android as well?** Kalima's Arabic audience skews towards Android in much of the region [unverified].
3. **UI stack.** Tauri 2 mobile (maximum reuse), native (maximum polish), or Flutter (familiar to the owner)?
4. **Keyboard strategy.** Ship a full typing keyboard (large, needed for 4.4.1) or launch keyboard-free (option 4)? Is the undocumented in-keyboard mic acceptable for a privacy-first brand?
5. **Local-only on the phone, or allow cloud?** Kalima desktop allows BYOK LLMs. Should phone dictation ever use a cloud ASR to match competitors' in-keyboard flow, or stay strictly local?
6. **Apple system speech.** Is using Apple's `DictationTranscriber` acceptable as a model choice, given it is local but not open? (It is already similar in spirit to using Apple Intelligence on desktop.)
7. **Sync channel.** LAN only, user folder, iCloud for Apple users, iroh with a self-hosted relay, or a combination? Running even a blind relay is a server.
8. **Audio retention.** Keep meeting audio on the recording device only (Monologue's choice), or sync it?
9. **Minimum devices.** Which iPhone and Android baseline (RAM, iOS 26+ only?) for local models?
10. **Pricing and distribution.** Free on the App Store and Play, given Apple's $99/yr and Google's fees? Does "no account" survive App Store and Play requirements such as account deletion rules, which only apply if accounts exist?
11. **Watch.** In scope at all, and if so, as a remote start for phone or desktop capture only?
12. **Legal.** Recording-consent copy for the US, EU and Gulf markets: who reviews it?

---

## Sources not verified in this pass

- Google Play ratings.
- Wispr's "Flow session" timeout options.
- Willow's exact Full Access wording.
- Whether Plaud records with the phone alone.
- Apple's Live Translation language list.
- The ActivityKit page body (8-hour figure).
- The iOS keyboard memory figures.
- iPhone RAM figures.
- Whether transcribe.cpp builds for iOS and Android.
- Whether `DictationTranscriber` supports Arabic.
- Gulf and EU recording-law specifics.
