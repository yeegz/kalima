# Frame study: how Wispr Notetaker and Granola animate meetings

Studied live in a real browser on 21 Dec 2026. Method: read every running Web Animation on the page (`document.getAnimations()`), dumped its keyframes, offsets and easing curves, then **paused every animation at exact milliseconds** and took a screenshot of each frozen moment. This gives exact numbers, not guesses from video. These are marketing re-creations of the apps, the closest measurable proxy we have without installing their apps or making accounts.

We learn the feel from these numbers. We do not copy their code, art, colours or copy.

---

## 1. Wispr Flow Notetaker, iPhone mock (wisprflow.ai/notetaker)

One loop is **12,254 ms**. Everything sits on one shared timeline, so the whole scene feels like one choreographed take instead of separate effects.

### Screen anatomy

- Title in a serif display face ("Cedar Café Kickoff"), a meta row under it: stacked attendee avatars, "Today · 1:00 pm".
- Three tabs: **My thoughts · Transcript · Summary**, with a sliding underline. "My thoughts" is your own notes; the AI never overwrites it.
- Transcript: speaker name in small caps, colour-coded per speaker (grey for one, amber for another), each turn in a soft rounded bubble.
- Bottom: a floating **recording pill**: green dot, a ticking clock ("15:12"), the word "Recording", and a round black stop button on the right.
- Summary tab: a "Next steps" heading and bullets in the form **(Owner) action by when**, owner names tinted in the speaker's colour.

### Timeline (ms from loop start)

| Time               | What happens                                                                   | Easing / detail                                                                 |
| ------------------ | ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------- |
| 900–1600           | Transcript scrolls up 64px to make room for a new turn                         | `cubic-bezier(.45,0,.25,1)`, 700ms                                              |
| 1050–1470          | New speaker label + empty bubble rise 3px and fade in                          | ease-out, 420ms                                                                 |
| 1320–2820          | **Words appear one by one**, 120ms apart, each fading in over 420ms            | ease-out. Reads like live captioning, not a typewriter (no cursor, no hard pop) |
| 1000, 2000…        | Recording clock ticks each second (15:09 → 15:12)                              | hard cut, no tween: a clock should snap                                         |
| 3840–4100          | Stop button **press**: scale 1 → 0.86 → 1                                      | ease-out, 117ms down, 143ms up. A real tap, felt                                |
| 4100–4280          | Stop icon shrinks to 0.6 and fades; "Recording" label fades                    | ease-in, 180ms                                                                  |
| 4100–4660          | **Pill width collapses 200px → 64px**                                          | `cubic-bezier(.34,1.22,.5,1)`, 560ms: slight overshoot spring                   |
| 4352–4660          | "Resume" fades into the smaller pill                                           | ease-out, starts 250ms after the collapse begins                                |
| 4324–4844          | Tab underline slides from Transcript to Summary; tab colours cross-fade        | `cubic-bezier(.45,0,.25,1)`, 520ms                                              |
| 4324–7754          | Sparkle icon on the Summary tab rotates 180° while it darkens                  | slow 3.4s turn: "AI is working" without a spinner                               |
| 5094–5654          | "Next steps" heading rises 7px and fades in                                    | `cubic-bezier(.2,.7,.2,1)`, 560ms                                               |
| 5794 / 6494 / 7194 | Each action item rises in, **700ms apart**                                     | same curve, 560ms each. Slow on purpose: each item gets read                    |
| 11354–11914        | Everything reverses: pill grows back, Resume out, Recording in, underline back | loop reset                                                                      |

### What makes it feel good

1. **Stopping turns into summarising in one move.** The stop tap, the pill shrinking, the tab switching to Summary and the first summary line all overlap within ~1s. There is no "processing…" screen between recording and results.
2. **Recording state lives in one object.** A single pill holds the dot, clock, label and stop button; it changes shape instead of being replaced.
3. **Three speeds.** Interaction feedback 120–180ms; layout moves 520–700ms; reading pace 700ms per item. Kalima's pill already nails the first; meetings need the third.
4. **Owners get colour, not badges.** "(Maya)" is tinted in Maya's transcript colour, so the summary links back to the speaker with no extra UI.

