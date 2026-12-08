# README, repo setup and product website study for Kalima

Research date: 7 Dec 2026.
Method: GitHub API (`gh api`, read-only) for READMEs, repo metadata and file lists. Homebrew's public API for cask install counts. WebFetch, raw HTML and browser screenshots for the websites. Nothing was starred, forked, posted or signed into.

**How claims are marked**

- **OBSERVED**: I saw it in the README, the repo, the page or a screenshot. In the per-repo and per-site blocks, every line is OBSERVED unless it says INFERRED.
- **INFERRED**: my reading of the evidence. Patterns and recommendations are marked one by one.

**Not verified**

- Raycast's hero did not fully render in the browser pane (it stayed dim). Its motion is described from text only.
- Spokenly's WebFetch returned its `llms.txt`. I read the real page from its HTML and a screenshot instead.
- I did not look at mobile layouts.

---

# Part 1: GitHub READMEs and repo setup

## 1.1 The repos at a glance

Stars and licence come from the GitHub API on 7 Dec 2026. Brew installs are Homebrew's own 365-day count for the cask (formulae.brew.sh). All OBSERVED.

| App                    | Repo                                        | Stars  | Licence                | Brew installs (365 days) | Discussions |
| ---------------------- | ------------------------------------------- | ------ | ---------------------- | ------------------------ | ----------- |
| Stats                  | https://github.com/exelban/stats            | 43,892 | MIT                    | 168,161                  | off         |
| Handy                  | https://github.com/cjpais/Handy             | 41,669 | MIT                    | 22,638                   | on          |
| Rectangle              | https://github.com/rxhanson/Rectangle       | 30,455 | MIT (+ Spectacle line) | 127,627                  | on          |
| Ice                    | https://github.com/jordanbaird/Ice          | 30,178 | GPL-3.0                | 56,915                   | on          |
| Buzz                   | https://github.com/chidiwilliams/buzz       | 23,349 | MIT                    | 2,743                    | on          |
| Maccy                  | https://github.com/p0deje/Maccy             | 22,612 | MIT                    | 109,127                  | on          |
| AltTab                 | https://github.com/lwouis/alt-tab-macos     | 16,628 | GPL-3.0                | 64,351                   | off         |
| Loop                   | https://github.com/MrKai77/Loop             | 12,094 | GPL-3.0                | 7,310                    | on          |
| VoiceInk               | https://github.com/Beingpax/VoiceInk        | 7,296  | GPL-3.0                | 9,029                    | on          |
| Whispering (Epicenter) | https://github.com/EpicenterHQ/epicenter    | 4,855  | AGPL-3.0               | 1,420                    | on          |
| OpenSuperWhisper       | https://github.com/Starmel/OpenSuperWhisper | 3,190  | MIT                    | 8,699                    | off         |

For comparison, closed dictation apps' casks: Wispr Flow 15,892, Superwhisper 9,200, Spokenly 3,146 (OBSERVED, formulae.brew.sh/api/cask/<name>.json).

## 1.2 Repo by repo

### Handy (our upstream)

URL: https://github.com/cjpais/Handy

- **Order:** title → one Discord badge → bold one-liner → paragraph → Why Handy? → How It Works → Quick Start (install, dev setup) → Sponsors → Integrations → Debug mode, CLI, hooks → Known Issues → Verify Release Signatures → Troubleshooting → How to Contribute → Related Projects → License → Acknowledgments.
- **Hero:** text only. No logo, no screenshot, no GIF. One Discord badge.
- **Install:** download from Releases or the website. Homebrew cask (`brew install --cask handy`), winget, `.deb`. It says the cask and winget packages are "not maintained by the Handy developers".
- **Features:** four values (Free, Open Source, Private, Simple) and four numbered steps. No pictures.
- **Licence:** "MIT License - see LICENSE". Then a brand clause: the Handy name, logo, icon and brand assets "are not open-source". Unofficial forks "must use their own branding and must not imply endorsement or affiliation".
- **Credits:** Acknowledgments list: Whisper, ggml, Silero, Tauri, contributors.
- **Contributor files:** CONTRIBUTING.md, CONTRIBUTING_TRANSLATIONS.md, BUILD.md, AGENTS.md, CLAUDE.md, FUNDING.yml, bug_report.md, issue `config.yml`, PULL_REQUEST_TEMPLATE.md. No CODE_OF_CONDUCT, no SECURITY.
- **Issue routing:** blank issues are off. Feature ideas go to Discussions through `config.yml` links.
- **PR template:** one change per PR, a feature freeze, and a required "Human Written Description". It says automated PRs will be closed.
- **Adoption drivers:** "Why Handy?" values, a privacy line in the intro, Homebrew and winget, and signature checks.
- INFERRED: at 532 lines, mostly troubleshooting, the README buries the install step and shows nothing of the app.

### VoiceInk

URL: https://github.com/Beingpax/VoiceInk

