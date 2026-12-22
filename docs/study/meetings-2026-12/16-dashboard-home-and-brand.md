# Home and brand: what the best apps show first, and what Kalima should

Researched 21 Dec 2026, web only (official sites, help centres, changelogs, reviews). No app was installed, signed into or downloaded. Kalima's current Home was read from its source (`src/pages/home/`, `src/i18n/locales/en/home.json`) so the recommendations start from what exists.

Builds on, and does not repeat: `../05-dashboard-layout-setup.md` (8 Dec: window, sidebar, settings, the first stats and history pass), `../wispr-flow.md`, `../spokenly-and-peers.md`, `../raycast-and-mac-craft.md`, `01-wispr-flow-deep-inventory.md`, `07-kalima-hands-on-audit.md`, `10-type-and-colour-measurements.md`, `11-design-language-and-motion-spec.md`. Where this file disagrees with one of them, section 7 says so.

**Labels**

- **OBSERVED**: the maker says it (docs, changelog, site), with the URL.
- **OBSERVED (3rd-party)**: a reviewer, store listing or search summary says it; not checked against the shipping app.
- **UNVERIFIED**: I looked and could not confirm it. Treat as a lead, not a fact.
- **INFERRED**: my reading or recommendation. No source states it.

**Limits of this pass**

- No app screenshots were measured. Store screenshots and Mobbin pages did not return readable content, so layouts come from docs and changelogs, not pixels.
- Wispr's Voice Profile article and VoiceInk's dashboard article now return 404; I used the older study files and mirrors where they exist, and say so.
- "Not documented" means the maker's public pages are silent. It does not prove the feature is absent.

---

## 1. Summary (one screen)

1. **Everyone landed on the same Home: a small status block, then history by day.** Wispr (word count, shortcut, stats, then history by date), Superwhisper 3.5 (Shortcut, Microphone and Stats cards, then "Today / Yesterday"), Monologue ("Dictations" with a stats toggle and activity chart), Spokenly 2.30 (stats and share cards). Kalima already has this shape. The gap is polish and the second week, not layout.
2. **Stats are getting louder, not calmer.** In December 2026 alone: Wispr shipped "Your Flow" with streaks, WPM against typing speed and one-click sharing (15 Dec); Willow put a year-in-words "Out Loud" at the top of Home (19 Dec); Aqua added a word-count Leaderboard (15 Dec) on top of a desktop pet that levels up with streaks. Kalima should not join that race. Its stats should be about the user's week and their privacy, framed as facts, never as rank.
3. **The best stat framing is concrete, not numeric.** Wispr turns lifetime words into books ("You've written 2 books", at 80,000 words a book). That is motivating and honest. Percentiles ("Top X%") and leaderboards cannot be checked by the user and are vanity.
4. **History has a settled 2026 baseline:** search, copy, replay (Wispr 14 days, Aqua 3 days), retry failed takes inline, raw vs polished, and "run it again with another mode" (Superwhisper "Process again", VoiceInk "Transcribe again" and "Enhance again", Spokenly "Apply any mode", Aqua "Rerun transcription"). Kalima has all of these except re-run with another style and bulk select.
5. **Nudges are the new battleground and the main source of dark patterns.** Wispr has four notification categories, all on by default, including "Milestones" for streaks and referrals; it slows dictation down as a free user nears the weekly limit and then shows a card that opens billing. Kalima is free and local, so it can be the calm one: silence-in-the-mic and language warnings yes, milestone pushes no.
6. **Brand: the leaders are type-led, warm and a little hand-made.** Wispr (EB Garamond + Figtree on cream), Granola's 2026 rebrand (Quadrant + Melange, hand-drawn wordmark, "Calm, but with energy underneath"), Monologue (black and white, "software with weight"), Raycast (a keycap figure, candid voice). Kalima's advantage nobody can copy: a mark that is an Arabic letter, and two scripts set side by side.
7. **Fix first in Kalima's own copy:** the row chip says "Enhanced" while the detail says "tidied by". Pick one verb ("Tidied") everywhere. Show the week line even on a quiet week. Make the newest take's Copy and Paste again visible without hover, because recovering text that missed is history's first job.

---

## 2. The dictation apps, one by one

### 2.1 Wispr Flow (the benchmark)

**Above the fold (OBSERVED).** "Home" holds setup or warning cards, statistics, your word count and shortcut, then transcript history grouped by date with search. Hovering a row shows copy and flag; play appears for rows from the last 14 days. "The weekly-words card opens Plans and Billing." Settings and Help sit at the bottom of the sidebar.

- https://docs.wisprflow.ai/articles/5096240724-navigating-the-wispr-flow-app-desktop-ios-and-android
- https://wisprflow.ai/whats-new (5 Aug 2026 replay; history moved home in "Flow Home 2.0", 9 May 2025, see `../wispr-flow.md`)

**Stats and framing (OBSERVED)**, from the "Your usage" tab of Insights:

- Words per minute with a "Top X%" percentile beside it; silence excluded "when possible".
- "Fixes made by Flow": words corrected (including fillers such as "um") plus dictionary fixes.
- "Total Words Dictated" with a milestone line: a book is 80,000 words, so 160,000 reads "You've written 2 books". "N% this month" only when monthly data exists.
- Desktop usage split by personal messages, work messages, emails, documents and other, each labelled "Power usage" (10,000+), "Moderate usage" or "Light usage" (under 1,000), plus "TOTAL APPS USED".
- Hover cards compare this month with the same days last month: under 2× as a percentage, 2× to 20× as a multiple, above that "↑ 20×+ this month".
- Streaks: "12 day streak" with "Longest streak", and a Sun to Sat grid in five shade bands (0, 1 to 249, 250 to 499, 500 to 749, 750+ words).
- Privacy: with "Never store my data", stats still count for the account; only usage figures are reported (counts, durations, timestamps, app), never transcript text.
- https://docs.wisprflow.ai/articles/8760230576-your-usage-tab-track-your-dictation-stats-in-wispr-flow