### Desktop transcript hero

- Lines like "okay I just shared my screen can everyone see it" from Tom, Mark, Alix: plain lowercase raw transcript, then a floating **task card** slides in: "✦ Post Ramp reminder in event channel" with an owner chip ("Hailey") in a coloured pill. The message: tasks get pulled out of chat live.
- Five voice bars (`rect.vbar`) each run their own scaleY loop at **900, 1000, 1100, 1200, 1300ms** (ease-in-out, keyframes like 1 → 0.55 → 1.25 → …). Different periods that never line up, so the motion never visibly repeats.

### Feature tabs shown on the page

"The details" (names and jargon spelled right because it reads your calendar and dictionary) · "Ask anything" (chat across meetings: "Searching meetings… Searched 20 meetings" then a result card with ticks: Budget reallocated, Timeline adjusted, Creative brief drafted) · "What did I miss?" (a recap of the last few minutes _during_ the call) · "Summary" (key takeaways, decisions, next steps, transcript under it) · "MCP" (meeting history in Claude, ChatGPT, Gemini).

Other claims on the page: starts automatically and catches calls that aren't on your calendar; works in Meet, Teams, Huddles and in person; imports history from Granola and Otter; enterprise can require a "I have consent" acknowledgement before recording; available on Mac, Windows, **Linux**, iPhone and iPad (dictation is also on Android). The dictation site now says "Wispr Flow is now available on Linux", which removes one of Kalima's listed advantages.

---

## 2. Granola (granola.ai)

### The hero loop, frame by frame (sampled every ~2s)

1. **Typing:** a window titled "Q3 GTM sync", meta row "Today · 4 people". The user types rough fragments ("confirm ICP alignment", "Deal stalls - sales input", "Q3 messaging rollout, are teams ready??") with a blinking caret (`pulse` 2s, opacity 1 → 0.5 → 1). A floating pill at the bottom says **Transcribing** with three dancing bars.
2. **Generate:** the pill turns black: "✦ Generate notes".
3. **Enhancing:** the pill moves up into the page as a wide bar, "Enhancing notes" with a small spinner, and **sweeps down** the document. Above it, the rough fragments have become headed sections ("ICP Alignment Confirmation"); below it the text is still blurred and coloured. Each heading is revealed by a gradient that slides across the text in 400ms (`bg-slide`, background-position 100% → 0).
4. **Result:** sections with bullets and sub-bullets, a "Next Steps" section in the form "Tanya: Update ICP doc and pause paid campaigns", and the pill becomes a segmented toggle: **My notes | Enhanced**.
5. Loops back to typing.

### Motion details

- "Transcribing" bars: 3 bars, each split into a top half and bottom half that move in opposite directions (`dancing-bar-top-n` / `dancing-bar-bottom-n`) by 2.5–5px, at **500, 600 and 920ms**. The mismatched periods make it organic. It's a small indicator, never an equaliser.
- Voice wave elsewhere: 9 green bars, scaleY 0.45 → 1 → 0.45 in 900ms ease-in-out.
- Much of the page uses **scroll-driven** animation (durations show as `NaN`, i.e. tied to scroll position): the demo window shrinks into a sticky preview, coloured cards fly in from a pile with `cubic-bezier(.7,0,.84,0)`.
- Post-meeting card ends with **recipe chips**: "List actions", "Write follow-up email", "Draft project plan". One tap runs a saved prompt over the meeting.

### Product ideas shown

- **Before:** a "Brief" before every external meeting: who's attending, what you discussed last time, what changed since (pulls from calendar and email).
- **During:** you write as little or as much as you like; the AI uses your words as the skeleton. Your words stay black, AI additions grey.
- **After:** notes, actions and follow-ups ready the moment the meeting ends.
- **Chat:** "What did I promise to do in my meetings this week?" across all meetings.
- **MCP** connector; **Voice typing** (Granola now ships dictation, free for Granola users). The notetakers are moving into dictation as fast as the dictation apps are moving into meetings.
- 31 languages on desktop, 17 on mobile. Basic free plan keeps 30 days of history; Business $14, Enterprise from $35 per user per month.
- An in-chat notification and a video watermark can tell everyone Granola is transcribing.

