import React, {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { soundUrl } from "@/lib/utils/soundUrl";
import { commands } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { AudioPlayerGroup } from "@/components/ui/AudioPlayer";
import {
  pickAndTranscribeFiles,
  useFileReadsStore,
} from "@/components/settings/history/transcribeFiles";
import { copyToClipboard } from "@/components/settings/history/clipboard";
import { useOsType } from "@/hooks/useOsType";
import { useSettings } from "@/hooks/useSettings";
import { notify } from "@/stores/noticeStore";
import { useTranscriptionJobsStore } from "@/stores/transcriptionJobsStore";
import { AppIcon } from "./AppIcon";
import { BlockingStrip } from "./BlockingStrip";
import { FilterChip } from "./FilterChip";
import { FirstDay } from "./FirstDay";
import { HistoryRow, ReadingRow } from "./HistoryRow";
import {
  NO_FILTERS,
  SAID,
  TIDIED,
  appChoices,
  dayKey,
  dayWords,
  groupByDay,
  isFiltering,
  languageChoices,
  lastDictation,
  matches,
  shownText,
  styleChoices,
  unwritten,
  type Filters,
} from "./homeModel";
import { useHomeFormat } from "./useHomeFormat";
import { useHomeHistory } from "./useHomeHistory";
import { WeekLine } from "./WeekLine";
import "./home.css";

type Menu = "week" | "app" | "lang" | "style" | null;

/**
 * Home (main-window board, `home` and `homeFirst`; order from study 16 §6.1):
 * a strip only when dictation can't work, the title with the week line, the
 * newest take with Copy and Paste again in reach, a line when takes still
 * need writing, then search and filters (App, Language, Style) over history
 * grouped by day with each day's words. ⌘- or Shift-click, or Select, picks
 * several takes to copy or delete together. Before the first take it is the
 * first-day card instead.
 */
export const HomePage: React.FC<{
  notice?: React.ReactNode;
}> = ({ notice }) => {
  const { t } = useTranslation();
  const f = useHomeFormat();
  const os = useOsType();
  const { getSetting } = useSettings();
  const spoken = getSetting("spoken_languages") ?? [];
  const jobs = useTranscriptionJobsStore((s) => s.jobs);
  const reads = useFileReadsStore((s) => s.reads);
  const { entries, loading, failed, hasMore, week, loadMore, loadAll, retry } =
    useHomeHistory();

  const [filters, setFilters] = useState<Filters>(NO_FILTERS);
  const [menu, setMenu] = useState<Menu>(null);
  const [openId, setOpenId] = useState<number | null>(null);
  const [detailsId, setDetailsId] = useState<number | null>(null);
  const [selecting, setSelecting] = useState(false);
  const [showFilters, setShowFilters] = useState(false);
  const [picked, setPicked] = useState<Set<number>>(() => new Set());
  const anchor = useRef<number | null>(null);
  const searchRef = useRef<HTMLInputElement>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const endRef = useRef<HTMLDivElement>(null);
  const toolsRef = useRef<HTMLDivElement>(null);
  const [stuck, setStuck] = useState(false);
  const onListScroll = () => {
    const list = listRef.current;
    const tools = toolsRef.current;
    if (!list || !tools) return;
    const gap =
      tools.getBoundingClientRect().top - list.getBoundingClientRect().top;
    setStuck(list.scrollTop > 0 && gap < 1);
  };

  const firstDay =
    !loading &&
    !failed &&
    !hasMore &&
    entries.length === 0 &&
    reads.length === 0;
  const filtering = isFiltering(filters);
  // The chips stay put away until asked for, or while one of them is on.
  const filtersOpen =
    showFilters || isFiltering({ ...filters, query: NO_FILTERS.query });

  // Search and filters look at all of history, not just the first page.
  useEffect(() => {
    if (filtering || (menu !== null && menu !== "week")) loadAll();
  }, [filtering, menu, loadAll]);

  // ⌘F finds; Escape closes an open menu, then leaves Select.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (
        (e.metaKey || e.ctrlKey) &&
        e.key.toLowerCase() === "f" &&
        searchRef.current
      ) {
        e.preventDefault();
        searchRef.current?.focus();
        searchRef.current?.select();
      } else if (e.key === "Escape" && menu) {
        setMenu(null);
        document
          .querySelector<HTMLButtonElement>(
            `[data-menu-root="${menu}"] > button`,
          )
          ?.focus();
      } else if (e.key === "Escape" && selecting) {
        setSelecting(false);
        setPicked(new Set());
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [menu, selecting]);

  // A click outside the open menu closes it.
  useEffect(() => {
    if (!menu) return;
    const onDown = (e: PointerEvent) => {
      const root = (e.target as Element | null)?.closest?.("[data-menu-root]");
      if (root?.getAttribute("data-menu-root") !== menu) setMenu(null);
    };
    document.addEventListener("pointerdown", onDown);
    return () => document.removeEventListener("pointerdown", onDown);
  }, [menu]);

  // The next page when the end of the list scrolls into view.
  useEffect(() => {
    const end = endRef.current;
    if (!end || !hasMore || filtering || loading || failed) return;
    const observer = new IntersectionObserver(
      (seen) => seen[0]?.isIntersecting && loadMore(),
      { root: listRef.current, rootMargin: "200px" },
    );
    observer.observe(end);
    return () => observer.disconnect();
  }, [hasMore, filtering, loadMore, loading, failed]);

  const getAudioUrl = useCallback(
    async (fileName: string) => {
      try {
        const r = await commands.getAudioFilePath(fileName);
        if (r.status !== "ok") return null;
        return await soundUrl(r.data, os);
      } catch (error) {
        console.error("Failed to get the recording:", error);
        return null;
      }
    },
    [os],
  );

  const transcribeFile = async () => {
    try {
      await pickAndTranscribeFiles();
    } catch (error) {
      console.error("Failed to pick a file to transcribe:", error);
      notify({ title: t("home.transcribeFailed") });
    }
  };

  const languages = useMemo(
    () => languageChoices(spoken, entries),
    [spoken, entries],
  );
  const apps = useMemo(() => appChoices(entries), [entries]);
  const styles = useMemo(() => styleChoices(entries), [entries]);
  // A filter whose app, language or style has left the list (its last
  // dictation was deleted) would hide everything behind a chip that no
  // longer names it.
  useEffect(() => {
    if (loading) return;
    setFilters((cur) => {
      const appGone = cur.app !== "all" && !apps.some((a) => a.id === cur.app);
      const languageGone =
        cur.language !== "all" && !languages.includes(cur.language);
      const styleGone = cur.style !== "all" && !styles.includes(cur.style);
      if (!appGone && !languageGone && !styleGone) return cur;
      return {
        ...cur,
        app: appGone ? "all" : cur.app,
        language: languageGone ? "all" : cur.language,
        style: styleGone ? "all" : cur.style,
      };
    });
  }, [apps, languages, styles, loading]);

  // The newest take (never a file) sits above search, not in the list. While
  // searching it steps aside so the results are the whole story.
  const latest = !filtering ? lastDictation(entries) : undefined;
  const listed = useMemo(
    () =>
      entries.filter((e) => e.id !== latest?.id && matches(e, filters, spoken)),
    [entries, filters, spoken, latest?.id],
  );
  const groups = useMemo(() => groupByDay(listed), [listed]);
  // Day totals count every take that day, the newest one too.
  const totals = useMemo(() => {
    const byDay = new Map<string, number>();
    for (const g of groupByDay(entries)) byDay.set(g.key, dayWords(g.items));
    return byDay;
  }, [entries]);
  const waiting = useMemo(
    () => unwritten(entries, (id) => jobs[id] !== undefined),
    [entries, jobs],
  );

  const today = dayKey(Date.now() / 1000);
  const visibleReads = filtering ? [] : reads;
  const readRows = visibleReads.map((r, i) => (
    <ReadingRow key={r.id} name={r.name} line={i > 0} />
  ));
  const transcribeButton = (
    <button
      type="button"
      className="btn secondary home-file"
      onClick={transcribeFile}
    >
      <ActionGlyph name="file" />
      {t("home.transcribeFile")}
    </button>
  );

  const toggleMenu = (m: Exclude<Menu, null>) =>
    setMenu((cur) => (cur === m ? null : m));
  const pick = (key: "app" | "language" | "style") => (id: string) => {
    setFilters((cur) => ({ ...cur, [key]: id }));
    setMenu(null);
  };

  /* ---------- bulk select ---------- */
  const order = useMemo(() => {
    const rows = groups.flatMap((g) => g.items);
    return latest ? [latest, ...rows] : rows;
  }, [groups, latest]);
  const select = (id: number, range: boolean) => {
    setSelecting(true);
    setOpenId(null);
    setDetailsId(null);
    setPicked((cur) => {
      const next = new Set(cur);
      const from = anchor.current;
      if (range && from !== null) {
        const a = order.findIndex((e) => e.id === from);
        const b = order.findIndex((e) => e.id === id);
        if (a >= 0 && b >= 0) {
          const [lo, hi] = a < b ? [a, b] : [b, a];
          for (const e of order.slice(lo, hi + 1)) next.add(e.id);
          return next;
        }
      }
      if (next.has(id)) next.delete(id);
      else next.add(id);
      anchor.current = id;
      return next;
    });
  };
  const endSelect = () => {
    setSelecting(false);
    setPicked(new Set());
    anchor.current = null;
  };
  const [confirmBulk, setConfirmBulk] = useState(false);
  const [bulkBusy, setBulkBusy] = useState(false);
  const [bulkCopied, setBulkCopied] = useState(false);
  useEffect(() => {
    if (!selecting) setConfirmBulk(false);
  }, [selecting]);
  // A pick the new results hide would still be copied or deleted.
  useEffect(() => {
    setPicked(new Set());
    setConfirmBulk(false);
    anchor.current = null;
  }, [filters]);
  // Picks that have since been deleted leave the count.
  const chosen = entries.filter((e) => picked.has(e.id));
  const copyChosen = async () => {
    const text = chosen
      .map(shownText)
      .filter((s) => s.trim())
      .join("\n\n");
    if (!text) return;
    if (!(await copyToClipboard(text))) {
      notify({ title: t("home.row.copyFailed") });
      return;
    }
    setBulkCopied(true);
    window.setTimeout(() => setBulkCopied(false), 1400);
  };
  const deleteChosen = async () => {
    setBulkBusy(true);
    let failedOne = false;
    for (const e of chosen) {
      try {
        const r = await commands.deleteHistoryEntry(e.id);
        if (r.status === "error") failedOne = true;
      } catch {
        failedOne = true;
      }
    }
    setBulkBusy(false);
    if (failedOne) notify({ title: t("home.row.deleteFailed") });
    endSelect();
  };
  const retryWaiting = () => {
    for (const e of waiting) {
      commands.retryHistoryEntryTranscription(e.id).catch((error) => {
        console.error("Failed to retry:", error);
        notify({ title: t("home.row.retryFailed") });
      });
    }
  };

  const styleName = (id: string) =>
    id === SAID
      ? t("home.row.justMyWords")
      : id === TIDIED
        ? t("home.row.aiEnhanced")
        : id;

  const rowFor = (
    e: (typeof entries)[number],
    line: boolean,
    isLatest = false,
  ) => (
    <HistoryRow
      key={e.id}
      entry={e}
      latest={isLatest}
      job={jobs[e.id]}
      open={openId === e.id}
      details={detailsId === e.id}
      line={line}
      selecting={selecting}
      selected={picked.has(e.id)}
      onSelect={(range) => select(e.id, range)}
      onToggle={() => {
        setOpenId((cur) => (cur === e.id ? null : e.id));
        setDetailsId(null);
        setMenu(null);
      }}
      onToggleDetails={() =>
        setDetailsId((cur) => (cur === e.id ? null : e.id))
      }
      getAudioUrl={getAudioUrl}
    />
  );

  return (
    <div className="page home-page">
      <div className="page-inner home-inner">
        <BlockingStrip />
        <header className="home-head">
          <h1 className="pagetitle">{t("home.title")}</h1>
          {!firstDay && week != null && (
            <WeekLine
              week={week}
              open={menu === "week"}
              onToggle={() => toggleMenu("week")}
            />
          )}
          {firstDay && transcribeButton}
        </header>
        {notice}

        {firstDay ? (
          <FirstDay />
        ) : (
          <div
            className="scroll home-list"
            ref={listRef}
            onScroll={onListScroll}
          >
            <AudioPlayerGroup>
              {latest && (
                <section className="home-latest" aria-label={t("home.latest")}>
                  <h2 className="home-dayhead">
                    <span>{t("home.latest")}</span>
                  </h2>
                  {rowFor(latest, false, true)}
                </section>
              )}

              {waiting.length > 0 && !filtering && (
                <div className="home-attention" role="status">
                  <ActionGlyph name="retry" />
                  <span>
                    {t("home.attention", {
                      count: waiting.length,
                      n: f.num(waiting.length),
                    })}
                  </span>
                  <button type="button" className="act" onClick={retryWaiting}>
                    {t("home.row.tryAgain")}
                  </button>
                </div>
              )}

              <div
                className="home-tools"
                ref={toolsRef}
                data-stuck={stuck || undefined}
              >
                <label className="sfield home-search">
                  <ActionGlyph name="search" style={{ color: "var(--ink3)" }} />
                  <input
                    ref={searchRef}
                    type="text"
                    placeholder={t("home.searchWord")}
                    aria-label={t("home.search")}
                    value={filters.query}
                    onChange={(e) =>
                      setFilters((cur) => ({ ...cur, query: e.target.value }))
                    }
                    onKeyDown={(e) => {
                      if (e.key === "Escape" && filters.query) {
                        e.stopPropagation();
                        setFilters((cur) => ({ ...cur, query: "" }));
                      }
                    }}
                  />
                  <span className="hint">
                    {t(
                      os === "macos"
                        ? "home.searchKey"
                        : "home.searchKeyWindows",
                    )}
                  </span>
                </label>
                <div className="home-acts">
                  <button
                    type="button"
                    className="act quiet"
                    aria-expanded={filtersOpen}
                    onClick={() => {
                      setMenu(null);
                      // Closing the row takes its picks with it: nothing
                      // filters the list out of sight.
                      if (filtersOpen)
                        setFilters((cur) => ({
                          ...NO_FILTERS,
                          query: cur.query,
                        }));
                      setShowFilters(!filtersOpen);
                    }}
                  >
                    <ActionGlyph name="filter" />
                    {t("home.filters.open")}
                  </button>
                  {(selecting || order.length > 0) && (
                    <button
                      type="button"
                      className="act quiet"
                      aria-pressed={selecting}
                      onClick={() =>
                        selecting ? endSelect() : setSelecting(true)
                      }
                    >
                      <ActionGlyph name={selecting ? "close" : "check"} />
                      {selecting
                        ? t("home.select.done")
                        : t("home.select.start")}
                    </button>
                  )}
                  {transcribeButton}
                </div>
                {filtersOpen && (
                  <div className="home-filters">
                    <FilterChip
                      menu="app"
                      label={t("home.filters.app")}
                      value={filters.app}
                      open={menu === "app"}
                      onToggle={() => toggleMenu("app")}
                      onPick={pick("app")}
                      choices={[
                        { id: "all", name: t("home.filters.any") },
                        ...apps.map((a) => ({
                          id: a.id,
                          name: a.name,
                          icon: (
                            <AppIcon
                              appId={a.id}
                              name=""
                              size={18}
                              className="home-menu-icon"
                            />
                          ),
                        })),
                      ]}
                    />
                    <FilterChip
                      menu="lang"
                      label={t("home.filters.language")}
                      value={filters.language}
                      open={menu === "lang"}
                      onToggle={() => toggleMenu("lang")}
                      onPick={pick("language")}
                      choices={[
                        { id: "all", name: t("home.filters.any") },
                        ...languages.map((code) => ({
                          id: code,
                          name: f.language(code),
                        })),
                      ]}
                    />
                    {styles.length > 0 && (
                      <FilterChip
                        menu="style"
                        label={t("home.filters.style")}
                        value={filters.style}
                        open={menu === "style"}
                        onToggle={() => toggleMenu("style")}
                        onPick={pick("style")}
                        choices={[
                          { id: "all", name: t("home.filters.any") },
                          ...styles.map((id) => ({ id, name: styleName(id) })),
                        ]}
                      />
                    )}
                    {filtering && (
                      <button
                        type="button"
                        className="act quiet"
                        onClick={() => setFilters(NO_FILTERS)}
                      >
                        {t("home.filters.clear")}
                      </button>
                    )}
                  </div>
                )}
              </div>

              {readRows.length > 0 && groups[0]?.key !== today && (
                <section className="home-day">
                  <h2 className="home-dayhead">
                    <span>{t("home.today")}</span>
                  </h2>
                  <div className="card home-card">{readRows}</div>
                </section>
              )}
              {groups.map((g) => {
                const total = totals.get(g.key) ?? 0;
                return (
                  <section
                    key={g.key}
                    className={`home-day${g.key === today ? " today" : ""}`}
                  >
                    <h2 className="home-dayhead">
                      <span>{f.day(g.key)}</span>
                      {total > 0 && (
                        <span className="home-daytotal">
                          {t("home.dayTotal", {
                            count: total,
                            n: f.num(total),
                          })}
                        </span>
                      )}
                    </h2>
                    <div className="card home-card">
                      {g.key === today && readRows}
                      {g.items.map((e, i) => {
                        const prev = g.items[i - 1];
                        const after =
                          i > 0 || (g.key === today && readRows.length > 0);
                        return rowFor(
                          e,
                          after &&
                            openId !== e.id &&
                            (!prev || openId !== prev.id),
                        );
                      })}
                    </div>
                  </section>
                );
              })}
              {groups.length === 0 &&
                filtering &&
                !loading &&
                !hasMore &&
                !failed && (
                  <div className="home-empty" role="status">
                    <p>{t("home.noResults")}</p>
                    <button
                      type="button"
                      className="btn secondary sm"
                      onClick={() => setFilters(NO_FILTERS)}
                    >
                      {t("home.filters.clear")}
                    </button>
                  </div>
                )}
            </AudioPlayerGroup>
            {loading && (
              <div className="home-empty" role="status">
                {t("home.loading")}
              </div>
            )}
            {failed && (
              <div className="home-empty" role="status">
                <p>{t("home.loadFailed")}</p>
                <button
                  type="button"
                  className="btn secondary sm"
                  onClick={retry}
                >
                  {t("home.retry")}
                </button>
              </div>
            )}
            <div ref={endRef} className="home-end" />
          </div>
        )}

        {selecting && (
          <div
            className="home-bulk"
            role="toolbar"
            aria-label={t("home.select.start")}
          >
            {confirmBulk ? (
              <>
                <span className="home-bulk-count">
                  {t("home.select.confirm", {
                    count: chosen.length,
                    n: f.num(chosen.length),
                  })}
                </span>
                <button
                  type="button"
                  className="btn danger sm"
                  disabled={bulkBusy}
                  onClick={deleteChosen}
                >
                  <ActionGlyph name="trash" />
                  {t("home.row.delete")}
                </button>
                <button
                  type="button"
                  className="act"
                  disabled={bulkBusy}
                  onClick={() => setConfirmBulk(false)}
                >
                  {t("home.row.cancel")}
                </button>
              </>
            ) : (
              <>
                <span className="home-bulk-count">
                  {chosen.length
                    ? t("home.select.count", {
                        count: chosen.length,
                        n: f.num(chosen.length),
                      })
                    : t("home.select.hint")}
                </span>
                <button
                  type="button"
                  className="btn secondary sm"
                  disabled={!chosen.length}
                  onClick={copyChosen}
                >
                  <ActionGlyph name={bulkCopied ? "check" : "copy"} />
                  {bulkCopied ? t("home.row.copied") : t("home.select.copy")}
                </button>
                <button
                  type="button"
                  className="act danger"
                  disabled={!chosen.length}
                  onClick={() => setConfirmBulk(true)}
                >
                  <ActionGlyph name="trash" />
                  {t("home.row.delete")}
                </button>
                <button type="button" className="act quiet" onClick={endSelect}>
                  {t("home.select.done")}
                </button>
              </>
            )}
          </div>
        )}
      </div>
    </div>
  );
};
