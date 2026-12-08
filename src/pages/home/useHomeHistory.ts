import { useCallback, useEffect, useRef, useState } from "react";
import {
  commands,
  events,
  type HistoryEntry,
  type HistoryUpdatePayload,
  type WeekStats,
} from "@/bindings";
import { useSettings } from "@/hooks/useSettings";

const PAGE_SIZE = 60;
const WEEK_REFRESH_MS = 250;

type Request = "first" | "next" | "all";

type HistoryState = {
  entries: HistoryEntry[];
  cursor: number | null;
  hasMore: boolean;
  loading: boolean;
  failed: boolean;
};

const INITIAL: HistoryState = {
  entries: [],
  cursor: null,
  hasMore: false,
  loading: true,
  failed: false,
};

function applyUpdate(
  state: HistoryState,
  update: HistoryUpdatePayload,
): HistoryState {
  switch (update.action) {
    case "added":
      return {
        ...state,
        entries: [
          update.entry,
          ...state.entries.filter((entry) => entry.id !== update.entry.id),
        ],
      };
    case "updated":
      return {
        ...state,
        entries: state.entries.map((entry) =>
          entry.id === update.entry.id ? update.entry : entry,
        ),
      };
    case "deleted":
      return {
        ...state,
        entries: state.entries.filter((entry) => entry.id !== update.id),
      };
    case "cleared":
      return { ...state, entries: [], cursor: null, hasMore: false };
    case "toggled":
      return state;
  }
}

/** Load history by page, keeping live updates even if they arrive during a fetch. */
export function useHomeHistory() {
  const { getSetting } = useSettings();
  const counting = getSetting("count_words_for_home") ?? true;
  const [history, setHistory] = useState<HistoryState>(INITIAL);
  const [week, setWeek] = useState<WeekStats | null>(null);
  const pending = useRef<HistoryUpdatePayload[] | null>(null);
  const previous = useRef<Request>("first");
  const weekTimer = useRef<ReturnType<typeof setTimeout>>();
  const weekRequest = useRef(0);

  const refreshWeek = useCallback(() => {
    const request = ++weekRequest.current;
    clearTimeout(weekTimer.current);
    weekTimer.current = setTimeout(async () => {
      try {
        const result = await commands.getWeekStats();
        if (request !== weekRequest.current) return;
        setWeek(result.status === "ok" ? result.data : null);
      } catch (error) {
        console.error("Failed to load the week:", error);
      }
    }, WEEK_REFRESH_MS);
  }, []);

  const load = useCallback(
    async (request: Request, cursor: number | null = null) => {
      if (pending.current) return;
      const changes: HistoryUpdatePayload[] = [];
      pending.current = changes;
      previous.current = request;
      setHistory((state) => ({ ...state, loading: true, failed: false }));
      try {
        const result = await commands.getHistoryEntries(
          cursor,
          request === "all" ? null : PAGE_SIZE,
        );
        if (result.status === "error") throw new Error(result.error);
        if (pending.current !== changes) return;
        const { entries, has_more } = result.data;
        setHistory((state) => {
          const seen = new Set(state.entries.map((entry) => entry.id));
          const merged =
            request === "next"
              ? [
                  ...state.entries,
                  ...entries.filter((entry) => !seen.has(entry.id)),
                ]
              : entries;
          return changes.reduce(applyUpdate, {
            entries: merged,
            cursor: entries[entries.length - 1]?.id ?? cursor,
            hasMore: has_more,
            loading: false,
            failed: false,
          });
        });
      } catch (error) {
        if (pending.current !== changes) return;
        console.error("Failed to load history:", error);
        setHistory((state) => ({ ...state, loading: false, failed: true }));
      } finally {
        if (pending.current === changes) pending.current = null;
      }
    },
    [],
  );

  useEffect(() => {
    let active = true;
    const off = events.historyUpdatePayload.listen(({ payload }) => {
      if (!active) return;
      pending.current?.push(payload);
      setHistory((state) => applyUpdate(state, payload));
      refreshWeek();
    });
    void off.catch(console.error).then(() => {
      if (active) void load("first");
    });
    return () => {
      active = false;
      pending.current = null;
      void off.then((unlisten) => unlisten()).catch(console.error);
    };
  }, [load, refreshWeek]);

  useEffect(() => {
    if (!counting) return;
    refreshWeek();
    window.addEventListener("focus", refreshWeek);
    return () => {
      window.removeEventListener("focus", refreshWeek);
      clearTimeout(weekTimer.current);
      weekRequest.current += 1;
    };
  }, [counting, refreshWeek]);

  const loadMore = useCallback(() => {
    if (history.hasMore && !history.loading && !history.failed) {
      void load("next", history.cursor);
    }
  }, [history, load]);
  const loadAll = useCallback(() => {
    if (history.hasMore && !history.loading && !history.failed)
      void load("all");
  }, [history, load]);
  const retry = () => {
    const request = previous.current;
    void load(request, request === "next" ? history.cursor : null);
  };

  return { ...history, week: counting ? week : null, loadMore, loadAll, retry };
}
