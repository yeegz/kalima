import type { TFunction } from "i18next";
import type { Segment, Session, SessionKind } from "@/bindings";

/** Kalima writes Arabic numbers with Latin digits, as the clocks here do. */
export const intlLocale = (language: string): string =>
  language.split("-")[0] === "ar" ? `${language}-u-nu-latn` : language;

/** `65_000` → "1:05"; past an hour, "1:02:03". */
export const clock = (ms: number): string => {
  const total = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor(total / 60) % 60;
  const s = total % 60;
  const two = (n: number) => String(n).padStart(2, "0");
  return h > 0 ? `${h}:${two(m)}:${two(s)}` : `${m}:${two(s)}`;
};

/** The name a session has until it gets its own: "Meeting, Tue 22 Dec, 13:16". */
const UNNAMED = /^(Meeting|Lecture|Note), \w{3} \d{1,2} \w{3}, \d\d:\d\d$/;

/**
 * A session's title. One without a name of its own yet is just "Meeting" in
 * the UI language: its date is always written beside or under it.
 */
export const sessionTitle = (
  t: TFunction,
  { title, kind }: { title: string; kind: SessionKind },
): string => (UNNAMED.test(title) ? t(`sessions.start.kinds.${kind}`) : title);

/** What a voice is called: the name it was given, or "Speaker 2". */
export const voiceName = (
  t: TFunction,
  session: Session,
  voice: number,
): string =>
  session.voice_names?.[voice - 1] ||
  t("sessions.voices.unnamed", { number: voice });

/**
 * Who says a line, and the class that colours it, when that is known: a voice
 * told apart, or your side and theirs on a call. In a room without voices
 * told apart, one microphone hears everybody.
 */
export const speakerOf = (
  t: TFunction,
  session: Session,
  segment: Segment | undefined,
): { name: string; tone: string } | null => {
  if (!segment) return null;
  if (segment.voice)
    return {
      name: voiceName(t, session, segment.voice),
      tone: `k-spk-v${segment.voice}`,
    };
  if (!session.system_audio) return null;
  return segment.speaker === "me"
    ? { name: t("sessions.live.you"), tone: "k-spk-me" }
    : { name: t("sessions.live.others"), tone: "k-spk-others" };
};

/** Who a task falls to, from the words the notes use for the unnamed. */
export const ownerName = (t: TFunction, owner: string): string => {
  if (owner === "You") return t("sessions.live.you");
  const voice = /^Speaker (\d)$/.exec(owner);
  return voice ? t("sessions.voices.unnamed", { number: voice[1] }) : owner;
};

/** Midnight of the day `ms` falls on, for grouping by day. */
export const dayStart = (ms: number): number => {
  const d = new Date(ms);
  d.setHours(0, 0, 0, 0);
  return d.getTime();
};

const written = (
  locale: string,
  options: Intl.DateTimeFormatOptions,
  ms: number,
): string =>
  new Intl.DateTimeFormat(intlLocale(locale), options)
    .formatToParts(new Date(ms))
    .map((part) => part.value)
    .join("");

/** "Today", "Yesterday", or the weekday and date in the UI language. */
export const dayLabel = (
  ms: number,
  locale: string,
  today: string,
  yesterday: string,
): string => {
  const start = dayStart(ms);
  const now = dayStart(Date.now());
  if (start === now) return today;
  if (start === now - 86_400_000) return yesterday;
  return written(
    locale,
    { weekday: "long", day: "numeric", month: "long" },
    ms,
  );
};

export const timeOfDay = (ms: number, locale: string): string =>
  written(locale, { hour: "numeric", minute: "2-digit" }, ms);

export const fullDate = (ms: number, locale: string): string =>
  written(
    locale,
    {
      weekday: "long",
      day: "numeric",
      month: "long",
      hour: "numeric",
      minute: "2-digit",
    },
    ms,
  );

export const KIND_GLYPH: Record<SessionKind, "people" | "cap" | "voice"> = {
  meeting: "people",
  lecture: "cap",
  note: "voice",
};

export const KINDS: SessionKind[] = ["meeting", "lecture", "note"];

/**
 * A sentence for a word the backend uses for what went wrong
 * (`sessions.trouble.*`), or the message itself when it has none.
 */
export const troubleText = (t: TFunction, code: string): string =>
  t(`sessions.trouble.${code}`, { defaultValue: code });

/** Splits an answer at its [1], [2, 3] citations. */
export const splitCitations = (
  text: string,
): Array<{ text: string } | { cites: number[] }> => {
  const parts: Array<{ text: string } | { cites: number[] }> = [];
  const re = /\[(\d+(?:\s*,\s*\d+)*)\]/g;
  let last = 0;
  for (const m of text.matchAll(re)) {
    const at = m.index ?? 0;
    if (at > last) parts.push({ text: text.slice(last, at) });
    parts.push({ cites: m[1].split(",").map((n) => Number(n.trim())) });
    last = at + m[0].length;
  }
  if (last < text.length) parts.push({ text: text.slice(last) });
  return parts;
};