---

## 3. What Kalima should take from this

| Pattern                                         | Seen in                        | Kalima version                                                                                                                  |
| ----------------------------------------------- | ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------- |
| One pill that changes shape through every state | Wispr, Granola                 | Extend the existing 10-bar pill: Listening → Recording (clock + stop) → Summarising (sweep) → Done (Open notes). No new window. |
| Stop flows straight into the summary            | Wispr                          | The summary page opens with cards writing in; no "processing" dead screen.                                                      |
| Your notes stay yours                           | Granola, Wispr ("My thoughts") | A "My notes" tab you can type or dictate into during the session; the AI builds on it, never edits it.                          |
| Reveal at reading pace                          | Wispr (700ms/item)             | Cards stagger in 400–700ms apart the first time only; later visits show everything at once.                                     |
| Owner colour links to the speaker               | Wispr                          | Speaker colour reused on action-item owners and on timeline segments.                                                           |
| Recipe chips after the meeting                  | Granola                        | Local prompts: "Minutes", "Follow-up email", "Action list", "Translate to Arabic", runnable offline.                            |
| Catch up during the call                        | Wispr                          | "What did I miss?" over the last N minutes, using the local LLM on the rolling transcript.                                      |
| Mismatched loop periods for idle motion         | Both                           | Any waiting indicator uses 3+ bars with non-harmonic periods; respects reduce-motion.                                           |

---

## 4. Video frame study: "Introducing Notetaker" (official, youtube.com/watch?v=PeJHTI2QiyQ, 2:01, 1280×720)

Method: paused the player, seeked to fixed timestamps, drew each frame into an in-page canvas grid (contact sheet), then read the grid. Coarse pass every 5s; detail passes at 1280-wide; motion pass at 15 frames per second around one interaction. Frames: `frames/wispr-video-*.jpg`.

### Story beats and the UI they reveal

| Time   | Beat                                                       | UI detail                                                                                                                                                                                 |
| ------ | ---------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 12–27s | Names spelled right ("Supercalifragilisticexpialidocious") | Note window: serif title ("Big Words Club"), tabs My thoughts · Transcript · ✦ Summary; transcript bubbles with coloured speaker names (Danny, Zoran).                                    |
| 32–34s | **Pre-read before the meeting**                            | Dark toast top right: calendar icon, "Playground Expansion", "● In 2 min · Brief ⌄", split button **Join Meeting & Start Notetaker ⌄**. Expanded Brief: _Purpose_, _Key context_ bullets. |
| 42–47s | During the call                                            | Narrow note window docked beside the video call. Bottom bar: **● Stop · Ask anything · What did I miss?**                                                                                 |
| 53s    | **Summary**                                                | Chip "1 MINUTE READ" with search and copy icons; a two-line overview paragraph; **Key Points**; **Decisions made**; next steps below.                                                     |
| 63s    | Chat across meetings                                       | Full window: "+ New Chat", list grouped "LAST 2 WEEKS" (meeting names), input "Ask a follow up about your meetings".                                                                      |
| 67s    | **Coaching across meetings**                               | "Improve: Mention dinosaurs less often. Save snacks for after the call. **Stop saying "Bazinga." (31 meetings)**", the evidence count in grey, highlighted row.                           |
| 73–79s | **What did I miss?** mid-call                              | A white pill pops up; click turns it into an Ask panel with a recap of the last minutes in bullets.                                                                                       |
| 107s   | Works wherever you do                                      | Zoom, Meet, Teams icons.                                                                                                                                                                  |

### Motion: "What did I miss?" at 15 fps (75.6s → 76.6s)

