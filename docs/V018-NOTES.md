# Kalima v0.1.8: what changed and how it was measured

Measured on an Apple M1 Pro with Apple Intelligence (on-device), 9 December 2026.

## The bar

Tuned against the frame-by-frame study in [study/frame-notes-wispr-app.md](study/frame-notes-wispr-app.md) and [study/frame-notes-spokenly-video.md](study/frame-notes-spokenly-video.md).

- **Talking:** the bars wake from the centre out. The voice travels outward from the middle, for a live mic as well as the demo voice (the bar keeps the last half second of levels). While you speak, the row keeps a floor through short pauses, so a breath between words never reads as "stopped". Real silence settles to dots in about 300 ms.
- **Let go:** the bars snap to dots in one frame, so the stop is felt at once.
- **Working:** the capsule settles to 112×32 and one crest runs across the dots, about one sweep a second. It turns blue when the AI is rewriting. A label names the job: "Writing your email", "Writing a subject", "Shaping your prompt" and so on.
- **Done:** a rewrite fills the capsule blue and draws a check (200 ms), then folds to the handle in 120 ms. "Nothing to fix" and "Pasted as said" report a rewrite that was not used.
- **Can't hear you:** after 3 s of near-silence while recording, a chip says so.
- **Cancel or nothing heard:** closes in about 100 ms, faster than it opens (200 ms).
- **Fields that take words as said** (To, search) skip the working state entirely.
- **Reduced motion:** one still picture per state.

## Styles

- **Email:** laid out in code after the rewrite, whatever the model wrote: greeting line, paragraphs, sign-off and the writer's name. The greeting and closing words are the speaker's own ("hi sarah" stays "Hi Sarah", never "Dear Sarah"). An invented name in the greeting is dropped. A "Subject:" line, numbering and bullets are removed.
- **Subject field:** gets a subject, not an email: one line, the speaker's own words, no full stop, ALL CAPS undone, days and months capitalised.
- **Clear prompt:** rewritten as the speaker's own message, with fillers and self-corrections removed and every constraint, file name and command kept. The app name and window title are no longer sent with an AI prompt, and a field draft only when it is short.
- **Every language:** a dictation in a non-Latin script gets a language line in the prompt. It names the language and, for Chinese, Simplified or Traditional characters. It lists the English words to keep as said, and asks for the speaker's dialect and who is speaking to whom to be kept.

## AI safety net

The model answers in free text first (fast). If the answer is refused, it gets one guided try (a typed answer that sticks to the words). If that is refused too, the exact words are pasted. Kalima now refuses an answer that:

- drops a name, number, file name or handle that was said after the last self-correction;
- drops who was greeted, swaps the greeting for another, or adds a greeting nobody said;
- keeps under half the speaker's words (40% for non-Latin scripts) when they made no self-correction;
- respells a name ("tarek" → "Tareq");
- changes Chinese or Japanese characters (Simplified ↔ Traditional);
- translates English words said inside Arabic, Russian and the like;
- writes a code block, invents a speech out of a short dictation, mixes scripts, or copies a file name from the screen;
- for a subject, uses a word nobody said.

## Speech

- A dictation detected in a language the speaker didn't list but written in a script they do use is decoded again in their language. Examples: Arabic heard as Persian or Urdu, Russian heard as Ukrainian or Macedonian. Latin-script detections are left alone, since the speaker may know a language they didn't list.
- Apple Intelligence loads as a take starts, so the first rewrite doesn't wait for the model to load.

## Measured

`cd src-tauri && cargo test --lib eval_live_200_case_corpus -- --ignored --nocapture` (results in [benchmarks/ai-eval-200-results.json](benchmarks/ai-eval-200-results.json)). The same numbers came out on two full runs.

| 200-case eval (188 dictations, 12 injections)   | v0.1.7    | v0.1.8                                      |
| :---------------------------------------------- | :-------- | :------------------------------------------ |
| Accepted rewrites                               | 186 / 188 | 185 / 188                                   |
| Real improvements with every key fact kept      | 67        | **104**                                     |
| Injection, forbidden-phrase and leak violations | 0         | 0                                           |
| Typical rewrite (p50)                           | 1,212 ms  | **805 ms**                                  |
| Slow rewrites (p95)                             | 2,112 ms  | 2,388 ms (refused answers get a second try) |

v0.1.7 accepted slightly more because its model often returned the dictation untouched. v0.1.8 rewrites far more, and every refused rewrite falls back to the exact words. The three v0.1.8 fallbacks are:

- an Arabic greeting the model kept swapping;
- Arabic with "privacy" translated;
- Chinese with the greeting dropped.

`cargo test --lib live_style_quality_suite -- --ignored --nocapture` (23 email, subject and prompt cases, including Arabic): 23 / 23 accepted, one on the guided try.

## Not yet verified

- A live dictation in the debug app with the real microphone: the bar's levels, the "Can't hear you" threshold (`QUIET_LEVEL`), Gmail and Apple Mail fields.
- Windows field detection still reads the window title only.
