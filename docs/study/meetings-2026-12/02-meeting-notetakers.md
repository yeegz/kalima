# 02. AI meeting notetakers: market study for Kalima

As of 21 December 2026. Kalima has no meeting features yet. This study asks what "record the meeting (or leave the mic open), then hand back a beautiful, organised summary" means in today's market, and where a free, local-first, Arabic/English product can win.

**How this was researched.** I read official product pages, help centres, pricing pages, changelogs and GitHub source, using WebSearch, WebFetch and the `gh` API. Reddit could not be reached (the search tool refuses the domain), so sentiment comes from Hacker News, GitHub issues, G2, Trustpilot, Zoom Community, Product Hunt and press that quotes Reddit.

- "(unverified)" marks a claim that rests on a search snippet or a single secondary source.
- Prices are list prices read on 21 December 2026. None of the pricing pages carries an effective date.
- Nothing in section 9 is legal advice.

Contents

1. Market shape in one page
2. Product profiles: Granola, Char/Hyprnote/anarlog (deep), then everyone else
3. Comparison tables
4. The canonical meeting output anatomy
5. The capture moment: UX patterns
6. What users love and hate
7. Gaps no product fills well
8. Implications for Kalima
9. Privacy and legal
10. Demo videos worth frame-studying

---

## 1. Market shape in one page

