import { useCallback, useEffect, useRef, useState } from "react";

export type Draft = { title: string; text: string };

/** What couldn't be saved, by script: the page it was written on can close
    before the disk takes it. */
const unsaved = new Map<string, Draft>();
export const draftOf = (key: string) => unsaved.get(key);

const SAVE_AFTER = 500;
const RETRY_AFTER = 5000;

const same = (a: Draft, b: Draft) => a.title === b.title && a.text === b.text;

/**
 * Saves a draft a moment after each change and on leaving. One that can't be
 * saved is tried again, and is there on the next visit. `write` answers with
 * what went wrong, and says so itself unless it is a `quiet` try.
 */
export const useAutosave = (
  key: string,
  draft: Draft,
  onDisk: Draft,
  write: (draft: Draft, quiet: boolean) => Promise<string | null>,
) => {
  const saved = useRef(onDisk);
  const latest = useRef(draft);
  latest.current = draft;
  const writing = useRef(write);
  writing.current = write;
  const last = useRef(Promise.resolve(true));
  const removing = useRef(false);
  const [trouble, setTrouble] = useState<{ why: string } | null>(null);

  // One at a time, so that the first save of new notes can't make them twice.
  const save = useCallback(
    (quiet = false) => {
      last.current = last.current.then(async () => {
        const now = latest.current;
        if (removing.current) return true;
        if (same(now, saved.current)) {
          unsaved.delete(key);
          setTrouble(null);
          return true;
        }
        unsaved.set(key, now);
        const why = await writing.current(now, quiet);
        setTrouble(why === null ? null : { why });
        if (why !== null) return false;
        saved.current = now;
        if (unsaved.get(key) === now) unsaved.delete(key);
        return true;
      });
      return last.current;
    },
    [key],
  );
  useEffect(() => {
    const id = window.setTimeout(save, SAVE_AFTER);
    return () => window.clearTimeout(id);
  }, [draft.title, draft.text, save]);
  useEffect(() => {
    // It won't get smaller by itself.
    if (!trouble || trouble.why === "too_big") return;
    const id = window.setTimeout(() => save(true), RETRY_AFTER);
    return () => window.clearTimeout(id);
  }, [trouble, save]);
  // Leaving by the sidebar keeps the last words typed too.
  useEffect(
    () => () => {
      void save();
    },
    [save],
  );

  /** Deletes it with `run`, and saves nothing more unless that fails. */
  const remove = async (run: () => Promise<boolean>) => {
    removing.current = true;
    await last.current;
    const gone = await run();
    if (gone) {
      unsaved.delete(key);
    } else {
      removing.current = false;
      void save();
    }
    return gone;
  };

  return { save, remove, trouble: trouble?.why ?? null };
};