**"Your Flow" (OBSERVED, 15 Dec 2026):** dictation and meeting stats on one page; streaks, total words, notes recorded, WPM "compared against typical typing speeds"; share speed, streak or Voice Profile in one click, with meeting topics and contacts excluded. https://wisprflow.ai/whats-new

**Voice Profile:** unlocks after 2,000 words; an AI-written portrait of how you speak, with your phrases in serif italics and a small hand-drawn character. OBSERVED (search summary of the official article, which now 404s): https://docs.wisprflow.ai/articles/4035125515-voice-profile-your-personalized-dictation-insights ; visual detail OBSERVED (3rd-party) in `../frame-notes-wispr-app.md`.

**Leaderboard:** an official article describes Leaderboard, Day Streak and weekly rank notifications; one version of it says they were still in internal testing. UNVERIFIED which is current. https://docs.wisprflow.ai/articles/7413787433-leaderboard-see-how-you-rank-among-wispr-flow-users

**Notifications and nudges (OBSERVED).** Settings › System › Notifications has four categories, all On by default: "Suggestions" (setup and usage tips), "Announcements" (new features), "Milestones" (word counts, meeting hours, streaks, referrals), "Team updates". One card shows at a time; others are skipped, not queued. Some tips have caps (for example the "Mute all audio while dictating" tip: at most once every 3 days, 3 times in total). Errors, recovery and billing notices ignore the switches.

