/**
 * Home's pure logic: which day an entry falls on, which language it was said
 * in, what search and the filters keep, and the week line's order.
 * No React, no Tauri: tested by `homeModel.test.ts`.
 */

/** The parts of a history entry Home's logic reads. */
export interface EntryLike {
  id: number;
  timestamp: number;
  transcription_text: string;
  post_processed_text: string | null;
  raw_transcription_text?: string | null;
  /** What the rewrite was asked; a voice edit is told by it. */
  post_process_prompt?: string | null;
  language: string | null;
  app_id: string | null;
  app_name: string | null;
  source_name: string | null;
  use_said: boolean;
  /** The style it was tidied in, when it was. */
  style_name?: string | null;
  /** Its share of the day's word count, when counting was on. */
  word_count?: number | null;
  /** The model ran and found nothing said. */
  no_speech?: boolean;
}

/** What Home shows and pastes for an entry. */
export const saidText = (entry: EntryLike) =>
  entry.raw_transcription_text ?? entry.transcription_text;

export const writtenText = (entry: EntryLike) =>
  entry.post_processed_text?.trim()
    ? entry.post_processed_text
    : entry.transcription_text;

export const shownText = (entry: EntryLike) =>
  entry.use_said ? saidText(entry) : writtenText(entry);

/**
 * A voice edit: what was said is an instruction, so it never stands in for
 * the text (`HistoryEntry::is_voice_edit`).
 */
export const isVoiceEdit = (entry: EntryLike) =>
  entry.post_process_prompt?.startsWith("Voice edit: ") ?? false;

/** Home's "Last dictation": the newest entry (they come newest first) that
 * isn't a transcribed file. */
export const lastDictation = <T extends EntryLike>(entries: T[]) =>
  entries.find((e) => e.source_name == null);