| Frame window    | What moves                                                                                          |
| --------------- | --------------------------------------------------------------------------------------------------- |
| 75.60 → 75.73s  | Click; the pill's label fades out (≈130ms). The pill does not disappear.                            |
| 75.73 → 75.87s  | Pill widens sideways into a wider bar (≈130ms).                                                     |
| 75.87 → 76.00s  | The question lands as a small dark chip at the top right ("What did I miss?"), like a sent message. |
| 76.00 → 76.13s  | Panel grows downward to full height in 2 frames (≈130ms), input field appears at the bottom.        |
| 76.13 → 76.60s+ | Answer lines stream in one by one.                                                                  |

Click to first answer line ≈ **530ms**, built from four short ≈130ms steps rather than one long animation. The same object (pill → bar → panel) carries the whole interaction, exactly like the website's recording pill.

## 5. The real app on Windows (tutorial, youtube.com/watch?v=i5fE_mIqAEE, Sep 2026 build)

Frames: `frames/wispr-app-*.{jpg,png}`. This is the shipping UI, not marketing.

- **Hub sidebar:** Dictation, Notetaker, Insights, Dictionary, Snippets, Style, **Transforms**, Scratchpad; then a **"Set up Notetaker" checklist card** (Take 2-min tour, Connect calendar, Import from Granola or Otter, Set up MCP) with a progress bar; Invite your team; Get a free month; Settings.
- **Home:** greeting with the shortcut drawn as keycaps ("get back into the flow with Ctrl + Win"), a "Try Flow in another app" card, a stats card (total words, wpm, day streak) and **"Your Voice Profile" with a progress bar that unlocks at 2K words**. History rows reveal play (audio), copy, flag and more on hover.
- **Notetaker page:** "Start tutorial" and "Start Notetaker" buttons; a Today panel fed by the calendar ("Done for the day! 🎉" when empty); tabs Past notes · Shared with me; each note row shows time and a **"Generate summary"** link (summaries are on demand for some notes); a bottom **Ask bar** with a rotating example ("What decisions did we make this week?") and "Past chats".
- **Note window:** opens as a narrow window docked to the side of the screen. Header: back, more, sidebar toggle, **Share**. Title "New note", time. Transcript tab shows a timer chip ("0:16") and a banner "After the meeting, Wispr will improve the transcript". Speakers are **Me / Them** (mic vs system audio). Footer: "Always get consent when transcribing others." and ● Stop · Ask anything · What did I miss?. Summary tab before stopping says "Summary generates when you stop".

### What to beat

1. Their Me/Them labels come from mic vs system audio. Kalima can do the same for free and then go further with local diarisation of "Them" into named speakers.
2. "Generate summary" links mean some summaries are not ready when you look. Kalima should summarise progressively during the meeting (rolling notes), so stopping only finishes the last chunk.
3. The note window is a separate narrow window. Kalima can reuse its caret-anchored pill as the live control and keep the full window optional.
4. Coaching ("Stop saying Bazinga, 31 meetings") is computed in their cloud. Kalima can compute filler and pace insights locally and show the evidence count the same way.

## 6. Video frame study: "Notetaker for iPhone" (official, youtube.com/watch?v=gYpp2JzC1iM, 1:18)

Frames: `frames/wispr-video-iphone-*.jpg`. Mostly lifestyle footage; the product UI appears in four places.

- **Start:** one green-ringed **● Record** pill, nothing else on screen.
- **Live bar while recording:** a slim dark capsule with a small level meter, the elapsed time, a **title that already exists mid-meeting** ("14:28 Diving Into Sales", "38:09 Happy Hour Chat") and a square stop button. Below it, the last two turns float as white bubbles with the speaker's name above each (Jim, Dave). It's live captions, not a transcript page.
- **Note on the phone:** the same three tabs as desktop (My thoughts · Transcript · ✦ Summary), share and more in the header, transcript as soft grey bubbles.
- **Desktop sync:** the same note opens on the laptop seconds later.

What to take: **name the session while it is still running** (from the first few minutes of transcript), so the live bar, the menu-bar item and the history row all have a real title instead of "New note". Kalima can do this locally after ~3 minutes and refine it at the end.
