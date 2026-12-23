import { create } from "zustand";
import { listen } from "@tauri-apps/api/event";
import { commands, type Session } from "@/bindings";
import { keepKnown } from "./revised";

export type Levels = { me: number; others: number };
/** A fifth of a second of the running session, or a moment marked in it. */
export type Beat = Levels | "mark";

/** Beats kept for the voice ribbon: more than the widest window shows. */
const KEPT_BEATS = 420;

/**
 * Sessions, kept current from the backend's events for the whole window (the
 * sidebar shows the clock while other pages are open):
 * `session-updated` (words, status, notes), `session-clock` (time),
 * `session-level` (how loud each side is, five times a second) and
 * `session-progress` (how much of one the notes have read).
 */
interface SessionStore {
  /** The session being recorded. */
  live: Session | null;
  clockMs: number;
  /** The last update of each session seen since the window opened. */
  latest: Record<string, Session>;
  /** 0 to 1 while a session's notes are written. */
  progress: Record<string, number>;
  /** Goes up with every change a list would show. */
  version: number;
  /** The note being typed for this moment: kept when its page goes away. */
  draft: string;
  /** The session whose page is open. */
  viewing: string | null;
  /** The running session whose page was left for the list. */
  leftLive: string | null;
  setLive: (session: Session) => void;
}

export const capturing = (s: Session) =>
  s.status === "recording" || s.status === "paused";

export const useSessionStore = create<SessionStore>()((set) => ({
  live: null,
  clockMs: 0,
  latest: {},
  progress: {},
  version: 0,
  draft: "",
  viewing: null,
  leftLive: null,
  setLive: (session) => {
    beats.length = 0;
    set({ live: session, clockMs: session.duration_ms, draft: "" });
  },
}));

// The ribbon reads these as it draws: five changes a second are no reason to
// render the page.
const beats: Beat[] = [];
const watchers = new Set<() => void>();

export const recentBeats = (): readonly Beat[] => beats;

export const onBeat = (watch: () => void) => {
  watchers.add(watch);
  return () => {
    watchers.delete(watch);
  };
};

const addBeat = (beat: Beat) => {
  beats.push(beat);
  if (beats.length > KEPT_BEATS) beats.splice(0, beats.length - KEPT_BEATS);
  watchers.forEach((watch) => watch());
};

let listening = false;

/** Starts following the backend, once per window. */
export const followSessions = () => {
  if (listening) return;
  listening = true;
  const { setState, getState } = useSessionStore;
  commands.liveSession().then((s) => {
    if (s && !getState().live) setState({ live: s, clockMs: s.duration_ms });
  });
  listen<Session>("session-updated", ({ payload: s }) => {
    setState((state) => {
      const live = capturing(s)
        ? s
        : state.live?.id === s.id
          ? null
          : state.live;
      const { [s.id]: _done, ...progress } = state.progress;
      const before = state.latest[s.id];
      // While one is recorded only its words change, and no list shows those.
      const wordsOnly =
        capturing(s) && before?.status === s.status && before.title === s.title;
      return {
        live,
        latest: { ...state.latest, [s.id]: s },
        // Each step counts from nothing.
        progress: before?.status !== s.status ? progress : state.progress,
        version: state.version + (wordsOnly ? 0 : 1),
      };
    });
  });
  listen<number>("session-clock", (e) => setState({ clockMs: e.payload }));
  listen<Levels>("session-level", (e) => {
    if (getState().live?.status === "recording") addBeat(e.payload);
  });
  listen<{ id: string; done: number }>("session-progress", (e) =>
    setState((state) => ({
      progress: { ...state.progress, [e.payload.id]: e.payload.done },
    })),
  );
};

/** Drops what was kept of a deleted session. */
export const forgetSession = (id: string) => {
  keepKnown(id, new Set());
  useSessionStore.setState((state) => {
    const { [id]: _gone, ...latest } = state.latest;
    return { latest, version: state.version + 1 };
  });
};

/** Steps between Stop and the finished notes. */
const WRITING = new Set(["transcribing", "voices", "summarising"]);

/** Calls `ready` when notes are finished and their page isn't open. */
export const onNotesReady = (ready: (session: Session) => void) =>
  useSessionStore.subscribe((state, before) => {
    if (state.latest === before.latest) return;
    for (const [id, session] of Object.entries(state.latest)) {
      const was = before.latest[id];
      if (session === was || session.status !== "done") continue;
      if (was && WRITING.has(was.status) && state.viewing !== id)
        ready(session);
    }
  });

/** Ends the one being recorded, with a note still being typed for it. */
export const stopLive = async () => {
  if (useSessionStore.getState().draft.trim()) await markNow();
  return commands.stopSession();
};

/** Marks this moment with the note typed for it, if any. */
export const markNow = async () => {
  const { draft } = useSessionStore.getState();
  const res = await commands.markSession(draft.trim());
  if (res.status === "ok") {
    addBeat("mark");
    useSessionStore.setState({ draft: "" });
  }
  return res;
};
