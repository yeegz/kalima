import React, { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import KalimaMark from "@/components/icons/KalimaMark";
import { useModelStore } from "@/stores/modelStore";
import { useOsType } from "@/hooks/useOsType";
import { ActionGlyph, NavGlyph } from "./Glyph";
import { DownloadCard } from "./DownloadCard";
import {
  GROUP_GLYPH,
  MAIN_PAGES,
  PAGE_GLYPH,
  SETTINGS_GROUPS,
  type Route,
  type SettingsGroupId,
} from "./routes";

interface AppSidebarProps {
  route: Route;
  onRoute: (route: Route) => void;
  /** Settings search text; groups filter on it in the settings page. */
  query: string;
  onQuery: (q: string) => void;
  showDebug: boolean;
}

/**
 * The main window's sidebar (main-window board, `.side`): mark and wordmark,
 * Home / Styles / Dictionary / Models, the download card and Settings at the
 * foot. In Settings it becomes "‹ Kalima", a search field (⌘F) and the groups.
 */
export const AppSidebar: React.FC<AppSidebarProps> = ({
  route,
  onRoute,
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
          {MAIN_PAGES.map((page) => {
            const on = route.kind === "page" && route.page === page;
            return (
              <button
                key={page}
                className="navbtn"
                aria-current={on ? "page" : undefined}
                onClick={() => onRoute({ kind: "page", page })}
              >
                <NavGlyph name={PAGE_GLYPH[page]} on={on} />
                <span>{t(`shell.pages.${page}`)}</span>
                {page === "models" && modelsBadge && (
                  <span className="badge">{modelsBadge}</span>
                )}
              </button>
            );
          })}
          <span className="side-fill" />
          <DownloadCard onOpen={openModel} />
          <button
            className="navbtn"
            onClick={() => onRoute({ kind: "settings", group: "shortcuts" })}
          >
            <NavGlyph name="settings" />
            <span>{t("shell.settings")}</span>
          </button>
        </>
      ) : (
        <>
          <button
            className="navbtn"
            style={{ marginBottom: 6 }}
            onClick={() => {
              onQuery("");
              onRoute({ kind: "page", page: "home" });
            }}
          >
            <ActionGlyph name="back" className="ai flipx" />
            <span>{t("shell.back")}</span>
          </button>
          <label className="sfield" style={{ margin: "0 2px 10px" }}>
            <ActionGlyph name="search" style={{ color: "var(--ink3)" }} />
            <input
              ref={searchRef}
              placeholder={t("shell.settingsSearch")}
              aria-label={t("shell.settingsSearch")}
              value={query}
              onChange={(e) => onQuery(e.target.value)}
            />
            <span className="hint">
              {t(os === "macos" ? "shell.searchKey" : "home.searchKeyWindows")}
            </span>
          </label>
          {groups.map((group) => {
            const on =
              !query && route.kind === "settings" && route.group === group;
            return (
              <button
                key={group}
                className="navbtn small"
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
