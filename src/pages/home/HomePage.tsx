import React, {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { convertFileSrc } from "@tauri-apps/api/core";
import { readFile } from "@tauri-apps/plugin-fs";
import { commands } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { AudioPlayerGroup } from "@/components/ui/AudioPlayer";
import {
  pickAndTranscribeFiles,
  useFileReadsStore,
} from "@/components/settings/history/transcribeFiles";
import { useOsType } from "@/hooks/useOsType";
import { useSettings } from "@/hooks/useSettings";
import { notify } from "@/stores/noticeStore";
import { useTranscriptionJobsStore } from "@/stores/transcriptionJobsStore";
import { AppIcon } from "./AppIcon";
import { FilterChip } from "./FilterChip";
import { FirstDay } from "./FirstDay";
import { HistoryRow, ReadingRow } from "./HistoryRow";
import {
  NO_FILTERS,
  appChoices,
  dayKey,
  groupByDay,
  isFiltering,
  languageChoices,
  matches,
  type Filters,
} from "./homeModel";
import { useHomeFormat } from "./useHomeFormat";
import { useHomeHistory } from "./useHomeHistory";
import { WeekLine } from "./WeekLine";
import "./home.css";

type Menu = "week" | "app" | "lang" | null;

/**
 * Home (main-window board, `home` and `homeFirst`): the title with the week
 * line beside it, then history: search, App and Language filters, "Transcribe
 * a file", and the takes grouped by day. Before the first take it is the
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
  const searchRef = useRef<HTMLInputElement>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const endRef = useRef<HTMLDivElement>(null);

  const firstDay =
    !loading &&
    !failed &&
    !hasMore &&
    entries.length === 0 &&
    reads.length === 0;
  const filtering = isFiltering(filters);

  // Search and filters look at all of history, not just the first page.
  useEffect(() => {
    if (filtering || menu === "app" || menu === "lang") loadAll();
  }, [filtering, menu, loadAll]);

  // ⌘F finds; Escape closes an open menu.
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
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [menu]);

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
        if (os === "linux") {
          const data = await readFile(r.data);
          return URL.createObjectURL(new Blob([data], { type: "audio/wav" }));
        }
        return convertFileSrc(r.data, "asset");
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
  // A filter whose app or language has left the list (its last dictation was
  // deleted) would hide everything behind a chip that no longer names it.
  useEffect(() => {
    if (loading) return;
    setFilters((cur) => {
      const appGone = cur.app !== "all" && !apps.some((a) => a.id === cur.app);
      const languageGone =
        cur.language !== "all" && !languages.includes(cur.language);
      if (!appGone && !languageGone) return cur;
      return {
        ...cur,
        app: appGone ? "all" : cur.app,
        language: languageGone ? "all" : cur.language,
      };
    });
  }, [apps, languages, loading]);
  const groups = useMemo(
    () => groupByDay(entries.filter((e) => matches(e, filters, spoken))),
    [entries, filters, spoken],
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
  const pick = (key: "app" | "language") => (id: string) => {
    setFilters((cur) => ({ ...cur, [key]: id }));
    setMenu(null);
  };

  const showWeek = !firstDay && week != null && week.words > 0;

  return (
    <div className="page home-page">
      <div className="page-inner home-inner">
        <header className="home-head">
          <h1 className="pagetitle">{t("home.title")}</h1>
          {showWeek && (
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
          <>
            <div className="home-tools">
              <label className="sfield home-search">
                <ActionGlyph name="search" style={{ color: "var(--ink3)" }} />
                <input
                  ref={searchRef}
                  type="text"
                  placeholder={t("home.search")}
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
                    os === "macos" ? "home.searchKey" : "home.searchKeyWindows",
                  )}
                </span>
              </label>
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
              {transcribeButton}
            </div>

            <div className="scroll home-list" ref={listRef}>
              <AudioPlayerGroup>
                {readRows.length > 0 && groups[0]?.key !== today && (
                  <section className="home-day">
                    <h2 className="stick">{t("home.today")}</h2>
                    <div className="card home-card">{readRows}</div>
                  </section>
                )}
                {groups.map((g) => (
                  <section key={g.key} className="home-day">
                    <h2 className="stick">{f.day(g.key)}</h2>
                    <div className="card home-card">
                      {g.key === today && readRows}
                      {g.items.map((e, i) => {
                        const prev = g.items[i - 1];
                        const after =
                          i > 0 || (g.key === today && readRows.length > 0);
                        return (
                          <HistoryRow
                            key={e.id}
                            entry={e}
                            job={jobs[e.id]}
                            open={openId === e.id}
                            details={detailsId === e.id}
                            line={
                              after &&
                              openId !== e.id &&
                              (!prev || openId !== prev.id)
                            }
                            onToggle={() => {
                              setOpenId((cur) => (cur === e.id ? null : e.id));
                              setDetailsId(null);
                              setMenu(null);
                            }}
                            onToggleDetails={() =>
                              setDetailsId((cur) =>
                                cur === e.id ? null : e.id,
                              )
                            }
                            getAudioUrl={getAudioUrl}
                          />
                        );
                      })}
                    </div>
                  </section>
                ))}
                {groups.length === 0 &&
                  filtering &&
                  !loading &&
                  !hasMore &&
                  !failed && (
                    <div className="home-empty" role="status">
                      {t("home.noResults")}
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
                    className="btn secondary"
                    onClick={retry}
                  >
                    {t("home.retry")}
                  </button>
                </div>
              )}
              <div ref={endRef} className="home-end" />
            </div>
          </>
        )}
      </div>
    </div>
  );
};
