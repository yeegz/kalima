import type { ScriptWord } from "@/bindings";

/** What is shown at once in the sentence view: a sentence, or a part of a
    long one, from word `from` up to `to`. */
export type Beat = { from: number; to: number };

/** About what fits in two or three lines and is said in one breath. */
const LONGEST = 15;
const SHORTEST = 5;

/** Written without spaces between the words. In Chinese and Japanese a word is
    long by its characters; in Thai and the others the text comes in words, with
    a space only where a phrase ends. */
const LETTERWISE = /[\p{sc=Han}\p{sc=Hira}\p{sc=Kana}]/gu;
const PHRASEWISE = /[\p{sc=Thai}\p{sc=Laoo}\p{sc=Khmr}\p{sc=Mymr}]/gu;
export const isUnspaced = (text: string) =>
  text.search(LETTERWISE) >= 0 || text.search(PHRASEWISE) >= 0;

/** How many spoken words these come to, about. */
export const lengthOf = (words: ScriptWord[]) =>
  words.reduce((sum, { text }) => {
    const letters = text.match(LETTERWISE)?.length ?? 0;
    const phrase = text.match(PHRASEWISE)?.length ?? 0;
    return sum + (letters / 2 + phrase / 4 || 1);
  }, 0);

/** The words as they were written: with spaces only where there were some. */
export const textOf = (words: ScriptWord[]) =>
  words.map((w, i) => (w.spaced && i > 0 ? " " : "") + w.text).join("");

/** Cuts a script into sentences, and long sentences where they pause. */
export const beatsOf = (words: ScriptWord[]): Beat[] => {
  const beats: Beat[] = [];
  let from = 0;
  for (let i = 1; i <= words.length; i++) {
    const before = words[i - 1];
    const ends =
      i === words.length ||
      words[i].sentence !== before.sentence ||
      words[i].line !== before.line;
    if (!ends) continue;
    // A heading is a label, not something to say.
    const said = words.slice(from, i).some((w) => !w.silent);
    if (said) beats.push(...cut(words, from, i));
    from = i;
  }
  return beats;
};

const cut = (words: ScriptWord[], from: number, to: number): Beat[] => {
  const out: Beat[] = [];
  // How much has been said up to each word, so a script that is one endless
  // sentence is measured once.
  const upTo = [0];
  for (let i = from; i < to; i++)
    upTo.push(upTo[upTo.length - 1] + lengthOf([words[i]]));
  const first = from;
  const long = (a: number, b: number) => upTo[b - first] - upTo[a - first];
  while (to - from > 1 && long(from, to) > LONGEST) {
    // The last place to cut that keeps the part no longer than this.
    const within = (length: number) => {
      let i = from + 1;
      while (i < to - 1 && long(from, i + 1) <= length) i++;
      return i;
    };
    const most = within(LONGEST);
    const half = within(Math.ceil(long(from, to) / 2));
    let at = Math.min(most, half);
    for (let i = most; i > from && long(from, i) >= SHORTEST; i--) {
      if (
        (/[,;:،؛—–，、；：]$/.test(words[i - 1].text) ||
          endsPhrase(words, i)) &&
        long(i, to) >= SHORTEST - 1
      ) {
        at = i;
        break;
      }
    }
    out.push({ from, to: at });
    from = at;
  }
  out.push({ from, to });
  return out;
};

/** A space where there is none between words ends a phrase, as a comma does. */
const endsPhrase = (words: ScriptWord[], i: number) =>
  words[i].spaced && isUnspaced(words[i - 1].text) && isUnspaced(words[i].text);

/** The beat holding `place`, or the next one when it is between two. */
export const beatAt = (beats: Beat[], place: number): number => {
  const at = beats.findIndex((b) => place < b.to);
  return at < 0 ? beats.length - 1 : at;
};
