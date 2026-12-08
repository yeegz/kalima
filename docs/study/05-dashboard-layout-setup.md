# Main window, dashboard, setup and preferences: what goes where

Researched 8 Dec 2026. Read-only: web search, web fetch, Apple's HIG (its public JSON), public GitHub issues through `gh api`, and this repo. No app was installed or signed into, and nothing was downloaded to run.

The question: how should Kalima's main window, Home, Styles, Dictionary, Models, Settings, onboarding and menu bar be laid out? What goes above the fold? How do lists, details and settings scale from a 13" Air to a 27" display, in English and in right-to-left Arabic?

**Labels**

- **OBSERVED**: stated by the maker (docs, changelog, HIG, code) or quoted from a named person, with the URL.
- **OBSERVED (3rd-party)**: a reviewer or search summary saw it; not checked against the shipping app.
- **INFERRED**: my reading or recommendation. No source states it.

**Limits of this pass**

- Reddit refuses our fetcher. User opinion therefore comes from GitHub issues (Handy's own), Product Hunt, App Store snippets and reviews.
- Mobbin, Refero and Lazyweb pages did not return readable text, so there are no measured row heights for competitors. Every pixel size below is INFERRED unless it cites code.
- Wispr's Settings presentation (modal or page) and Things 3's settings tabs could not be confirmed.

Related: `wispr-flow.md`, `spokenly-and-peers.md`, `raycast-and-mac-craft.md`, `02-inventory.md`, `04-oss-dictation-standouts.md`, `01-design-system.md`, drafts in `docs/design-drafts/`.

---

## Summary (one screen)

1. **Every leader moved history onto Home in 2025–2026.** Wispr (May 2025), Superwhisper 3.0 and 3.5 ("scroll down right into your History"), Monologue ("Dictations"). Stats sit above the history as a small block. Kalima's draft already does this. Keep it.
2. **Stats: people ask for them, makers distrust them.** Handy's maintainers rejected five stats PRs; one called streaks "borderline… a dark pattern". A Handy user wanted words and minutes per day and called time saved "speculative". Superwhisper had to fix "negative time saved". **Kalima: one sentence of words and minutes this week. No streak, heatmap, leaderboard, percentile or share card. WPM and time saved go behind "How this is counted".**
3. **History is a safety net first.** It is there for text that "landed in the wrong field" (Handy's maintainer). The 2026 baseline is: search over both raw and polished text, copy on hover, replay audio for 14 days, retry failed ones inline, and keep the raw text next to the polished. Privacy baseline: keep, auto-delete after 24 hours, or never store (Wispr). Stats are counted separately and contain no text.
4. **Row detail: expand in place, one row at a time.** Wispr, Superwhisper and Monologue use cards that expand. Superwhisper and VoiceInk add a details sidebar for power data. Kalima keeps inline expand at every width and puts engine and timing data behind "More detail".
5. **Settings: stay in the main window, but behave like a Mac settings window.** Wispr, Spokenly, Monologue and Voibe put Settings in the main window's sidebar. Raycast and the HIG use a separate ⌘, window. Kalima has one window (and tight memory), so:
   - ⌘, opens the main window on Settings, at the last group used (HIG: "Restore the most recently viewed pane").
   - The sidebar _swaps_ to the settings groups with "‹ Kalima" on top (Linear and System Settings pattern). No third column.
   - A search field sits on top of that sidebar, and ⌘F focuses it (Raycast).
6. **Controls follow the HIG's grouped-form rule.** Mini switches in grouped rows ("consider using a mini switch… rows that have a consistent height"). Checkboxes only for sub-options and multi-select lists. Pop-ups for more than about five choices. Radio pictures for Appearance and bar position. Sliders only for volume.
7. **Onboarding: 6 screens, not 9.**
   1. Welcome + languages, with the model download agreed on the same screen
   2. Permissions
   3. Microphone
   4. Shortcut
   5. Try it
   6. You're set
   - Cut "Writing" and "Last things": the HIG says to postpone non-essential customisation. Cut the "Speech model" screen: the pick and its size sit on the Welcome screen.
8. **Menu bar: a native menu, not a popover.** The HIG says "Display a menu — not a popover", and Wispr, Superwhisper, VoiceInk and Spokenly all use menus. A native menu is right-to-left, keyboard and VoiceOver correct for free, and costs no second webview.
9. **Window:**
   - Default 980×680 pt, minimum 760×520.
   - Content capped at about 760 pt and centred. Sidebar 208 pt; it becomes a 56 pt icon rail below 860 pt.
   - It mirrors fully in Arabic.
   - Today Handy's main window is 720×600 and that is also its minimum (`src-tauri/src/utils.rs:26`).
10. **Text size is ours to provide.** macOS's per-app Text size is reported as unusable by third-party apps, and WebKit pins the system body font at 13 px. Copy Raycast: Default, Large, Larger, plus ⌘+ and ⌘−.
11. **Notices:** say it where it matters (Models row, Settings row). Use one top strip only when dictation is blocked. Never toasts in the window.
12. **Surprises:**
    - Apple's HIG prefers **checkboxes** for single settings on the Mac, but allows mini switches in grouped forms. System-Settings-style rows are on the HIG's side.
    - The HIG says **not** to put critical items at the bottom of a sidebar. The draft's "Ready to listen / fn" card sits there; cut it.
    - Superwhisper's search matches **only the original dictation**, not the AI result. Search both.

---

## 1. Main windows of the dictation apps (2026)

### 1.1 At a glance

| App              | Sidebar                                                                                              | Lands on                                             | Above the fold                                                                        | History detail                                                                                                        | Search / filter                                           | Settings                                                                                                     |
| ---------------- | ---------------------------------------------------------------------------------------------------- | ---------------------------------------------------- | ------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| **Wispr Flow**   | Home, Insights, Dictionary, Snippets, Style, Scratchpad, Transforms; Settings and Help at the bottom | Home                                                 | Stats widget (collapsible), word count, your shortcut, then history by date           | Hover row: copy, flag, play (14 days); inline Retry / Recover                                                         | Search box over history grouped by date                   | Sections: General, System, Account, Plans and Billing, Data and Privacy, Notifications, Shortcuts (a dialog) |
| **Superwhisper** | Home, History (merged into Home), Meetings, Modes, Vocabulary, Configuration; sidebar can hide       | Home; "Opening the app again shows settings" (3.3.1) | "simpler setup, new design & scroll down right into your History" (3.5.0)             | Cards with expand/collapse and copy on hover; info icon opens a details sidebar; reprocess icon                       | "Search history" matches the original dictation only      | Settings window with a sidebar, redesigned five times since 2024                                             |
| **Spokenly**     | Home, Settings, Transcribe File, History, Modes, Contact Us, AI Models                               | Home                                                 | Stats and share cards (2.30.0)                                                        | Every pipeline stage with diffs; model and speed; paste destination                                                   | Search by app (2.25.0); sortable table (2.36.0)           | In-window, "grouped into clear sections" (2.31.2), "Cleaner settings dialogs"                                |
| **Monologue**    | Dictations (was Home), Instructions, Dictionary; Settings                                            | Dictations                                           | Stats with 30-day or lifetime toggle, activity chart, "Recent dictations", "View all" | Cards: play/pause, copy, retry, delete, feedback; audio 14 days                                                       | Search with highlighting (1.5.1)                          | Sections: Account, Plan, Dictation, Mic and audio (live meter), System, Notes, Data and privacy              |
| **VoiceInk**     | Dashboard, History, Modes, Dictionary, Settings…                                                     | Dashboard                                            | Activity, "estimated time saved", model performance                                   | Click opens details: Recorded (play), Transcribed, Processed, Enhanced, each with "Show changes"; ⌘I for full details | Search + Mode buttons above the list; checkboxes for bulk | Gear on History opens History Settings                                                                       |
| **Voibe**        | Dashboard tabs: history, dictionary, settings, account                                               | Dashboard                                            | Not documented                                                                        | One-click copy                                                                                                        | Not documented                                            | In-window tab; ⌘, works since 2.25.0                                                                         |
| **Aqua Voice**   | History tab, Settings                                                                                | Not documented                                       | Not documented                                                                        | "Replay"                                                                                                              | Not documented                                            | Keybindings with a pencil per row                                                                            |
| **Willow**       | Not documented                                                                                       | Home                                                 | Reportedly a "Learning Center… one quick step at a time"                              | Play or download audio (Windows)                                                                                      | Not documented                                            | Notifications tab; "Redo Personalization Setup"                                                              |
| **MacWhisper**   | File transcription app; dictation history is in the menu bar (10 most recent)                        | File list                                            | —                                                                                     | —                                                                                                                     | —                                                         | Separate settings                                                                                            |

Sources:

- Wispr: https://docs.wisprflow.ai/articles/5096240724-navigating-the-wispr-flow-app-desktop-ios-and-android, https://wisprflow.ai/whats-new, https://docs.wisprflow.ai/articles/2503460374-retry-failed-transcriptions
- Superwhisper: https://superwhisper.com/changelog, https://superwhisper.com/docs/get-started/history.md
- Spokenly: https://spokenly.app/changelog, plus `spokenly-and-peers.md` §1.4
- Monologue: https://www.monologue.to/changelog, plus `spokenly-and-peers.md` §4.4
- VoiceInk: https://tryvoiceink.com/docs/transcription-history, https://tryvoiceink.com/docs/introduction
- Voibe: https://www.getvoibe.com/release-notes/
- Aqua: https://app.aquavoice.com/guide/history, https://aquavoice.com/faq
- Willow: Learning Center from a search summary of its changelog (OBSERVED, 3rd-party); Notifications tab and Redo Personalization from https://willowvoice.featurebase.app/changelog
- MacWhisper: `spokenly-and-peers.md` §7

All rows are OBSERVED except where marked.

### 1.2 What the timeline shows (OBSERVED, dates from the changelogs above)

- **History came home.**
  - Wispr: "Flow Home 2.0" (9 May 2025).
  - Superwhisper: "History now lives on the Home screen" (3.0.0, 15 Oct 2026). Before that it went through "History moved to it's own window" (1.24.0, Jan 2024) and "Bring Recording History into settings view" (1.18.3).
  - Monologue renamed Home to "Dictations" (1.5.0).
  - Three makers tried separate places and converged on one page.
- **Promo cards get removed.**
  - Superwhisper: "Removed the import card from the top of History" (3.2.1), five days after adding it.
  - Monologue added "a sidebar card when an update is available" (1.0.68). That is an informational card, not a promo.
- **Stats keep being added, and fixed.**
  - Superwhisper added stats (2.7.0), then "Fixed negative time saved showing on homepage stats" (2.10.0), then "Empty dictations no longer count toward WPM and time saved" (3.2.0).
  - Voibe Windows: "Deleting a transcript no longer lowers your Home stats" (2.0.1).
  - VoiceInk: stats are "separate text-free session metrics" that survive deleting history.
- **Window behaviour.**
  - Wispr: "Flow now starts quietly in the background when it launches at login, instead of popping the hub window open" (21 Aug 2026).
  - Superwhisper 3.3.1: menu bar only and no Dock icon by default.
  - Voibe 3.0.0: "The Voibe window can now be made bigger, and it remembers the size you choose."

### 1.3 First run vs day 30

- **First run:**
  - Superwhisper's 3.5.0 Home puts "simpler setup" at the top (OBSERVED).
  - Willow reportedly has a step-by-step Learning Center on Home (OBSERVED, 3rd-party search summary).
  - Wispr shows your shortcut and word count on Home (OBSERVED).
  - Monologue's 1.5.0 Home has "clearer instructions" (OBSERVED).
- **Day 30:**
  - The problems change to scale: Superwhisper "Fixed scroll stutter in Home with large histories" (3.5.1); Monologue "History opens faster… even with tens of thousands of dictations" (1.6.0).
  - Search, multi-select and bulk delete arrive: Superwhisper 2.8–2.14; VoiceInk checkboxes.
- **Empty states:** almost undocumented. Monologue fixed "empty activity states" (1.0.38). INFERRED: nobody treats them as a designed moment, which is a chance for Kalima.

---

## 2. Reference apps for lists and settings

- **Raycast Settings (OBSERVED, https://manual.raycast.com/settings):**
  - A separate window opened with ⌘,.
  - Tabs: Account, General, Launcher, Shortcuts, Keyboard, Advanced, Organizations, About, AI (with sub-panes), Applications, Extensions.
  - **⌘F searches settings** "for a setting, command, extension, or keyword", and picking a result jumps to it.
  - The Extensions tab is a list with a detail area.
  - General → Appearance has **Interface Size: Default, Large, Larger**, which scales every window ("all UI elements scale with it", `raycast-and-mac-craft.md` §1).
- **Raycast Clipboard History (OBSERVED, https://www.raycast.com/core-features/clipboard-history.md, https://manual.raycast.com/clipboard-history):**
  - Layout: a list on the left; "On the right is a detailed view with the full content and some additional metadata". Typing filters.
  - ⌘P filters by type. ⌘⇧P pins. ⌃X removes; ⌃⇧X removes all, marked as a danger zone.
  - Retention 1 day to 3 months, longer on Pro. "Longer retention isn't enabled automatically."
  - Disabled Applications list, with Passwords and Keychain Access excluded by default.
- **Maccy (OBSERVED, https://github.com/p0deje/Maccy):**
  - ⇧⌘C pops up a menu. You type to filter; ⌘1…9 picks; ⌥Return pastes; ⌥Delete removes; ⌥P pins.
  - Full text appears in a tooltip after a pause.
  - It skips confidential and temporary types (password managers) by default.
  - Lesson (INFERRED): a recent-items picker can be a native menu with type-to-filter. No window is needed.
- **Paste (OBSERVED, App Store listing via search):** filter by app, date, device or type. Pinboards "never expire".
- **Linear (OBSERVED):**
  - Settings are in-window pages with a "Back to app" control (fixed in a 2026 changelog). ⌘K moves between settings pages: https://linear.app/changelog/2025-07-24-dashboards.
  - The 2026 refresh made sidebars "slightly dimmer, allowing the main content area to stand out": https://linear.app/changelog/2026-03-12-ui-refresh.
  - The essay "Settings are not a design failure" treats the settings home as a place to teach features: https://linear.app/blog/settings-are-not-a-design-failure.
- **Things 3, Craft, Notion Calendar:** I found no readable source for their settings or dashboard layout.
  - Notion Calendar has a dedicated menu bar settings tab ("Menu bar calendar", days shown) and onboarding steps: sign in → connect calendar accounts → link Notion → notifications. OBSERVED: https://www.notion.com/help/guides/getting-started-with-notion-calendar
  - Things 3 is widely known to use a separate ⌘, window with toolbar tabs. INFERRED, not verified.

---

## 3. Stats: valued vs gimmicky

**Demand is real (OBSERVED).** Handy has rejected five stats contributions:

- #194 "Dashboard for Handy"
- #442 "analytics dashboard"
- #1086 "basic stats to history panel"
- #2038 "dictation usage stats on the History page"
- #2086 "lifetime word counter and GitHub-style Insights heatmap"

The maintainer on #2086: "NO. I've literally closed so many of these". https://github.com/cjpais/Handy/pull/2086

**What users say they value (OBSERVED):**

- "what I want are minutes per day and words per day. I don't really care for time saved as that's speculative anyway." Handy #194: https://github.com/cjpais/Handy/issues/194
- A contributor: "the streak was a fun way to build the habit". A co-maintainer replied that streaks were "the only bit… I might look at occasionally". Handy #442: https://github.com/cjpais/Handy/pull/442
- A 2026 review: stats are "a useful gauge of how embedded the tool has become". https://www.buildfastwithai.com/blogs/wispr-flow-review-2026-pricing-alternatives
- Reviewers quote their own WPM percentile and corrections count as proof in reviews ("top 11 percent… 154 words per minute"). https://mrktcorrect.com/blog/wispr-flow-review
  - So share cards work as marketing for the maker. INFERRED: that is the maker's interest, not the user's.

**What is gimmicky or risky (OBSERVED):**

- Streaks: "I'm personally a bit against 'streaks'… borderline of being a dark pattern/fueling some addictive tendency" (cjpais, Handy #442).
- Time saved is an estimate against an assumed typing speed. It needed fixes for negative values and empty dictations (Superwhisper 2.10.0 and 3.2.0).
- Percentile ranks and leaderboards (Wispr Insights) can't be checked. The other studies class gamified ranks as fighting a calm brief (`spokenly-and-peers.md` §10.3).
- Wispr's own stats page shows how heavy this gets: a WPM tile with "Top X%", a corrections tile, words by platform, category bars with half-weighting for email, a heatmap with five shade bands, and current and longest streak. https://docs.wisprflow.ai/articles/8760230576-your-usage-tab-track-your-dictation-stats-in-wispr-flow
- Privacy: Wispr keeps counting stats even under "Never store my data" ("usage figures only": words, duration, timestamp, app).

**Recommendation (INFERRED):**

- One sentence on Home: words this week and minutes of talking.
- Clicking it opens "How this is counted". That shows words a minute and time saved, with the method in one line ("compared with typing at 40 words a minute").
- Count only dictations that produced text.
- Keep the counters text-free, so deleting history doesn't lower them, and let "Count words for Home" turn them off.
- No streak, heatmap, gauge, percentile, leaderboard or share card. That also fits the design law's ban on stat tiles and "Hello name" dashboards.

---

## 4. History: what people use it for

**Jobs, in order of evidence (OBSERVED):**

1. **Recover text that didn't land.**
   - "history was implemented because occasionally if you paste into the wrong text field or none at all and you wanna come back to the history." (cjpais, Handy #108: https://github.com/cjpais/Handy/issues/108)
   - Wispr: no text field means the text goes to the clipboard and History.
   - Wispr: "Reopen the app, go to History, and click Recover" after quitting mid-dictation (1 May 2026).
2. **Retry failed ones.**
   - Wispr: inline Retry for "Failed or empty recordings lasting at least 5 seconds", Recover for interrupted ones, Enter on a selected row retries, and the retried text replaces the row.
   - Audio has a "14-day retry window". After that "transcript rows remain, but inline Retry/Recover and playback disappear."
   - Monologue: "Retry failed transcriptions directly from history" (1.0.41).
3. **Re-paste and copy.** Copy on hover is everywhere (Wispr, Superwhisper 3.3.0, Monologue). VoiceInk's right-click menu has Copy and Paste.
4. **Audio replay.**
   - Wispr: "Hover over any row from the last 14 days and hit play" (5 Aug 2026).
   - Monologue: play/pause on cards. Superwhisper: segmented playback.
5. **Raw vs polished.**
   - VoiceInk shows each stage with "Show changes". Spokenly shows "every stage of the processing pipeline, with diffs".
   - Wispr's "Undo AI edit" restores the raw transcript (24 Apr 2026).
6. **Re-run with another style.** Superwhisper Reprocess, VoiceInk "Transcribe again" and "Enhance again", Spokenly Windows "Apply any mode to a past History dictation".

**Grouping and search (OBSERVED):**

- Wispr groups by date, newest first.
- Spokenly macOS moved to a sortable table (2.36.0). INFERRED: that suits power users, not Kalima's calm brief.
- Superwhisper search matches the original dictation only. VoiceInk searches text and filters by Mode chips above the list. Spokenly searches by app.

**Privacy expectations (OBSERVED):**

- Wispr local storage: keep, auto-delete after 24 hours, or never store ("History is disabled and no audio is saved for recovery").
- Spokenly: from "not saving history" to forever, with the warning "You cannot undo it" on delete-all. https://spokenly.app/docs/history
- Superwhisper "Keep recordings for": Forever by default, 1 day to 1 year.
- VoiceInk:
  - Auto-delete transcripts after Immediately, 1 hour, 1 day, 3 days or 7 days.
  - Auto-delete audio alone after 1–30 days.
  - "Run Cleanup Now".
- Voibe added a "Save transcript history" toggle (2.19.0).
- Handy hid "don't keep history" in the debug menu on purpose. A user said "A couple of non-technical people I recommended Handy to were looking for this." (Handy #352: https://github.com/cjpais/Handy/pull/352)
  - Lesson (INFERRED): a no-history mode must be a plain, visible setting.

**Recommendation (INFERRED):**

- Search matches both what you said and what Kalima wrote.
- Filters: app, and "Needs retry" when there are failures.
- Keep the raw and polished text side by side only when they differ.
- Play while audio is kept. Retry is visible on failed rows, not only on hover.
- Privacy settings: Keep history (Don't keep / 1 day / 2 weeks / 3 months / Forever) and Keep recordings (Don't keep / 1 day / 14 days / 3 months). The defaults are history 3 months and recordings 14 days, matching Wispr's 14 days and the draft.

---

## 5. Settings and preferences

### 5.1 Separate ⌘, window or in-window?

**What the HIG says (OBSERVED, https://developer.apple.com/design/human-interface-guidelines/settings):**

- "When people choose the Settings item in your app's or game's App menu, your custom settings window opens. Typically, a custom settings window contains a toolbar that includes buttons for switching between views — called panes".
- "Avoid adding settings buttons to a window's toolbar".
- "Dim a settings window's minimize and maximize buttons".
- "Update the window's title to reflect the currently visible pane."
- "Restore the most recently viewed pane."
- "Minimize the number of settings you offer… too many settings can make the experience feel less approachable".
- "prefer letting people modify task-specific options without going to your settings area… filtering a list, make these options available in the screens they affect".
- "Respect people's systemwide settings and avoid including redundant versions of them".

**What apps do (OBSERVED, §1–2):**

- Separate window: Raycast, Superwhisper (its "settings window" is the app), MacWhisper.
- In the main window: Wispr, Spokenly, Monologue, Voibe, Linear.

**Recommendation (INFERRED): in-window, with the HIG's behaviour.**

- Kalima already has a main window with five sections. A second window means a second webview. That costs memory on a 16 GB Mac and duplicates the sidebar concept, and the design law says "one home per concept".
- So:
  - App menu → "Settings… ⌘," opens the main window on Settings.
  - Settings remembers its last group.
  - The window title becomes the group name.
  - There is no settings button in the toolbar.
- Inside Settings, the main sidebar is **replaced** by the settings groups, with "‹ Kalima" at the top to return. This is Linear's "Back to app" pattern.
  - It avoids the draft's three columns (212 sidebar + 188 group list + content). On a 760 pt window those leave about 360 pt for rows.
- Task options stay on their pages (HIG):
  - Styles holds tidy-up and the provider.
  - Dictionary holds fillers.
  - Models holds languages.
  - Settings holds only general, rarely changed things.

### 5.2 Making about 60 settings findable

- **Search** at the top of the settings sidebar, focused by ⌘F (Raycast).
  - It matches labels, descriptions and synonyms in English and Arabic (for example "dock", "mic", "ميكروفون").
  - Results list under their group. Return jumps to the row and outlines it for about 1.2 s; with Reduce Motion that becomes a fade.
  - INFERRED; Raycast's ⌘F is OBSERVED.
- **Groups** (INFERRED): Shortcuts, Microphone, Bar, Sound, Pasting, Privacy, App, Advanced, About. Nine is the draft's set, and it is fine.
  - The HIG's sidebar rule: "show no more than two levels of hierarchy".
- **Advanced disclosure:**
  - One "Advanced" group at the end holds acceleration, VAD, chunking, model memory, typing tool, external script, audio channel, data folder and logs.
  - Debug stays behind ⌘⇧D as in Handy.
  - Don't scatter "Show more" inside every group (INFERRED).
- **Settings that are really pages** (languages, tidy-up provider, fillers) get a row in search results that jumps to that page. Two entry points to one _search_ is fine; two homes for one _setting_ is not.

### 5.3 Control per setting type (OBSERVED, https://developer.apple.com/design/human-interface-guidelines/toggles)

- "To present a single setting that can be on or off, prefer a checkbox."
- "Prefer a switch for settings that you want to emphasize… to turn on or off a group of settings".
- "Within a grouped form, consider using a mini switch to control the setting in a single row… rows that have a consistent height… use a regular switch for the primary setting and mini switches for the subordinate settings."
- "Use a checkbox instead of a switch if you need to present a hierarchy of settings."
- Radio buttons: "groups of two to five"; past about five, "consider… a pop-up button".
- Segmented controls: "Use a tab view in the main window area — instead of a segmented control — for view switching." https://developer.apple.com/design/human-interface-guidelines/segmented-controls
- Pop-ups: "a flat list of mutually exclusive options… Provide a useful default selection." https://developer.apple.com/design/human-interface-guidelines/pop-up-buttons

**Kalima's rules (INFERRED, from the above):**

| Setting type                                                                   | Control                                                          |
| ------------------------------------------------------------------------------ | ---------------------------------------------------------------- |
| On/off in a settings row                                                       | Mini switch, trailing edge, about 26×15 pt visual in a 44 pt row |
| The on/off that governs a group ("Tidy up my words", "Show the bar")           | Regular switch; dependent rows dim below it                      |
| A choice of up to 4 short options shown as pictures (Appearance, bar position) | Radio cards with a small picture: show the outcome               |
| 2–5 text options                                                               | Pop-up (keeps rows equal height)                                 |
| More than 5 options or long names (mic, model, sound, language)                | Pop-up                                                           |
| Multi-select (languages, apps to ignore)                                       | Checkbox list in a sheet                                         |
| Continuous with live feedback (volume)                                         | Slider that plays a preview on release                           |
| A duration or threshold (hold threshold, end padding, retention)               | Pop-up with named presets ("Short 0.15 s"), not a slider         |
| A key                                                                          | Key caps + "Change" (records in place)                           |
| An action                                                                      | Text button; red text plus a confirm for destructive actions     |

This changes the draft: Sound and Appearance segmented controls become a pop-up and radio pictures; the "Keep a little more at the end" slider becomes a pop-up.

### 5.4 Copy for labels and descriptions

OBSERVED models:

- Wispr is "plain, second person, verbs first" (`wispr-flow.md` §3.2).
- Spokenly says "simplicity first, with powerful features available when you need them".
- Apple: "Avoid using settings to ask for setup information you can get in other ways."

INFERRED rules:

- The label says the outcome in under 6 words and in sentence case ("Put my clipboard back", not "Clipboard restoration: Enabled").
- A description exists only to state a consequence or a cost ("Starts faster, but the orange mic light stays on."). Drop descriptions that restate the label: the draft's "Show the bar — The small pill that listens." The design law says "no label that restates its control".
- Values are in the user's units ("14 days", "Same as the Mac").
- Write the Arabic first-hand, not translated; mixed-script labels keep product names in Latin.

---

## 6. Onboarding and setup

### 6.1 What the best flows do

| App                 | Steps                                                                                                                                                                                           | Progress                                                    | Permissions                                                                                                 | Ending                                                                                        |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| **Wispr**           | Long. Lazyweb counts 21 steps (OBSERVED 3rd-party). Sign in → why → about you → privacy → permissions → mic test → shortcut → languages → practice in fake Gmail/Notion → time savings → Hub    | Short dashes at the top, Back/Next bottom right (3rd-party) | One card per permission with Allow. The page shows even when granted. Continue appears when all are granted | Opens the Hub. No closing screen                                                              |
| **Superwhisper**    | 4: permissions → mic test + shortcut → (auto Message mode) → practice message                                                                                                                   | Not documented                                              | Allow buttons; system audio optional; skipped permissions can be granted later                              | "Setup ends with a practice message." https://superwhisper.com/docs/get-started/quickstart.md |
| **Aqua**            | Sign in → mic + Accessibility → check that "microphone and shortcut work" → guided first dictation in another app                                                                               | —                                                           | —                                                                                                           | First real dictation                                                                          |
| **VoiceInk**        | 8: permissions → mic → model → AI key (skippable) → practice per mode → context → trust → licence                                                                                               | —                                                           | —                                                                                                           | While incomplete, the menu shows only "Complete Onboarding" and Quit                          |
| **Monologue**       | Sign in → mic → Accessibility → Screen Recording ("Not now") → restart. Later: "contextual onboarding help with animations and live shortcut hints"; "The Dot is now visible during onboarding" | —                                                           | One per screen                                                                                              | —                                                                                             |
| **Raycast v1**      | Welcome → extensions → hotkey → email → Launch Raycast (opens the real product)                                                                                                                 | —                                                           | Asks for Accessibility the first time a window command runs                                                 | Opens the product with a walkthrough item                                                     |
| **Arc**             | Account (criticised as pushy; https://deceptive.design/articles/arc-browsers-pushy-account-requirements) → import (skippable) → search engine → default browser                                 | —                                                           | —                                                                                                           | —                                                                                             |
| **Notion Calendar** | Sign in → connect calendars → link Notion → notifications (menu bar countdown)                                                                                                                  | —                                                           | —                                                                                                           | —                                                                                             |

Sources: `wispr-flow.md` §3, `spokenly-and-peers.md` §2.4, 3.4, 4.3, 5.2, `raycast-and-mac-craft.md` §5, plus the links in the table.

**Complaints (OBSERVED):**

- Wispr: "a few hoops to jump through", permissions took longer than expected (Product Hunt, in `wispr-flow.md`).
- Superwhisper: "Settings can feel overwhelming at first" and "15 to 30 minutes of configuration" (reviews collected at https://tldv.io/blog/superwhisper-review/ and https://www.getvoibe.com/resources/superwhisper-review/; the Voibe one is a competitor).
- Handy: users stuck on the Accessibility wait on macOS 26/27 ("It doesn't show Handy within Accessibility", "this message is outdated too"). https://github.com/cjpais/Handy/issues/2546
- Superwhisper had to add "skip button to onboarding model download screen" (2.9.0) and fix "shortcut keys not being accepted during onboarding" (3.3.0).

**The HIG's rules (OBSERVED, https://developer.apple.com/design/human-interface-guidelines/onboarding):**

- "Teach through interactivity."
- "design a brief, enjoyable experience that doesn't require people to memorize a lot".
- "Don't let large downloads hinder onboarding."
- "Postpone nonessential setup flows or customization steps. Provide reasonable default settings".
- Put permission requests in onboarding when the app can't work without them.

### 6.2 The "set up and turned on" default (INFERRED from the above)

- Everything that makes dictation work is on at the end, with no review screen:
  - start at login
  - sounds
  - the bar
  - history (14-day recordings)
  - paste last (⌃⌘V)
  - Apple Intelligence tidy-up with the "Clean" style
- Only things that need consent are asked: the download size, permissions, and start at login (the HIG says to let people choose the menu bar extra "during setup").

---

## 7. The menu bar

- **HIG (OBSERVED, https://developer.apple.com/design/human-interface-guidelines/the-menu-bar):**
  - "Display a menu — not a popover — when people click your menu bar extra. Unless the app functionality you want to expose is too complex for a menu".
  - "Avoid relying on the presence of menu bar extras… consider exposing app-specific functionality in other ways" (Dock menu).
  - The menu bar is 24 pt tall. Use a template symbol.
- **Apps (OBSERVED):**
  - Wispr: Open Wispr Flow, Help center, Talk to support, Quit.
  - Superwhisper: Toggle Recording, Transcribe File, History, Settings, input device, mode, update, Quit; history came back to the menu in 3.3.0.
  - VoiceInk: Toggle Recorder, Mode, Audio Input, Retry Last, Copy Last (⇧⌘C), Quick History (⇧⌘H), Show/Hide Dock Icon, Launch at Login, Settings, updates, Quit.
  - Spokenly: recent transcriptions (2.25.0).
  - MacWhisper: 10 recent.
  - Monologue: a popover that switches Dictation and Notes.
  - Sources: `wispr-flow.md` §5, `spokenly-and-peers.md` §2.2, 3.5, 4.5, 7.
- **INFERRED: a native menu beats the planned custom panel.**
  - It mirrors for Arabic, works with VoiceOver and the keyboard, and uses no webview memory.
  - Every needed item fits a menu: last dictation, recent items, language, mic, model status, notices.
  - Superwhisper's menu-bar state dot is coloured, which the design law bans. Kalima's icon changes shape instead (§10.9).

---

## 8. Scaling, accessibility and right-to-left

### 8.1 Window and display sizes

- HIG, all platforms (OBSERVED, https://developer.apple.com/design/human-interface-guidelines/windows): "Choose a minimum and maximum size for each window… If you don't set a minimum and maximum size… people could make it so small that UI elements overlap".
- HIG macOS sidebars (OBSERVED, https://developer.apple.com/design/human-interface-guidelines/sidebars):
  - "Consider automatically hiding and revealing a sidebar when its container window resizes."
  - "Avoid hiding the sidebar by default".
  - "Avoid putting critical information or actions at the bottom of a sidebar."
  - "show no more than two levels of hierarchy".
- HIG layout, macOS (OBSERVED): "Avoid placing controls or critical information at the bottom of a window." https://developer.apple.com/design/human-interface-guidelines/layout
- Displays:
  - 13" MacBook Air (M4) defaults to "looks like" 1470×956. "Larger Text" options go down to about 1280×832. OBSERVED (3rd-party, Apple Community): https://discussions.apple.com/thread/256083056
  - Native panel 2560×1664 (Apple spec, via the same search).
  - 27" Studio Display: 2560×1440 pt at 2x. INFERRED, standard figure.
- Today: Handy's window is 720×600, and the minimum equals the default (`src-tauri/src/utils.rs:26`, `src-tauri/src/lib.rs:1024`). The draft canvas is 1180×820, which is too big for a 13" Air with the Dock showing (about 956 − 37 menu bar − about 70 Dock ≈ 850 pt tall).

### 8.2 Text size, keyboard, contrast

- HIG (OBSERVED, https://developer.apple.com/design/human-interface-guidelines/accessibility):
  - "give people the option to enlarge text by at least 200 percent".
  - macOS default and minimum text: 13 pt and 10 pt.
  - Control size: 28×28 pt default, 20×20 pt minimum.
  - Spacing: about 12 pt around bezelled elements.
  - "Let people use the keyboard alone… Full Keyboard Access".
  - Increase Contrast: provide a higher-contrast scheme.
- macOS Text size per app: System Settings → Accessibility → Display → Text size. A developer reports it "isn't usable by 3rd party apps" (OBSERVED, forum, https://lists.apple.com/archives/cocoa-dev/2024/Jan/msg00004.html).
  - WebKit's `-apple-system-body` is 13 px on macOS and doesn't track a system setting (OBSERVED, https://bugs.webkit.org/show_bug.cgi?id=230348).
  - So Kalima must ship its own text size (Raycast's "Interface Size"), sized in rem, with ⌘+ / ⌘− / ⌘0. INFERRED.
- Design-law tension: the law asks for 44–48 px targets. The Mac's standard control is 28–32 pt, and `01-design-system.md` already chose 32 pt. Resolve it with 32 pt visual controls inside rows and hit areas of 40 pt or more. INFERRED.

### 8.3 Right-to-left (OBSERVED, https://developer.apple.com/design/human-interface-guidelines/right-to-left)

- Sliders and progress bars flip, and so do back, next and previous controls ("a back button must point to the right").
- "Preserve the direction of a control that refers to an actual direction".
- "Don't reverse the order of numerals in a specific number."
- "Align a paragraph based on its language, not on the current context." Paragraphs are three or more lines.
- "Use a consistent alignment for all text items in a list… including items that are displayed in a different script."
- "Don't flip logos or universal signs and marks", such as the checkmark.
- Clocks don't flip. A speaker icon's waves do.
- Arabic next to all-caps Latin may need "about 2 points" larger.
- Arabic may use Western or Eastern Arabic numerals depending on region. Use system formatting.

What this means for Kalima (INFERRED):

- Collapsed history rows align to the UI direction, even an English dictation in the Arabic UI.
- The expanded full text uses `dir="auto"` so a long English paragraph reads left-aligned.
- The "said → wrote" arrows in Dictionary flip; the play icon does not.
- Download bars fill from the right.
- Format numbers and dates with `Intl` and the user's locale (design law: "No hardcoded… locale").

---

## 9. In-window notices

OBSERVED patterns:

- **Wispr:**
  - Cards beside the bar, rate-limited.
  - "Smarter Notifications" with per-category mute (31 Mar 2026).
  - Language cards ("Speaking a different language?").
  - "Updates wait until you're done".
  - Sources: https://wisprflow.ai/whats-new and `wispr-flow.md` §1.4.
- **Monologue:** a sidebar card for updates (1.0.68).
- **Spokenly:** "Update checks now appear quietly in the sidebar and tray" (Linux 0.3.13).
- **Superwhisper:** "onboarding toasts" (2.13.0).
- **Willow:** an inactivity notification that "cannot be disabled" drew complaints (`spokenly-and-peers.md` §6).
- **Handy today:** a notice panel whose toasts last 8 s "Longer than a usual toast: a notice can carry a raw error worth reading" (`src/components/notices/NoticePanel.tsx`).

Kalima's rule (INFERRED):

1. **Inline first.**
   - A download's progress lives in its Models row.
   - A missing permission shows in the Settings row it breaks.
   - A failed dictation shows in its history row.
2. **One top strip only when dictation can't work.**
   - Mic or Device Control permission missing, no model and no Apple fallback, or disk full.
   - It sits under the page title, is full content width, and carries one action ("Open System Settings").
   - It disappears by itself when fixed (Wispr's self-clearing mic card).
   - Never more than one; show the most serious.
3. **Quiet sidebar line for non-urgent news:** "Update ready · Restart". It is text only, never a card and never a dot.
4. **No toasts in the main window.** Results and errors of a dictation belong to the bar.

---

## 10. What Kalima should do

All INFERRED, built on the evidence above. Sizes are in pt (= CSS px at 1x).

### 10.1 Window and scaling

- **Sizes:**
  - Default 980×680, centred on first open, then remembered (Voibe 3.0.0).
  - Minimum 760×520. 520 fits a 13" Air at "Larger Text" with the Dock showing.
  - No maximum. Full screen allowed.
- **Opening:**
  - At login: quiet, no window (Wispr Aug 2026).
  - The window opens on first run, from the menu, from the Dock icon, or with ⌘,.
  - It always opens on Home, except ⌘, (Settings, last group).
- **Dock icon:** shown while the window is open, hidden when it closes (menu bar app).
  - This changes Handy's documented rule ("Tray on → menu bar only, no Dock icon", AGENTS.md → Window and tray behavior). Decide it on purpose and update that table if adopted.
  - Watch Handy #2132 ("Dock icon keeps bouncing after closing the settings window", macOS 27.2 beta): https://github.com/cjpais/Handy/issues/2132
- **Layout:**
  - Sidebar 208 (the draft has 212).
  - Content area: max reading width **760** (Home, Dictionary, Styles), **680** for settings forms, **880** for Models. Centred, with 32 side padding (24 below 900 window width).
- **Narrow, under 860 window width:**
  - The sidebar becomes a 56 rail with icons and tooltips, plus a toolbar toggle (View → Show Sidebar ⌃⌘S).
  - Two-column parts stack: Styles' "For each app" and "Who tidies it up"; the expanded row's "You said" and "Kalima wrote".
  - Models table columns fold into a second line.
- **Wide (27"):** nothing new appears. More rows show. Content stays centred at its max width. No inspector column.
- **Text size:** App → Text size: Default (13), Large (15), Larger (17), plus ⌘+ / ⌘− / ⌘0. Everything in rem; rows grow, nothing clips.
- **Keyboard:**
  - ⌘1…⌘5 for sidebar pages, ⌘F search, ⌘, Settings.
  - ↑ ↓ move in lists; Return expands; Space plays; ⌘C copies the selected row; Esc collapses or clears search; ⌘⌫ deletes, with a confirm.
  - Full Keyboard Access: every control is reachable with Tab.
- **Contrast and motion:**
  - `prefers-contrast: more` raises hairlines from 8% to 20% and ink-2 to ink.
  - `prefers-reduced-motion` turns all moves into 120 ms fades (design system).
  - Check that WebKit supports `prefers-reduced-transparency` before relying on it.
- **RTL:** the whole window mirrors, sidebar on the right. Follow §8.3.

### 10.2 Sidebar

- **Items, top to bottom:**
  - Home ⌘1, Styles ⌘2, Dictionary ⌘3, Models ⌘4.
  - A spacer.
  - Settings ⌘5, with the update line above it when there is one.
- **Each item:** 32 tall, 16 icon + 13/500 label, radius 8. Selected fill is ink 6%. Same hover and press as the design system.
- **Header:** the brand mark 28 + "Kalima" (Alexandria 600, 18), in the title bar area beside the real traffic lights. Drop the fake ones (canvas only).
- **Look:** sidebar tint slightly dimmer than the content (Linear 2026).
- **Cut** the "Ready to listen / fn hold to talk" card.
  - It is status the HIG says not to put at the bottom of a sidebar, it duplicates the menu bar, and the design law says no status chips.
  - The shortcut is taught on the first-run Home and lives in Settings → Shortcuts.

### 10.3 Home

**Above the fold at 980×680** (content about 716 wide, about 600 tall):

1. Title "Home" (Alexandria 600, 26/34).
2. The sentence "This week: **4,812 words**, about **38 minutes** of talking."
   - 14/22, ink-2, numbers ink.
   - Click → "How this is counted" sheet (words a minute, time saved against 40 wpm typing, what counts).
   - Hidden until the first 100 words.
3. Search row, 36 tall:
   - a full-width field "Search what you said"
   - a trailing pop-up "All apps ▾" (real app icons, sorted by use)
   - a "Needs retry (2)" text button only when failures exist
4. History: date groups, about 7 rows visible.

**"Transcribe a file":** a secondary button at the title row's trailing edge, plus drop-anywhere on Home, plus File → Transcribe a File ⌘O. It no longer competes with search.

**Row, collapsed (56 tall, padding 10/16):**

- Leading: the **real app icon**, 20×20. Not a tinted plate with a drawn glyph: the design law says "Use real app icons".
- Line 1: text, 14/20, one line with an ellipsis.
- Line 2: meta, 12/16, ink-2: "Mail · 9:41 · Email style".
- Trailing:
  - On hover or focus: Copy, a 28 icon button with a 36 hit area.
  - Failed rows: an always-visible text button "Try again" (32), and line 2 says why in plain words ("Stopped early, the Mac ran low on memory · recording kept").
- Dividers are inset to the text.
- Rows sit straight on the page, not inside a 14-radius card per group. This also removes the draft's "every surface a card" look.

**Group headers:**

- 13/600 ink-2, 32 tall.
- Labels: Today, Yesterday, weekday names for the past week, then "Earlier in December", then month names.
- The header stays at the top while scrolling and fades in, with no slab (design law).

**Row, expanded (inline; one at a time; Return or click toggles; Esc closes):**

- The full text, `dir="auto"`, selectable.
- When the tidy-up changed something, two blocks side by side (stacked under 640): **You said** and **Kalima wrote**, with changed words underlined. When nothing changed, show the text once.
- Actions, 32 tall:
  - Copy (primary)
  - Paste again
  - Use what I said (only if different)
  - Play 0:02 (only while audio is kept)
  - Try with another style ▾
  - trailing: Delete (red text, then confirm)
- One line: "Stayed on this Mac." or "The text (not the audio) went to Groq." Then "More detail" discloses the engine, timings, language and parts.

**Empty and edge states:**

- **First run, no dictations:** a centred block at about 40% height.
  - Key caps **fn** + "Hold fn in any app and talk."
  - A second line: "What you say shows up here, newest first."
  - A one-line field "Try it here" that takes a real dictation.
  - No stats sentence. No checklist, because onboarding finished everything.
- **Model still downloading:** the Models row shows progress. Home shows no strip while Apple speech covers the wait. If it can't, the top strip says so.
- **History off:** "History is off, so Kalima doesn't keep what you say." + "Change in Settings" link. Stats still show if counting is on.
- **No search results:** "Nothing matches “cairo”." + "Clear search".
- **Day 30+:** virtualised list; search uses SQLite FTS over raw and polished text (`04-oss-dictation-standouts.md`). Multi-select with ⌘-click and ⇧-click, then a selection bar with Copy and Delete.

### 10.4 Styles

- **Above the fold:**
  - Title + "Tidy up my words" regular switch (trailing).
  - Category tabs (Personal / Work / Email / Other), 32 tall. Use a tab control (HIG: tabs, not segmented, for view switching).
  - Three example cards in an `auto-fit, minmax(200px, 1fr)` grid, each at least 132 tall. Picking saves at once (Wispr).
- **Below:**
  - "For each app": rows 44, real icon 20, name, pop-up.
  - "Who tidies it up": radio rows 56; a cloud choice reveals provider + key.
  - These sit side by side at 720+ content width and stack below.
- **Off state:** everything below the switch dims to 40% and the switch row says "Kalima pastes exactly what it heard."
- **Empty "For each app":** "Kalima uses your style everywhere. Add an app to give it its own." + "Add an app".
- **Cut:** the subtitle "How Kalima tidies what you say… Pick the example that sounds like you." It explains the page; the cards already show it. Keep at most one short line.

### 10.5 Dictionary

- **Above the fold:**
  - Title, with Import and Add (primary) at the trailing edge.
  - Tabs: Words / Snippets.
  - List rows 44: "When I say" → "Write"; edit on hover or Return; the arrow flips in RTL.
  - A search field appears once there are more than 20 entries.
- **Under Words:** the filler-words row (switch + "Edit list").
- **Add:** a small sheet with two fields and Save; Return saves and adds the next. Import CSV shows a preview and "Import 12 words" (Wispr).
- **Bulk:** ⌘-click for multi-select, then Delete with a confirm.
- **Empty:** "Add names and words Kalima gets wrong." Example row in ink-3: "kohere → Cohere". "Add a word" button.

### 10.6 Models

- **Above the fold:**
  - Language rows, 48 each: Languages you speak · Which language · Quick switch · Translate to English.
  - "Using now" with one model row.
  - "Better picks for English and Arabic" with up to 3 rows.
  - "Show all models (N)" opens the rest.
- **Model row, 64:**
  - Name (13/600) and a plain note (12).
  - Grade chips per language, the speed bars, size, and the action ("Download 2.4 GB", "Use", "In use ✓").
  - Under 700 content width, grades, speed and size move to a second meta line.
- **Downloading:** progress bar (fills from the right in RTL), "42% · about 3 min left", Pause, Cancel. Failed: "Stopped at 61%. Check the connection." + "Try again".
- "How grades work" stays a link to a short sheet.

### 10.7 Settings

**Layout:** the sidebar swaps to "‹ Kalima", a search field, then the groups. Content is one group per page, max 680 wide, rows 44 (56 with a description). Group title 17/650.

Settings and controls, mapped from the draft and `02-inventory.md`, about 58 in all. Descriptions are kept only where they state a cost.

| Group          | Settings (control)                                                                                                                                                                                                                                                                                                                                                                                |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Shortcuts**  | Hold to talk (keys) · Hands-free (keys) · Paste the last dictation (keys) · Swap to what I said (keys) · Switch language (keys) · Cancel (keys) · Tap or hold threshold (pop-up: Short, Normal, Long)                                                                                                                                                                                             |
| **Microphone** | Microphone (pop-up; "Comes back to this one when AirPods disconnect") · When the lid is closed (pop-up) · Keep the microphone ready (mini switch; "the orange mic light stays on") · AirPods mode (mini switch) · While I talk, other sound (pop-up: Pauses, Gets quieter, Keeps playing) · Keep a little more at the end (pop-up: Off, 0.2 s, 0.5 s) · A live level meter at the top (Monologue) |
| **Bar**        | Show the bar (regular switch; governs the rest) · Where it sits (radio pictures: Bottom, Top, Near the text) · Show words as I talk (mini switch; disabled with a reason when the model can't stream) · Show the app and style (mini switch) · Keep a small handle on screen (mini switch)                                                                                                        |
| **Sound**      | Start and stop sounds (mini switch; turning on plays it, as Wispr does) · Sound (pop-up, previews on change) · Volume (slider) · Play through (pop-up)                                                                                                                                                                                                                                            |
| **Pasting**    | How the text goes in (pop-up: Paste, Type) · Put my clipboard back (mini switch) · Press Return after pasting (mini switch + key pop-up when on) · Add a space after (mini switch) · Paste where I started (mini switch)                                                                                                                                                                          |
| **Privacy**    | What leaves this Mac (value + "See per dictation" link to Home) · Keep history (pop-up) · Keep recordings (pop-up) · Count words for Home (mini switch) · Delete everything (red text button; the confirm names what goes and says it can't be undone)                                                                                                                                            |
| **App**        | Menus and settings in (pop-up: System, English, العربية) · Appearance (radio pictures: System, Light, Dark) · Text size (radio: Default, Large, Larger) · Start at login (mini switch) · Show in the menu bar (mini switch) · Check for updates (mini switch) · Show what's new after updates (mini switch)                                                                                       |
| **Advanced**   | Acceleration (pop-up) · GPU (pop-up) · Skip silence (mini switch) · Silence detector (pop-up) · Long recordings in parts (mini switch) · Free model memory (pop-up) · Typing tool (pop-up) · External paste script (field) · Audio channel (pop-up) · Experimental features (mini switch) · Data folder (button) · Logs (button)                                                                  |
| **About**      | Version + Check now · Licence (MIT) · Built on Handy by CJ Pais · Source code · Report a problem                                                                                                                                                                                                                                                                                                  |

- **Cut "Open this window at start".** Use the Wispr behaviour instead: open on first run, quiet at login.
- **Missing permissions:** the affected row shows an inline line, for example under Pasting: "Kalima can't paste until Device Control and Data Access is on." + "Open System Settings".

### 10.8 Onboarding (6 screens)

- **Window:** 760×580 fixed, centred, not resizable.
- **Progress:** 6 short dashes in the title bar. Back on screens 2–6; screen 1 has none.
- **Primary button:** 40 tall, bottom trailing. No Skip except on Try it.
- **Keys:** Esc does nothing. ⌘Q asks "Quit setup? You can finish later from the menu bar."
- **Menu bar during setup:** only "Finish setting up Kalima" and Quit (VoiceInk).

1. **Welcome:** "Talk. Kalima writes."
   - The bar plays once as the hero and stops (design law: motion that settles).
   - Language chips (English, العربية, more…) and a small "Menus in" pop-up at the top trailing.
   - Under the chips, one line that changes with them: "For English and Arabic, Kalima will download Cohere Transcribe Arabic (1.1 GB). Change".
   - Button: **Download and continue**. The download then runs as a strip at the bottom of every later screen.
   - (Replaces the separate "Speech model" screen. The draft's CTA already said "Download".)
2. **Permissions:**
   - Two cards: Microphone, and Device Control and Data Access (macOS 27's name). Each has one Allow and one reason.
   - Cards tick themselves when you come back; re-check every 2 s (Wispr).
   - A "Not showing in the list?" link opens a sheet with the drag-in fix (Handy #2546).
   - Continue unlocks when both are on.
3. **Microphone:**
   - The real bar is the meter. "Say something. Do the bars move?" with Yes, and Change microphone.
   - The built-in mic is preferred, and AirPods get a one-line warning.
4. **Shortcut:**
   - Two rows: Hold to talk (fn) and Hands-free (fn Space).
   - "Press it now": the key caps light when pressed. Change records in place and warns of clashes.
5. **Try it:**
   - A pretend note. Hold, talk, let go. "You said / Kalima wrote" appears.
   - If the model is still downloading, Apple speech covers it (one line says so).
   - Buttons: Try again, Skip for now.
6. **You're set:**
   - A drawing of the menu bar with Kalima's icon: "Kalima lives up here."
   - "Hold fn in any app and talk."
   - One checkbox, checked: "Start Kalima when I log in".
   - One line: "History stays on this Mac. Recordings are deleted after 14 days."
   - Button: **Open Kalima** → Home, first-run state.

**Cut from the 9-step draft:**

- **"Writing"** (styles). The default "Clean" plus Apple Intelligence works. Styles appear once, as a quiet line on Home after the 10th dictation: "Want Mail to sound more formal? Styles".
- **"Last things":** five switches that are all on is a screen of reading with no decision. Start at login moves to screen 6. The other four are defaults, findable in Settings.
- **"Speech model"** as its own screen (merged into Welcome).
- The screen-tab row in `onb_markup.html` (canvas only).

### 10.9 Menu bar

- **Icon:** a template image of the mark, as 4 bars.
  - Listening: the bars fill solid.
  - Working: the bars hollow.
  - Needs you: the mark with a small cut-out "!".
  - All in shape, no colour and no dot (design law, plus the HIG's template-icon rule).
- **Native menu, top to bottom:**
  1. While recording: **Cancel recording** (Esc). Otherwise the last dictation, a disabled item truncated to about 40 characters ("Hi Sara, I looked at the draft…").
  2. Copy last ⇧⌘C · Paste again ⌃⌘V · Use what I said (only when different).
  3. Recent ▸ (5 items; click to copy; "Show all in Kalima").
  4. —
  5. Language ▸ (Auto, Arabic, English; checkmark on the current one) · Microphone ▸ · Style ▸ (for now).
  6. One status line, only when true: "Downloading Cohere Transcribe Arabic · 42%" or "Kalima can't paste. Fix…".
  7. —
  8. Open Kalima · Settings… ⌘, · Check for Updates… · Quit Kalima ⌘Q.
- Also add a Dock menu with Paste again and Recent (the HIG's backup for a hidden menu bar extra).

### 10.10 Notices

§9 applies, in short:

- Inline in the row it concerns.
- One top strip only when dictation is blocked; it clears itself.
- "Update ready · Restart" as a sidebar text line.
- Never a toast in the window. The bar owns dictation results.
- **Fit with the code:** Handy routes every failure through `notices::raise` and draws it in `NoticePanel.tsx` as a toast plus a footer list (AGENTS.md → Error notices).
  - Keep that pipeline.
  - Change only the drawing: an error-level notice that blocks dictation renders as the top strip; others render inline or in the footer list.
  - The toast stays for click results (`notify` without a key).

### 10.11 Cut or change in the current drafts (`app_markup.html`, `app_script.js`, `onb_*`)

1. The sidebar "Ready to listen / fn" card (§10.2).
2. Settings' nested 188 pt group column inside the main content. Swap the sidebar instead (§5.1).
3. App filter chips. Use a pop-up that scales to 30 apps, plus a conditional "Needs retry".
4. The tinted plate + drawn glyph as app icons. Use real app icons (design law).
5. The history groups wrapped in raised cards. Rows sit on the page with inset dividers.
6. In the expanded row:
   - show "You said / Kalima wrote" only when they differ
   - move the engine line behind "More detail"
   - add "Try with another style"
   - stack the blocks under 640
7. The Home stats sentence: drop "words a minute" and "saved you 1 h 52 min" from the headline and move them behind "How this is counted". Add minutes of talking.
8. Segmented controls in Settings: Sound becomes a pop-up, Appearance becomes radio pictures, bar position becomes radio pictures. The "Keep a little more at the end" slider becomes a pop-up.
9. Settings descriptions that restate the label, such as "The small pill that listens." and "Menus and settings. Separate from the languages you speak." (keep the second only if testing shows confusion).
10. Page lead sentences on Styles, Dictionary and Models: at most one short line, or none.
11. The "Open this window at start" setting.
12. Onboarding: 9 → 6 screens (§10.8).
13. The canvas sizes: the main window 1180×820 and the onboarding 860×620 should be drawn at 980×680 and 760×580, plus 760×520 to show the narrow layout.

---

## 11. Not verified, check on real installs

- Row heights and spacing of Wispr, Superwhisper and Monologue history rows (no readable gallery).
- Whether Wispr's Settings is a modal over the Hub or a page.
- Things 3 and Craft settings layout.
- Whether macOS 27's Text size setting affects a Tauri WKWebView at all. Test before saying it doesn't.
- WebKit support for `prefers-reduced-transparency` in the macOS 27 WebView.
- Real Reddit sentiment on stats and history (blocked for this fetcher).

---

## Sources

**Apple HIG** (read through `developer.apple.com/tutorials/data/design/human-interface-guidelines/<page>.json`)

- https://developer.apple.com/design/human-interface-guidelines/settings
- https://developer.apple.com/design/human-interface-guidelines/toggles
- https://developer.apple.com/design/human-interface-guidelines/right-to-left
- https://developer.apple.com/design/human-interface-guidelines/sidebars
- https://developer.apple.com/design/human-interface-guidelines/windows
- https://developer.apple.com/design/human-interface-guidelines/layout
- https://developer.apple.com/design/human-interface-guidelines/segmented-controls
- https://developer.apple.com/design/human-interface-guidelines/pop-up-buttons
- https://developer.apple.com/design/human-interface-guidelines/onboarding
- https://developer.apple.com/design/human-interface-guidelines/the-menu-bar
- https://developer.apple.com/design/human-interface-guidelines/search-fields
- https://developer.apple.com/design/human-interface-guidelines/lists-and-tables
- https://developer.apple.com/design/human-interface-guidelines/accessibility

**Dictation apps**

- Wispr Flow:
  - https://docs.wisprflow.ai/articles/5096240724-navigating-the-wispr-flow-app-desktop-ios-and-android
  - https://docs.wisprflow.ai/articles/8760230576-your-usage-tab-track-your-dictation-stats-in-wispr-flow
  - https://docs.wisprflow.ai/articles/2503460374-retry-failed-transcriptions
  - https://docs.wisprflow.ai/articles/6274675613-privacy-mode-data-retention
  - https://docs.wisprflow.ai/articles/4709791908-understanding-privacy-mode-and-cloud-sync
  - https://wisprflow.ai/whats-new
  - https://roadmap.wisprflow.ai/changelog/sparkles-introducing-flow-home-20-sparkles
- Superwhisper:
  - https://superwhisper.com/changelog
  - https://superwhisper.com/docs/get-started/history.md
  - https://superwhisper.com/docs/get-started/quickstart.md
  - https://superwhisper.com/docs/llms.txt
- Spokenly: https://spokenly.app/changelog, https://spokenly.app/docs/history, https://spokenly.app/llms.txt
- Monologue: https://www.monologue.to/changelog
- VoiceInk: https://tryvoiceink.com/docs/transcription-history, https://tryvoiceink.com/docs/introduction
- Voibe: https://www.getvoibe.com/release-notes/
- Aqua Voice: https://app.aquavoice.com/guide/history, https://aquavoice.com/faq
- Willow: https://willowvoice.featurebase.app/changelog, https://help.willowvoice.com/en/articles/10876111-setting-up-permissions-microphone-accessibility-etc

**Handy (our base), public issues**

- https://github.com/cjpais/Handy/issues/194
- https://github.com/cjpais/Handy/pull/442
- https://github.com/cjpais/Handy/pull/1086
- https://github.com/cjpais/Handy/pull/2038
- https://github.com/cjpais/Handy/pull/2086
- https://github.com/cjpais/Handy/issues/108
- https://github.com/cjpais/Handy/pull/352
- https://github.com/cjpais/Handy/issues/2546
- https://github.com/cjpais/Handy/issues/2132

**Reference apps**

- Raycast: https://manual.raycast.com/settings, https://manual.raycast.com/clipboard-history, https://www.raycast.com/core-features/clipboard-history.md
- Maccy: https://github.com/p0deje/Maccy
- Paste: https://apps.apple.com/app/id967805235
- Linear:
  - https://linear.app/blog/settings-are-not-a-design-failure
  - https://linear.app/changelog/2026-03-12-ui-refresh
  - https://linear.app/changelog/2025-07-24-dashboards
  - https://linear.app/now/behind-the-latest-design-refresh.md
- Notion Calendar: https://www.notion.com/help/guides/getting-started-with-notion-calendar, https://www.notion.com/help/notion-calendar-settings
- Arc: https://deceptive.design/articles/arc-browsers-pushy-account-requirements, https://computingforgeeks.com/install-arc-browser-macos-windows/

**Reviews and third parties**

- https://www.buildfastwithai.com/blogs/wispr-flow-review-2026-pricing-alternatives
- https://mrktcorrect.com/blog/wispr-flow-review
- https://tldv.io/blog/superwhisper-review/
- https://www.getvoibe.com/resources/superwhisper-review/ (competitor-written)
- https://discussions.apple.com/thread/256083056 (13" Air scaling)
- https://lists.apple.com/archives/cocoa-dev/2024/Jan/msg00004.html (Text size and third-party apps)
- https://bugs.webkit.org/show_bug.cgi?id=230348 (`-apple-system-body` 13 px on macOS)

**This repo**

- `src-tauri/src/utils.rs:26`, `src-tauri/src/lib.rs:1015-1055` (window size)
- `src/components/notices/NoticePanel.tsx`
- `docs/design-drafts/app_markup.html`, `app_script.js`, `app_css.txt`, `onb_markup.html`, `onb_script.js`
- `docs/study/wispr-flow.md`, `spokenly-and-peers.md`, `raycast-and-mac-craft.md`, `02-inventory.md`, `01-design-system.md`, `00-design-study.md`, `04-oss-dictation-standouts.md`, `feature-matrix.md`