- https://docs.wisprflow.ai/articles/2250194357-customize-notification-preferences-by-category
- Recent nudges (OBSERVED, https://wisprflow.ai/whats-new): "Speaking a different language?" card with a shortcut to language settings (28 Sep 2026); an immediate alert when the mic hears no sound, and an offer to add a language you just spoke (9 Oct 2026).

**Referral (OBSERVED, 15 Dec 2026):** invitees get a 30-day Pro trial; the inviter earns a month when a friend dictates 2,000 words or starts Pro; you can send "up to two reminders, one day apart" to people who have not joined. https://wisprflow.ai/whats-new

**Upgrade surfaces (OBSERVED), noted only so Kalima avoids them:**

- As a free user nears the weekly allowance, "Flow slows down until the weekly reset"; past it, new dictations are blocked. Mobile copy: "Flow will slow down until next week", then "No words remaining… Upgrade to continue using Flow". Desktop shows an error card at most once a day with "Get unlimited dictation". https://docs.wisprflow.ai/articles/4760791189
- A sidebar card shows "Trial ends in N day(s)" with "Upgrade to Pro". https://docs.wisprflow.ai/articles/7140488640-trial-end-value-summary-in-wispr-flow
- The pricing page no longer states the free word number ("Limited words per week"). https://wisprflow.ai/pricing ; change tracked at https://pricingsaas.com/news/article/wispr-flow-drops-numeric-free-plan-limits-makes-pro-meetings-unlimited (3rd-party)

**Tone (OBSERVED, https://wisprflow.ai/):** short, confident, upbeat. "Don't type, just speak." "Ramble, pause, or change your mind mid-sentence." "Your voice stays yours." Proof by numbers: 45 wpm keyboard vs 220 wpm Flow, "4x faster than typing".

**Visual identity:** cream ground (#FFFFEB), EB Garamond display with an italic second line, Figtree UI, a lilac sticker-style CTA with a 2 px ink border; Light by default, Dark and System since 19 Oct 2026. MEASURED in `10-type-and-colour-measurements.md`; theme date OBSERVED at https://wisprflow.ai/whats-new.

### 2.2 Superwhisper

- **Above the fold (OBSERVED):** a Shortcut card, a Microphone card and a Stats card, plus a Pro trial bar; then "Dictations" grouped under "Today", "Yesterday" and older dates. Each row: text, app, time. Search reads "Search dictations" on Home and "Search history" in the full list, and covers dictations only. https://superwhisper.com/docs/get-started/history.md
- **3.5.0 (27 Nov 2026):** "A new Home: simpler setup, new design & scroll down right into your History". 3.6.1 (8 Dec) shows your toggle shortcut when push-to-talk is not set. https://superwhisper.com/changelog
- **Stats (OBSERVED):** words and WPM; click for a Stats view with sharing on X and a typing speed test. Fixed "negative time saved" (2.10.0); empty dictations stopped counting (3.2.0); share card (2.16.0). Same two URLs.
- **History (OBSERVED):** click a row to expand into a waveform player and action row; "Formatted", "Raw", "Segmented" switch; **Process again** with any mode; Report issue; an "i" details sidebar with Voice and Language timings and "Open file location"; Select Multiple; retention "Keep recordings for" from 1 day to Forever (default Forever), with a warning before shortening. History hides takes with no speech and shows takes still in progress (3.5.0). They removed an import card from the top of History five days after adding it (3.2.1).
- **First run (OBSERVED):** a guided first dictation; onboarding toasts (2.13.0). https://superwhisper.com/docs/get-started/quickstart
- **Missed text (OBSERVED, 3.2.0):** missed dictations stay on the clipboard "with a notification". https://superwhisper.com/changelog

### 2.3 Monologue (Every)

- **Home is "Dictations" (OBSERVED, 1.5.0, 24 Aug 2026)** with "clearer instructions"; a 30-day vs lifetime stats toggle that remembers your choice (1.0.60, 6 Feb 2026); a Home activity chart fixed to total words per day (1.5.4). https://www.monologue.to/changelog
- **History (OBSERVED):** retry failed transcriptions from history (1.0.41); play and pause on cards (1.4.2); search with highlighting (1.5.1); "Delete all local transcripts" in Settings › Privacy; history sync off by default and audio stays on the recording device (Dec 2026). Same URL.
- **Nudges (OBSERVED, 1.6.0):** alerts when the mic is quiet or a meeting seems over.
- **Brand (OBSERVED):** "Type at the speed of talk."; black and white, Braun and Teenage Engineering as references, every state designed (`../spokenly-and-peers.md` §4.6; https://every.to/source-code/how-to-design-software-with-weight). In 1.6.1 the recorder lost its blur, shadows and glow ("looks cleaner"). https://www.monologue.to/changelog

### 2.4 Spokenly

- **Home (OBSERVED):** "New Home screen with your dictation stats and share cards" (macOS 2.30.0, 24 Sep 2026); "New Home screen with your dictation streak, pace and stats" (Windows and Linux 0.4.0). https://spokenly.app/changelog
- **History (OBSERVED):** search by app and see paste destinations (2.25.0); model and processing speed in details (2.28.5); local clean-up timing (2.31.2); "sortable history table" (2.36.0); "Apply any mode to a past History dictation and copy the result" (Windows and Linux 1.5.5); export and multi-select (iOS 1.16.14). Same URL.
- **Nudge (OBSERVED):** "Get a helpful alert when no microphone audio is detected" (2.25.4). Same URL.

### 2.5 VoiceInk (open source)

- **History (OBSERVED):** search, Mode filter buttons above the list, right-click Copy / Paste / Delete; a details view with stages "Recorded", "Transcribed", "Processed", "Enhanced", each with "Show changes"; "Transcribe again" (saved as a new recording) and "Enhance again"; ⌘I details including the "AI Request"; bulk Analyze, Export (CSV), Delete; auto-delete transcripts (Immediately to 7 days) or audio only (1 to 30 days) with "Run Cleanup Now"; a Quick History shortcut to paste a recent take into any app. https://tryvoiceink.com/docs/transcription-history
- **Dashboard:** activity, "estimated time saved", model performance, per `../05-dashboard-layout-setup.md`. UNVERIFIED today: the dashboard article now 404s.

### 2.6 Aqua Voice

- **History (OBSERVED):** merges this device's history with account history; Play audio (kept locally up to three days), **Rerun transcription**, Copy, Download audio, Delete from history; feedback form that includes audio "even with Privacy Mode on". https://aquavoice.com/guide/history
- **Gamification (OBSERVED):** **Aqua Pet** lives where the floating bar sits, "levels up as you talk", earns gear from streaks and best days, naps after two quiet minutes, can be poked by friends (25 pokes unlock a Glitter Star), and has unlocks tied to friends who join through your link. Missing a day does not remove earned items. https://aquavoice.com/pet
- **Stats (OBSERVED):** "a new pixel-style stats popup" (17 Oct 2026); "Compare word counts in Stats" with friends, team or globally (15 Dec 2026). Setup now checks mic and shortcut before the first dictation (25 Aug 2026). https://aquavoice.com/changelog
- **Tone (OBSERVED):** "Speak into your apps.", "Think out loud.", benchmark charts as proof. `../spokenly-and-peers.md` §5.3.

### 2.7 Willow Voice

- **Home (OBSERVED, 19 Dec 2026):** "Open Out Loud at the top of Home to see your year in words." Which stats it shows is not documented. https://willowvoice.com/changelog
- **First run (OBSERVED):** a first-dictation walkthrough on Mac, a guided tour on Windows, and a Learning Center with hands-on guides (June and July 2026); share your dictation recap and milestones (June 2026). Same URL.
- **History (OBSERVED):** download original audio (Mac, July 2026); play or download (Windows, Aug 2026). Same URL.
- **Nudges:** a reviewer reports "an annoying inactivity notification that cannot be disabled". OBSERVED (3rd-party, competitor-authored): https://www.getvoibe.com/resources/willow-voice-review/
- **Brand (OBSERVED):** "Speak naturally, Willow writes it"; heavy use of numbers (4x, 200 ms, 150,000+ users). https://willowvoice.com
- **Home stats layout:** UNVERIFIED. No source describes a personal stats block on Home before Out Loud.

### 2.8 MacWhisper

- A file-transcription app first. Dictation history is in the menu bar (copy the 10 most recent); reviewers praise a "Minimal UI". No Home dashboard. `../spokenly-and-peers.md` §7, https://docs.macwhisper.com/article/14-how-to-use-the-dictation-feature

### 2.9 At a glance

| App          | Above the fold                                   | Stats on Home                           | Re-run with another mode        | Replay window    | Milestone or rank features                                     | Free-tier pressure                    |
| ------------ | ------------------------------------------------ | --------------------------------------- | ------------------------------- | ---------------- | -------------------------------------------------------------- | ------------------------------------- |
| Wispr Flow   | Cards, stats, shortcut, history by date          | Words, link to billing                  | Undo AI edit only               | 14 days          | Streaks, percentile, share cards, referrals, Milestones pushes | Slows down, then blocks; billing card |
| Superwhisper | Shortcut, Microphone, Stats cards; Pro trial bar | Words, WPM                              | Process again                   | Not stated       | Share card, typing test                                        | Trial bar                             |
| Monologue    | Dictations, stats toggle, activity chart         | 30 days or lifetime                     | Retry only                      | 14 days (05 doc) | None documented                                                | Not studied                           |
| Spokenly     | Stats and share cards                            | Streak, pace, stats                     | Apply any mode (Win, Linux)     | Not stated       | Streak, share cards                                            | Not studied                           |
| VoiceInk     | Dashboard                                        | Time saved, activity (UNVERIFIED today) | Transcribe again, Enhance again | Up to 30 days    | None documented                                                | Paid licence, no nags documented      |
| Aqua Voice   | History tab                                      | Pixel stats popup                       | Rerun transcription             | 3 days           | Pet, streak gear, Leaderboard, friend pokes                    | Not studied                           |
| Willow       | Out Loud year view on top of Home                | Year in words                           | Not documented                  | Not stated       | Recap and milestone sharing                                    | Weekly free allowance on Mac          |

---

## 3. Non-dictation references (only what transfers)

### 3.1 Granola

- **Home (OBSERVED):** five areas in order: "Coming up" (upcoming meetings from your calendar; click one to start a note), your notes, spaces and folders ("My notes" plus a team space), Granola Chat, Settings. https://docs.granola.ai/help-center/getting-started/granola-101
- **Rebrand (OBSERVED, Feb 2026):** the old identity "made the product look like any other SaaS tool"; a hand-drawn wordmark, intentionally unpolished; Quadrant (slab serif) for display and Melange for UI; green kept inside a fuller system; the guiding idea "Calm, but with energy underneath". https://www.granola.ai/blog/a-new-look-for-granola
- **Lesson (INFERRED):** Home leads with what is about to happen (Coming up), then what happened. For Kalima, "about to happen" is a scheduled meeting (once sessions exist) or nothing; never invent a module to fill the space.

### 3.2 Otter

- The only documented Home is from 2019: "Agenda Today" and "Recent Activity", each with an "Upgrade to Premium" button. https://otter.ai/blog/home-update . No 2026 Home write-up found (UNVERIFIED).
- **Lesson (INFERRED):** an upgrade button inside every module is what Kalima's free, no-account model lets it skip entirely. Say so in the brand.

### 3.3 Raycast (brand polish)

- Principles "fast, simple, and delightful"; the icon is a figure (a keycap), not a colour fill; brand red #FF6363 on dark grounds; voice "candid and honest", "Intentional about what we share, what we promise, and when we deliver". `../raycast-and-mac-craft.md` §6 and §7, https://raycast.com/press, https://raycast.com/blog/hype-team

### 3.4 Linear (desktop polish)

- 2026 refresh: "Don't compete for attention you haven't earned"; "Structure should be felt not seen"; dimmer navigation, fewer and smaller icons, softer borders. https://linear.app/now/behind-the-latest-design-refresh.md (via `../raycast-and-mac-craft.md`)
- Earlier redesign: themes generated in LCH from three inputs (base, accent, contrast) instead of 98 variables; Inter Display for headings; alignment work users "feel" after a few minutes. https://linear.app/now/how-we-redesigned-the-linear-ui

### 3.5 Things 3 (calm benchmark)

- Mostly white space with bold type and sparing colour; a tapped task pops into a card while the list fades back; the Today view splits "This Evening" from daytime; calendar events turn grey once past. https://www.macstories.net/reviews/things-3-beauty-and-delight-in-a-task-manager/
- **Lesson (INFERRED):** past items fade, the present is crisp. Kalima's history can do the same: today's rows at full ink, older days in a slightly lighter meta line, with no extra chrome.

### 3.6 Arc and Dia (trust lesson)

- Arc stops working on macOS and Windows on 22 Dec 2026, accounts are deactivated and personal data deleted within 30 days; users are told to export or import before the deadline. The note is warm and candid. https://arc.net/
- **Lesson (INFERRED):** users of beloved tools fear the tool vanishing with their data. A local-first, open-source app can promise in plain words that the history is theirs, readable without Kalima. See idea 6 in section 6.6.

---

## 4. Patterns: motivating, vanity, and dark

**Motivating (worth copying in spirit)**

- A concrete comparison instead of a big number: "You've written 2 books" (Wispr). INFERRED: it works because the user can picture it and nothing can be gamed.
- Change against your own past, not other people: Wispr's "this month vs the same days last month" hover. Monologue's 30-day vs lifetime toggle.
- Warnings that save a lost take: mic silence alerts (Wispr 9 Oct, Spokenly 2.25.4, Monologue 1.6.0), "Speaking a different language?" (Wispr 28 Sep), Superwhisper keeping a missed take on the clipboard.

**Vanity (skip)**

- Percentiles ("Top X%") and leaderboards (Wispr, Aqua): unverifiable by the user and social pressure in a private tool.
- "Power usage / Light usage" labels (Wispr): grading the user.
- Pets and wardrobes earned by word counts (Aqua). Fun for some; it turns a calm tool into a game.

**Dark patterns (never)**

- Throttling a free user before blocking (Wispr "Flow slows down until the weekly reset").
- A stats card that doubles as an upsell door ("The weekly-words card opens Plans and Billing").
- Referral reminders sent to friends on the user's behalf (Wispr: up to two).
- Milestone and streak notifications on by default (Wispr "Milestones" is On).
- Notifications that cannot be turned off (Willow, per a competitor-authored review; treat as UNVERIFIED).
- Counting usage after the user chose "Never store my data" (Wispr counts for the account). Kalima's "Count words for Home" switch already avoids this; keep it.

---

## 5. Kalima's Home today (from source, 21 Dec 2026)

- **Header:** the page title "Home" and, beside it, the week line: a 7-day mini bar chart with one rotating fact ("4,812 words this week" → "About 1 h 52 min saved" → "N words a minute" → back to words). Clicking opens "This week" with Last week, Talking, Your pace and Time saved "about {{time}} vs typing". It hides when the week has 0 words. `src/pages/home/WeekLine.tsx`, `homeModel.ts` lines 261 to 280.
- **No greeting exists in code.** The brief mentions one; it may be in a draft. See 6.1.
- **History:** "Search what you said" (⌘F / Ctrl+F) over what you said, what Kalima wrote, the app and the file name, folded for case and Arabic diacritics (`homeModel.ts` `fold`, `matches`); App and Language filters, including "Both in one"; "Transcribe a file"; Today, Yesterday, then dates.
- **Row detail:** You said vs Kalima wrote, "Use what I said / Use what Kalima wrote", Play, Fix a word, Style, "Heard by {{model}} · tidied by {{tidier}}", and **"What left your Mac:"** with honest answers ("Nothing. Speech and tidy-up both ran on this Mac." / "The text (not the audio) went to {{provider}} for tidy-up."). Failed takes say "Not written yet · recording kept" with Try again and Try another model.
- **First day:** `FirstDay.tsx`: your real app icons arrive, "Say your first words", and a button that is the hold shortcut, recording for real.
- **Privacy:** "Count words for Home" ("Only totals, kept on this Mac.") and "Delete everything".
- **Copy inconsistency found:** the row chip is "Enhanced" / "Enhanced by {{provider}}" (`row.aiEnhanced`), while the detail says "tidied by". Styles calls the chooser "Who tidies it up" (`07-kalima-hands-on-audit.md`).

Kalima already beats every competitor on two things nobody else documents: the per-take "What left your Mac" line, and a first day that records for real instead of showing a tour.

---

## 6. Recommendations

All INFERRED unless a citation says otherwise. Copy is British English, no em dashes, and every string must fit at the minimum window (760×520) in English and Arabic without truncation; where it would not, the shorter variant is given.

### 6.1 (a) Above the fold: modules and order

Window 980×680, content column capped at about 760 pt (per `../05-dashboard-layout-setup.md` §10.1). From the top:

1. **Blocking strip (only when dictation cannot work).** Mic permission off, model missing, Accessibility revoked. One line and one action, for example "Kalima can't hear you. Allow the microphone ›". Nothing else ever takes this slot: no tips, no updates, no announcements. (Wispr mixes setup and warning cards here; Kalima keeps the slot for blockers only.)
2. **Header row.** Left: the title. Right: the week line, as today.
   - **No "Good morning, name" plus a stats row.** The design law bans exactly that pattern (YOUSOF-DESIGN-LAW, "The generic AI look"). If a greeting is wanted, merge it with the week sentence so the line carries information: "Good morning. 4,812 words this week." / "صباح الخير. ٤٬٨١٢ كلمة هذا الأسبوع." No name, no tiles. Time-of-day switches at 05:00, 12:00 and 18:00 local.
   - **Show the week line on a quiet week** instead of hiding it: "Nothing yet this week" with last week's bars greyed. Hiding it makes Home jump between layouts.
3. **The newest take, always ready.** The first row under "Today" shows Copy and Paste again without hover for 10 minutes after a dictation, and if the paste failed or there was no text field, it says so in words: "Didn't land anywhere. Copy it ›". This is history's first job (see `../05-dashboard-layout-setup.md` §4, Handy #108) and the competitor equivalent is Superwhisper's clipboard notification. No card, no new chrome.
4. **Needs attention line (only when true).** "2 recordings not written yet · Try both" above the list, which scrolls to and retries them. Disappears when cleared.
5. **Sessions (only once meetings ship).** The strip specified in `11-design-language-and-motion-spec.md` §4.4, with a scheduled meeting shown first (Granola's "Coming up" lesson). Hidden entirely until the user has a session.
6. **Search and filters row.** "Search what you said" · App · Language · **Style** (new) · "Transcribe a file".
7. **History by day.** Day headers carry a quiet total in the trailing edge: "Today · 1,204 words". Older days use `--ink2` for meta (the Things lesson: the present is crisp).

What does **not** go above the fold: share cards, streaks, tips, "What's new", referral, a Pro card, a setup percentage. At 680 pt this leaves room for about eight rows on a normal day, which is the point of Home.

### 6.2 (b) Stats worth showing, and their exact words

**Rules**

- Count only takes that produced text (Superwhisper had to fix negative and empty counts).
- Totals are text-free and survive deleting history; "Count words for Home" stops counting and clears them (already built).
- Compare the user only with their own past. No percentile, rank, grade, leaderboard or "Power usage".
- Every derived number has its method one click away ("How this is counted").
- Numbers follow the user's numeral preference (Western 0 to 9 or Arabic-Indic ٠ to ٩).

**Week line, rotating facts (keep the order: words first, end on words)**

| Fact                             | English                      | Short variant (narrow window) | Arabic draft (needs native review) |
| -------------------------------- | ---------------------------- | ----------------------------- | ---------------------------------- |
| Words                            | 4,812 words this week        | 4,812 words                   | ٤٬٨١٢ كلمة هذا الأسبوع             |
| Talking                          | in 38 minutes of talking     | 38 min talking                | خلال ٣٨ دقيقة من الكلام            |
| Change                           | 1,100 more than last week    | +1,100 on last week           | ١٬١٠٠ أكثر من الأسبوع الماضي       |
| Quieter week                     | Quieter than last week       | Quieter week                  | أهدأ من الأسبوع الماضي             |
| Languages (bilingual users only) | 60% English, 40% Arabic      | EN 60% · AR 40%               | ٦٠٪ إنجليزي، ٤٠٪ عربي              |
| Private                          | All of it stayed on this Mac | Stayed on this Mac            | بقي كله على هذا الجهاز             |

- "Quieter than last week" replaces any negative number. Never "−300 words" and never guilt.
- "All of it stayed on this Mac" only shows when it is true for every take that week; otherwise the panel says "3 tidy-ups sent text to OpenAI" (fact, not alarm).

**"This week" panel (opens from the week line)**

- Talking: "38 min".
- Your pace: "142 words a minute" with the note "Silence isn't counted." (Wispr excludes silence "when possible"; Kalima has the audio locally, so it can do it always.)
- Time saved: "About 1 h 52 min, compared with typing at 40 words a minute". The typing speed is editable ("Change ›"), so the claim is the user's own. A Handy user called time saved "speculative" (Handy #194); an editable baseline answers that.
- Learned: "Kalima learned 3 words this week" (Dictionary entries added, by hand or by suggestion).
- Lifetime, as a picture, not a score: "About the length of a short novel" at 40,000 words; "About two novels" at 160,000 (Wispr's book idea, with Kalima's own thresholds; the 80,000-word book is Wispr's). Shown once a milestone is crossed, inside the panel only. No notification.

**Not on Home:** streaks, heatmaps, WPM gauges, filler counts. They belong, if anywhere, in a later Insights page (`11-design-language-and-motion-spec.md` §4.7). See section 7 for the streak decision.

### 6.3 (c) History design

**Search**

- Keep searching both what you said and what Kalima wrote (already true; Superwhisper only searches one side).
- Extend the Arabic fold beyond diacritics: treat أ إ آ ٱ as ا, ة as ه, ى as ي, drop tatweel (ـ), and match Arabic-Indic digits to Western digits. Today's `fold` only strips diacritics and combining marks.
- Highlight matches in both texts (Monologue 1.5.1 does highlighting).

**Filters:** App, Language (with "Both in one"), **Style** (new: Formal, Casual, Just my words…), and **Needs attention** (only shown when something failed). All filters are chips with the current value in words ("App: Slack"), cleared with one "Clear" link.

**Grouping:** by day, newest first, day total on the header. No grouping by app (the App filter does that job; a second grouping mode adds a control and a decision).

**Row**

- App icon, the text (user content may clamp at 3 lines; our labels never truncate), time and length.
- Chip only where the text changed: **"Tidied"** (rename from "Enhanced"), "Tidied by OpenAI" when a cloud provider did it.
- Hover or focus: Copy, Paste again, Play. Visible without hover on the newest take (6.1 item 3) and on failed takes (Try again).

**Expanded**

- You said / Kalima wrote, with changes highlighted (VoiceInk "Show changes").
- **Rewrite as…** (new): pick another style and get a new version under the same take, with "Use this one" to swap which text Copy and Paste again use. The original take is never overwritten. Competitor precedent: Superwhisper "Process again", VoiceInk "Enhance again", Spokenly "Apply any mode", Aqua "Rerun transcription".
- **Write it in English / اكتبها بالعربية** (new, see idea 3).
- Play with a scrubber; "Heard by … · tidied by …"; "What left your Mac" (keep exactly as is).
- Fix a word (already built) and Learn a correction.

**Keyboard:** ↑ ↓ move, Return expands, Space plays, ⌘C copies, ⌘⇧V pastes again, ⌘⌫ deletes (with the confirmation), ⌘F search, Esc collapses. Shown in a "Keyboard" line in Help, not on the page.

**Bulk:** ⌘-click or Shift-click selects; a bar appears with Copy all, Export, Delete. (VoiceInk and Superwhisper have bulk; Kalima does not yet.)

**Privacy controls (Settings › Privacy, linked from Home's "…" menu)**

- Keep history: Don't keep / 1 day / 2 weeks / 3 months / Forever. Keep recordings: Don't keep / 1 day / 14 days / 3 months. Defaults 3 months and 14 days, matching `../05-dashboard-layout-setup.md` §4.
- **Never keep history from these apps** (new): a list prefilled with password managers and Keychain Access (Raycast's clipboard history excludes Passwords and Keychain Access by default, `../05-dashboard-layout-setup.md` §2).
- Export: Markdown (one file a day), CSV, JSON. See idea 6.

### 6.4 (d) Empty, first-run and error states

**First run (before any take):** keep `FirstDay.tsx` as is. It records for real, which is better than Willow's tour or Superwhisper's toasts.

**Days 1 to 7 (after the first take): a three-line "Getting set" list**, under the header, gone for good once done or dismissed:

- "Dictate into a real app" (ticks itself when a take lands in any app other than Kalima).
- "Teach Kalima a word" (opens Dictionary › Words).
- "Choose how emails read" (opens Styles › Email).
  No percentage, no progress bar, no badge on the sidebar, no notification. "Hide this" link at the end. (Willow's Learning Center and Wispr's setup cards are the precedent; the design law's "one idea per screen" is why it is three lines, not a checklist card.)

**Empty states**

| Situation                     | Copy                                                                           |
| ----------------------------- | ------------------------------------------------------------------------------ |
| Search finds nothing          | Nothing matches. Try fewer words. (exists)                                     |
| Filter finds nothing          | No dictations in Arabic yet. / No dictations in Slack yet.                     |
| Quiet week                    | Nothing yet this week (week line, last week greyed)                            |
| History kept off              | History is off. Kalima still writes, it just doesn't keep a copy. Turn it on › |
| Recordings expired            | The recording was cleared after 14 days. The text is kept.                     |
| Insights not unlocked (later) | Your patterns show after about 2,000 words. 640 so far.                        |

**Error states**

| Situation                            | Where                    | Copy                                                                                               |
| ------------------------------------ | ------------------------ | -------------------------------------------------------------------------------------------------- |
| Mic heard silence                    | Pill, then the row       | Pill: "Nothing heard. Check the microphone". Row: "Nothing heard · 6 s recording kept · Try again" |
| Text didn't land                     | Newest row               | Didn't land anywhere. Copy it ›                                                                    |
| Model stopped                        | Row                      | {{model}} stopped before it finished. Your recording is kept. (exists)                             |
| Cloud tidy-up failed                 | Row                      | Couldn't reach OpenAI. Kept what you said, untidied.                                               |
| Spoke a language not in My languages | Row, once a week at most | Sounded like French. Add it to your languages ›                                                    |
| History couldn't load                | Page                     | Couldn't load history. Try again (exists)                                                          |
| Disk full                            | Blocking strip           | Your Mac is out of space, so recordings can't be kept. Free some space ›                           |

The mic-silence and language rows copy the nudges every rival shipped in 2026 (Wispr, Spokenly, Monologue), but Kalima keeps them **in context** (pill and row) rather than as notifications.

**Notifications:** none by default except system-level failures. No milestone, tip, announcement or "come back" pushes. "What's new" lives in the update note and an About line, never on Home.

### 6.5 (e) Brand voice and visual identity

**Voice: calm, exact, bilingual, honest**

| Principle                          | Do                                                              | Don't                                                 |
| ---------------------------------- | --------------------------------------------------------------- | ----------------------------------------------------- |
| Say what happened, in verbs        | "Kalima wrote it in Slack."                                     | "Success!"                                            |
| One verb per idea, everywhere      | "Tidied", "tidy-up", "Who tidies it up"                         | Mix "Enhanced", "Polished", "AI-improved"             |
| Name what left the Mac             | "The text (not the audio) went to OpenAI."                      | "Your data is safe with us."                          |
| Facts about the user, never grades | "Quieter than last week"                                        | "Light usage", "Top 5%"                               |
| Short and plain                    | "Try again"                                                     | "Oops! Something went wrong. Please try again later." |
| Same warmth in both languages      | Arabic written by an Arabic writer, not translated line by line | Literal calques of English idioms                     |

Vocabulary to lock (INFERRED from the current strings): dictation (one take), recording (the audio), "what you said", "what Kalima wrote", tidy / tidied / tidy-up, style, Dictionary. Retire "Enhanced" and "AI" in user-facing copy where "tidied" works.

**Tagline options (for site and README, pick one):**

1. "Speak in Arabic or English. Kalima writes it, on your Mac."
2. "Say it once. In either language."
3. "Your words, written on your Mac."
   The current README line ("Offline, open-source AI dictation for macOS, Win & Linux", `docs/project/launch-kit.md`) is accurate but reads like a listing. Keep it for directories; lead the site with a human line.

**Visual identity**

- **The mark is the brand.** ة with two nuqtas (`../01-design-system.md`). Use it the way Raycast uses the keycap: as a figure, never recoloured, never decorated. The nuqta diamond is Kalima's only ornament (already used for timeline markers in spec 11 §4.5); do not add sparkles, gradients or glows (Monologue removed blur, shadow and glow from its recorder in 1.6.1).
- **Bilingual lockup.** "Kalima كلمة" set as a pair, Alexandria with its Arabic. No competitor can make this; Wispr's hub is in five European languages (`../wispr-flow.md` §4) and no rival documents an Arabic UI (UNVERIFIED, searched 21 Dec 2026).
- **Type-led, no mascot.** Wispr uses a small hand-drawn character, Aqua a pet. Kalima's character is the two scripts. Alexandria for numbers and big moments; Kalima Serif (Newsreader + Markazi Text) for documents and one line per page at most (spec 11 §2.4); SF for everything you operate.
- **Colour:** stay monochrome with the user's system accent for focus. Colour only for meaning (speaker identity later, delete in red). This matches Wispr, Granola and Linear's "colour only means something" pattern (`10-type-and-colour-measurements.md`).
- **Motion signature:** text "writes in" when a take lands on Home (spec 11 §5.3), right to left for Arabic and left to right for English. Nothing loops; reduced motion becomes a 120 ms fade.
- **Warmth without slop:** consider a very slightly warm ground in light mode (Wispr cream #FFFFEB and Granola's near-black ink are the references) only if it passes contrast in both themes; Linear found going too warm made neutrals muddy, so test before committing.

### 6.6 (f) Ten ideas competitors don't do, suited to a local-first bilingual app

None of these appeared in the competitor docs and changelogs read for this file. "Not found" is not proof of absence; check before claiming "first" in marketing.

1. **A weekly privacy receipt.** In the "This week" panel: "No audio left this Mac. 3 tidy-ups sent text to OpenAI." Built from the per-take "What left your Mac" data Kalima already records. Wispr counts usage even under "Never store my data"; Kalima can show the opposite with evidence.
2. **Language mix as a first-class fact.** "60% English, 40% Arabic, 14 dictations used both." The filter "Both in one" already exists; surface it in the week panel and as a filter result count.
3. **Write it in the other language, from history.** One action on an expanded row: "Write it in English" / "اكتبها بالعربية", run by the same tidier the user chose (local model by default), saved as a new version under the take. Wispr's Transforms are custom prompts (01 inventory §3.2); none of the rivals documents a one-click cross-language rewrite in history (UNVERIFIED).
4. **Arabic-aware search.** Fold alef forms, taa marbuta, alef maqsura, tatweel and digits (6.3), and later match a name across scripts ("Yousof" finds "يوسف") using the Dictionary's own pairs. Rivals document plain text search only.
5. **Keep my dialect, or write فصحى.** A Style choice for Arabic: keep the speaker's dialect as said, or tidy into Modern Standard Arabic. Willow markets dialect recognition (https://willowvoice.com/use-cases/arabic) but no rival documents a dialect-vs-MSA output choice (UNVERIFIED).
6. **History you can read without Kalima.** An optional folder where Kalima writes one Markdown file a day (Obsidian-friendly, Arabic and English intact). Pair it with a plain promise on the About page: "Your history is files on your Mac. If Kalima stopped tomorrow, you could still read every word." Arc's shutdown (https://arc.net/) is why people value this.
7. **A private take.** Hold a modifier (or say "off the record" at the start) and that one dictation is written but never stored, counted or kept as audio. Plus the per-app "Never keep history" list prefilled with password managers.
8. **Your year in words, made on your Mac.** A December recap rendered locally as an image the user can save: words, talking time, language mix, most-used style, "about two novels". No upload, no text from dictations, no rank. Willow's "Out Loud" (19 Dec 2026) and Wispr's share cards are cloud-account features; this one never leaves the Mac unless the user drags the image somewhere. Offer the Hijri year as an alternative calendar for users who prefer it.
9. **Bidi-safe copy.** "Copy for this app" adds the invisible direction marks (RLM/LRM) that keep punctuation and numbers in the right place when mixed Arabic and English text is pasted into apps that handle bidi badly. A real pain for bilingual writers that English-first apps have no reason to solve.
10. **Quiet milestones.** Milestones exist ("About the length of a short novel") but appear only when the user opens the week panel. Never a notification, never a badge, never a streak that can break. Positioned openly against Wispr's "Milestones" pushes being on by default.

---

## 7. Where this departs from earlier study files

- **Streaks.** `11-design-language-and-motion-spec.md` §4.7 puts "12 days in a row" in a future Insights page; `../05-dashboard-layout-setup.md` §3 says no streak anywhere. Recommendation here: **no streak on Home, and none in Insights either.** The 7-day bars already show which days you dictated without a number that can break. Handy's maintainer called streaks "borderline… a dark pattern" (https://github.com/cjpais/Handy/pull/442), and the December 2026 market (Wispr streak pushes, Aqua's streak gear) makes calm the clearer position. Owner decision.
- **Time saved.** 05 hides it behind "How this is counted". Kept, with one change: the typing baseline is editable, so the number is the user's own claim.
- **Greeting.** 05 and the design law reject "Hello, name" dashboards. Kept, with the one-line greeting-plus-fact as the only allowed form (6.1).
- **Filler coaching** (spec 11 §4.7) is not recommended for Home. If Insights ships, keep it there and phrase it as a fact with evidence, as spec 11 already does.

## 8. Not verified, check on real installs

- Wispr Home's exact card order and whether a setup checklist exists (no source describes one).
- What Willow's "Out Loud" shows.
- Whether Wispr's Leaderboard is live for individuals or still internal.
- VoiceInk's current dashboard (article 404s).
- Whether any rival has an Arabic or right-to-left app interface (searched; none found).
- Spokenly's Home layout beyond "stats and share cards" and "streak, pace and stats".
- The Arabic drafts in 6.2 need a native writer's pass before shipping.

## Sources

Dictation apps

- https://wisprflow.ai/ · https://wisprflow.ai/whats-new · https://wisprflow.ai/pricing
- https://docs.wisprflow.ai/articles/5096240724-navigating-the-wispr-flow-app-desktop-ios-and-android
- https://docs.wisprflow.ai/articles/8760230576-your-usage-tab-track-your-dictation-stats-in-wispr-flow
- https://docs.wisprflow.ai/articles/2250194357-customize-notification-preferences-by-category
- https://docs.wisprflow.ai/articles/4760791189
- https://docs.wisprflow.ai/articles/7140488640-trial-end-value-summary-in-wispr-flow
- https://docs.wisprflow.ai/articles/7413787433-leaderboard-see-how-you-rank-among-wispr-flow-users
- https://docs.wisprflow.ai/articles/4035125515-voice-profile-your-personalized-dictation-insights (404 on 21 Dec; content via search summary)
- https://pricingsaas.com/news/article/wispr-flow-drops-numeric-free-plan-limits-makes-pro-meetings-unlimited (3rd-party)
- https://superwhisper.com/changelog · https://superwhisper.com/docs/get-started/history.md · https://superwhisper.com/docs/get-started/quickstart
- https://www.monologue.to/changelog · https://www.monologue.to/ · https://every.to/source-code/how-to-design-software-with-weight
- https://spokenly.app/changelog
- https://tryvoiceink.com/docs/transcription-history
- https://aquavoice.com/guide/history · https://aquavoice.com/pet · https://aquavoice.com/changelog
- https://willowvoice.com/changelog · https://willowvoice.com · https://willowvoice.com/use-cases/arabic · https://www.getvoibe.com/resources/willow-voice-review/ (competitor-authored)
- https://docs.macwhisper.com/article/14-how-to-use-the-dictation-feature
- https://github.com/cjpais/Handy/pull/442 · https://github.com/cjpais/Handy/issues/194 · https://github.com/cjpais/Handy/issues/108

Other references

- https://docs.granola.ai/help-center/getting-started/granola-101 · https://www.granola.ai/blog/a-new-look-for-granola
- https://otter.ai/blog/home-update
- https://raycast.com/press · https://raycast.com/blog/hype-team
- https://linear.app/now/how-we-redesigned-the-linear-ui · https://linear.app/now/behind-the-latest-design-refresh.md
- https://www.macstories.net/reviews/things-3-beauty-and-delight-in-a-task-manager/
- https://arc.net/

Repo files read: `src/pages/home/HomePage.tsx`, `WeekLine.tsx`, `FirstDay.tsx`, `homeModel.ts`, `src/i18n/locales/en/home.json`, `docs/study/01-design-system.md`, `docs/project/launch-kit.md`, and the study files listed at the top.