/** Local `YYYY-MM-DD` of a unix timestamp (seconds). */
export const dayKey = (timestamp: number) => {
  const d = new Date(timestamp * 1000);
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${d.getFullYear()}-${m}-${day}`;
};

/** Days from `key` to today's key (0 today, 1 yesterday). */
export const daysAgo = (key: string, now: Date = new Date()) => {
  const [y, m, d] = key.split("-").map(Number);
  const then = Date.UTC(y, m - 1, d);
  const today = Date.UTC(now.getFullYear(), now.getMonth(), now.getDate());
  return Math.round((today - then) / 86_400_000);
};

/** Entries (newest first) split into days, newest day first. */
export const groupByDay = <T extends EntryLike>(entries: T[]) => {
  const groups: { key: string; items: T[] }[] = [];
  for (const e of entries) {
    const key = dayKey(e.timestamp);
    const last = groups[groups.length - 1];
    if (last && last.key === key) last.items.push(e);
    else groups.push({ key, items: [e] });
  }
  return groups;
};

/* ---------- language ---------- */

type Script =
  | "latin"
  | "arabic"
  | "cyrillic"
  | "han"
  | "kana"
  | "hangul"
  | "hebrew"
  | "greek"
  | "devanagari"
  | "thai"
  | "armenian";

const SCRIPT_OF_LANGUAGE: Record<string, Script> = {
  ar: "arabic",
  fa: "arabic",
  ur: "arabic",
  ps: "arabic",
  ru: "cyrillic",
  uk: "cyrillic",
  bg: "cyrillic",
  sr: "cyrillic",
  mk: "cyrillic",
  be: "cyrillic",
  kk: "cyrillic",
  zh: "han",
  yue: "han",
  ja: "kana",
  ko: "hangul",
  he: "hebrew",
  yi: "hebrew",
  el: "greek",
  hi: "devanagari",
  mr: "devanagari",
  ne: "devanagari",
  th: "thai",
  hy: "armenian",
};

/** The base language of a code like "en-US" or "zh-Hans". */
export const baseLanguage = (code: string) =>
  code.toLowerCase().split(/[-_]/)[0];

const scriptOfLanguage = (code: string): Script =>
  SCRIPT_OF_LANGUAGE[baseLanguage(code)] ?? "latin";

const scriptOfChar = (c: string): Script | null => {
  const n = c.codePointAt(0) ?? 0;
  if ((n >= 0x41 && n <= 0x5a) || (n >= 0x61 && n <= 0x7a)) return "latin";
  if (n >= 0xc0 && n <= 0x24f && n !== 0xd7 && n !== 0xf7) return "latin";
  if ((n >= 0x600 && n <= 0x6ff) || (n >= 0x750 && n <= 0x77f)) return "arabic";
  if (n >= 0x400 && n <= 0x4ff) return "cyrillic";
  if (n >= 0x3040 && n <= 0x30ff) return "kana";
  if (n >= 0x4e00 && n <= 0x9fff) return "han";
  if (n >= 0xac00 && n <= 0xd7af) return "hangul";
  if (n >= 0x590 && n <= 0x5ff) return "hebrew";
  if (n >= 0x370 && n <= 0x3ff) return "greek";
  if (n >= 0x900 && n <= 0x97f) return "devanagari";
  if (n >= 0xe00 && n <= 0xe7f) return "thai";
  if (n >= 0x530 && n <= 0x58f) return "armenian";
  return null;
};

/** Letters per script in `text`. */
const scriptCounts = (text: string) => {
  const counts = new Map<Script, number>();
  for (const c of text) {
    const s = scriptOfChar(c);
    if (s) counts.set(s, (counts.get(s) ?? 0) + 1);
  }
  return counts;
};

/** "mixed" is the "Both in one" filter: two of your languages in one take. */
export const MIXED = "mixed";

/**
 * Whether "Both in one" can be told apart for these languages: only when two
 * of them are written in different scripts (English and Arabic, say).
 */
export const canTellMixed = (languages: string[]) =>
  new Set(languages.map(scriptOfLanguage)).size > 1;

/**
 * Which language an entry is in, for the Language filter: "mixed" when it
 * holds real runs of two of your languages' scripts, else the language it was
 * transcribed in (or, when that wasn't kept, the one of yours its script
 * points to). `null` when it can't be told.
 */
export const entryLanguage = (
  e: EntryLike,
  languages: string[],
): string | null => {
  const text = saidText(e) || shownText(e);
  const counts = scriptCounts(text);
  const mine = new Map<Script, string>();
  for (const code of languages) {
    const s = scriptOfLanguage(code);
    if (!mine.has(s)) mine.set(s, baseLanguage(code));
  }
  // Two or more letters of each, so a stray name or symbol isn't a mix.
  const present = [...mine.keys()].filter((s) => (counts.get(s) ?? 0) >= 2);
  if (present.length > 1) return MIXED;
  if (e.language) return baseLanguage(e.language);
  if (present.length === 1) {
    const s = present[0];
    // Several of your languages share it (English and French): can't say.
    const sharing = languages.filter((c) => scriptOfLanguage(c) === s);
    return sharing.length === 1 ? baseLanguage(sharing[0]) : null;
  }
  return null;
};

/**
 * The Language filter's choices after "Any": each language you speak (or,
 * before you've said, each one history holds), then "Both in one" when it
 * can be told.
 */
export const languageChoices = (
  spoken: string[],
  entries: EntryLike[],
): string[] => {
  const base = [...new Set(spoken.map(baseLanguage))];
  const list = base.length
    ? base
    : [
        ...new Set(entries.map((e) => e.language && baseLanguage(e.language))),
      ].filter((c): c is string => !!c);
  return canTellMixed(list) ? [...list, MIXED] : list;
};

/* ---------- search and filters ---------- */

export interface Filters {
  query: string;
  /** "all", or an app id. */
  app: string;
  /** "all", a language code, or MIXED. */
  language: string;
  /** "all", SAID, TIDIED, or a style's name. */
  style: string;
}

export const NO_FILTERS: Filters = {
  query: "",
  app: "all",
  language: "all",
  style: "all",
};

export const isFiltering = (f: Filters) =>
  f.query.trim() !== "" ||
  f.app !== "all" ||
  f.language !== "all" ||
  f.style !== "all";

/* ---------- styles ---------- */

/** The Style filter's "Just my words": takes Kalima didn't tidy. */
export const SAID = "said";
/** Tidied, in a style history didn't keep the name of. */
export const TIDIED = "tidied";

/** Which Style filter choice an entry falls under. */
export const styleKey = (e: EntryLike) => {
  if (e.use_said || !e.post_processed_text?.trim()) return SAID;
  return e.style_name?.trim() || TIDIED;
};

/**
 * The Style filter's choices after "Any": "Just my words", then each style
 * history holds, most used first. Only what's there, so no choice is empty.
 */
export const styleChoices = (entries: EntryLike[]) => {
  const uses = new Map<string, number>();
  for (const e of entries) {
    const key = styleKey(e);
    uses.set(key, (uses.get(key) ?? 0) + 1);
  }
  const named = [...uses.entries()]
    .filter(([key]) => key !== SAID)
    .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
    .map(([key]) => key);
  return uses.has(SAID) ? [SAID, ...named] : named;
};

/**
 * Folded for search: lower case, no Arabic diacritics or tatweel, the alef
 * forms as ا, ة as ه, ى as ي, and Arabic-Indic digits as 0 to 9, so "صحّح"
 * finds "صحح" and "مدرسة" finds "مدرسه".
 */
export const fold = (s: string) =>
  s
    .toLocaleLowerCase()
    .normalize("NFKD")
    .replace(/[\u064B-\u065F\u0670\u0300-\u036F\u0640]/g, "")
    .replace(/[\u0622\u0623\u0625\u0671]/g, "\u0627")
    .replace(/\u0629/g, "\u0647")
    .replace(/\u0649/g, "\u064A")
    .replace(/[\u0660-\u0669]/g, (d) => String(d.charCodeAt(0) - 0x0660))
    .replace(/[\u06F0-\u06F9]/g, (d) => String(d.charCodeAt(0) - 0x06f0));

export const matches = (
  e: EntryLike,
  f: Filters,
  languages: string[],
): boolean => {
  if (f.app !== "all" && e.app_id !== f.app) return false;
  if (f.language !== "all" && entryLanguage(e, languages) !== f.language)
    return false;
  if (f.style !== "all" && styleKey(e) !== f.style) return false;
  const q = fold(f.query.trim());
  if (!q) return true;
  const hay = fold(
    [
      shownText(e),
      saidText(e),
      writtenText(e),
      e.transcription_text,
      e.app_name ?? "",
      e.source_name ?? "",
    ].join(" "),
  );
  return q.split(/\s+/).every((word) => hay.includes(word));
};

/** The App filter's choices: each app history holds, most used first. */
export const appChoices = (entries: EntryLike[]) => {
  const apps = new Map<string, { id: string; name: string; uses: number }>();
  for (const e of entries) {
    if (!e.app_id || !e.app_name) continue;
    const a = apps.get(e.app_id);
    if (a) a.uses += 1;
    else apps.set(e.app_id, { id: e.app_id, name: e.app_name, uses: 1 });
  }
  return [...apps.values()].sort(
    (a, b) => b.uses - a.uses || a.name.localeCompare(b.name),
  );
};

/* ---------- day totals and attention ---------- */

const segmenter =
  typeof Intl !== "undefined" && "Segmenter" in Intl
    ? new Intl.Segmenter(undefined, { granularity: "word" })
    : null;

/** Words in `text`, by the language's own word breaks where it has them. */
export const countWords = (text: string) => {
  if (!text.trim()) return 0;
  if (!segmenter) return text.trim().split(/\s+/).length;
  let n = 0;
  for (const part of segmenter.segment(text)) if (part.isWordLike) n += 1;
  return n;
};

/** A day's words: the counted share when it was kept, else what it says. */
export const dayWords = (entries: EntryLike[]) =>
  entries.reduce(
    (sum, e) => sum + (e.word_count ?? countWords(shownText(e))),
    0,
  );

/** Takes with a recording but no text, not being written right now. One with
 * no speech in it has nothing to write. */
export const unwritten = <T extends EntryLike>(
  entries: T[],
  busy: (id: number) => boolean,
) =>
  entries.filter(
    (e) => !busy(e.id) && !e.no_speech && shownText(e).trim() === "",
  );

/* ---------- the week line ---------- */

/** One step of the week line's single round. */
export const ROTATION_STEP_MS = 3200;
/** The first step waits a little longer, so the page settles first. */
export const ROTATION_FIRST_MS = ROTATION_STEP_MS;

/**
 * The order the week line shows its facts in: from the first (words) through
 * the others once, and back to rest on words. Facts it can't say are left
 * out; a single fact doesn't move.
 */
export const rotationOrder = (available: boolean[]) => {
  const others = available
    .map((ok, k) => (ok && k > 0 ? k : -1))
    .filter((k) => k > 0);
  return others.length ? [...others, 0] : [];
};

/** Whole hours and minutes in `minutes`. */
export const splitMinutes = (minutes: number) => {
  const total = Math.max(0, Math.round(minutes));
  return { h: Math.floor(total / 60), m: total % 60 };
};

/** How tall a day's bar is in the 7-day strip, in px (stubs for empty days). */
export const barHeight = (words: number, max: number) =>
  words > 0 && max > 0 ? Math.max(3, Math.round((words / max) * 18)) : 2;