- **Order:** centred icon → name → tagline → 5 badges → Website · YouTube links → big "Download Now" badge → paragraph → screenshot → founder story and licence pitch → Features → Get Started (Download, Homebrew, Build from Source) → Requirements → Documentation → Contributing → License → Support → Acknowledgments → "Made with ❤️ by Pax".
- **Hero:** 180 px app icon. Badges: License, Platform, Release, Downloads, Stars. One app screenshot.
- **Install:** paid signed build from the website (free trial). `brew install --cask voiceink`. Build from source via BUILDING.md.
- **Features:** 8 bullets, each starting with an emoji.
- **Licence:** GPL v3, one line.
- **Credits:** two lists, "Core Technology" and "Essential Dependencies", one line each. It credits transcribe.cpp from the handy-computer org.
- **Contributor files:** CODE_OF_CONDUCT, CONTRIBUTING, BUILDING.md, bug and feature templates (Markdown), PR template.
- **Contribution stance:** "not accepting pull requests at this time".
- **Adoption drivers:** the repo description says "The best open-source alternative to Superwhisper & Wispr Flow", plus a "100% offline" privacy bullet.

### Ice

URL: https://github.com/jordanbaird/Ice

- **Order:** centred icon and name → one paragraph → wide banner screenshot → 6 badges → "in active development" note → Buy Me a Coffee button → Install → Features/Roadmap → Why macOS 14+ → Gallery → License.
- **Hero:** 200 px icon, then a banner of the real app. Flat-square badges: Download, Platform, Requirements, Sponsor, Website, License.
- **Install:** two ways. Download the zip and drag it to Applications, or `brew install --cask jordanbaird-ice`.
- **Features:** a checkbox roadmap (`[x]` done, `[ ]` planned). Then a Gallery: 5 captioned screenshots, one per feature.
- **Licence:** "GPL-3.0", one line.
- **Contributor files:** CODE_OF_CONDUCT, FREQUENT_ISSUES.md, FUNDING.yml, YAML issue forms (bug, feature, config). No CONTRIBUTING, no PR template.
- **Adoption drivers:** real screenshots, Homebrew, and the roadmap shows momentum. INFERRED: the roadmap also tells contributors where to help.

### Maccy

URL: https://github.com/p0deje/Maccy

- **Order:** warning about fake websites → 128 px logo → name linked to maccy.app → language switch (English | 简体中文) → 2 badges → 2-line description → macOS requirement → Linux alternative → table of contents → Features → Install → Usage → Advanced → FAQ → Translations → Motivation → License.
- **Hero:** logo only. Badges: Downloads and Build. No screenshot in the README.
- **Install:** one sentence. Releases page or `brew install maccy`.
- **Features:** 5 bullets of 2–4 words each: "Lightweight and fast", "Keyboard-first", "Secure and private", "Native UI", "Open source and free". Usage is 12 numbered steps with `<kbd>` keys.
- **Licence:** "[MIT]", one word.
- **Translations:** hosted on Weblate, with a live status widget. README.zh-CN.md.
- **Contributor files:** FUNDING.yml, YAML issue forms. GitHub's community profile reports a contributing guide (I did not find where).
- **Adoption drivers:** "Motivation" is a short, honest "why another one" note. The fake-site warning protects trust.

### Rectangle

URL: https://github.com/rxhanson/Rectangle

- **Order:** title → language switch → "based on Spectacle" line → one large screenshot → System Requirements → Installation → How to use it (snap-area table) → more usage → Execute by URL → Hidden preferences link → Differences with Spectacle → Known Issues → Troubleshooting → Debug logging → Import/export → Preferences storage → Uninstallation → Contributing → Credits.
- **Hero:** no logo, no badges. One screenshot of the real settings window.
- **Install:** DMG from the website or Releases, or `brew install --cask rectangle`.
- **Features:** a table (drag here → result). No feature list.
- **Licence and credit:** the LICENSE keeps both lines. "Copyright (c) 2019-2026 Ryan Hanson" and "Based on the Spectacle app, Copyright (c) 2017 Eric Czarny". The README opens with "based on Spectacle" and has a "Differences with Spectacle" section.
- **Credits:** MASShortcut fork, Sparkle, and the icon designers by name.
- **Contributor files:** CODE_OF_CONDUCT, CONTRIBUTING, **SECURITY.md**, funding.yml, Markdown issue templates, README.zh-Hans.md, TerminalCommands.md.
- **Adoption drivers:** a successor story ("worthy successor to Spectacle" on the site). Contributors of significant merged code can ask for a free Pro licence.
- INFERRED: the GitHub API reports the licence as NOASSERTION because of the extra "Based on" line. GitHub's detector expects the plain template.

### Loop

URL: https://github.com/MrKai77/Loop

- **Order:** centred logo → name → tagline → "Explore Loop »" → "Download for macOS" link → compatibility line → paragraph → note → demo GIF → 5 badges → Features (a video for each) → Usage (install, triggering, shortcuts) → FAQ: a comparison table of 16 apps → How to Contribute → License.
- **Hero:** 225 px logo, then a demo GIF of the real app. For-the-badge badges: Discord, License, Stars, Forks, Issues.
- **Install:** `brew install loop`, or a direct zip download.
- **Features:** one heading and one short video per feature.
- **Contributor files:** CODE_OF_CONDUCT, CONTRIBUTING, **AI_POLICY.md**, FUNDING.yml, YAML issue forms (including "suggest an icon"), PR template, Crowdin config for translations.
- **AI policy:** AI use must be disclosed and tested by a human. AI-generated media is not allowed. Maintainers are exempt.
- **Adoption drivers:** the comparison table against Rectangle, Magnet, Moom and others, with a note that the data "may be outdated".

