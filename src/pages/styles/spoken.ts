/** What tidying up took out of a spoken sentence, for the Styles page. */

export interface SpokenPart {
  text: string;
  /** Spoken, but not in what Kalima writes. */
  gone: boolean;
}

const segmenter =
  "Segmenter" in Intl
    ? new Intl.Segmenter(undefined, { granularity: "word" })
    : null;

const split = (text: string) =>
  segmenter
    ? Array.from(segmenter.segment(text), (s) => ({
        text: s.segment,
        word: !!s.isWordLike,
      }))
    : (text.match(/\s+|\S+/g) ?? []).map((s) => ({
        text: s,
        word: /\S/.test(s),
      }));

const fold = (word: string) =>
  word
    .toLocaleLowerCase()
    .normalize("NFKD")
    .replace(/\p{M}/gu, "")
    .replace(/[^\p{L}\p{N}]/gu, "");

/** Marks the words of `said` that `written` doesn't have, in order. */
export const spokenParts = (said: string, written: string): SpokenPart[] => {
  const a = split(said);
  const spoken = a.filter((p) => p.word).map((p) => fold(p.text));
  const kept = split(written)
    .filter((p) => p.word)
    .map((p) => fold(p.text));
  // Longest run of words both have, in the same order.
  const best = Array.from({ length: spoken.length + 1 }, () =>
    new Array<number>(kept.length + 1).fill(0),
  );
  for (let i = spoken.length - 1; i >= 0; i--)
    for (let j = kept.length - 1; j >= 0; j--)
      best[i][j] =
        spoken[i] === kept[j]
          ? best[i + 1][j + 1] + 1
          : Math.max(best[i + 1][j], best[i][j + 1]);
  let i = 0;
  let j = 0;
  return a.map((part) => {
    if (!part.word) return { text: part.text, gone: false };
    while (
      j < kept.length &&
      spoken[i] !== kept[j] &&
      best[i][j + 1] >= best[i + 1][j]
    )
      j++;
    const same = j < kept.length && spoken[i] === kept[j];
    i++;
    if (same) j++;
    return { text: part.text, gone: !same };
  });
};
