# Personal info ("Me"): say "my LinkedIn", get the link (21 Dec 2026)

Owner request: Kalima stores facts about you (LinkedIn, email, phone, website and so on). When you say "my LinkedIn", it writes the link. Each item can be turned on or off, and one main switch turns them all on or off.

## 1. What exists today

| Kalima piece                                                             | What it does                                                       | Limit for this feature                                                                                                                         |
| ------------------------------------------------------------------------ | ------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `DictionarySnippet { said, written }` (`src-tauri/src/dictionary.rs:29`) | Exact phrase swap after transcription (`apply_snippets`, line 241) | No per-item switch, no main switch, no types. It fires on every mention, so "I updated my LinkedIn yesterday" gets the URL pasted mid-sentence |
| Dictionary page › Snippets tab                                           | Add, edit, import                                                  | A flat list. Nothing says "this is about you"                                                                                                  |
| Styles prompts                                                           | Know nothing about the user                                        | Can't sign an email with your name, or spell it correctly                                                                                      |

## 2. What competitors do

| Product    | Feature                             | Notes                                                                                                                                          |
| ---------- | ----------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| Wispr Flow | Snippets                            | Spoken cue up to 60 characters, expansion up to 4,000, rich text on desktop, static only, shared across teams; admins can switch them off (01) |
| Willow     | "About You" (Oct 2026)              | Profile context for its writing (04)                                                                                                           |
| Monologue  | "About Me", up to 10,000 characters | Used as context in summaries (04)                                                                                                              |
| Windows    | Voice shortcuts in fluid dictation  | OS-level phrase expansion (04)                                                                                                                 |
| Omi        | Memories                            | Facts about you, each linked to its source; review, edit or delete (03)                                                                        |

None of them combines a typed profile, per-item switches, a main switch, intent-aware insertion, and values that never reach the model. That combination is the "better than Wispr" bar.

## 3. The design

### 3.1 Data

```text
PersonalItem {
  id, kind: link | email | phone | text | address | handle,
  label: "LinkedIn",                  // shown in the UI
  value: "https://linkedin.com/in/…",
  cues: ["my LinkedIn", "my LinkedIn link", "لينكدإن حقي"],   // prefilled per kind, editable
  enabled: bool,                       // per-item switch
  use_as_context: bool,                // may AI styles read it? (default: name, role, company on; the rest off)
  apps: all | only [...] | never [...] // optional, e.g. never paste the home address in Slack
}
personal_info_enabled: bool            // the main switch
```

- Starter set (each pre-labelled, empty until filled): name, email, work email, phone, LinkedIn, website, GitHub, X, calendar link, company, role, address, email sign-off. Custom items can be added.
- Values are validated per kind: URLs, emails, and phone numbers in the region's format through the region layer.
- Phone, address and anything else marked sensitive is stored in the OS keychain, not in the settings JSON. Kalima refuses to store passwords or card numbers, and says so in the add sheet.

### 3.2 Insertion: only when you are giving it

The existing exact-match engine becomes the candidate finder. A candidate is inserted only when the sentence is handing the value over:

1. **With a tidy-up style on (any model):** before the text goes to the model, each cue is replaced with a placeholder token (`⟦me:linkedin⟧`). The prompt says to keep a token where the speaker is giving the value, and to write the plain words back where they are only talking about it. Kalima expands surviving tokens locally **after** the model returns. **The values never reach the model**, cloud or local. Nobody else does this.
2. **Without a model (raw mode):** a small local rule set. Insert when the cue follows a giving phrase ("here's", "here is", "this is", "add", "insert", "paste", "send", "my X is", "you can find me at", plus Arabic equivalents), or when the cue is the whole utterance. Otherwise leave the words alone.
3. **Explicit form, always works:** "insert my LinkedIn".

After pasting, the pill shows one line for 3 s: "Added your LinkedIn · Undo". Undo puts the spoken words back.

### 3.3 Context use

Items with `use_as_context` on feed one line into style prompts: name, role, company and sign-off. Emails get your sign-off, your name is always spelt your way, and meeting summaries recognise "me" (the "You" speaker). This line, too, is skipped when the main switch is off.

### 3.4 UI

- A new **Me** tab next to Words and Snippets on the Dictionary page, or its own sidebar item if Dictionary gets crowded.
- The header row has the main switch: **Use my info** with a one-line status ("8 of 11 on"). When it's off, the list stays visible but dimmed and nothing is inserted.
- Each row shows the kind icon, label, value (masked for sensitive kinds until hovered) and a switch. Clicking a row opens an edit sheet with value, cues, "Let styles read this", and Apps.
- The main switch also lives in the tray menu and the command palette, and is available as a deep link (`kalima://me/off`) and over MCP (which can only toggle it, not read values).
- First run: an optional "Fill from my contact card" (macOS Contacts "Me" card, Windows People), imported only after you approve each field.
- RTL: labels and cues in Arabic; values such as URLs stay left-to-right inside RTL rows (`dir="ltr"` on the value).

### 3.5 Copy (British English, no em dashes)

| Place          | Copy                                                                           |
| -------------- | ------------------------------------------------------------------------------ |
| Tab            | Me                                                                             |
| Main switch    | Use my info                                                                    |
| Empty state    | Add your links and details, then say “my LinkedIn” and Kalima writes the link. |
| Sensitive note | Stored in your Mac’s keychain. Never sent to any model.                        |
| Refusal        | Kalima doesn’t keep passwords or card numbers.                                 |
| Toast          | Added your LinkedIn · Undo                                                     |

## 4. Edge cases to test

- "I updated my LinkedIn yesterday" → no insertion (with and without a model).
- "Here's my LinkedIn and my email" → both inserted, in order.
- Item switched off, or main switch off → the spoken words stay as said.
- A cue that is also a dictionary word → dictionary words first, then personal info, then snippets (fixed order).
- A cloud model that rewrites or drops the token → fall back to the raw-mode rule on the original transcript; never paste a raw `⟦…⟧`.
- Arabic and English mixed in one sentence; RTL paste of a URL.
- A per-app "never" rule (address in Slack) → the words stay as said, and the toast says why once.

## 5. Effort and phase

**S to M (about 1 to 2 weeks).** It reuses `replace_phrases`, the Dictionary page and the existing prompt plumbing. New work: the typed model, keychain storage, the placeholder round trip and the Me tab. It makes a good quick win alongside Phase 0, before the meetings MVP, and it improves meetings later (it knows who "You" are).
