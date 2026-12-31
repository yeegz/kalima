import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands, type SessionKind } from "@/bindings";
import KalimaMark from "@/components/icons/KalimaMark";
import { useModelStore } from "@/stores/modelStore";
import { useOsType } from "@/hooks/useOsType";
import { ActionGlyph, NavGlyph } from "./Glyph";
import { followSessions, useSessionStore } from "@/pages/sessions/sessionStore";
import { RecordButton } from "@/pages/sessions/RecordButton";
import { DownloadCard } from "./DownloadCard";
import {
  GROUP_BREAKS,
  GROUP_GLYPH,
  KIND_PAGE,
  MAIN_PAGES,
  PAGE_GLYPH,
  SETTINGS_GROUPS,
  type MainPage,
  type Route,
  type SettingsGroupId,
} from "./routes";

const PAGE_KIND: Partial<Record<MainPage, SessionKind>> = {
  meetings: "meeting",
  lectures: "lecture",
  notes: "note",
};

const PAGE_SECTION: Partial<Record<MainPage, "recordings" | "customize">> = {
  meetings: "recordings",
  styles: "customize",
};

interface AppSidebarProps {
  route: Route;
  onRoute: (route: Route) => void;
  onExitSettings: () => void;
  /** Settings search text; groups filter on it in the settings page. */
  query: string;
  onQuery: (q: string) => void;
  showDebug: boolean;
}

/**
 * The main window's sidebar (main-window board, `.side`): mark and wordmark,
 * Record, the pages in three clear clusters with counts, the download card and
 * Settings at the foot. In Settings it becomes "‹ Kalima", a search field (⌘F)
 * and the groups.
 */
export const AppSidebar: React.FC<AppSidebarProps> = ({
  route,
  onRoute,
  onExitSettings,
  query,
  onQuery,
  showDebug,
}) => {
  const os = useOsType();
  const { t } = useTranslation();
  const searchRef = useRef<HTMLInputElement>(null);
  const inSettings = route.kind === "settings";
  // Models shows the slowest live download's percentage, as on the board.
  const progress = useModelStore((s) => s.downloadProgress);
  const live = Object.values(progress);
  const modelsBadge = live.length
    ? `${Math.round(Math.min(...live.map((p) => p.percentage)))}%`
    : "";

  const liveId = useSessionStore((s) => s.live?.id);
  const sessionVersion = useSessionStore((s) => s.version);
  const [counts, setCounts] = useState<Record<SessionKind, number>>({
    meeting: 0,
    lecture: 0,
    note: 0,
  });

  useEffect(followSessions, []);

  useEffect(() => {
    let active = true;
    commands.listSessions().then((res) => {
      if (!active || res.status !== "ok") return;
      const next: Record<SessionKind, number> = {
        meeting: 0,
        lecture: 0,
        note: 0,
      };
      for (const item of res.data) {
        // The one being recorded isn't on its page's list yet.
        if (item.kind in next && item.id !== liveId) next[item.kind] += 1;
      }
      setCounts(next);
    });
    return () => {
      active = false;
    };
  }, [sessionVersion, liveId]);

  useEffect(() => {
    if (!inSettings) return;
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "f") {
        e.preventDefault();
        searchRef.current?.focus();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [inSettings]);

  const openModel = (id: string) =>
    onRoute({ kind: "page", page: "models", focus: id });

  const groups: SettingsGroupId[] = showDebug
    ? [...SETTINGS_GROUPS, "debug"]
    : [...SETTINGS_GROUPS];

  return (
    <nav className="side" aria-label={t("shell.nav")}>
      <div className="side-drag" data-tauri-drag-region />
      {!inSettings ? (
        <>
          <div className="sidebar-brand" data-tauri-drag-region>
            <span className="sidebar-mark">
              <KalimaMark width={25} />
            </span>
            <span className="sidebar-wordmark">{t("shell.brand")}</span>
          </div>
          <RecordButton
            quiet={
              route.kind === "page" &&
              Object.values<string>(KIND_PAGE).includes(route.page)
            }
            onOpen={(kind) =>
              onRoute({
                kind: "page",
                page: KIND_PAGE[kind],
                focus: useSessionStore.getState().live?.id,
              })
            }
          />
          {MAIN_PAGES.map((page) => {
            const on = route.kind === "page" && route.page === page;
            const kind = PAGE_KIND[page];
            const section = PAGE_SECTION[page];
            const count = kind ? counts[kind] : 0;
            return (
              <React.Fragment key={page}>
                {section && (
                  <div className="side-section" aria-hidden="true">
                    {t(`shell.sections.${section}`)}
                  </div>
                )}
                <button
                  className="navbtn"
                  aria-current={on ? "page" : undefined}
                  onClick={() => onRoute({ kind: "page", page })}
                >
                  <NavGlyph name={PAGE_GLYPH[page]} on={on} />
                  <span>{t(`shell.pages.${page}`)}</span>
                  {page === "models" && modelsBadge ? (
                    <span className="badge">{modelsBadge}</span>
                  ) : count > 0 ? (
                    <span className="badge">{count}</span>
                  ) : null}
                </button>
              </React.Fragment>
            );
          })}
          <span className="side-fill" />
          <DownloadCard onOpen={openModel} />
          <div className="side-foot">
            <button
              className="navbtn"
              onClick={() => onRoute({ kind: "settings", group: "shortcuts" })}
            >
              <NavGlyph name="settings" />
              <span>{t("shell.settings")}</span>
              <span className="badge side-key" aria-hidden="true">
                {os === "macos" ? "⌘," : "Ctrl+,"}
              </span>
            </button>
          </div>
        </>
      ) : (
        <>
          <button
            className="navbtn"
            style={{ marginBottom: 6 }}
            onClick={() => {
              onQuery("");
              onExitSettings();
            }}
          >
            <ActionGlyph name="back" className="ai flipx" />
            <span>{t("shell.back")}</span>
          </button>
          <label className="sfield" style={{ margin: "0 2px 10px" }}>
            <ActionGlyph name="search" style={{ color: "var(--ink3)" }} />
            <input
              ref={searchRef}
              placeholder={t("home.searchWord")}
              aria-label={t("shell.settingsSearch")}
              value={query}
              onChange={(e) => onQuery(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Escape" && query) {
                  e.stopPropagation();
                  onQuery("");
                }
              }}
            />
            {query ? (
              <button
                type="button"
                className="sfield-clear"
                aria-label={t("common.clear")}
                onClick={() => {
                  onQuery("");
                  searchRef.current?.focus();
                }}
              >
                <ActionGlyph name="close" />
              </button>
            ) : (
              <span className="hint">
                {t(
                  os === "macos" ? "shell.searchKey" : "home.searchKeyWindows",
                )}
              </span>
            )}
          </label>
          {groups.map((group) => {
            const on =
              !query && route.kind === "settings" && route.group === group;
            return (
              <button
                key={group}
                className={`navbtn small${GROUP_BREAKS.includes(group) ? " apart-line" : ""}`}
                aria-current={on ? "page" : undefined}
                onClick={() => {
                  onQuery("");
                  onRoute({ kind: "settings", group });
                }}
              >
                <NavGlyph name={GROUP_GLYPH[group]} on={on} />
                <span>{t(`shell.groups.${group}`)}</span>
              </button>
            );
          })}
          <span className="side-fill" />
          <DownloadCard onOpen={openModel} />
        </>
      )}
    </nav>
  );
};