- **Bots are out, bot-free capture is the default.** Every serious player now has a desktop app that records mic plus system audio with no participant joining the call:
  - Fireflies desktop went GA in Nov 2025 ([blog](https://fireflies.ai/blog/fireflies-launches-live-assist-and-desktop-app/)).
  - Fathom launched bot-free on Mac ([what's new](https://www.fathom.ai/whats-new)).
  - Otter ([desktop](https://otter.ai/desktop)), Read ([desktop](https://www.read.ai/desktop)) and tl;dv ([help](https://support.tldv.io/en/articles/14433337-bot-free-recording)) all added desktop apps.
  - Supernormal retired its bot entirely on 2 Apr 2026 ([help](https://help.supernormal.com/en/articles/13890833-how-and-why-is-supernormal-changing)).
  - Voicenotes retired its bots on 30 Apr 2026 ([help](https://help.voicenotes.com/en/articles/11622644-meeting-bot-and-calendar-integration-what-s-changing)).
- **Dictation and notetaking have merged.** This is the most important finding for Kalima.
  - Wispr Flow launched Notetaker on Mac on 5 Aug 2026. It is included in Flow's free plan and now runs on Mac, Windows, Linux, iPhone and iPad ([9to5Mac](https://9to5mac.com/2026/08/05/wispr-flow-takes-on-ai-meeting-assistants-with-notetaker-its-first-product-beyond-dictation/), [wisprflow.ai/notetaker](https://wisprflow.ai/notetaker)).
  - The same move came from Superwhisper (Oct 2026, with Cohere: [docs](https://superwhisper.com/docs/modes/meeting)), Aqua Voice (Aqua Notetaker, Nov 2026: [page](https://aquavoice.com/notetaker)), MacWhisper (live meetings in 15.0, voiceprints in 16: [9to5Mac](https://9to5mac.com/2026/11/27/macwhisper-now-remembers-speakers-voices-across-recordings/)) and Spokenly ([site](https://spokenly.app)).
  - It also runs the other way: Fireflies shipped free dictation ("Fireflies Talk") on 29 Sep 2026 ([TechCrunch](https://techcrunch.com/2026/09/29/fireflies-adds-dictation-to-its-desktop-notetaking-apps/)), and Granola ships Voice Typing ([docs index](https://docs.granola.ai/llms.txt)).
  - **A dictation app without meetings now looks incomplete next to Wispr.**
- **Granola still sets the design bar.** Its model: you type sparse notes, the AI expands them after the call, your words stay in black and the AI's in grey ([granola.ai/llms.txt](https://granola.ai/llms.txt)).
  - Wispr ("My thoughts" tab), Notion, Zoom My Notes and anarlog have all copied the "your notes steer the summary" idea.
- **MCP is now table stakes.** Granola, Fireflies (including Free), Fathom, Otter, Read, Krisp, Jamie, tl;dv, Bluedot, Avoma, Superwhisper, Aqua, Plaud, Wispr and anarlog all expose meeting history to Claude, ChatGPT or Cursor. Sources are in section 3.
- **Litigation is shaping defaults.** Four actions are live:
  - _In re Otter.AI Privacy Litigation_ survived a motion to dismiss in Aug 2026 ([UC Today](https://uctoday.com/productivity-automation/otter-ai-fails-to-dismiss-core-privacy-claims-in-u-s-court/)).
  - _Chamberlain v. Granola_ (Jul 2026) is the first suit against a **bot-free** tool ([Barnes & Thornburg](https://btlaw.com/en/insights/alerts/2026/what-the-granola-class-action-means-for-companies-building-and-deploying-conversation-capture-tools)).
  - Fireflies faces Illinois BIPA suits ([Epstein Becker Green](https://www.ebglaw.com/insights/publications/ai-meeting-assistants-and-biometric-privacy-lessons-from-the-fireflies-ai-lawsuit)).
  - _Luner v. Fathom/Superhuman_ was filed on 7 Dec 2026 ([Benesch](https://www.beneschlaw.com/insight/is-your-ai-notetaker-a-liability-new-class-action-puts-every-recorded-meeting-in-play/)).
- **Free tiers are shrinking**:
  - Krisp is trial-only ([pricing](https://krisp.ai/pricing/)).
  - tl;dv gives full AI notes for the first 10 meetings only ([help](https://support.tldv.io/en/articles/8919450-what-are-the-limits-of-the-free-plan)).
  - Bluedot gives 5 lifetime meetings ([pricing](https://www.bluedothq.com/pricing)).
  - Granola Basic keeps only 30 days of history ([llms.txt](https://granola.ai/llms.txt)).
  - Fathom ([pricing](https://www.fathom.ai/pricing)) and Wispr's bundled Notetaker are the generous outliers.
- **Arabic and code-switching are weak everywhere**, and weakest in local tools.
  - Apple Notes transcription has no Arabic ([Apple](https://support.apple.com/guide/iphone/record-and-transcribe-audio-iphbe11247b5/ios)).
  - Krisp has no Arabic ([pricing](https://krisp.ai/pricing/)).
  - Google Meet added Arabic on 8 Dec 2026 but allows one language per meeting ([Workspace Updates](https://workspaceupdates.googleblog.com/2026/12/take-notes-for-me-and-meeting-transcripts-in-Google-Meet-expand-to-25-languages.html), [help](https://support.google.com/meet/answer/17020724)).
  - Meetily users report garbled Arabic ([#427](https://github.com/Zackriya-Solutions/meetily/issues/427)).

---

## 2. Product profiles

### 2.1 Granola (the bot-free design leader)

London company, founded March 2023 ([llms.txt](https://granola.ai/llms.txt)).

**Recording**

- Captures device audio directly: "no bot joins your call" ([transcription doc](https://docs.granola.ai/help-center/taking-notes/transcription.md)).
- It records the combined system audio stream and "can't isolate audio from a single application", so other audio on the machine can leak into the transcript.
- Transcription is live and streamed to an unnamed cloud provider ("Audio passes directly from your microphone and system audio to our transcription provider in real time").
- Audio is not kept: "Granola doesn't record or save audio or video from your meetings, so there are no audio files to play back later" (same doc).
- No file upload or import of MP3s.

**Start and stop**

- Starts from a meeting notification, from opening a calendar meeting after its start time, from "+ New Note", or automatically at the scheduled time if the upcoming note is open.
- "Granola never transcribes a meeting in the background unless you've opened a note for it."
- Stops when you press stop, when it detects the call has ended, after 10 minutes with no speech, or when the machine sleeps (same doc).

**The notepad that AI enhances**

- During the call you write in a plain notepad.
- After the call Granola "automatically generates summarized notes" from the transcript, your private notes, calendar context and your profile (Settings > Profile) ([AI-enhanced notes](https://docs.granola.ai/help-center/taking-notes/ai-enhanced-notes.md)).
- Your own points stay black and AI additions are grey ([llms.txt](https://granola.ai/llms.txt)).
- Provenance: hover any line and click the magnifying glass for a short explanation plus the matching transcript quotes. Clicking a quote jumps to that point in the Transcript tab ([AI-enhanced notes](https://docs.granola.ai/help-center/taking-notes/ai-enhanced-notes.md)).
- Tabs are "Enhanced" and "My notes". To regenerate, pick a different template, use Regenerate, or ask Chat to rewrite.

**Templates**

- "29+ meeting templates" ([llms.txt](https://granola.ai/llms.txt)), grouped by category under "All templates…".
- Insert one with `/` during the call.
- Custom templates are written as purpose, length and style, plus sections (examples given: "Key discussion points", "Decisions made", "Action items"). They start private and can be shared with your email domain ([templates doc](https://docs.granola.ai/help-center/taking-notes/customise-notes-with-templates.md)).
- The default format "adapts to most meetings". No automatic template-by-meeting-type is documented.

**Chat and Recipes**

- "Ask Granola" works live during meetings (Jan 2025) and across all meetings (8 May 2025).
- Chat was rebuilt as agentic with inline citations on 21 Apr 2026 ([updates](https://granola.ai/updates)).
- Recipes (30 Sep 2025) are expert-written saved prompts you trigger with `/` in Chat, for example follow-up emails or feature-request extraction ([updates](https://granola.ai/updates), [recipes doc](https://docs.granola.ai/help-center/getting-more-from-your-notes/recipes.md)).
- Chat opens with ⌘J (Mac) or Ctrl+J (Windows).

**Organisation**

- Folders, then Team Folders (14 Jul 2025), then Spaces and Folders ([docs](https://docs.granola.ai/help-center/sharing/folders/spaces-and-folders.md)).
- People and Companies views (8 Sep 2025).
- @Mentions with attendee cards (Dec 2025 and Jan 2026).
- Briefs: a pre-meeting summary when you open a note (20 May 2026).
- Agent brief: a daily snapshot written for Claude or ChatGPT (11 Nov 2026).
- Crunched: a year-in-review (Dec 2025, Dec 2026).
- You can delete parts of a transcript (28 Jan 2026) ([updates](https://granola.ai/updates)).

**Speakers**

- Display names come from Meet, Zoom and Teams on macOS and Windows. Mobile can separate in-person speakers.
- Otherwise the labels are just **Me** (mic) and **Them** (system audio) ([transcription doc](https://docs.granola.ai/help-center/taking-notes/transcription.md)). This "Me/Them" split is the cheapest diarisation there is, and Kalima can ship it on day one.

**Languages**

- 31 on desktop, **including Arabic**, Hebrew, Persian and Urdu. 17 on mobile, with no Arabic.
- Desktop "Auto" handles switching between languages mid-meeting, with up to 10 preferred languages.
- Mobile picks a single language.
- Summary language is either English or the majority language transcribed ([multi-language doc](https://docs.granola.ai/help-center/customising-granola/multi-language.md)). There is no "mixed" summary option.

**Integrations**

- Slack on all plans.
- Business and above add Notion, HubSpot, Affinity, Attio, Pipedrive, Salesforce, Gmail, Outlook and Zapier.
- MCP (4 Feb 2026; on Basic it covers the last 30 days), API and webhooks ([llms.txt](https://granola.ai/llms.txt), [docs index](https://docs.granola.ai/llms.txt)).
- Export is CSV ([docs index](https://docs.granola.ai/llms.txt)).

**Consent**

- An automated chat message: the example reads "Hey, I'm using www.granola.ai to transcribe and take notes."
- A camera watermark ([transparency doc](https://docs.granola.ai/help-center/consent-security-privacy/transparency-solutions/introduction.md)).
- Enterprise "Heads Up" pages add a link to the calendar invite. They are off until an admin enables them, and joins are audit-logged ([Heads Up](https://docs.granola.ai/help-center/consent-security-privacy/heads-up-for-enterprise.md)).
- "Allow participants to stop transcription" lets anyone in the call click "Stop Granola for everyone" via the chat link. It is admin-enabled ([doc](https://docs.granola.ai/help-center/consent-security-privacy/stop-granola-transcription.md)).
- The Chamberlain complaint alleges these notices are off by default ([btlaw](https://btlaw.com/en/insights/alerts/2026/what-the-granola-class-action-means-for-companies-building-and-deploying-conversation-capture-tools)).

**Data**

- Every plan can opt out of training. Third-party AI providers are contractually barred from training on the data.
- Enterprise can enforce auto-deletion. SOC 2 Type II, plus HIPAA on Enterprise ([llms.txt](https://granola.ai/llms.txt)).

**Pricing**

- Basic is free with 30 days of history.
- Business is $14 per user per month.
- Enterprise starts at $35 ([llms.txt](https://granola.ai/llms.txt)).

**Platforms**

- macOS, Windows (11 Jun 2025), iOS (30 Apr 2025), Android (1 Jul 2026), Apple Watch (28 Jul 2026) ([updates](https://granola.ai/updates)).
- The web app cannot capture audio.

**Weak spots**

- No audio playback. Granola itself lists this as "less suited for" teams that need to verify ([llms.txt](https://granola.ai/llms.txt)).
- Cloud-only processing.
- Org-wide folder visibility surprised users ([HN](https://news.ycombinator.com/item?id=44736878)).
- The consent lawsuit.

### 2.2 Hyprnote, Char and anarlog (the closest open-source analogue): deep study

**Naming, untangled**

- Hyprnote was Fastrepl's open-source notetaker (YC S25, Seoul). It briefly took the name "Char".
- Fastrepl now ships two products. **anarlog** is the MIT-licensed meeting notetaker, at github.com/fastrepl/anarlog. **Char** is a separate "local-first AI notepad and personal command center" ([anarlog README](https://raw.githubusercontent.com/fastrepl/anarlog/main/README.md), [YC page](https://www.ycombinator.com/companies/char)).
- The README says "If you came here from Hyprnote, welcome back."
- Repository on 21 Dec 2026: 11,762 stars, 940 forks, written in Rust, last pushed that day (`gh api repos/fastrepl/anarlog`).
- The Launch HN for Hyprnote drew 180 comments ([HN](https://news.ycombinator.com/item?id=44725306)).

**Architecture change that matters to Kalima**

- anarlog 2.0 **dropped Tauri and WebView for GPUI** (Zed's Rust UI framework).
- Reported macOS figures: cold launch fell from 4,404.8 ms to 248.7 ms, and idle memory from 985.1 MiB to 52.2 MiB, against 1.4.35 ([README](https://raw.githubusercontent.com/fastrepl/anarlog/main/README.md)).
- Kalima is on Tauri 2 with a measured ~203 MB idle UI tree (Kalima README). The anarlog numbers show what a meeting app's long-lived window can cost if it is careless.

**Platforms**

- macOS 15+ (Apple silicon and Intel).
- Windows x64, Debian/Ubuntu APT, AppImage and Arch are all beta.
- The Mac App Store build lacks the CLI ([README](https://raw.githubusercontent.com/fastrepl/anarlog/main/README.md)).

**Capture, read from source**

- macOS uses a Core Audio global process tap (`TapDesc::with_mono_global_tap_excluding_processes`) attached to an aggregate device, via the `cidre` crate ([macos.rs](https://github.com/fastrepl/anarlog/blob/main/crates/audio-actual/src/speaker/macos.rs)).
- Windows and Linux have their own speaker backends.
- There is a dedicated acoustic echo cancellation crate (`crates/aec`, with CI), so your own voice coming back through the speakers is not transcribed twice.
- Other crates: `vad`, `vad-masking`, `voiceprint`, `pyannote-local` and `pyannote-cloud` (diarisation), `camera-watermark-core` (a consent watermark), and `browser-meeting-extension` (reads Meet participant names) (repo tree via `gh api .../git/trees/main`).

**Meeting auto-detection, read from source**

`apps/desktop/src/meeting/automation/detect.rs` ([source](https://github.com/fastrepl/anarlog/blob/main/apps/desktop/src/meeting/automation/detect.rs)):

- It watches **which app holds the microphone**. When a tracked app has held the mic for **15 seconds** (`DEFAULT_THRESHOLD_SECS`), it fires a prompt.
- Each app then has a **10-minute cooldown**.
- There is a `respect_dnd` option.
- `DEFAULT_IGNORED` lists apps that must never trigger a meeting prompt: **Wispr Flow, Superwhisper, VoiceInk, MacWhisper, Aqua Voice, Willow**, Voice Memos, Siri, ChatGPT, Claude, Raycast, Loom, OBS, CleanShot and others.
- Kalima is not on that list yet, so a Kalima dictation would currently count as "a meeting" to anarlog. Kalima needs the mirror-image ignore list, and should ask Fastrepl to add Kalima's bundle IDs.

**Local models**

- Live transcription uses Soniqo or Apple Speech on Apple silicon. Batch transcription uses Whisper on Apple silicon, Windows and Linux.
- The LLM can be Ollama, LM Studio, Apple Intelligence or a BYOK cloud model. STT and LLM are chosen independently ([README](https://raw.githubusercontent.com/fastrepl/anarlog/main/README.md)).
- Managed (Pro) transcription prefers Soniox, and managed summaries use Claude Sonnet via OpenRouter.

**Storage**

- Local SQLite for notes and transcripts, local recording files, Markdown export at any time ([README](https://raw.githubusercontent.com/fastrepl/anarlog/main/README.md)).
- The anarlog binary is both a CLI and a local MCP server that "opens no port and sends no meeting data to Anarlog's servers".

**Templates, read from source**

- 17 default templates are seeded in `crates/db-app/migrations/20260524000000_default_templates.sql` ([source](https://github.com/fastrepl/anarlog/blob/main/crates/db-app/migrations/20260524000000_default_templates.sql)).
- Each template has a title, description, category, target roles, and a list of `{title, description}` sections. Examples:

| Template                     | Sections (exact)                                                                                                                                   |
| ---------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1:1 Meeting                  | Updates; Wins & Challenges; Goals & Progress; Feedback; Action Items                                                                               |
| Daily Standup                | Yesterday's Accomplishments; Today's Plan; Blockers; Team Updates                                                                                  |
| Sales Discovery Call         | Company Overview; Current Situation; Challenges & Pain Points; Goals & Success Criteria; Budget & Timeline; Next Steps                             |
| Customer Discovery Interview | Background; Current Process; Pain Points; Needs & Goals; Feedback on Solution; Key Insights                                                        |
| Incident Postmortem          | Incident Summary; Timeline of Events; Root Cause Analysis; Impact Assessment; Response & Resolution; Lessons Learned; Action Items                 |
| Technical Design Review      | Problem Statement; Proposed Solution; Alternatives Considered; Implementation Plan; Testing Strategy; Risks & Mitigation; Decisions & Action Items |
| Lecture Notes                | Lecture Information; Key Concepts; Important Definitions; Examples & Applications; Questions & Clarifications; Action Items                        |
| Board Meeting                | Company Performance; Strategic Initiatives; Financial Review; Board Decisions; Risk & Compliance; Next Steps                                       |

Other seeded templates: Brainstorming Session, Client Kickoff, Executive Briefing, Investor Pitch, Performance Review, Product Roadmap Review, Project Kickoff, Sprint Planning, Sprint Retrospective.

**The enhance prompt, read from source**

Rules in `crates/template-app/assets/enhance.system.md.jinja` and `enhance.format.md.jinja` ([system](https://github.com/fastrepl/anarlog/blob/main/crates/template-app/assets/enhance.system.md.jinja), [format](https://github.com/fastrepl/anarlog/blob/main/crates/template-app/assets/enhance.format.md.jinja)):

- The summary is written in a chosen `{{ language }}`, with technical terms and product names kept in English.
- Do not add generic "Overview", "Meeting Overview", "Introduction" or "Participants" sections unless the template asks for them.
- Compare **Pre-Meeting Notes** (a snapshot taken at start) with **Meeting Notes** to see what the user added live.
- Treat user emphasis (bold, italic, underline, strikethrough) and **H3 headings in notes as "must retain"**.
- Default format: H1 sections only, at least 3 concrete bullets per section, no nesting beyond one level.
- Put explicit owners, commitments and deadlines in a final "# Next Steps" section.
- There are also prompt templates for title, chat, `daily-summary`, `event-contact` and `transcript-patch`, which corrects the transcript with the LLM.
- Kalima can adopt this structure almost directly (it is MIT).

**Pricing**

- Free: $0, unlimited on-device transcription, BYO keys, community templates, chat and exports, manual speaker labelling, local API, CLI, MCP and webhooks.
- Pro: $14 per person per month ($140 a year). Adds cloud STT and LLM, end-to-end-encrypted sync, sharing, custom templates, "Better Speaker Identification", scheduled auto-recording and system-wide dictation ([anarlog.so](https://anarlog.so)).
- So anarlog also sells dictation, in the Pro tier, which puts it in direct competition with Kalima.

**Consent**

- The founders said on HN they were exploring chat messages, "silent bots", blinking backgrounds and consent links ([HN](https://news.ycombinator.com/item?id=44725798)).
- A `camera-watermark-core` crate exists in the repo.

**Video**

- Official Hyprnote video: <https://www.youtube.com/watch?v=-apfueHQHBk> (title matches the Hyprnote tagline).
- anarlog README demo GIF: `assets/readme/anarlog-2.0-demo.gif` in the repo.

### 2.3 Otter.ai

- **Capture:**
  - The OtterPilot/Notetaker bot auto-joins from the calendar.
  - A bot-free Mac and Windows desktop app shows a "Meeting detected" prompt and pre-meeting reminders ([desktop](https://otter.ai/desktop)).
  - Chrome extension, iOS and Android ([pricing](https://otter.ai/pricing)).
- **Languages:** 17 live. Arabic is among 14 "coming soon". A code-switching mode was announced on 10 Nov 2026 but is not yet live ([blog](https://otter.ai/blog/otter-ai-announces-its-biggest-multilingual-leap-yet-27-new-languages-and-multilingual-capabilities), [TechCrunch](https://techcrunch.com/2026/11/09/otter-ai-can-now-follow-conversations-across-30-languages/)).
- **Summary sections:** "Overview", "Action Items", "Insights", "Outlines", "Custom Prompt" (Export Summary help, via snippet, unverified). Custom Meeting Type Templates toggle Action Items, Insights and Outline ([help](https://help.otter.ai/hc/en-us/articles/31402572907415-Custom-Meeting-Type-Templates), unverified because of a 403).
- **AI and agents:**
  - AI Chat: 20 queries a month on Free.
  - Cross-tool enterprise search with Otter as an MCP client (Apr 2026, [TechCrunch](https://techcrunch.com/2026/04/28/otters-new-feature-lets-users-search-across-their-enterprise-tools)).
  - Hosted MCP server ([Claude connector](https://claude.com/marketplace/connectors/otter-ai)).
  - A voice-activated Meeting Agent ("Hey Otter", Mar 2025, [BusinessWire](https://businesswire.com/news/home/20250325249430/en/Otter.ai-Breaks-%24100M-ARR-Barrier-and-Transforms-Business-Meetings-Launching-Industry-First-AI-Meeting-Agent-Suite)).
- **Data:** trains on "de-identified" user data. Deleted items sit in Trash for 30 days ([privacy-security](https://otter.ai/privacy-security)). Defendant in the consolidated class action.
- **Pricing:** Basic free, with 300 min a month, 30 min per conversation and the last 25 conversations. Pro $16.99 monthly or $8.33 annual. Business $30 or $19.99 ([pricing](https://otter.ai/pricing)).
- **Infamy:** it auto-emailed a transcript of investors' private post-call chat to every invitee ([Fortune](https://fortune.com/2024/10/06/ai-assistants-ratting-out-for-badmouthing-coworkers/)).

### 2.4 Fireflies.ai

- **Capture:**
  - The bot "Fireflies.ai Notetaker {name}".
  - Bot-free Mac and Windows desktop with auto-detect (GA Nov 2025).
  - Chrome, native Meet, mobile ([consent guide](https://guide.fireflies.ai/articles/7003995379), [desktop](https://fireflies.ai/desktop)).
- **Languages:** 100+, Arabic listed. "Multi-Language (Auto-Detect)" beta handles 60+ languages in one conversation ([languages](https://guide.fireflies.ai/articles/2973706448-learn-about-fireflies-supported-languages)). Whether Arabic is in that mode is unverified.
- **Summary (General Summary template):** "Meeting Keywords", "Meeting Overview", "Meeting Notes", "Time-stamped Notes", "Action Items" ([guide](https://guide.fireflies.ai/articles/9547055509-Fireflies-AI-Meeting-Summaries:-View,-Customise,-Expand,-Regenerate)). The API also exposes overview, outline, shorthand_bullet, gist, bullet_gist and short_summary ([schema](https://docs.fireflies.ai/schema/summary)).
- **Templates:**
  - Built-in: General, 1:1, Team Meeting, Standup, BANT, Sales Call, plus custom templates.
  - "Meeting rules" pick a template automatically by title, host, participants or duration.
  - Each extra section costs 1 AI credit.
- **Other features:** soundbites, playlists, comments, bookmarks. API on Free. MCP on every plan including Free ([MCP guide](https://guide.fireflies.ai/articles/3039542843-learn-about-fireflies-mcp-server-connect-your-ai-tool)).
- **Consent (best in class for bot-free):** the desktop app turns on by default an "AI Taking Notes" camera watermark, a spoken audio notice, and a chat message "This meeting is being transcribed by Fireflies.ai" (chat on Mac only) ([desktop consent](https://guide.fireflies.ai/articles/3917896272-how-consent-notifications-work-on-the-fireflies-desktop-app)).
- **Free plan (viral by design):**
  - 3 transcriptions, unless you enable auto-join for all meetings and send recaps to everyone on the invite.
  - 20 one-time AI credits, 400 min storage ([free tier](https://guide.fireflies.ai/articles/6176608577-free-tier-features)).
- **Paid:** Pro $10 annual or $18 monthly. Business $19 or $29.
- **Legal:** BIPA suits _Cruz_ and _Fricker_ allege that telling speakers apart is voiceprinting ([EBG](https://www.ebglaw.com/insights/publications/ai-meeting-assistants-and-biometric-privacy-lessons-from-the-fireflies-ai-lawsuit)).

### 2.5 Fathom

- **Capture:** bot or bot-free on every plan. Bot-free is Mac-only, with Windows "coming soon". Per-meeting modes are reported as bot video, bot-free video, bot-free audio and transcript-only ([what's new](https://www.fathom.ai/whats-new); modes via [anavem](https://www.anavem.com/news/fathom-bot-free-capture-2026-04), unverified).
- **Languages:** 38 transcript languages, Arabic included ([help](https://help.fathom.video/en/articles/296192)).
- **Summary:** "Meeting Purpose", "Key Takeaways", "Topics", "Next Steps" ([G2](https://www.g2.com/products/fathom-video), unverified). Summaries come from 12 templates, with deal templates for Sales, SPICED, MEDDPICC and BANT ([help](https://help.fathom.video/en/articles/3239809)).
- **Features:** live summaries and a scratchpad on Mac. Clips and playlists on Free. MCP for all users. New API.
- **Consent:** an "Auto Request Recording Consent" email goes to external attendees about 24 hours ahead, with a "No, I'd prefer not to be recorded" option. A chat message in bot-free mode. Bot banner text: "Recording and taking notes" ([help](https://help.fathom.video/en/articles/294272)).
- **Pricing:** Free gives unlimited recording and transcription. Premium $20 monthly or $16 annual ([pricing](https://www.fathom.ai/pricing)).
- **Legal:** sued on 7 Dec 2026 ([Benesch](https://www.beneschlaw.com/insight/is-your-ai-notetaker-a-liability-new-class-action-puts-every-recorded-meeting-in-play/)).

### 2.6 tl;dv

- **Capture:** bot, plus a bot-free desktop app that records **mic and system audio, audio only**. The help doc describes manual Start and Stop, while the homepage claims it "detects calls" ([help](https://support.tldv.io/en/articles/14433337-bot-free-recording), [tldv.io](https://tldv.io/)).
- **Languages:** 100+ claimed ([languages](https://tldv.io/features/languages/)).
- **Features:** Ask AI across meetings with links to moments, AI Reports, clips, CRM sync, MCP.
- **Data:** EU-hosted. Data "never used to train AI models".
- **Pricing:** Free gives full AI notes for the first 10 meetings, then only the first 10 minutes of each meeting ([free limits](https://support.tldv.io/en/articles/8919450-what-are-the-limits-of-the-free-plan)). Pro €18 a month (annual) ([pricing](https://tldv.io/app/pricing/)).

### 2.7 Read.ai

- **Capture:** the "Read" bot, plus a bot-free desktop app on Windows 10+ and macOS 14+ with a live transcript ([desktop](https://www.read.ai/desktop)).
- **Languages:** 25+, Arabic included (unverified, via snippet). Multi-language meetings are "not fully supported" (unverified).
- **Reports:** "Meeting Summary", "Key Discussion Points", "Action Items", "Transcription", "Playback & Highlights", plus "Deep Dive" engagement metrics (talk time, "charisma") and Coaching ([meeting-reports](https://www.read.ai/meeting-reports)). Engagement scoring is the kind of feature the EU AI Act targets (section 9).
- **Consent:** the chat commands "Read stop" and "Opt out" ([support](https://support.read.ai/hc/en-us/articles/52118782802579-How-to-Stop-or-Opt-Out-of-a-Read-AI-Recording-Read-AI)).
- **Pricing:** Free gives 5 transcripts a month with a 1-hour cap. Pro $15 annual. Playback is Enterprise-only ([pricing](https://www.read.ai/plans-pricing)).
- **Reputation:** widely seen as "viral" and hard to remove. UW-Madison published "How to Get Rid of It" ([UW KB](https://kb.wisc.edu/138719)).

### 2.8 Notion AI Meeting Notes (now "Notion Notetaker")

- **Capture:** no bot. The desktop app records mic and system audio; the browser and mobile record mic only.
- **Detection:** the desktop prompts when another process uses the mic, and can auto-stop when you leave a call ([help](https://www.notion.com/help/ai-meeting-notes)). Calendar auto-start arrived on 1 Dec 2026 ([release](https://www.notion.com/releases/2026-12-01)).
- **Speakers and languages:** speaker labels work in 23 languages including Arabic. Zoom on Mac and Meet in Chrome get per-participant labels.
- **Summary:** no fixed headings. Instruction sets are "Auto" or a meeting type, the summary blends your typed notes with the transcript, and citations jump to transcript lines ([help](https://www.notion.com/help/ai-meeting-notes)).
- **In-meeting skills:** "Catch me up", "Suggest questions", "Recap decisions". After the meeting: "Create follow-up tasks".
- **Consent:** a start-time reminder to "disclose your use of Notion Notetaker and obtain consent", offering a copyable message, a spoken voice message played through speakers, or asking aloud. Owners can enforce an automatic consent message.
- **Data:** audio is not stored locally by default. Meetings are "never used to train AI models" ([product](https://www.notion.com/product/ai-meeting-notes)).
- **Pricing:** Business plan or above, $20 per seat ([pricing](https://www.notion.com/pricing)).
- **Video:** <https://www.youtube.com/watch?v=exuatB2LK7g> (linked from [Notion's guide](https://www.notion.com/help/guides/preserve-perfect-meeting-memory-with-notion-notetaker)).

### 2.9 Jamie (bot-free, EU)

- **Capture:** "No bot joins your calls" ([home](https://www.meetjamie.ai/)). Calendar auto-start with a cancellable countdown, AutoStop on silence ([changelog](https://www.meetjamie.ai/changelog/meetings-with-jamie-on-autopilot)).
- **Languages:** "80+" in the docs, "99+" on the pricing page. Arabic is named only on a blog page ([docs](https://docs.meetjamie.ai/faqs-troubleshooting/language-support)).
- **Speaker naming:** listen to clips and type names. Names are remembered within the account.
- **Consent:**
  - An optional "Recording notice email" before the meeting.
  - An optional chat line, "Jamie (meetjamie.ai) is transcribing this meeting" ([consent docs](https://docs.meetjamie.ai/getting-started/recording-consent)).
- **Data:** "No audio is retained". EU hosting with transcripts in Frankfurt. STT runs on Soniox ([trust](https://trust.meetjamie.ai/)).
- **Pricing:** Free gives 10 notes a month at up to 30 minutes each. Plus €21 a month annual ([pricing](https://www.meetjamie.ai/pricing)). BYOK option added 10 Nov 2026.
- **Sentiment:** Trustpilot 4.8/5, with praise for non-English accuracy ([Trustpilot](https://www.trustpilot.com/review/meetjamie.ai)).

### 2.10 Krisp AI Meeting Notes

- **Capture:** works "at the audio level on your device", bot-free, with an optional bot ([product](https://krisp.ai/ai-meeting-assistant/)). Apple Watch recording added 9 Dec 2026 ([blog](https://krisp.ai/blog/krisp-expands-voice-ai-with-advanced-mcp-apple-watch-recording-dictation/)).
- **Languages:** 16 to 17, **no Arabic**. English is transcribed on-device, the rest server-side ([pricing](https://krisp.ai/pricing/)).
- **Summary sections:** "Key Points", "Action Items", "Outline" ([blog](https://krisp.ai/blog/take-notes-in-your-preferred-language-with-krisp/)).
- **Consent:** an optional audio prompt plus chat message ([release notes](https://krisp.launchnotes.io/announcements/ann_CUiEGnbhwQ5YU)).
- **Pricing:** no free plan. A 7-day trial, then Core $8 a month annual.
- **Sentiment:** Trustpilot 2.8/5. Complaints include lost recordings and not being able to choose which calls are recorded ([Trustpilot](https://www.trustpilot.com/review/krisp.ai)).

### 2.11 Zoom AI Companion and My Notes

- **Native meeting summary:**
  - The classic email has "Quick recap", "Summary" (with topic sub-headings) and "Next steps" ([CU Boulder OIT](https://oit.colorado.edu/services/conferencing-services/web-conferencing-zoom/help/ai-companion)).
  - The current product page shows "Executive summary", "Key discussion topics", "Decisions made", "Action items", "Open questions and blockers", "Next steps", possibly as a template example ([product](https://www.zoom.com/en/products/ai-assistant/features/ai-note-taking/meeting-summary/)).
- **My Notes (bot-free, cross-platform):**
  - Records mic and, where supported, system audio. Prompts "start a new note" when it detects mic activity.
  - Shows the live transcript beside your notes. Summaries emphasise what you noted.
  - Does not store audio. 12 languages for in-person and third-party meetings, including Arabic.
  - For third-party meetings there are "no Zoom-native in-meeting indicators" ([whitepaper](https://library.zoom.com/ai/ai-whitepaper/my-notes.md)).
- **In Zoom meetings:** an "AI spark" icon and notice, with "Ask host to stop" ([Cornell](https://it.cornell.edu/zoom/zoom-ai-companion-attendee-quick-start)).
- **Pricing:** Basic free gives summaries for 3 meetings a month. Pro $14.16 per user per month annual ([product](https://www.zoom.com/en/products/ai-assistant/features/ai-note-taking/meeting-summary/)).
- **Video:** <https://www.youtube.com/watch?v=DqzsDfxFMl0> (linked from [Zoom news](https://news.zoom.com/my-notes-on-mobile/)).

### 2.12 Google Meet "Take notes for me" (Gemini)

- **Capture:** native in Meet. In-person notes on web and mobile since Aug 2026 ([Workspace Updates](https://workspaceupdates.googleblog.com/2026/08/take-notes-with-me-for-in-person-meetings-is-now-available.html)). Other platforms only via Chrome tab audio ([help](https://support.google.com/meet/answer/14754931?hl=en)).
- **Languages:** 25 since 8 Dec 2026, including five Arabic variants. **One language per meeting** ([help](https://support.google.com/meet/answer/17020724)).
- **Doc structure:** two tabs, "Quick notes" and "Full notes". Toggleable sections "Summary", "Next steps", "Details". Length "Standard" or "Longer".
- **Citations:** transcript citation timestamps since Feb 2025 ([Workspace Updates](https://workspaceupdates.googleblog.com/2025/02/transcript-citations-take-notes-for-me-google-meet.html)).
- **Consent:** a "Capturing" badge visible to all. Admins can require explicit consent.
- **Plans:** Workspace Business Standard and up, or Google AI Pro/Ultra. No free tier.

### 2.13 Microsoft Teams intelligent recap, Copilot and Facilitator

- **Recap contents:** "AI meeting notes", "AI recommended tasks", personalised timeline markers (name mentions, screen shares, join and leave), speaker markers, "Meeting chapters", Audio recap and Video recap ([Learn](https://learn.microsoft.com/en-us/microsoftteams/intelligent-recap-calls-meetings)).
- **UI tabs:** "AI summary" (desktop), "AI notes" (mobile), "@ Mentions", "Speakers" ([support](https://support.microsoft.com/en-us/teams/meetings/recap-in-microsoft-teams)).
- **Without a saved transcript:** Copilot can summarise anyway, and the temporary transcript is purged within 24 hours ([Learn](https://learn.microsoft.com/en-us/microsoftteams/intelligent-recap-without-saving-transcripts)).
- **Facilitator:** keeps live collaborative notes visible to everyone, but needs one spoken language set in advance ([Learn](https://learn.microsoft.com/en-us/microsoftteams/facilitator-teams)).
- **Licence:** Teams Premium or Copilot ($21 per user per month list, [Microsoft](https://www.microsoft.com/en-us/copilot/pricing/business)).
- **Design lesson:** the **personalised timeline scrubber** with coloured markers is the richest playback UI in the market.

### 2.14 Apple Notes, Voice Memos and Phone call recording

- **Capture:** Notes records the device mic, with a live transcript, "Find in Transcript", and tap-text-to-play-audio ([iPhone guide](https://support.apple.com/guide/iphone/record-and-transcribe-audio-iphbe11247b5/ios), [Mac guide](https://support.apple.com/guide/notes/apdb5106e334/mac)).
- **Languages:** transcription in 10 languages, **no Arabic**. Apple Intelligence gives a single "Summary" with no documented headings. No diarisation documented.
- **Call recording (iOS 18.1+):** "Both call participants hear an audio notice that the call is being recorded". Unavailable in the EU, Saudi Arabia and others ([call guide](https://support.apple.com/guide/iphone/record-and-transcribe-a-call-iph57c6590e9/ios)).
- **Lesson:** Apple's audible notice is the cleanest consent model, and its tap-a-word-to-seek is the minimum bar for transcript UX.

### 2.15 Meetily (open source)

- **Repository:** MIT, 33,601 stars, Rust. **Tauri 2 with a Rust core and Next.js frontend**, the closest stack to Kalima ([repo](https://github.com/Zackriya-Solutions/meetily), [Cargo.toml](https://github.com/Zackriya-Solutions/meetily/blob/main/frontend/src-tauri/Cargo.toml)).
- **Capture:**
  - macOS: ScreenCaptureKit by default, with an optional Core Audio aggregate device plus tap.
  - Windows: WASAPI loopback through cpal.
  - Linux: PipeWire (v0.5.0, 14 Nov 2026).
  - Mic and system audio are mixed with ducking ([releases](https://github.com/Zackriya-Solutions/meetily/releases)).
- **Models:** Whisper (Metal, CoreML, CUDA, Vulkan) or Parakeet via ONNX. Summaries through Ollama or cloud.
- **"Standard Meeting Notes" template:** "Summary / Key Decisions / Action Items / Discussion Highlights". Action items render as a table: **Owner | Task | Due | Reference Transcript Segment | Segment Time stamp** ([template](https://github.com/Zackriya-Solutions/meetily/blob/main/frontend/src-tauri/templates/standard_meeting.json)). The citation column is the best anti-hallucination pattern found.
- **Open core:** Pro costs $10 per user per month and holds **diarisation, custom templates, PDF/DOCX export and meeting auto-detect**.
- **Top issues:**
  - Diarisation ([#230](https://github.com/Zackriya-Solutions/meetily/issues/230)).
  - Arabic garbled ([#427](https://github.com/Zackriya-Solutions/meetily/issues/427)).
  - Per-segment language detection turning Russian into hallucinated English ([#581](https://github.com/Zackriya-Solutions/meetily/issues/581)).
  - Windows GPU not used (#333).

### 2.16 MacWhisper

- **Detection:** a "Meeting Detected" notification with a Record button that disappears after 10 seconds, and a "Meeting Ended" notification. Covers 15 apps including WhatsApp and Telegram, but not FaceTime. Direct-download build only. The docs warn of possible data loss ([docs](https://docs.macwhisper.com/article/30-record-meetings)).
- **Capture API:** on macOS 26, system audio moves to CoreAudio with the "System Audio Recording" permission. Echo cancellation on by default (release-notes mirror, unverified as official).
- **Speakers:** 15.2 added Nemotron diarisation for up to 8 speakers ([TidBITS](https://tidbits.com/watchlist/macwhisper-15-2/)). 16 added on-device voiceprints that auto-name known speakers, plus a pinnable floating meeting window ([9to5Mac](https://9to5mac.com/2026/11/27/macwhisper-now-remembers-speakers-voices-across-recordings/)).
- **Summaries:** Apple Foundation Models, LM Studio or cloud. Exports to Markdown, SRT, VTT, PDF and JSON.

### 2.17 Superwhisper

- **Capture:** bot-free mic plus Mac audio.
- **Detection:** three settings, **Off / Notify ("Meeting detected") / Auto-record**, covering Zoom, Meet, Teams, Slack huddles and FaceTime. It confirms before stopping.
- **Calendar and menu bar:** a "Join & Record" reminder about a minute ahead. The menu bar shows the meeting name and a countdown from T-15 minutes ([docs](https://superwhisper.com/docs/modes/meeting)).
- **Offline stack:** Cohere Transcribe (14 languages including Arabic) plus **Tiny Aya 3B** for summaries in 60+ languages. Speaker separation always runs locally (~150 MB model) ([offline docs](https://superwhisper.com/docs/meetings/offline.md)).
- **Summary order (3.5.2):** **Title + 1 to 2 sentence overview / Action items / Decisions / Open questions / Key points (up to 8)**, with empty sections omitted. Action items look like `- [ ] @Sam send the revised quote` ([summaries docs](https://superwhisper.com/docs/meetings/summaries.md)).
- **Sharing:** summary-only share links that expire after 30 days. A read-only MCP "Talk with" agent and a CLI. Importers for Granola, Wispr Flow and Otter ([share docs](https://superwhisper.com/docs/meetings/share.md)).
- **Pricing:** Pro $8.49 a month ([plans](https://superwhisper.com/docs/billing/plans.md)).

### 2.18 Spokenly

- Mac 14.4+, records "microphone and system audio without a bot", then transcribes the file locally or in the cloud ([spokenly.app](https://spokenly.app)).
- Summaries, speaker labels and auto-detect are not documented, and the pricing page does not say which tier includes meetings ([pricing](https://spokenly.app/pricing)).
- This is the thinnest meeting implementation in the set.

### 2.19 Aqua Voice: Aqua Notetaker

- **Capture:** bot-free mic plus computer audio. Mac 14.2+, Windows, iPhone, Android.
- **Coverage:** Zoom, Meet, Teams, Webex, Slack huddles, FaceTime, browser calls and in-person meetings.
- **Speakers and language:** per-line speaker labels. Language is auto-detected and notes are written in that language.
- **Agents:** MCP, CLI and API.
- **Pricing:** Free gives the first 3 meetings. Pro $10 a month annual for 3 meetings a month. Max $19, unlimited.
- **Consent:** no automatic notice is sent ([aquavoice.com/notetaker](https://aquavoice.com/notetaker)).

### 2.20 Wispr Flow Notetaker (the direct threat)

- **Capture:** bot-free: "if your computer can play it, Notetaker can capture it". Detects Meet, Zoom, Teams, WhatsApp and FaceTime calls and asks whether to take notes.
- **Languages and speakers:** 21 languages **including Arabic**, Urdu, Hindi and Turkish. Speakers are named from calendar, Slack and the personal dictionary, with no voiceprints.
- **Summary tab:** topic headings, then "Next steps", "My thoughts" and "Transcript".
- **Access and price:** MCP access. **Included in the free plan**, unlimited on Pro ([wisprflow.ai/notetaker](https://wisprflow.ai/notetaker)).
- **Data:** audio is stored temporarily, on the device and sometimes in the cloud.

### 2.21 Plaud (NotePin S, Note Pro, Plaud Desktop)

- **Hardware:** NotePin S $179 with "Press to Highlight". Note Pro $189 with a four-mic array ([compare](https://www.plaud.ai/pages/compare-plaud-devices)).
- **Plaud Desktop (free, Windows and macOS, Jan 2026):**
  - Bot-free system-audio capture "even with headphones on".
  - Auto, prompt or manual modes.
  - A **floating widget with waveform and timer, tap-to-mark key moments, text notes and screenshots** ([desktop](https://www.plaud.ai/pages/plaud-desktop)).
- **Plaud Intelligence:**
  - Cloud: ChatGPT, Gemini, Claude. 112 languages, "10,000+" templates.
  - Ask Plaud and Agent produce reports, slides and sheets.
  - MCP. SOC 2 and ISO 27001 ([intelligence](https://www.plaud.ai/pages/plaud-intelligence)).
- **Plans:** Starter free with 300 min a month. Pro 1,200 min.
- **Market note:** Plaud runs a UAE storefront ([uae.plaud.ai](https://uae.plaud.ai/pages/plaud-desktop)), so it is already selling into Kalima's Gulf audience.

### 2.22 Bluedot, Tactiq, Supernormal, Avoma

- **Bluedot**
  - Bot-free only: Chrome tab audio plus mic, a desktop app, mobile and Apple Watch.
  - 100+ languages, with anecdotal praise for Arabic accuracy. Chat notification toggle. Data never used for training.
  - Free gives 5 lifetime meetings ([pricing](https://www.bluedothq.com/pricing), [extension](https://www.bluedothq.com/chrome-extension)).
- **Tactiq**
  - Bot-free via a Chrome extension (reads captions, per third parties) and a desktop app. Stores **text only, no audio**.
  - 5 Arabic variants on Meet, one language at a time.
  - Free gives 10 transcripts a month ([pricing](https://tactiq.io/pricing), [help](https://help.tactiq.io/en/articles/8627989-what-languages-does-tactiq-support)).
- **Supernormal**
  - Desktop-only and bot-free since 2 Apr 2026. **Dropped audio and video recording entirely** on 2 Mar 2026.
  - 7 languages, no Arabic, with no plans to add more. Credits-based pricing ([help](https://help.supernormal.com/en/articles/13890833-how-and-why-is-supernormal-changing)).
- **Avoma**
  - Bot-based sales intelligence. Smart Categories (pain points, budget, next steps, competitors), Smart Chapters, MEDDIC/SPICED/BANT templates.
  - No free plan. Startup $19 a month annual ([pricing](https://www.avoma.com/pricing), [AI notes](https://www.avoma.com/product/ai-generated-notes)).

---

## 3. Comparison tables

### 3.1 Capture and processing

| Product               | Bot-free       | Bot option  | Auto-detect prompt        | Keeps audio    | Local STT              | Local LLM                      | Open source    |
| --------------------- | -------------- | ----------- | ------------------------- | -------------- | ---------------------- | ------------------------------ | -------------- |
| Granola               | Yes            | No          | Calendar notification     | No             | No                     | No                             | No             |
| anarlog (ex-Hyprnote) | Yes            | No          | Mic-in-use 15 s           | Yes, local     | Yes                    | Yes (Ollama, LM Studio, Apple) | MIT            |
| Meetily               | Yes            | No          | Pro only                  | Yes, local     | Yes                    | Yes (Ollama)                   | MIT, open core |
| Wispr Notetaker       | Yes            | No          | Yes                       | Temporary      | No                     | No                             | No             |
| Superwhisper          | Yes            | No          | Off/Notify/Auto           | Yes            | Yes (Cohere, Parakeet) | Yes (Tiny Aya, Qwen)           | No             |
| MacWhisper            | Yes            | No          | 10 s notification         | Yes            | Yes                    | Yes (Apple FM, LM Studio)      | No             |
| Aqua Notetaker        | Yes            | No          | Yes (unverified detail)   | Unclear        | No                     | No                             | No             |
| Spokenly              | Yes            | No          | Not documented            | Yes            | Yes                    | n/a                            | No             |
| Otter                 | Desktop        | Yes         | Yes                       | Yes            | No                     | No                             | No             |
| Fireflies             | Desktop        | Yes         | Yes                       | Yes            | No                     | No                             | No             |
| Fathom                | Mac            | Yes         | Unverified                | Yes            | No                     | No                             | No             |
| tl;dv                 | Desktop        | Yes         | Disputed                  | Yes            | No                     | No                             | No             |
| Read.ai               | Desktop        | Yes         | Unverified                | Yes            | No                     | No                             | No             |
| Notion                | Desktop        | No          | Mic-in-use, calendar      | Optional local | No                     | No                             | No             |
| Jamie                 | Yes            | No          | Calendar countdown        | No             | No                     | No                             | No             |
| Krisp                 | Yes            | Optional    | Auto-records              | Yes            | English only           | No                             | No             |
| Zoom My Notes         | Yes (non-Zoom) | Zoom native | Mic-activity prompt       | No             | No                     | No                             | No             |
| Google Meet           | Native         | n/a         | Calendar                  | With recording | No                     | No                             | No             |
| Teams                 | Native         | n/a         | n/a                       | With recording | No                     | No                             | No             |
| Apple Notes           | Mic only       | n/a         | No                        | Yes            | Yes (no Arabic)        | Apple Intelligence             | No             |
| Plaud Desktop         | Yes            | No          | Auto/prompt/manual        | Yes            | No                     | No                             | No             |
| Supernormal           | Yes            | Retired     | Calendar prompt           | No             | No                     | No                             | No             |
| Tactiq                | Yes            | No          | Unverified                | No (text only) | No                     | No                             | No             |
| Bluedot               | Yes            | No          | Meet auto, off by default | Yes            | No                     | No                             | No             |
| Avoma                 | No             | Yes         | Calendar                  | Yes            | No                     | No                             | No             |

Sources: the section 2 profile for each row.

### 3.2 Language, speakers and output

| Product      | Arabic                           | Code-switching in one meeting        | Speaker naming                       | Summary headings (exact where verified)                                             |
| ------------ | -------------------------------- | ------------------------------------ | ------------------------------------ | ----------------------------------------------------------------------------------- |
| Granola      | Desktop yes                      | Desktop "Auto", up to 10 languages   | Platform display names, else Me/Them | Template-driven; default "adapts"                                                   |
| anarlog      | Via Whisper (quality unverified) | Unverified                           | Manual (free), better ID (Pro)       | Template sections; default H1 topics + "Next Steps"                                 |
| Meetily      | Poor (#427)                      | Breaks (#581)                        | Pro only                             | Summary; Key Decisions; Action Items; Discussion Highlights                         |
| Wispr        | Yes                              | Unverified                           | Calendar, Slack, dictionary          | Topic headings; Next steps; My thoughts; Transcript                                 |
| Superwhisper | Yes (Cohere)                     | Cohere Transcribe 2 auto language ID | Local separation                     | Overview; Action items; Decisions; Open questions; Key points                       |
| Otter        | Coming soon                      | Announced, not live                  | Unverified                           | Overview; Action Items; Insights; Outlines (unverified)                             |
| Fireflies    | Yes                              | Beta, 60+ languages                  | Labels                               | Meeting Keywords; Meeting Overview; Meeting Notes; Time-stamped Notes; Action Items |
| Fathom       | Yes                              | Unverified                           | Unverified                           | Meeting Purpose; Key Takeaways; Topics; Next Steps (unverified)                     |
| Read.ai      | Yes (unverified)                 | "Not fully supported"                | Unverified                           | Meeting Summary; Key Discussion Points; Action Items                                |
| Krisp        | No                               | No                                   | Yes                                  | Key Points; Action Items; Outline                                                   |
| Zoom         | Yes (12 languages for My Notes)  | Main language auto-detected          | Participant names                    | Quick recap; Summary; Next steps                                                    |
| Google Meet  | Yes (since 8 Dec 2026)           | No, one language                     | Meet identity                        | Summary; Next steps; Details                                                        |
| Teams        | Unverified                       | Facilitator: no                      | Display names                        | AI notes; AI recommended tasks; Chapters                                            |
| Apple Notes  | No                               | No                                   | None                                 | Summary                                                                             |
| Notion       | Speaker labels yes               | Unverified                           | Calendar, Zoom, Meet                 | Instruction-set driven                                                              |
| Supernormal  | No                               | No                                   | n/a                                  | Not published                                                                       |

### 3.3 Integrations and price

| Product      | MCP                   | API         | CRM                                             | Notion/Docs            | Free tier               | Paid entry (per month)      |
| ------------ | --------------------- | ----------- | ----------------------------------------------- | ---------------------- | ----------------------- | --------------------------- |
| Granola      | Yes (30 days on free) | Business    | HubSpot, Attio, Affinity, Salesforce, Pipedrive | Notion                 | 30-day history          | $14                         |
| anarlog      | Local, free           | Local, free | Unverified                                      | Markdown               | Unlimited local         | $14                         |
| Wispr        | Yes                   | Unverified  | No                                              | Unverified             | Included in Flow free   | ~$12 annual (unverified)    |
| Superwhisper | Read-only             | CLI         | No                                              | Obsidian, Notion share | Unverified              | $8.49                       |
| Fireflies    | Yes, free             | Yes, free   | Paid                                            | Yes                    | 3 meetings or viral     | $10 annual                  |
| Fathom       | Yes                   | Yes         | Business                                        | Unverified             | Unlimited recording     | $16 annual                  |
| Otter        | Hosted                | Enterprise  | Pro                                             | Notion in chat         | 300 min                 | $8.33 annual                |
| Read.ai      | Yes                   | Webhooks    | Pro                                             | Notion                 | 5 a month               | $15 annual                  |
| tl;dv        | Yes                   | Yes         | Yes                                             | Notion                 | 10 meetings of AI notes | €18 annual                  |
| Jamie        | Pro                   | Pro         | Pro                                             | Docs, Notion, OneNote  | 10 notes of 30 min      | €21 annual                  |
| Krisp        | Yes                   | Yes         | HubSpot (Core)                                  | Notion                 | Trial only              | $8 annual                   |
| Notion       | Agents                | n/a         | n/a                                             | Native                 | No                      | $20 (Business)              |
| Zoom         | n/a                   | n/a         | n/a                                             | Docs                   | 3 meetings              | $14.16                      |
| Meetily      | Pro                   | Pro         | No                                              | PDF/DOCX Pro           | Unlimited local         | $10                         |
| Plaud        | Yes                   | SDK         | Salesforce preview                              | Notion                 | 300 min                 | ~$99.99 a year (unverified) |
| Aqua         | Yes                   | Yes         | Unverified                                      | Unverified             | 3 meetings              | $10 annual                  |

---

## 4. The canonical meeting output anatomy

Across the best products, the after-meeting view converges on a **header, then a summary stack, then evidence**. The order below is the consensus. Superwhisper's documented order is the closest to it ([summaries docs](https://superwhisper.com/docs/meetings/summaries.md)), and Zoom's current template adds the "blockers" card ([product](https://www.zoom.com/en/products/ai-assistant/features/ai-note-taking/meeting-summary/)).

| #   | Card                                                                                    | Who does it well                                                                                                               | Pattern details                                                                                                                                                                                                     |
| --- | --------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0   | Header: auto title, date, duration, attendees, source app, template chip, language chip | Granola (template name under the title is a menu), Teams                                                                       | Title is generated by a dedicated prompt (anarlog `title.system.md.jinja`). Template chip doubles as "regenerate with…"                                                                                             |
| 1   | TL;DR / Overview (1 to 3 sentences)                                                     | Superwhisper, Zoom "Quick recap", Fathom "Meeting Purpose", Fireflies "Meeting Overview"                                       | anarlog deliberately avoids a generic "Overview" unless asked: keep it to one or two sentences, never a paragraph                                                                                                   |
| 2   | Decisions                                                                               | Meetily "Key Decisions", Superwhisper "Decisions", Zoom "Decisions made", Notion "Recap decisions"                             | A decisions log is what minutes are for. Show it above actions, as Superwhisper does                                                                                                                                |
| 3   | Action items                                                                            | Everyone                                                                                                                       | Checkbox + owner + due date + citation. Superwhisper: `- [ ] @Sam …`. Meetily: Owner, Task, Due, transcript segment, timestamp. Teams: "AI recommended tasks". Export to Linear, Jira or Reminders is the next step |
| 4   | Open questions / blockers                                                               | Superwhisper, Zoom                                                                                                             | Often missing elsewhere. High value for follow-up                                                                                                                                                                   |
| 5   | Topics / chapters with timestamps                                                       | Fireflies "Time-stamped Notes", Otter "Outline", Teams "Meeting chapters", Zoom Smart Recording chapters, Avoma Smart Chapters | Each chapter is a card with a start time that seeks the audio                                                                                                                                                       |
| 6   | Key points / highlights / quotes                                                        | Superwhisper "Key points (up to 8)", Read "Key Discussion Points", Fireflies soundbites                                        | Cap the count. Verbatim quotes carry speaker colour and a timestamp                                                                                                                                                 |
| 7   | My notes (user-authored)                                                                | Granola black vs grey, Wispr "My thoughts", Zoom My Notes, anarlog pre- vs in-meeting notes                                    | User text is visually distinct and never rewritten                                                                                                                                                                  |
| 8   | Follow-ups: email draft, next-meeting agenda                                            | Granola follow-up emails, Superwhisper "Email follow up" template, Tactiq                                                      | Generated on demand (Recipe or skill), not always shown                                                                                                                                                             |
| 9   | Transcript tab                                                                          | Apple (tap word to seek), Teams (speaker markers), Granola (quote jump)                                                        | Speaker-coloured turns, search ("Find in Transcript"), click to seek, edit and delete spans (Granola, 28 Jan 2026)                                                                                                  |
| 10  | Ask / chat panel                                                                        | Granola ⌘J with citations, Notion skills ("Catch me up"), Otter AI Chat                                                        | Per meeting and across all meetings. Answers cite meeting and timestamp                                                                                                                                             |

**Patterns that make it scannable**

- **Provenance on every AI line.**
  - Granola: magnifying glass to transcript quotes ([doc](https://docs.granola.ai/help-center/taking-notes/ai-enhanced-notes.md)).
  - Google: transcript citations ([Workspace Updates](https://workspaceupdates.googleblog.com/2025/02/transcript-citations-take-notes-for-me-google-meet.html)).
  - Notion: citations to transcript lines.
  - Meetily: segment timestamps in action items.
  - This is the strongest answer to hallucinated action items.
- **Omit empty sections** rather than printing "None" (Superwhisper).
- **Your words versus the AI's**: Granola's black and grey. Pairs well with a "regenerate" that never touches user text.
- **Timeline scrubber with markers**: the Teams personalised timeline (your name mentions, screen shares, joins, per-speaker tracks) ([Learn](https://learn.microsoft.com/en-us/microsoftteams/intelligent-recap-calls-meetings)). No bot-free tool has this. A local tool that keeps audio could.
- **Speaker colour** consistent across the transcript, quotes and timeline. Fall back to "Me/Them" when there is no diarisation (Granola).
- **Quick and full views**: Google's "Quick notes" and "Full notes" tabs, and its "Standard" and "Longer" lengths ([help](https://support.google.com/meet/answer/14754931?hl=en)).
- **Template-as-sections data model**: anarlog stores `{title, description}` pairs and the LLM fills each one. That makes templates editable by non-technical users and keeps card layouts predictable.
- **User emphasis is a signal**: anarlog treats bold and H3 text in user notes as must-keep.
- **Markers taken during recording surface as cards**: Plaud tap-to-mark, NotePin "Press to Highlight".

---

## 5. The capture moment: UX patterns

| Pattern                                            | Examples                                                                                                                                                        | Notes for Kalima                                                                                                       |
| -------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| Auto-detect prompt "Meeting detected, take notes?" | MacWhisper (vanishes after 10 s), Superwhisper Notify, Wispr, Otter, Notion (mic-in-use), Zoom My Notes, Plaud prompt mode, Voicenotes                          | Trigger on "another app holds the mic for N seconds" (anarlog: 15 s, 10 min cooldown), not on app launch               |
| Three-level setting                                | Superwhisper Off / Notify / Auto-record; Plaud auto / prompt / manual                                                                                           | Default to Notify. Auto-record raises consent risk                                                                     |
| Ignore list                                        | anarlog `DEFAULT_IGNORED` (dictation, screen recorders, Siri, ChatGPT)                                                                                          | Kalima's own dictation must not trigger meeting mode                                                                   |
| Calendar pre-roll                                  | Superwhisper menu-bar countdown from T-15 and "Join & Record" one minute ahead; Jamie cancellable countdown; Granola notification                               | Optional. Needs calendar access (EventKit on macOS)                                                                    |
| Menu-bar / tray state                              | anarlog tray icons (`tray_recording_0..2.png` animate, `tray_degraded.png`); Superwhisper countdown                                                             | Animated recording glyph plus a degraded state when capture fails                                                      |
| Floating widget                                    | Plaud (waveform, timer, mark, note, screenshot), MacWhisper 16 pinnable meeting window                                                                          | Kalima already has a floating pill. A meeting variant could show a timer, level meters for Me and Them, mark and pause |
| Pause / resume, mute-me                            | Common in recorders. Zoom My Notes keeps transcribing when you mute in the call app ([whitepaper](https://library.zoom.com/ai/ai-whitepaper/my-notes.md))       | Offer "mute me in Kalima" independently of the call app, which surprises users otherwise                               |
| Bookmarks / markers                                | Plaud tap-to-mark, NotePin "Press to Highlight", Fireflies bookmarks                                                                                            | A global hotkey to drop a marker. Markers become highlight cards                                                       |
| Live transcript beside notes                       | Zoom My Notes, Granola, Read desktop                                                                                                                            | Optional pane. Local live STT costs CPU                                                                                |
| Stop logic                                         | Granola: call end, 10 min silence or sleep; Superwhisper confirms before stopping; MacWhisper "Meeting Ended" notification; Voicenotes warns if still recording | Never silently keep recording after the call                                                                           |
| Hidden during screen share                         | anarlog "stays hidden while sharing screens" ([anarlog.so](https://anarlog.so))                                                                                 | Exclude Kalima windows from capture                                                                                    |
| Consent at start                                   | Notion copy, voice or ask-aloud; Fireflies default watermark, audio and chat; Granola chat message; Plaud sample script                                         | See section 9                                                                                                          |

---

## 6. What users love and hate

Short quotes are limited by policy. The rest are paraphrases with links.

**Love**

- No bot, it "just sits in the background". Fathom praise cited by G2 ([G2](https://learn.g2.com/switching-ai-meeting-assistants)).
- Accuracy in noisy rooms and non-English meetings (Jamie, [Trustpilot](https://www.trustpilot.com/review/meetjamie.ai)).
- Local means the cloud is pointless for some users ([HN](https://news.ycombinator.com/item?id=44731795)). Privacy objections centre on companies holding the data, not on recording as such ([HN](https://news.ycombinator.com/item?id=48823358)).
- A one-line heads-up removes most of the awkwardness ([Product Hunt](https://www.producthunt.com/p/general/am-i-the-only-one-who-finds-it-awkward-when-an-ai-notetaker-bot-joins-the-call-as-a-participant)).

**Hate**

- **Bots.** IT admins call them a major annoyance driving tickets ([Inc.](https://www.inc.com/bruce-crumley/your-company-needs-rules-for-ais-recording-online-meetings-heres-why/91210137)). Zoom forum threads ask how to block Otter, Read and Fireflies ([Zoom Community](https://community.zoom.com/t5/Zoom-Meetings/How-do-I-disable-AI-Notetakers-otter-ai-read-ai-fireflies-ai-etc/td-p/233848)). Bloomberg ran "Please Stop Inviting AI Notetakers to Meetings" ([Bloomberg](https://www.bloomberg.com/news/articles/2025-02-14/ai-notetakers-in-meetings-are-making-me-queasy)).
- **Viral spread.** Read.ai "infects" everyone on the call, per Trustpilot reviewers ([Trustpilot](https://nl-be.trustpilot.com/review/read.ai)). Fireflies unlocks its free plan only if you auto-join every meeting and email everyone ([guide](https://guide.fireflies.ai/articles/6176608577-free-tier-features)).
- **Leaks.** Otter emailed a private post-call conversation to every invitee ([Fortune](https://fortune.com/2024/10/06/ai-assistants-ratting-out-for-badmouthing-coworkers/)). Granola folders were visible org-wide ([HN](https://news.ycombinator.com/item?id=44736878)).
- **Accuracy is the top reason people switch.** 30% of 839 switch stories cite output quality: weak summaries, unreliable action items, wrong speakers, accent and language errors. Price and limits are 16% ([G2, 17 Dec 2026](https://learn.g2.com/switching-ai-meeting-assistants)).
- **Hallucinated action items.** Zoom assigned a task to someone who was absent ([Zoom Community](https://community.zoom.com/ai-companion-21/ai-companion-and-hallucinations-75452)). A GPT-5 summary invented content ([HN](https://news.ycombinator.com/item?id=44905265)).
- **Diarisation.** One HN user said "the inability to tell who said what is a show stopper" ([HN](https://news.ycombinator.com/item?id=44736736)). Another got a 20-person meeting as one speaker ([HN](https://news.ycombinator.com/item?id=44734986)).
- **Local quality and resources.** Local post-processing eats resources ([HN](https://news.ycombinator.com/item?id=50457025)). Whisper large-v3 does not match Google STT on code-switching ([HN](https://news.ycombinator.com/item?id=50800313)). Arabic dialects need heavy clean-up ([HN](https://news.ycombinator.com/item?id=40176122)).
- **"Local-first" that is not.** A local app demanded API keys ([HN](https://news.ycombinator.com/item?id=44733146)).
- **Cost and subscription fatigue.** A user cancelled Fireflies as unnecessary ([HN](https://news.ycombinator.com/item?id=44731701)). Supernormal's credits are opaque ([TechPresso](https://academy.techpresso.co/reviews/is-supernormal-worth-it)).
- **Lost recordings.** Krisp reviews; MacWhisper's own docs warn of possible data loss ([Trustpilot](https://www.trustpilot.com/review/krisp.ai), [MacWhisper docs](https://docs.macwhisper.com/article/30-record-meetings)).

---

## 7. Gaps no product fills well

1. **Free, local and good at Arabic/English code-switching.** No product does all three.
   - Granola desktop handles mixed languages but is cloud and paid beyond 30 days.
   - Superwhisper's offline Cohere stack has Arabic but is paid and Mac-only.
   - Meetily and anarlog are free and local but weak on Arabic.
   - Google and Teams force one language per meeting.
2. **A bilingual summary.** Every product writes notes in one language: English, or the majority language (Granola, Zoom, Aqua). Nobody offers "Arabic summary with English terms kept", or both languages side by side. anarlog's prompt keeping tech terms in English is the nearest.
3. **Local diarisation on the free tier.** Meetily paywalls it. anarlog's free tier is manual labelling. Users cite diarisation as the top gap.
4. **Audio playback with a timeline in a bot-free tool.** Granola, Jamie, Tactiq and Supernormal discard audio. Teams has the best scrubber but is cloud and licensed. A local tool can keep audio privately and offer a Teams-grade timeline.
5. **Citations on every action item** are rare: only Meetily's table and Granola's per-line lookup.
6. **Consent that is on by default and works across jurisdictions.** Most bot-free tools put it on the user. Nobody ships a bilingual Arabic/English notice or a jurisdiction-aware first run.
7. **Windows parity for local tools.** anarlog is beta on Windows, Fathom bot-free is Mac-only, and MacWhisper and Superwhisper are Mac-only.
8. **One shared mic between dictation and meetings.** Nobody documents how dictation behaves while a meeting recording is running. Wispr's Notetaker is the nearest case and it does not explain it.
9. **Minutes for formal settings** (boards, councils, Gulf government and corporate). The format is attendees, agenda items, resolutions and actions, in Arabic. Only anarlog has a "Board Meeting" template, and it is English-only.

---

## 8. Implications for Kalima (decision-relevant)

1. **Shipping meetings is defensive, not optional.** Wispr bundles Notetaker free with dictation. anarlog sells dictation in its Pro tier. Fireflies gives dictation away. Kalima's "free alternative to Wispr" pitch loses ground without meetings.
2. **Capture stack:**
   - macOS: Core Audio process tap plus aggregate device, as anarlog does with `cidre`, falling back to ScreenCaptureKit as Meetily does.
   - Windows: WASAPI loopback.
   - Linux: PipeWire.
   - Add AEC (anarlog has a crate for it; MacWhisper turned it on by default).
   - Kalima's README says macOS 10.15+. Process taps need macOS 14.2 or later ([Apple](https://developer.apple.com/documentation/coreaudio/capturing-system-audio-with-core-audio-taps); version floor from Apple docs, not fetched this pass). Meeting mode will need a higher OS floor than dictation.
3. **Detection:** use mic-in-use by a non-ignored app for about 15 s, then a Notify prompt, with an Off/Notify/Auto setting. Put Kalima, Wispr, Superwhisper and the other dictation apps in the ignore list, and ask Fastrepl to add Kalima to anarlog's.
4. **Speakers on day one:** Me/Them from the two streams (free, exact). Local diarisation for "Them" as a fast follow. **No persistent voiceprints by default** (BIPA suits).
5. **Language:**
   - A language-pair setting, for example AR+EN, instead of per-segment auto-detect (Meetily #581).
   - Cohere Transcribe 2 (Arabic, automatic language ID, 7 Dec 2026, [HF blog](https://huggingface.co/blog/CohereLabs/cohere-transcribe-03-2026-release)) and Tiny Aya are the local building blocks Superwhisper uses.
   - Summary language options: Auto, Arabic, English, or Bilingual.
6. **Output:**
   - Adopt the anatomy in section 4: Overview, Decisions, Action items with citations, Open questions, Chapters with timestamps, Key points, My notes, Transcript, Ask.
   - Seed templates by porting anarlog's MIT `{title, description}` model and translating to Arabic. Add an Arabic formal minutes template (محضر اجتماع).
7. **Keep audio locally, with a retention setting.** That enables the timeline scrubber and click-to-seek, which cloud bot-free rivals cannot offer.
8. **Notice on by default:** a copyable bilingual disclosure line, an optional auto-paste into meeting chat, and a first-run jurisdiction note. No sentiment or engagement scoring.
9. **MCP:** extend Kalima's existing MCP server with read-only meeting tools, as Superwhisper and anarlog do. That is parity, not a differentiator.

---

## 9. Privacy and legal (not legal advice)

**United States**

- Federal law is one-party consent (18 U.S.C. §2511(2)(d)).
- **All-party states:** California, Florida, Illinois, Maryland, Massachusetts, Montana, New Hampshire, Pennsylvania, Washington.
- **Hybrid or disputed:** Connecticut, Delaware, Oregon (in-person), Michigan, Nevada, Hawaii ([recordinglaw.com](https://recordinglaw.com/united-states-recording-laws/), [Justia](https://justia.com/50-state-surveys/recording-phone-calls-and-conversations)).
- On multi-state calls, practitioners apply the strictest law.
- **Illinois BIPA** is the live risk for speaker identification and voiceprints (Fireflies and Fathom suits).

**Litigation lessons**

- **Otter:** ECPA, CIPA §631 and BIPA claims survived because the vendor allegedly retains and trains on recordings, which makes it a possible third-party eavesdropper ([order](https://storage.courtlistener.com/recap/gov.uscourts.cand.454675/gov.uscourts.cand.454675.68.0.pdf)).
- **Granola:** the complaint pleads off-by-default notice and opt-out training as evidence ([btlaw](https://btlaw.com/en/insights/alerts/2026/what-the-granola-class-action-means-for-companies-building-and-deploying-conversation-capture-tools)).
- **For Kalima:** a tool where the vendor never receives audio is structurally weaker as an "eavesdropper" target. That does not remove the user's own all-party-consent exposure (analysis, not advice).

**United Kingdom**

- Interception now sits in the Investigatory Powers Act 2016 s.3.
- Recording your own call for personal use is generally lawful. Business use brings UK GDPR duties: a lawful basis, Art 13 notice, and possibly a DPIA ([CMS](https://cms.law/en/gbr/legal-updates/can-you-record-telephone-calls), [Eversheds](https://www.eversheds-sutherland.com/en/united-kingdom/insights/uk-ai-transcription-harness-benefits-manage-risks)).

**European Union**

- **GDPR:** household exemption (Art 2(2)(c)), lawful basis (Art 6), notice (Arts 13 to 14), DPIA (Art 35).
- **Germany:** §201 StGB criminalises unauthorised recording of non-public speech ([gesetze-im-internet](https://www.gesetze-im-internet.de/stgb/__201.html)).
- **EU AI Act:** Art 5(1)(f) has banned emotion recognition in workplaces and education since 2 Feb 2025 ([FPF](https://fpf.org/blog/red-lines-under-eu-ai-act-unpacking-the-prohibition-of-emotion-recognition-in-the-workplace-and-education-institutions/)). Art 50(3) has required disclosure since 2 Aug 2026 ([text](https://artificialintelligenceact.eu/article/50/)). Avoid voice "sentiment" and "engagement" features of the Read.ai kind.

**Gulf and Egypt**

- **UAE:** Federal Decree-Law 34/2021 (cybercrime) Art 44 criminalises recording conversations without consent. Imprisonment plus a fine of AED 150,000 to 500,000 ([Legal500](https://www.legal500.com/firms/18180-awatif-mohammad-shoqi-advocates-legal-consultancy/c-united-arab-emirates/news-and-developments/framework-of-cybercrime-and-online-defamation-laws-in-the-united-arab-emirates)). The PDPL is Decree-Law 45/2021. Treat the UAE as consent-of-all in practice.
- **Saudi Arabia:** Anti-Cyber Crime Law Art 3 provides up to 1 year and/or a fine of up to SAR 500,000 ([MCIT text](https://www.mcit.gov.sa/sites/default/files/anti_cyber_crime_law_en_0.pdf)). PDPL enforcement started Sept 2024 with consent as the default basis ([Clyde & Co](https://www.clydeco.com/en/insights/2026/03/enforcement-of-the-saudi-pdp-law)). Cross-border transfer rules favour local processing. Apple disables iPhone call recording in Saudi Arabia ([Apple](https://support.apple.com/guide/iphone/record-and-transcribe-a-call-iph57c6590e9/ios)).
- **Egypt:** Penal Code Art 309 bis provides up to 1 year for recording private conversations without consent ([Andersen](https://eg.andersen.com/recording-in-person-or-phone-conversations/)). PDPL Law 151/2020.

**How products give notice**

| Product                                | Default notice      | Mechanism                                                           |
| -------------------------------------- | ------------------- | ------------------------------------------------------------------- |
| Apple call recording                   | On, unavoidable     | Audible announcement to both parties                                |
| Google Meet                            | On                  | "Capturing" badge for all participants; admin can require consent   |
| Zoom native                            | On                  | AI spark icon, notice, "Ask host to stop"                           |
| Zoom My Notes (third-party calls)      | None                | User tooltip only                                                   |
| Fireflies desktop                      | On                  | Camera watermark, spoken notice, chat message                       |
| Fathom                                 | Admin or opt-in     | Pre-meeting email with opt-out; chat message                        |
| Granola                                | Off (per complaint) | Chat message, watermark, Heads Up link, "Stop Granola for everyone" |
| Notion                                 | Reminder each time  | Copy text, play voice message, or ask aloud; admin-enforced message |
| Jamie                                  | Optional            | Pre-meeting email, chat line                                        |
| Krisp                                  | Optional            | Audio prompt plus chat message                                      |
| Plaud                                  | Advice only         | Sample consent script                                               |
| Aqua, Wispr, Voicenotes, tl;dv desktop | None                | User's responsibility                                               |

Sources: section 2 profiles.

---

## 10. Demo videos worth frame-studying

I could not watch the videos, so **no timestamps below are verified**. Each entry gives the moments to look for. Use the separate frame study (06) to log real timestamps.

| Product                          | URL                                                                                                                                                                                                                                                                         | Status                                                         | Moments to study                                                                                           |
| -------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| Hyprnote (anarlog's predecessor) | <https://www.youtube.com/watch?v=-apfueHQHBk>                                                                                                                                                                                                                               | Official (title matches tagline)                               | Notepad during the call; the end-of-meeting "enhance" transition; template picker                          |
| anarlog 2.0                      | `assets/readme/anarlog-2.0-demo.gif` in github.com/fastrepl/anarlog                                                                                                                                                                                                         | Official                                                       | GPUI motion; tray states; summary layout                                                                   |
| Granola                          | No official YouTube found. The homepage hosts video, and new accounts get a demo meeting with a founder video ([Unite.ai](https://www.unite.ai/granola-review/)). Third-party: <https://www.youtube.com/watch?v=XLNx9QoHREA>, <https://www.youtube.com/watch?v=khjvfe_j090> | Third-party                                                    | Black-to-grey enhance animation; magnifying-glass quote popover; `/` template menu; ⌘J chat with citations |
| Otter                            | <https://www.youtube.com/watch?v=va9kUilGiiQ> ("Otter Meeting Agent")                                                                                                                                                                                                       | Channel not confirmed                                          | Live transcript; "Hey Otter" voice agent; outline with timestamps                                          |
| Fathom                           | Channel playlists <https://www.youtube.com/channel/UC0QztgHW_Mb-JtyZwIv9zGw/playlists>; <https://www.youtube.com/watch?v=PWdlX0XBPRM>; <https://www.youtube.com/watch?v=wpzPFxiIJUI>                                                                                        | Channel appears official; the individual videos are unverified | Highlight-during-call button; summary sections; clip creation                                              |
| Fireflies desktop                | <https://www.youtube.com/watch?v=nbVEsPvyO9M>, <https://www.youtube.com/watch?v=7HkGX04TfiI>                                                                                                                                                                                | Unverified                                                     | Auto-detect prompt; consent watermark                                                                      |
| Notion Notetaker                 | <https://www.youtube.com/watch?v=exuatB2LK7g>                                                                                                                                                                                                                               | Official (linked from Notion help)                             | Mic-in-use prompt; consent reminder; summary with citations                                                |
| Zoom My Notes                    | <https://www.youtube.com/watch?v=DqzsDfxFMl0>                                                                                                                                                                                                                               | Official (linked from Zoom news)                               | Live transcript beside notes; "start a new note" prompt                                                    |