### Stats

URL: https://github.com/exelban/stats

- **Order:** title → icon → two screenshots → one-line tagline → Installation (DMG, Homebrew, headless, uninstall, legacy) → Requirements → Features → FAQs → "Open source, but not open contribution" → Supported languages → License.
- **Hero:** icon and two real screenshots (menu bar items, popups). No badges.
- **Install:** download `Stats.dmg` and move it to Applications, or `brew install stats`.
- **Features:** a plain list of 10 nouns ("CPU utilization", "Battery level" and so on).
- **Licence:** "MIT License", one link.
- **Contribution stance:** unsolicited PRs are generally not accepted. Open an issue first. Translations are always welcome.
- **Contributor files:** FUNDING.yml, YAML issue forms. No CONTRIBUTING, no COC.
- **Adoption drivers:** the most Homebrew installs in this set (168k a year), with the plainest README. INFERRED: what earns adoption is the app and Homebrew, not README decoration.

### AltTab

URL: https://github.com/lwouis/alt-tab-macos

- **Order:** the README is just two images. A designed SVG banner links to alt-tab.app, and a JetBrains sponsor banner sits below it.
- **Hero:** the banner's alt text is the pitch: "Find the right window. Keep your flow… Download free for Mac."
- **Install, features, docs:** all on the website.
- **Contributor files:** LICENCE.md, changelog.md, AGENTS.md, CLAUDE.md, FUNDING.yml, three Markdown issue templates (bug, feature suggestion, other), PR template.
- INFERRED: this works once a strong website exists. Before that it would hide everything.

### Whispering (EpicenterHQ/epicenter)

URL: https://github.com/EpicenterHQ/epicenter · app README: https://github.com/EpicenterHQ/epicenter/tree/main/apps/whispering

- **Order (root):** centred logo → name → bold tagline → paragraph → pointer to Whispering → one licence line with a "What that means" link → 3 badges → row of anchor links → Try the CLI → How it works → Status → Repo map → Architecture → Development → Design notes → Contributing → License → contact footer.
- **Hero:** logo, no screenshot. Flat-square badges: Stars, License, Discord.
- **App README:** aimed at developers. It opens with the dev command, then "What it stores", which lists every file the app writes (settings, log, dictionary, recordings).
- **Licence:** AGPL explained in plain English: use it freely, but if you share or host a changed version, share your source.
- **Contributor files:** CODE_OF_CONDUCT, CONTRIBUTING, **SECURITY.md**, FUNDING.yml, YAML issue forms, PR template, AGENTS.md, CLAUDE.md.
- INFERRED: "What it stores" is the most convincing privacy statement in this set because you can check it.

### OpenSuperWhisper

URL: https://github.com/Starmel/OpenSuperWhisper

- **Order:** title → paragraph → two screenshots side by side → Features → Installation → Requirements → Support → Building locally → Contributing → License → Whisper models.
- **Hero:** two real screenshots (main window, recording indicator). No badges, no logo.
- **Install:** `brew install opensuperwhisper`, or Releases.
- **Features:** 9 bullets, each starting with an emoji.
- **Contributing:** a TODO checklist, each item linked to an issue.
- **Contributor files:** none of the community files. Only Dependabot and workflows.

### Buzz

URL: https://github.com/chidiwilliams/buzz

- **Order:** language links (简体中文, **العربية**) → title → Documentation link → tagline → 5 badges → banner → Features → Installation (macOS, Windows, Linux, PyPI) → Support → Screenshots.
- **Hero:** banner image. Badges: MIT, CI, codecov, Release, Downloads.
- **Install:** DMG from SourceForge. Flatpak, Snap, AppImage, PyPI. The README does not mention Homebrew, but a `buzz` cask exists.
- **Translations:** README.ar_SA.md (Arabic) and README.ja_JP.md.
- **Contributor files:** CODE_OF_CONDUCT, CONTRIBUTING, YAML issue forms, a docs site.

## 1.3 What most of the best ones share

INFERRED from the 11 repos above unless noted.

