import assert from "node:assert/strict";
import {
  MIXED,
  appChoices,
  barHeight,
  canTellMixed,
  countWords,
  dayWords,
  daysAgo,
  dayKey,
  entryLanguage,
  fold,
  groupByDay,
  isVoiceEdit,
  languageChoices,
  lastDictation,
  matches,
  NO_FILTERS,
  rotationOrder,
  SAID,
  shownText,
  splitMinutes,
  styleChoices,
  styleKey,
  TIDIED,
  unwritten,
  type EntryLike,
} from "./homeModel";

let nextId = 1;
const entry = (over: Partial<EntryLike>): EntryLike => ({
  id: nextId++,
  timestamp: Date.UTC(2026, 11, 8, 9, 41) / 1000,
  transcription_text: "",
  post_processed_text: null,
  language: null,
  app_id: null,
  app_name: null,
  source_name: null,
  use_said: false,
  ...over,
});

// Shown text: tidied unless you chose your own words.
{
  const e = entry({
    transcription_text: "um hi sara",
    post_processed_text: "Hi Sara,",
  });
  assert.equal(shownText(e), "Hi Sara,");
  assert.equal(shownText({ ...e, use_said: true }), "um hi sara");
}

// Days: local keys, grouped newest first, today/yesterday counted.
{
  const at = (y: number, m: number, d: number, h: number) =>
    new Date(y, m - 1, d, h).getTime() / 1000;
  const list = [
    entry({ timestamp: at(2026, 12, 8, 9) }),
    entry({ timestamp: at(2026, 12, 8, 8) }),
    entry({ timestamp: at(2026, 12, 7, 18) }),
  ];
  const groups = groupByDay(list);
  assert.deepEqual(
    groups.map((g) => [g.key, g.items.length]),
    [
      ["2026-12-08", 2],
      ["2026-12-07", 1],
    ],
  );
  assert.equal(dayKey(at(2026, 1, 3, 0)), "2026-01-03");
  const now = new Date(2026, 11, 8, 23, 59);
  assert.equal(daysAgo("2026-12-08", now), 0);
  assert.equal(daysAgo("2026-12-07", now), 1);
  assert.equal(daysAgo("2026-11-30", now), 8);
}

// Language: English, Arabic, and both in one.
{
  const mine = ["en", "ar"];
  assert.equal(
    entryLanguage(entry({ transcription_text: "see you at three" }), mine),
    "en",
  );
  assert.equal(
    entryLanguage(
      entry({ transcription_text: "بكرة الاجتماع الساعة عشرة" }),
      mine,
    ),
    "ar",
  );
  assert.equal(
    entryLanguage(
      entry({
        transcription_text: "send me the PR link و بعدين نتكلم",
        language: "ar",
      }),
      mine,
    ),
    MIXED,
  );
  // A lone letter isn't a mix.
  assert.equal(
    entryLanguage(
      entry({ transcription_text: "خطة A للأسبوع", language: "ar" }),
      mine,
    ),
    "ar",
  );
  // The stored language wins when there's no mix.
  assert.equal(
    entryLanguage(entry({ transcription_text: "ok", language: "en-US" }), mine),
    "en",
  );
  // English and French share a script: only the stored language can tell.
  assert.equal(
    entryLanguage(entry({ transcription_text: "bonjour" }), ["en", "fr"]),
    null,
  );
  assert.equal(canTellMixed(["en", "fr"]), false);
  assert.equal(canTellMixed(["en", "ar"]), true);
  assert.deepEqual(languageChoices(["en", "ar"], []), ["en", "ar", MIXED]);
  assert.deepEqual(languageChoices(["en", "fr"], []), ["en", "fr"]);
  assert.deepEqual(
    languageChoices([], [entry({ language: "de" }), entry({ language: "de" })]),
    ["de"],
  );
}

