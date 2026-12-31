/** A script's sections, as the editor writes them: each starts with a `# `
    line. What comes before the first is a section without a title. `start` is
    where it begins in the text. */
export type Section = { title: string; body: string; start: number };

const HEADING = /^#{1,6}\s+/;

export const sectionsOf = (text: string): Section[] => {
  const out: Section[] = [];
  let start = 0;
  for (const line of text.split("\n")) {
    if (HEADING.test(line)) {
      out.push({ title: line.replace(HEADING, "").trim(), body: line, start });
    } else if (out.length) {
      out[out.length - 1].body += `\n${line}`;
    } else {
      out.push({ title: "", body: line, start });
    }
    start += line.length + 1;
  }
  return out.filter((s) => s.body.trim());
};

/** Whether a section can trade places with the one above (-1) or below (1).
    What comes before the first heading would become part of another one. */
export const canMove = (all: Section[], at: number, by: -1 | 1): boolean =>
  !!all[at] && !!all[at + by] && HEADING.test(all[Math.min(at, at + by)].body);

/** The script with one section moved one place up (-1) or down (1). */
export const moveSection = (text: string, at: number, by: -1 | 1): string => {
  const all = sectionsOf(text);
  const to = at + by;
  if (!canMove(all, at, by)) return text;
  [all[at], all[to]] = [all[to], all[at]];
  return all.map((s) => s.body.trim()).join("\n\n");
};

/** Spoken words: headings and [notes to self] aren't read out. */
export const spokenWords = (text: string): number =>
  text
    .split("\n")
    .filter((l) => !HEADING.test(l))
    .join(" ")
    .replace(/\[[^\]]*\]/g, " ")
    .split(/\s+/)
    .filter(Boolean).length;

/** At a talk's usual pace. */
export const minutesOf = (words: number) =>
  Math.max(1, Math.round(words / 140));