1. **The first screen says what it is in one plain line.** Maccy ("lightweight clipboard manager"), Stats ("system monitor in your menu bar"), Rectangle.
2. **They show the real app early.** Stats, Rectangle, Ice, VoiceInk, OpenSuperWhisper and Loop show it before or right after install. Handy and Maccy show nothing (OBSERVED).
3. **Install takes one or two steps, near the top.** Homebrew plus a direct download. 10 of 11 mention Homebrew in the README (OBSERVED).
4. **Features stay short.** Either a plain list of a few words each (Maccy, Stats) or one picture or clip per feature (Ice, Loop).
5. **Long material moves out of the README.** Examples: TerminalCommands.md (Rectangle), FREQUENT_ISSUES.md (Ice), BUILD.md and BUILDING.md (Handy, VoiceInk). Handy keeps troubleshooting inline, which is why it runs to 532 lines (OBSERVED).
6. **Licence is one line at the bottom.** Credits are a short list of named projects and people.
7. **Contribution rules are explicit, and often strict.** Stats ("not open contribution"), VoiceInk (no PRs), Handy (feature freeze, human-written PR description), Loop (AI policy). All OBSERVED.
8. **YAML issue forms, plus a `config.yml` that sends ideas to Discussions** (Handy, Ice, Maccy, Stats, Loop, Buzz, Epicenter: OBSERVED).
9. **Translations go through a platform** (Weblate for Maccy, Crowdin for Loop) or translated READMEs (Rectangle, Maccy, Buzz incl. Arabic). All OBSERVED.
10. **The biggest installs come with the plainest READMEs.** Stats, Rectangle and Maccy have 0–2 badges (OBSERVED). Badges do not drive adoption.
11. **A credible "why this one" helps.** Rectangle's "successor to Spectacle", Maccy's "Motivation", Handy's "Why Handy?", Loop's comparison table.

## 1.4 What to avoid

INFERRED, with the example that shows each problem (OBSERVED).

