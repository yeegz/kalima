# 07 · Mobbin references and what Kalima takes from them

Pulled 8 Dec 2026 through the Mobbin MCP (Pro). Every screen below links to Mobbin. Each section ends with the decision for Kalima's boards. Where a reference disagrees with an earlier study (05/06) or with the no-clutter rules, the earlier rule wins and the reason is noted.

Wispr Flow is on Mobbin for iOS only, so its desktop app is not here. Its iOS screens still show its language, tone and patterns.

---

## 1. Home and history

| App        | Screen                                                                                         | What it does well                                                                                                                                             |
| ---------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Wispr Flow | [Home, words-per-minute card](https://mobbin.com/screens/9be88810-b1e3-4c01-91c1-76cdd2a5cc9c) | One big number in a serif ("80 wpm") with one line under it. History below, grouped by "Today".                                                               |
| Wispr Flow | [Home, row actions](https://mobbin.com/screens/39e90ef0-57bd-4998-bd4c-b288853b7d14)           | Pressing a row shows three round buttons: Copy, Retry, Report, each an icon with a label.                                                                     |
| Wispr Flow | [Home, first run](https://mobbin.com/screens/09b27349-c850-4074-90bc-2c3afe9e9248)             | Before any dictation, the stat card becomes "Or in any app you like" with real app icons. The empty row says "The transcription is empty."                    |
| Perplexity | [History list](https://mobbin.com/screens/abb780b9-f64a-4c58-9669-94805ac13e6e)                | Dense one-line rows: type icon + label on the left, title, tags, relative time on the right. Filters as small pop-up chips ("Type ▾"), sort on the far right. |
| ElevenLabs | [Sound effects history](https://mobbin.com/screens/4bd6753e-d951-4d5e-8f16-0d74ab63f2eb)       | Search field full width, then small filter chips, then a "Today" group. Row actions are quiet icons at the end.                                               |
| Voicenotes | [Notes list](https://mobbin.com/screens/71e4bc0a-6923-4526-9cec-11e5cfa3fdc2)                  | Centred column (~560 px) with no sidebar; pill filters (All / Shared / Starred). Actions are small icon+label buttons under each item.                        |

**Decisions**

- Keep the one-sentence stat line from study 05 instead of Wispr's big card. The big card is a carousel with dots, which the no-clutter rules rule out. Take one idea from it: the **number** is the loudest thing in the sentence (Alexandria, set larger and heavier).
- **First run:** before the first dictation, Home shows the app icons the person uses most (Notes, Mail, Slack, Messages) with "Hold Fn and talk in any of these". This replaces an empty-list message. It comes from Wispr's first-run screen.
- **Row actions:** Copy, Paste again and Retry with a different model, as icon+label buttons that appear when a row is open, matching Wispr's trio. "Report" becomes "Wrong word? Add to Dictionary", which fixes the problem instead of reporting it.
- **Filters:** Perplexity-style pop-up chips ("App ▾", "Language ▾"), not segmented pills. They take less room and grow to any number of apps.
- **Grouping:** "Today", "Yesterday", then dates. The group label is small, secondary, and sticks to the top while scrolling.

## 2. Settings

| App       | Screen                                                                            | What it does well                                                                                                                                                                |
| --------- | --------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Linear    | [Preferences](https://mobbin.com/screens/8720abc2-c855-44ee-911d-bc15fc1707eb)    | The sidebar swaps to settings with "‹ Back to app" at the top. Section headings sit outside the cards. Each row: title, one grey line, control on the right. Switches are small. |
| Attio     | [Notifications](https://mobbin.com/screens/e1752107-979b-4bda-a376-dd3dea959e38)  | Breadcrumb "Account settings › Notifications" above the page title. Grouped sidebar with tiny uppercase group labels.                                                            |
| Todoist   | [Settings modal](https://mobbin.com/screens/3e19254e-92ba-4fb1-8834-1ea4527e7bdb) | Search field at the top of the settings sidebar. Icons on every settings group.                                                                                                  |
| ClickUp   | [My settings](https://mobbin.com/screens/97dbb2bf-724c-4adb-a474-b0b718110b66)    | "Danger zone" kept at the bottom with its own heading.                                                                                                                           |
| Fireflies | [Settings](https://mobbin.com/screens/a107c870-4f05-447e-93e9-dbce6aa5d2e1)       | Counter-example: three columns (app nav + settings nav + content) feel crowded.                                                                                                  |

**Decisions**

- This confirms study 05: Settings **swaps the sidebar** (Linear), never adds a second column (Fireflies). The top item is "‹ Kalima".
- A **search field** at the top of the settings sidebar (Todoist), focused with ⌘F.
- **Icons** on every settings group in the sidebar (Todoist and Linear do this; Attio uses them too). These are 16 px glyphs from the custom set.
- **Rows** follow Linear: title, at most one grey line, control at the trailing edge. Section heading above the card, not inside it.
- **No lead sentence** under page titles (Attio has one; the no-clutter rule wins).
- Destructive actions ("Delete all history", "Reset Kalima") go at the bottom of their group as a red text link with a confirm step, not ClickUp's big red button.

## 3. Shortcuts

| App     | Screen                                                                                | What it does well                                                                                                      |
| ------- | ------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| Fabric  | [Keyboard shortcuts](https://mobbin.com/screens/a64127bb-005b-4293-b841-13a3045bab2c) | Label on the left, a wide grey key field on the right showing "⌘ + ⌥ + F".                                             |
| Replit  | [Keyboard shortcuts](https://mobbin.com/screens/ad55f28c-1bc4-466e-9a57-c11bac9d8dda) | Search over shortcuts; each key shown as its own small keycap; edit and delete icons; "+ Add shortcut" for empty ones. |
| Whereby | [Shortcuts panel](https://mobbin.com/screens/4d1acd06-1708-4a3e-bd89-b4bacdeb72eb)    | While recording, the pressed keys appear as large keycaps at the top.                                                  |
| Heidi   | [Shortcut sheet](https://mobbin.com/screens/f56b18d3-6984-4261-8430-ec8a75f7b75a)     | Grouped list with keycaps; "then" for sequences.                                                                       |

**Decisions**

- **Keycaps**, one per key (Replit), not "⌘ + ⌥ + F" text (Fabric). Clicking the field starts recording, and the pressed keys appear as **large keycaps** while held (Whereby). This doubles as the onboarding "Shortcut" step.
- Empty shortcuts show "Add shortcut" with a plus icon, not a blank field.

## 4. Models

| App              | Screen                                                                             | What it does well                                                                                                                   |
| ---------------- | ---------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Relevance AI     | [Select model](https://mobbin.com/screens/94a61b0c-d8b5-4254-8147-426391e60452)    | List on the left, **details panel on the right** for the selected model. A "Pick for me" option sits first.                         |
| Google AI Studio | [Model selection](https://mobbin.com/screens/11f0700f-d065-4974-b67a-c6e43f7799c1) | Search plus filter chips (Starred / All / Featured / by family). Each card: name, id, one-line description, key facts as icon rows. |
| Vercel           | [Model list](https://mobbin.com/screens/43b56b19-c2f2-4adf-acdc-445c98112c87)      | A real table with sortable numeric columns (latency, throughput). Good for comparing, too dense for most people.                    |
| Grok             | [Models](https://mobbin.com/screens/5bd333e7-0817-404f-bf6b-096b48461f2d)          | One featured model shown big, the rest in a table below.                                                                            |

**Decisions**

- The Models page becomes **list + details** (Relevance AI). The list on the left, about 300 px wide, shows each model's name, size and grades for your languages. Selecting one fills the right side with its **details page**, so no extra page or window.
- The **details page** holds:
  - grades per language (A–F with the real error rate);
  - speed on this Mac (seconds per 10 s of speech, from our three test passes);
  - peak memory, download size and licence;
  - "Best for", and the buttons Use / Download / Remove.
- The top of the list is **"Kalima's pick for your languages"**, the "Pick for me" idea from Relevance AI, so most people never browse.
- **Filters:** "Downloaded", "Fast", "Most accurate", "All" chips (Google AI Studio). Search covers model names and languages.
- An optional **"Compare" table** (Vercel) for people who want numbers side by side, sortable by speed or accuracy. It stays out of the default view.

## 5. Languages

| App      | Screen                                                                                 | What it does well                                                                          |
| -------- | -------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| Airbnb   | [Language picker](https://mobbin.com/screens/a5582033-be5f-4d40-84be-855c4d915432)     | Each language in **its own script** first, the region underneath. Grid, no flags.          |
| Kiwi.com | [Region and language](https://mobbin.com/screens/8e64ca07-d238-4ae4-9a12-849b504bf5a9) | Native name plus English; a "Global" fallback row when your region isn't listed.           |
| Podia    | [Site language](https://mobbin.com/screens/82082a35-f40b-4ff2-8b61-62576d781d47)       | Counter-example: flags for languages. Flags mean countries, not languages (Arabic has 22). |

**Decisions**

- With 7,038 languages, the picker is a **search-first list**, not a grid. Each row shows the native name in its own script, the English name under it, and the grade of the best model on the right.
- **No flags** (Podia shows why not).
- Kiwi's "Global" fallback becomes the **related-language row** from study 06. When a language has no model, the picker shows: "No model for this yet. Closest: Egyptian Arabic, grade C."
- In onboarding, start from the keyboard languages already on the Mac, as Wispr does in [Confirm your language](https://mobbin.com/screens/395f584b-aa98-47c1-9b37-5138b4371a06): "We picked this from your keyboard".

## 6. Onboarding

| App        | Flow                                                                                          | What it does well                                                                                                                                                                                                     |
| ---------- | --------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Wispr Flow | [Onboarding, 21 screens](https://mobbin.com/flows/8e8615c6-73d9-4b05-933e-275401ccb16a)       | A thin segmented progress bar at the top, a back arrow, one question per screen, a big serif title, a full-width button at the bottom. Languages are prefilled from the keyboard. Style is picked with live examples. |
| Wispr Flow | [Completing setup, 11 screens](https://mobbin.com/flows/fe6c2752-5959-48e3-9398-643b7980c27e) | "Let's set up Flow · This only takes a moment", then each app with its real icon ("Time to Flow in Notes").                                                                                                           |
| Hume AI    | [Mic required](https://mobbin.com/screens/d8ee0853-d1b4-48cc-9cf1-e42b98cb4303)               | Microphone-required state: an icon, one bold line, one grey line, one black "Allow access" button, centred.                                                                                                           |

**Decisions**

- Keep **6 screens** (study 05), not Wispr's 21. Leave out its marketing questions ("Where did you hear about us?", "Which of these do you resonate with?"), which collect data for Wispr and do nothing for the person.
- Take Wispr's **frame**: a segmented progress bar of 6 parts, a back arrow, one title per step, the main button full width at the bottom, Skip at top right where a step is optional.
- **Languages** are prefilled from the Mac's keyboards, with an "Edit" button.
- **Style** is chosen from cards with a live example sentence under each (Wispr's Formal / Casual / very casual / Excited cards). In Kalima this is the Tidy step, inside "You're set".
- **Permissions:** one centred block per permission, in Hume's form: icon, bold line, grey line, one button. When granted, the button becomes "Allowed ✓" and the step moves on by itself.
- **Try it:** use Wispr's "Time to Flow in Notes" idea, a real app icon and "Hold Fn and say something". Kalima's own text box stands in, so nothing leaves the app.

## 7. Dictionary and styles

| App        | Screen                                                                                     | What it does well                                                                                              |
| ---------- | ------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------- |
| Wispr Flow | [Dictionary](https://mobbin.com/screens/f55d7a67-d935-46c2-abd9-8b17afe1ec39)              | Plain rows: "lmo → In my opinion", or just a word. One floating "+" button.                                    |
| Wispr Flow | [Dictionary, first visit](https://mobbin.com/screens/e5acebf2-50cc-4271-ae9d-f9164a9b799f) | A one-time card explains the page ("Flow speaks the way you speak"), with "Add new word"; it can be dismissed. |
| Wispr Flow | [Style](https://mobbin.com/screens/4fb424b8-11cb-4c5a-9125-af99367dfecc)                   | The chosen style shown with a chat-bubble example of how text will look.                                       |

**Decisions**

- Dictionary rows use exactly this form: a word, or "from → to", with the arrow mirrored in Arabic. "Add word" is a button with a plus icon in the page header (no floating button on desktop).
- A first-visit card is allowed **once**. It goes away after the first word is added or when closed, and never comes back.
- Every Style card shows a **live example**: the same sentence rewritten in that style.

## 8. Empty states

| App         | Screen                                                                             | What it does well                                                           |
| ----------- | ---------------------------------------------------------------------------------- | --------------------------------------------------------------------------- |
| incident.io | [No post-mortems](https://mobbin.com/screens/09281df1-fee2-47c2-9b92-2ef07d9fe39e) | A small icon in a soft tile, one bold line, one grey line. No illustration. |
| Tana        | [No items](https://mobbin.com/screens/d94e0560-b097-4d6c-8959-edf8a8c2aaad)        | The same, plus two small buttons.                                           |
| Heidi       | [No tasks](https://mobbin.com/screens/4152fce4-6267-41fb-9fab-fa217a18108a)        | Icon, line, grey line, one dark button with a plus icon.                    |
| HubSpot     | [Empty list](https://mobbin.com/screens/1f61dd9a-ad64-47ed-bdef-f840c67cdfbc)      | Counter-example: a colourful illustration that doesn't match the product.   |

**Decisions**

- The empty-state pattern is the **incident.io / Heidi** form: a 32 px icon tile, a bold line, a grey line, at most one button. No illustrations.
- The Rive animations (logo, model ready, onboarding hero) are the only motion art. Empty states stay still.

## 9. Common details across the best of these

- **Search fields** show their shortcut inside the field on the trailing side (⌘K in Otter and Voicenotes; ⌘F for Kalima).
- **Buttons:** one dark main button per view; the rest are quiet outline or text buttons with an icon in front ("+ New", "↓ Download").
- **Sidebar:** small group labels (Linear, Attio, ElevenLabs "Pinned"), in sentence case: the design law bans tracked uppercase. The selected item has a soft filled background, never a coloured bar.
- **No badges or "New" pills** on navigation (Fireflies, ElevenLabs and Attio have them; the no-dots rule wins).
- **No upgrade or credit cards** at the bottom of the sidebar (PlayAI, ElevenLabs, Otter); Kalima is free, and that space stays empty.
