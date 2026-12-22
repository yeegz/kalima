import type { SessionKind } from "@/bindings";

/** `65_000` → "01:05"; past an hour, "1:02:03". */
export const clock = (ms: number): string => {
  const total = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor(total / 60) % 60;
  const s = total % 60;
  const two = (n: number) => String(n).padStart(2, "0");
  return h > 0 ? `${h}:${two(m)}:${two(s)}` : `${two(m)}:${two(s)}`;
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
  new Intl.DateTimeFormat(locale, options)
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

export const KIND_GLYPH: Record<SessionKind, "people" | "cap" | "lines"> = {
  meeting: "people",
  lecture: "cap",
  note: "lines",
};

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