- **Badge walls.** Loop has 5 for-the-badge badges and VoiceInk has 5 plus a badge used as a button. They add noise and say nothing about the app. Use none, or at most two plain ones (latest release, licence).
- **An emoji on every bullet.** VoiceInk and OpenSuperWhisper do this. It reads as generated text, and the owner's design law rejects it.
- **Emoji headings in contributor docs** (Handy's CONTRIBUTING: "⚠️ Feature Freeze", "📖 Philosophy").
- **Superlatives you cannot check:** "99% accuracy", "the best", "almost instantly". Say what it does instead.
- **Troubleshooting in the README.** Handy's Linux and Windows workarounds fill hundreds of lines. Link to docs instead.
- **Donation buttons in the hero** (Ice's Buy Me a Coffee image). Use FUNDING.yml; GitHub shows a Sponsor button.
- **Big tables of competitors.** Loop's table compares 16 apps and admits it "may be outdated". It goes stale fast and invites arguments. One honest sentence on how Kalima differs is enough.
- **A README that is only an image** (AltTab), until the website exists.
- **Typical AI-looking markers:** "seamless", "powerful", "effortlessly", "elevate", "game-changer"; an "✨ Features" heading; three-word bold labels with colons on every line; a closing "Made with ❤️".

## 1.5 Recommended README outline for Kalima

One line per section, top to bottom. INFERRED (recommendation).

| #   | Section           | What goes in it                                                                                                                                                                          |
| --- | ----------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | Title             | 128 px icon, "Kalima", and one line: "Hold a key, talk, and the text lands where your cursor is." Under it, small: "كلمة, Arabic for 'word'."                                            |
| 2   | Demo              | One 6–10 second muted clip or GIF of the real app: dictate into Notes or Slack, half Arabic and half English, with clean text landing. No badges, or at most "latest release" and "MIT". |
| 3   | Install           | `brew install --cask kalima` (once eligible) or "Download the DMG", then one line of requirements (macOS version, Apple silicon or Intel).                                               |
| 4   | How it works      | Three numbered steps: hold the key, speak, release and the text appears. Mention the first-run permissions (microphone, accessibility).                                                  |
| 5   | What it does      | 5–6 plain bullets with no emoji: local speech-to-text, AI clean-up, a writing style per app, personal dictionary, mixed Arabic and English, history.                                     |
| 6   | Privacy           | What stays on your Mac, what leaves only if you turn on a cloud model or AI clean-up with your own key, and a list of the files Kalima writes (like Whispering's "What it stores").      |
| 7   | Models            | One sentence and a link to `docs/models.md` (which models, sizes, languages).                                                                                                            |
| 8   | Build from source | Three commands, then a link to BUILD.md.                                                                                                                                                 |
| 9   | Contributing      | Link to CONTRIBUTING.md. Bugs go to issues, ideas to Discussions. Translations welcome. One line on the AI policy.                                                                       |
| 10  | Credits           | The Handy attribution line (section 1.6), then a short list: whisper.cpp / transcribe-rs, Parakeet, Silero VAD, Tauri.                                                                   |
| 11  | License           | "MIT. See LICENSE."                                                                                                                                                                      |

Keep the README under about 150 lines. Everything else goes in `docs/`. INFERRED.

## 1.6 Attribution for an MIT fork: exact approach

**What MIT requires (OBSERVED, Handy's LICENSE):** "The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software."

**Precedent (OBSERVED, Rectangle's LICENSE):** it keeps the original author's line under its own: "Copyright (c) 2019-2026 Ryan Hanson" / "Based on the Spectacle app, Copyright (c) 2017 Eric Czarny".

**Kalima LICENSE (INFERRED, recommended).** Keep CJ's line word for word and add ours above it.

```
MIT License

Copyright (c) 2026 Yousof Selim and Kalima contributors
Based on Handy (https://github.com/cjpais/Handy), Copyright (c) 2025 CJ Pais

Permission is hereby granted, free of charge, ... (rest of the MIT text unchanged)
```

**README credit line (INFERRED, recommended), in the Credits section:**

> Kalima began as a fork of [Handy](https://github.com/cjpais/Handy) by CJ Pais, released under the MIT licence. Thank you to CJ and the Handy contributors. Kalima is an independent project and is not affiliated with or endorsed by Handy.

The last sentence answers Handy's brand clause. OBSERVED: forks "must use their own branding and must not imply endorsement or affiliation".

**Brand clean-up this implies.** OBSERVED in our repo, not changed:

- `src-tauri/tauri.conf.json`: `productName` is "Handy" and `identifier` is `com.pais.handy`.
- `src-tauri/tauri.conf.json`: the **updater endpoint is `https://github.com/cjpais/Handy/releases/latest/download/latest.json` with Handy's public key.** INFERRED: if this ships unchanged, Kalima would offer Handy's updates. Use our own endpoint and signing key before the first release.
- `.github/FUNDING.yml` points to cjpais (GitHub, handy.computer/donate, PayPal, Buy Me a Coffee, Ko-fi).
- `sponsor-images/` holds Handy's sponsors. Remove it.
- Handy links also appear in: `.github/ISSUE_TEMPLATE/config.yml` (its discussions), `PULL_REQUEST_TEMPLATE.md`, `CONTRIBUTING.md`, `BUILD.md`, `AGENTS.md`, `package.json`, two workflow files and two release-notes files.
- Remove or replace the Handy logo, icon and mascot.

**Fork or standalone repo?**

- OBSERVED (GitHub Docs, https://docs.github.com/en/search-github/searching-on-github/searching-in-forks): "By default, forks are not shown in search results."
- INFERRED: publish Kalima as its own repo, not a GitHub fork, so people can find it. Keep `upstream` as a git remote to pull Handy fixes. The LICENSE and README lines carry the credit that the "forked from" label would have shown. Also, on a GitHub fork, PRs default to the parent repo, which is easy to get wrong.

**Homebrew eligibility (OBSERVED, https://docs.brew.sh/Package-Acceptance-Policy):**

- The usual bar is "at least 30 forks, 30 watchers or 75 stars".
- If the repo owner submits the cask, the bar is "90 forks, 90 watchers or 225 stars".
- Casks "must not require ... Gatekeeper to be disabled or bypassed" (https://docs.brew.sh/Acceptable-Casks).
- INFERRED: sign and notarise the DMG first. Let a user submit the cask after 75 stars, or submit it ourselves after 225.

## 1.7 Repo files to add or replace

INFERRED (recommendation). "Seen in" shows which studied repos have the file (OBSERVED).

| File                                          | What it holds                                                                             | Seen in                                                   |
| --------------------------------------------- | ----------------------------------------------------------------------------------------- | --------------------------------------------------------- |
| `LICENSE`                                     | MIT with both copyright lines (section 1.6)                                               | all                                                       |
| `README.md`                                   | the outline in section 1.5                                                                | all                                                       |
| `README.ar.md` (later)                        | Arabic README, right-to-left                                                              | Buzz (README.ar_SA.md)                                    |
| `CONTRIBUTING.md`                             | setup, the one-change-per-PR rule, "ideas go to Discussions first", how translations work | Handy, Loop, Rectangle, VoiceInk, Buzz, Epicenter         |
| `AI_POLICY.md` (or a section in CONTRIBUTING) | disclose AI use, a human tests the change, no AI-generated media                          | Loop; Handy's PR template                                 |
| `CODE_OF_CONDUCT.md`                          | Contributor Covenant 2.1, with our contact email                                          | Ice, Loop, Rectangle, VoiceInk, Buzz, Epicenter           |
| `SECURITY.md`                                 | report privately through GitHub's private vulnerability reporting; supported versions     | Rectangle, Epicenter                                      |
| `.github/ISSUE_TEMPLATE/bug_report.yml`       | form: macOS version, Kalima version, model, steps, logs                                   | Ice, Maccy, Stats, Loop, Buzz, Epicenter                  |
| `.github/ISSUE_TEMPLATE/config.yml`           | blank issues off; send ideas and questions to Discussions                                 | Handy, Ice, Maccy, Stats, Loop, Buzz                      |
| `.github/PULL_REQUEST_TEMPLATE.md`            | what and why in your own words, linked issue, how tested, screenshots for UI              | Handy, Loop, AltTab, VoiceInk, Epicenter                  |
| `.github/FUNDING.yml`                         | our own accounts, or delete it                                                            | most                                                      |
| `BUILD.md`                                    | rebranded from Handy's                                                                    | Handy, VoiceInk (BUILDING.md)                             |
| `CHANGELOG.md` or GitHub Releases notes       | what changed per version                                                                  | AltTab (changelog.md)                                     |
| `docs/privacy.md`                             | what is stored, where, and what goes over the network and when                            | Whispering README ("What it stores")                      |
| `docs/troubleshooting.md`                     | permissions, Bluetooth mics, the fn key; moved out of the README                          | Ice (FREQUENT_ISSUES.md), Rectangle (TerminalCommands.md) |

Repo settings (INFERRED):

- Turn on Discussions and private vulnerability reporting.
- Write a one-line description, set the homepage and add topics (`dictation`, `speech-to-text`, `macos`, `tauri`, `arabic`, `whisper`, `local-first`).
- Upload a social preview image showing the real app.

---

# Part 2: Product websites

## 2.1 Site by site

### Wispr Flow: https://wisprflow.ai

- **Sections:**
  1. announcement bar
  2. hero "Don't type, just speak."
  3. raw-vs-clean demo
  4. "Used by professionals at" logo row
  5. "4x faster than typing" (45 vs 220 wpm)
  6. "How it works"
  7. three feature cards
  8. tone selector ("Built around how you work…")
  9. four more feature cards
  10. "Your voice stays yours." (privacy)
  11. Canto-2 accuracy stats
  12. testimonials and case studies
  13. FAQ (12 questions)
  14. closing CTA
  15. footer
- **Hero:** a large serif headline on cream. A ribbon of spoken text flows across the page through the Flow pill. It is an element of the real product, not a full screenshot. GSAP is loaded (seen in the HTML).
- **CTA and pricing:** "Get started on macOS" (platform-aware) and "Download for free" repeated. The FAQ says free for "2,000 words per week"; "Flow Pro" is unlimited.
- **Privacy:** "Your data is never sold". "SOC 2 Type II, HIPAA and ISO 27001 certified". No local-processing claim.
- **Nav:** Dictation / Notetaker toggle, Business, Pricing, Lab, CTA button.
- **Footer:** 5 dense columns (products, get started, professions, resources, company) and a legal row.
- Our earlier frame-by-frame notes: `docs/study/frame-notes-wispr-site.md`.

### Spokenly: https://spokenly.app

- **Sections:**
  1. hero
  2. "The reviews speak for themselves" (3 App Store quotes)
  3. "See Spokenly in action" (YouTube embed of a real recording)
  4. "What makes Spokenly different?" (6 short claims)
  5. "Choose your plan"
  6. FAQ (8 questions)
  7. footer
- **Hero:** dark. Three chips on top ("100,000+ active users", "4.8 App Store rating", "Privacy-first design"). App icon. Two-line headline "Think out loud / Work 4x faster", the second line blue. "Download for macOS" with a platform dropdown. A "Perfect for" row of app logos (Claude, Codex, ChatGPT, Terminal, VS Code). No product UI in the hero.
- **Pricing:** Free $0 "forever" ("No account needed"), Local+ $39 lifetime, Pro $12 a month.
- **Privacy:** "Local-only mode blocks every network request. With on-device models your voice never leaves your Mac."
- **Mixed language:** "mix two mid-sentence." Close to our Arabic and English pitch.
- **Nav:** Download (button), Pricing, Docs, Discord, Contact.
- **Footer:** long SEO link list (platforms, "Claude Code", "ChatGPT", and more).

### Superwhisper: https://superwhisper.com

- **Sections:**
  1. hero
  2. scroll into a "Ready to see how it works? / Play Demo" screen
  3. try-it prompt ("press ⌥ + space")
  4. logo row of 20 companies
  5. "Used by those who move fast"
  6. "Adaptability" (one message in 4 styles)
  7. "What's inside" feature cards
  8. app UI mock
  9. "Custom Mode"
  10. "Works anywhere you can type" (about 35 app icons)
  11. agentic coding
  12. mobile QR
  13. tweets
  14. pricing
  15. 7 tutorial videos
  16. FAQ
  17. newsletter and footer
- **Hero:** a dark photo of a person's profile facing a laptop, with "Just speak. Write faster." and two buttons (Mac, Windows). As you scroll, the photo zooms into a rounded "screen" card and the nav appears (seen in screenshots). The real product only appears further down.
- **Pricing:** Free / Pro / Enterprise, with a Monthly, Yearly or Lifetime toggle.
- **Privacy:** "Works offline", "No Wi-Fi, no problem". SOC 2 for Enterprise.
- **Nav:** Home, Meetings, Blog, Docs, Pricing, Download.
- **Footer:** 6 columns, including "Free tools" SEO pages.

### Handy: https://handy.computer

- **Sections:**
  1. hero
  2. demo video with a full written transcript
  3. four values (Free, Open Source, Private, Simple)
  4. Sponsors
  5. "Want to sponsor Handy?"
  6. footer
- **Hero:** a cartoon hand mascot, "speak into any text field", "the free and open source app for speech to text", and a pink "download handy for mac / apple silicon · v0.10.2" button with a platform dropdown.
- **Product:** right below the hero, a real screen recording with a face cam. The `<video>` has controls, `aria-describedby` points to the transcript, and nothing autoplays.
- **Framing:** "free and open source". Donate links (Stripe, GitHub Sponsors). No prices.
- **Privacy:** "Your voice stays on your computer. Get transcriptions without sending audio to the cloud."
- **Nav:** download, about, docs, donate (button), plus Discord and GitHub icons.
- **Footer:** one row: privacy, github, contact, made with.

### VoiceInk: https://tryvoiceink.com

- **Sections:**
  1. hero
  2. "Works Across All Apps"
  3. dictionary ("Teach VoiceInk the words you use.")
  4. five before/after writing examples
  5. "our little wall of love"
  6. pricing ("Buy once. Own forever.")
  7. FAQs
  8. "Open Source & Privacy-First"
  9. footer
- **Hero:** cream background, a serif headline over two lines ("Write at the speed of thought", the second line brown italic), three chips ("100% Private", "Open Source", "Lightning Fast"), a "Buy Now" button, avatar row, "Loved by 13,469+". Polaroid-style testimonial photos sit under the hero.
- **Motion:** product clips are muted, looping `<video>` elements (seen in the HTML).
- **Pricing:** $25 / $39 / $49, one-time. 7-day trial.
- **Privacy:** "audio is transcribed on your Mac and never leaves it". "If you choose a cloud speech model, audio goes to that provider."
- **Nav:** Features, Testimonials, Pricing, Affiliate, GitHub star link.
- **Footer:** 5 columns (Product, Resources, Support, Download, Legal).

### Raycast: https://www.raycast.com

- **Sections:**
  1. hero "Your shortcut to everything."
  2. "It's not about saving time." (four qualities around a keyboard graphic)
  3. extensions grid
  4. AI
  5. about 25 testimonials
  6. "Don't repeat yourself." (snippets, quicklinks, hotkeys, notes)
  7. community and YouTube grid
  8. developer API
  9. "Take the short way." closing download
  10. footer
- **Hero:** dark. The headline fades in over a dark scene that stayed dim in our browser. INFERRED: a 3D or WebGL scene. The hero has a keyboard illustration (per page text), not the product. The product UI appears in later sections.
- **CTA:** "Download for Mac", plus "Install via Homebrew" right next to it. "Download and use Raycast for free."
- **Privacy:** none on the homepage beyond "99.8% crash-free rate" and footer links (Trust Center, Privacy Policy).
- **Nav:** Store, Pro, AI, iOS, Windows, Teams, Enterprise, Blog, Pricing, Log in, Download.
- **Footer:** 6 large columns and a newsletter.

### AltTab: https://alt-tab.app

- **Sections:**
  1. hero
  2. press quotes (The Verge, MacRumors, Lifehacker, How-To Geek)
  3. "Keep your mind on what matters": 4 features, each a real screenshot with a full-sentence caption
  4. "8 years of refinement" (365 releases, 443 features, 730 fixes, 17K stars)
  5. "Questions" (short, with an "All questions →" link)
  6. closing repeat of the headline and "Download Free for Mac"
  7. footer
- **Hero:** two lines, "Find the right window. Keep your flow.", one subline, "Download Free for Mac", then "9.9M downloads" and "17K GitHub stars" as plain numbers. Below that, a **real screenshot of the app on a MacBook** in a room photo.
- **Framing:** free, with "AltTab Pro" in the nav.
- **Nav:** Features, AltTab Pro, FAQ, Download.
- **Footer:** product links plus "AltTab vs Contexts / Witch / Raycast" comparison pages and how-to pages.
- INFERRED: the closest to the owner's rules. Six sections, a real-product hero, plain numbers instead of chips. Its 4-feature grid and press-quote row are the parts to skip.

### Maccy: https://maccy.app

- **Sections:**
  1. fake-site warning
  2. hero (logo, tagline, App Store and download buttons, requirement)
  3. "Why?" (6 cards)
  4. "How?" (one instruction image)
  5. "What People Say?" (4 quotes)
  6. closing buttons
  7. footer
- **Hero:** the header video autoplays, loops and is muted.
- **Framing:** "It is and will always be free." MIT.
- **Privacy:** "Everything is stored on your computer."
- **Footer:** copyright and email.

### Ice: https://icemenubar.app

- **Sections:** nav → "Ice" with Download and Donate buttons beside a looping video of the real menu bar → paragraph → "Features" (5 captioned media) → "…and more!" → copyright.
- **Framing:** no "free" or licence wording on the page. Only "View on GitHub".

### Rectangle: https://rectangleapp.com

- **Sections:** "Official home of the Rectangle Mac App" → Download and Open Source links → Rectangle Pro upsell → "Shortcut Simplicity" → "Pick your snap areas" → "A worthy successor to the Spectacle Mac app" → Donate and GitHub Sponsors → Multitouch cross-sell → footer (versions, terms, EULA, 简体中文).
- **Credit:** names the original app on the homepage.

## 2.2 Site patterns

INFERRED unless marked.

- **Download CTA:** one primary button, platform-aware ("Get started on macOS", "Download for macOS ▾"). It repeats at the end. Raycast puts Homebrew right next to it (OBSERVED).
- **Open-source framing in one phrase:** "the free and open source app" (Handy), "It is and will always be free" (Maccy), plus a GitHub link in the nav (all OBSERVED). None of them argues about licences on the homepage.
- **Privacy is strongest when concrete:** "Local-only mode blocks every network request" (Spokenly). "If you choose a cloud speech model, audio goes to that provider." (VoiceInk). Both OBSERVED. Badges and certificates (Wispr) suit cloud apps, not ours.
- **Real product vs illustration:** AltTab, Ice, Maccy, Handy and Wispr (the pill) show the real product at or right under the hero (OBSERVED). Superwhisper, Raycast and Spokenly open with a photo, a 3D scene or just text (OBSERVED). Their product appears lower.
- **Motion that helps:** short muted loops of the real app (Ice, Maccy, VoiceInk), and Wispr's text-through-the-pill ribbon. Motion that adds little: scroll-driven zooms (Superwhisper) and headline fade-ins that leave a blank first frame (Raycast).
- **Accessibility done well:** Handy's demo has a full transcript linked by `aria-describedby` (OBSERVED). Copy it.
- **Breaks the owner's rules:** Spokenly's and VoiceInk's hero chips, Wispr's and Superwhisper's logo rows, three- and four-up feature cards (Wispr, Superwhisper, Maccy), FAQ walls (Wispr 12, Spokenly 8), and two-line headlines with a coloured or italic second line (Spokenly, VoiceInk, Wispr). All OBSERVED.
- **Footers:** big SEO footers (Wispr, Superwhisper, Spokenly, Raycast) belong to companies with content teams. Open-source apps use one row (Handy) or a short list (AltTab). All OBSERVED.

## 2.3 Recommended site structure for Kalima

Six sections, one idea each. Every visual is the real app. INFERRED (recommendation).

| #   | Section                          | One idea                                  | What it shows                                                                                                                                                                                                                                                                                                                                                                                              |
| --- | -------------------------------- | ----------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | **Hero**                         | What Kalima does                          | "Kalima" and one short line ("Speak. It's written.", or the README line). One sentence under it. A "Download for Mac" button, and beside it a copyable `brew install --cask kalima` (once eligible). One quiet line: "Free and open source · macOS 14+". The visual is a real screen recording: the Kalima pill on a real Mac window and the sentence landing at the cursor. Muted loop, under 10 seconds. |
| 2   | **Clean text, in your voice**    | AI clean-up and per-app styles            | One real before/after: the same spoken sentence lands casual in Messages and tidy in Mail. One short paragraph.                                                                                                                                                                                                                                                                                            |
| 3   | **Arabic and English, together** | Mixed-language dictation (our difference) | A real recording of one sentence that switches language mid-way, right-to-left and left-to-right correct. One line on the personal dictionary for names and terms.                                                                                                                                                                                                                                         |
| 4   | **Stays on your Mac**            | Local-first privacy                       | Plain statements: speech is transcribed on your Mac; nothing leaves unless you turn on a cloud model or AI clean-up with your own key; here is what Kalima stores. A real screenshot of the privacy setting. Link to `docs/privacy.md`.                                                                                                                                                                    |
| 5   | **Open source**                  | Anyone can read, build and improve it     | Link to GitHub, "MIT licence", and one line: "Built on Handy by CJ Pais." Links to Contribute and Translate. The star count, if shown, is plain text, not a chip.                                                                                                                                                                                                                                          |
| 6   | **Download**                     | Get it                                    | The download button again, the brew command, requirements, and links to the changelog and release signatures.                                                                                                                                                                                                                                                                                              |

- **Nav:** wordmark on the left. Docs, Changelog and GitHub as text. "Download" as the only button.
- **Footer:** one row: GitHub, Docs, Privacy, Changelog, Contact, "Built on Handy (MIT)", © year.

**Motion rules for the site (INFERRED):**

- Real recordings only: `autoplay muted loop playsinline`, with a poster frame. Respect `prefers-reduced-motion` by showing the poster and a play button.
- Give each recording a short text transcript or caption, as Handy does.
- No scroll-jacking or parallax. No headline that fades in from blank.
- One signature moment, like Wispr's pill: the Kalima pill appears, listens, and the text lands. Reuse it in sections 1–3 rather than inventing new animations.

**Left out on purpose (owner's rules):** icon-eyebrow chips, headlines longer than two short lines, three-up feature cards, FAQ walls (link to Docs instead), tilted phone mocks, trust-logo rows, testimonial walls, and pricing tables (Kalima is free).

---

## Sources

READMEs and repo files (GitHub API, 7 Dec 2026):

- https://github.com/cjpais/Handy
- https://github.com/Beingpax/VoiceInk
- https://github.com/jordanbaird/Ice
- https://github.com/p0deje/Maccy
- https://github.com/rxhanson/Rectangle (LICENSE: https://github.com/rxhanson/Rectangle/blob/main/LICENSE)
- https://github.com/MrKai77/Loop (AI policy: https://github.com/MrKai77/Loop/blob/main/AI_POLICY.md)
- https://github.com/exelban/stats
- https://github.com/lwouis/alt-tab-macos
- https://github.com/EpicenterHQ/epicenter and https://github.com/EpicenterHQ/epicenter/tree/main/apps/whispering
- https://github.com/Starmel/OpenSuperWhisper
- https://github.com/chidiwilliams/buzz

Homebrew:

- https://formulae.brew.sh/api/cask/<name>.json (365-day installs)
- https://docs.brew.sh/Package-Acceptance-Policy
- https://docs.brew.sh/Acceptable-Casks

GitHub docs:

- https://docs.github.com/en/search-github/searching-on-github/searching-in-forks

Websites (WebFetch, raw HTML and screenshots, 7 Dec 2026):

- https://wisprflow.ai
- https://spokenly.app
- https://superwhisper.com
- https://handy.computer
- https://tryvoiceink.com
- https://www.raycast.com
- https://alt-tab.app
- https://maccy.app
- https://icemenubar.app
- https://rectangleapp.com