// Search and filters.
{
  const mail = entry({
    transcription_text: "thanks for the quick reply",
    post_processed_text: "Thanks for the quick reply.",
    app_id: "com.apple.mail",
    app_name: "Mail",
    language: "en",
  });
  const notes = entry({
    transcription_text: "صحّح الموعد",
    app_id: "com.apple.Notes",
    app_name: "Notes",
    language: "ar",
  });
  const langs = ["en", "ar"];
  assert.ok(matches(mail, { ...NO_FILTERS, query: "QUICK reply" }, langs));
  assert.ok(!matches(mail, { ...NO_FILTERS, query: "slow" }, langs));
  assert.ok(matches(notes, { ...NO_FILTERS, query: "صحح" }, langs));
  assert.ok(matches(mail, { ...NO_FILTERS, query: "mail" }, langs));
  assert.ok(!matches(mail, { ...NO_FILTERS, app: "com.apple.Notes" }, langs));
  assert.ok(matches(notes, { ...NO_FILTERS, language: "ar" }, langs));
  assert.ok(!matches(notes, { ...NO_FILTERS, language: "en" }, langs));
  assert.deepEqual(
    appChoices([mail, notes, { ...notes, id: 99 }]).map((a) => a.name),
    ["Notes", "Mail"],
  );
}

// The week line: words, then the others once, back to words.
{
  assert.deepEqual(rotationOrder([true, true, true]), [1, 2, 0]);
  assert.deepEqual(rotationOrder([true, false, true]), [2, 0]);
  assert.deepEqual(rotationOrder([true, false, false]), []);
  assert.deepEqual(splitMinutes(86), { h: 1, m: 26 });
  assert.deepEqual(splitMinutes(119.7), { h: 2, m: 0 });
  assert.deepEqual(splitMinutes(34.2), { h: 0, m: 34 });
  assert.equal(barHeight(1372, 1372), 18);
  assert.equal(barHeight(180, 1372), 3);
  assert.equal(barHeight(0, 1372), 2);
}

// The Style filter: what wasn't tidied, then names, most used first.
{
  const said = entry({ transcription_text: "hey" });
  const formal = entry({
    transcription_text: "hi",
    post_processed_text: "Hi.",
    style_name: "Formal",
  });
  const formal2 = { ...formal, id: nextId++ };
  const unnamed = entry({ transcription_text: "x", post_processed_text: "X." });
  const swapped = { ...formal, id: nextId++, use_said: true };
  assert.equal(styleKey(said), SAID);
  assert.equal(styleKey(formal), "Formal");
  assert.equal(styleKey(unnamed), TIDIED);
  assert.equal(styleKey(swapped), SAID);
  assert.deepEqual(styleChoices([unnamed, formal, said, formal2]), [
    SAID,
    "Formal",
    TIDIED,
  ]);
  assert.ok(matches(formal, { ...NO_FILTERS, style: "Formal" }, []));
  assert.ok(!matches(said, { ...NO_FILTERS, style: "Formal" }, []));
}

// Arabic-aware search: alef forms, taa marbuta, alef maqsura, digits.
{
  assert.equal(fold("أحمد"), fold("احمد"));
  assert.equal(fold("مدرسة"), fold("مدرسه"));
  assert.equal(fold("على"), fold("علي"));
  assert.equal(fold("ـكـلـمـة"), fold("كلمه"));
  assert.equal(fold("٢٠٢٦"), "2026");
  const e = entry({ transcription_text: "موعد المدرسة الساعة ١٠" });
  assert.ok(matches(e, { ...NO_FILTERS, query: "مدرسه 10" }, []));
}

// Day totals and takes that still need writing.
{
  assert.equal(countWords("Hi Sara, see you at 3."), 6);
  assert.equal(countWords("  "), 0);
  const counted = entry({ transcription_text: "one two", word_count: 5 });
  const plain = entry({ transcription_text: "three four five" });
  assert.equal(dayWords([counted, plain]), 8);
  const blank = entry({ transcription_text: "" });
  assert.deepEqual(
    unwritten([counted, blank], () => false).map((e) => e.id),
    [blank.id],
  );
  assert.deepEqual(
    unwritten([blank], (id) => id === blank.id),
    [],
  );
  assert.deepEqual(
    unwritten([{ ...blank, no_speech: true }], () => false),
    [],
  );
}

// The last dictation is never a transcribed file, even a newer one.
{
  const file = entry({ source_name: "talk.mp3" });
  const failed = entry({ transcription_text: "" });
  const older = entry({ transcription_text: "hi" });
  assert.equal(lastDictation([file, failed, older]), failed);
  assert.equal(lastDictation([file]), undefined);
}

// A voice edit's spoken words are an instruction.
{
  const edit = entry({ post_process_prompt: "Voice edit: make it shorter" });
  assert.ok(isVoiceEdit(edit));
  assert.ok(!isVoiceEdit(entry({ post_process_prompt: "Tidy this up" })));
  assert.ok(!isVoiceEdit(entry({})));
}

console.log("homeModel: all checks passed");
