import type {
  ReaderFont,
  ReaderLook,
  ReaderView,
  ScriptWord,
} from "@/bindings";
import { contrast, isHex } from "@/lib/utils/look";

/** The look a new reader has (the backend's defaults). */
export const CLASSIC: ReaderLook = {
  text: 22,
  width: 480,
  lines: 3,
  font: "kalima",
  centered: false,
  colour: "#ff7a2e",
  mark_colour: null,
  glow_colour: null,
  glow_size: 100,
  show_neighbours: false,
  mark: "underline",
  mark_size: 3,
  glow: "soft",
  said: "dim",
  focus: true,
  solid: 100,
  motion: "lively",
  show_progress: true,
  show_status: true,
  show_buttons: true,
  show_parts: true,
  show_notes: true,
  show_cues: false,
  show_time: false,
  mirror: false,
};

/** From the card's edge to the words. */
export const INSET = 26;
/** How much larger one word on its own is. */
const ALONE = 2.1;

export const FONTS: Record<ReaderFont, string> = {
  kalima:
    'Alexandria, -apple-system, BlinkMacSystemFont, "Segoe UI Variable Text", system-ui, sans-serif',
  system:
    '-apple-system, BlinkMacSystemFont, "Segoe UI Variable Text", system-ui, sans-serif',
  serif: 'ui-serif, "New York", Georgia, "Noto Serif", serif',
};

/** The lengths a look comes down to, in points. */
export const measure = (look: ReaderLook, view: ReaderView) => {
  const alone = view === "word";
  const text = alone ? Math.round(look.text * ALONE) : look.text;
  const line = Math.round(text * (alone ? 1.36 : 1.6));
  const lines = alone ? 1 : view === "sentence" ? 3 : look.lines;
  return {
    text,
    line,
    lines,
    height: line * lines,
    column: look.width - INSET * 2,
  };
};

const channels = (hex: string) =>
  [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));

/**
 * `r, g, b` of the colour asked for, made lighter until it reads on black. A
 * grey has no hue to be told by, so it goes on to white.
 */
export const onBlack = (colour: string): string => {
  const from = isHex(colour) ? colour : CLASSIC.colour;
  const parts = channels(from);
  const least = Math.max(...parts) - Math.min(...parts) < 24 ? 15 : 5;
  for (let white = 0; ; white += 0.04) {
    const mixed = parts.map((c) =>
      Math.round(c + (255 - c) * Math.min(1, white)),
    );
    const hex = `#${mixed.map((c) => c.toString(16).padStart(2, "0")).join("")}`;
    if (white >= 1 || contrast(hex, "#000000") >= least)
      return mixed.join(", ");
  }
};

/** Keep the glow saturated even when its colour is too dark for letters. */
export const wordColours = (look: ReaderLook) => {
  const word = onBlack(look.colour);
  return {
    "--c": word,
    "--rd-mark": look.mark_colour ? onBlack(look.mark_colour) : word,
    "--rd-glow":
      look.glow_colour && isHex(look.glow_colour)
        ? channels(look.glow_colour).join(", ")
        : word,
    "--rd-spread": look.glow_size / 100,
  };
};

export type WordKind = "cue" | "said" | "part" | "note";

/** What each word is: the name of a part, a [note to self], or to be said. */
export const kindsOf = (words: ScriptWord[]): WordKind[] => {
  const kinds: WordKind[] = [];
  for (let from = 0, to = 0; from < words.length; from = to) {
    while (to < words.length && words[to].line === words[from].line) to++;
    const line = words.slice(from, to);
    const part = line.every((w) => w.silent) && !line[0].text.startsWith("[");
    let note = false;
    let cue = false;
    for (const { text } of line) {
      note ||= text.startsWith("[");
      cue ||= text.startsWith("[!");
      kinds.push(cue ? "cue" : part ? "part" : note ? "note" : "said");
      if (text.includes("]")) {
        note = false;
        cue = false;
      }
    }
  }
  return kinds;
};

/** Whether a look shows a word. Hidden ones aren't drawn: they take no room. */
export const drawn = (
  kind: WordKind,
  look: Pick<ReaderLook, "show_parts" | "show_notes">,
) =>
  kind === "cue"
    ? false
    : kind === "part"
      ? look.show_parts
      : kind === "note"
        ? look.show_notes
        : true;

/** Where the names of the parts and the notes can be on the card at all: one
    word on its own is always one to say, and a part's name is no sentence. */
export const shows = (
  look: Pick<ReaderLook, "show_neighbours">,
  view: ReaderView,
) => {
  const beside = view === "word" && look.show_neighbours;
  return {
    parts: view === "words" || beside,
    notes: view !== "word" || beside,
  };
};

/**
 * How long things take, in milliseconds, at a steady pace of so many words a
 * minute: the mark has come to rest before even the shortest word is over, so
 * it goes from word to word like a pointer and never has to catch up.
 */
export const steadyTimes = (speed: number, unspaced: boolean) => {
  const beat = 60000 / speed;
  return {
    glide: Math.min(420, beat * (unspaced ? 0.38 : 0.6)),
    // The next sentence, in time for its first word however short.
    enter: Math.min(340, beat * 0.5),
    leave: Math.min(120, beat * 0.3),
    wait: Math.min(80, beat * 0.12),
  };
};

/** Seconds as m:ss. */
export const clock = (seconds: number) =>
  `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
