/**
 * Which questions of each lecture you got right, so the next visit asks the
 * others first. A question is kept as a number, never as its words: those go
 * when the session is deleted.
 */
const KEY = "kalima.sessions.known";

const read = (): Record<string, number[]> => {
  try {
    return JSON.parse(localStorage.getItem(KEY) ?? "{}");
  } catch {
    return {};
  }
};

/** The number a question is kept as. */
export const mark = (question: string): number => {
  let n = 5381;
  for (const ch of question) n = (n * 33 + ch.codePointAt(0)!) | 0;
  return n;
};

export const knownOf = (id: string): Set<number> => new Set(read()[id] ?? []);

export const keepKnown = (id: string, known: Set<number>) => {
  const { [id]: _before, ...rest } = read();
  localStorage.setItem(
    KEY,
    JSON.stringify(known.size ? { ...rest, [id]: [...known] } : rest),
  );
};
