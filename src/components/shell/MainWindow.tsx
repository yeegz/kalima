import React, { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { commands, type SessionKind } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { useAutoUpdater } from "@/hooks/useAutoUpdater";
import { getLanguageDirection } from "@/lib/utils/rtl";
import SecureInputWarning from "@/components/SecureInputWarning";
import type { OnboardingStep } from "@/components/onboarding/onboardingStore";
import { HomePage } from "@/pages/home/HomePage";
import { ModelNotice } from "@/pages/home/ModelNotice";
import { StylesPage } from "@/pages/styles/StylesPage";
import { SessionsPage } from "@/pages/sessions/SessionsPage";
import {
  onNotesReady,
  stopLive,
  useSessionStore,
} from "@/pages/sessions/sessionStore";
import { lastKind, startNow } from "@/pages/sessions/startSession";
import { sessionTitle } from "@/pages/sessions/sessionFormat";
import { notify } from "@/stores/noticeStore";
import { DictionaryPage } from "@/pages/dictionary/DictionaryPage";
import { ModelsPage } from "@/pages/models/ModelsPage";
import { SettingsPage } from "@/pages/settings/SettingsPage";
import { AppSidebar } from "./AppSidebar";
import {
  KIND_PAGE,
  MAIN_PAGES,
  routeKey,
  type MainPage,
  type Route,
} from "./routes";
import { NavigationContext } from "./navigation";
import "./shell.css";
import "./board.css";

/** Ask the backend for the main window's frame (980 × 680, title hidden). */
export const useAppWindowFrame = () => {
  useEffect(() => {
    commands.setMainWindowMode("app").catch(() => {});
  }, []);
};

/**
 * The main window after onboarding (main-window board): sidebar plus one page.
 * Opens on Home. Nothing here owns data; each page reads its own stores.
 */
export const MainWindow: React.FC<{
  onPreviewOnboarding: (step: OnboardingStep) => void;
  onRunOnboarding: () => void;
  onRunModelMigration: () => void;
  /** Set by the file drop overlay: jump to Home, where new history shows. */
  routeRequest?: Route | null;
}> = ({
  onPreviewOnboarding,
  onRunOnboarding,
  onRunModelMigration,
  routeRequest,
}) => {
  const { t, i18n } = useTranslation();
  const { settings } = useSettings();
  const [route, setRouteRaw] = useState<Route>({ kind: "page", page: "home" });
  const lastPageRef = useRef<MainPage>("home");
  const setRoute = useCallback((next: Route) => {
    if (next.kind === "page") lastPageRef.current = next.page;
    setRouteRaw(next);
  }, []);
  const exitSettings = useCallback(() => {
    setRouteRaw({ kind: "page", page: lastPageRef.current });
  }, []);
  const [query, setQuery] = useState("");
  useAppWindowFrame();
  useAutoUpdater();

  // Standard desktop navigation shortcuts: ⌘, for Settings, ⌘1–⌘7 for sections.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!(e.metaKey || e.ctrlKey) || e.altKey || e.shiftKey) return;
      const el = e.target as HTMLElement | null;
      if (
        el &&
        (el.tagName === "INPUT" ||
          el.tagName === "TEXTAREA" ||
          el.isContentEditable ||
          el.closest("[data-capturing-shortcut]"))
      ) {
        return;
      }
      if (e.key === ",") {
        e.preventDefault();
        setRouteRaw((cur) =>
          cur.kind === "settings"
            ? { kind: "page", page: lastPageRef.current }
            : { kind: "settings", group: "shortcuts" },
        );
        return;
      }
      const idx = Number(e.key) - 1;
      if (idx >= 0 && idx < MAIN_PAGES.length && /^[1-9]$/.test(e.key)) {
        e.preventDefault();
        const page = MAIN_PAGES[idx];
        lastPageRef.current = page;
        setRouteRaw({ kind: "page", page });
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  useEffect(() => {
    if (routeRequest) setRoute(routeRequest);
  }, [routeRequest]);

  useEffect(() => {
    const off = listen("open-settings", () => {
      setRoute({ kind: "settings", group: "shortcuts" });
    });
    return () => {
      off.then((fn) => fn());
    };
  }, []);

  // "Open Kalima" in the menu bar goes to Home. Words that aren't saved yet
  // (an entry being written, a style being changed) would be lost by leaving,
  // so the window opens on them instead.
  useEffect(() => {
    const off = listen("open-home", () => {
      if (document.querySelector("[data-unsaved]")) return;
      setQuery("");
      setRoute({ kind: "page", page: "home" });
    });
    return () => {
      off.then((fn) => fn());
    };
  }, [setRoute]);

  // From the menu bar or the shortcut: start this kind, or stop what runs.
  useEffect(() => {
    const off = listen<SessionKind | null>(
      "record-session",
      async ({ payload }) => {
        const { live } = useSessionStore.getState();
        const kind = live?.kind ?? payload ?? lastKind();
        if (!live) await startNow(t, kind);
        else if (!payload) await stopLive();
        setRoute({ kind: "page", page: KIND_PAGE[kind] });
      },
    );
    return () => {
      off.then((fn) => fn());
    };
  }, [t]);

  // Notes take a while: whoever went to do something else is told.
  useEffect(
    () =>
      onNotesReady((session) =>
        notify({
          title: t("sessions.view.ready"),
          detail: sessionTitle(t, session),
          action: {
            label: t("sessions.view.open"),
            onClick: () =>
              setRoute({
                kind: "page",
                page: KIND_PAGE[session.kind],
                focus: session.id,
              }),
          },
        }),
      ),
    [t],
  );

  const page = (() => {
    if (route.kind === "settings") {
      return (
        <SettingsPage
          group={route.group}
          query={query}
          onPreviewOnboarding={onPreviewOnboarding}
          onRunOnboarding={onRunOnboarding}
          onRunModelMigration={onRunModelMigration}
        />
      );
    }
    switch (route.page) {
      case "home":
        return (
          <HomePage
            notice={
              <ModelNotice
                onOpenModel={(id) =>
                  setRoute({ kind: "page", page: "models", focus: id })
                }
              />
            }
          />
        );
      case "meetings":
        return <SessionsPage key="meeting" kind="meeting" visit={route} />;
      case "lectures":
        return <SessionsPage key="lecture" kind="lecture" visit={route} />;
      case "notes":
        return <SessionsPage key="note" kind="note" visit={route} />;
      case "styles":
        return <StylesPage focus={route.focus} />;
      case "dictionary":
        return <DictionaryPage focus={route.focus} />;
      case "models":
        return (
          <ModelsPage
            focus={route.focus}
            onChangeLanguages={() =>
              setRoute({ kind: "settings", group: "languages" })
            }
          />
        );
    }
  })();

  return (
    <NavigationContext.Provider value={setRoute}>
      <div
        className="kalima-app select-none cursor-default"
        dir={getLanguageDirection(i18n.language)}
        style={textSizeStyle(settings?.text_size)}
      >
        <AppSidebar
          route={route}
          onRoute={setRoute}
          onExitSettings={exitSettings}
          query={query}
          onQuery={setQuery}
          showDebug={settings?.debug_mode ?? false}
        />
        <main className="main">
          <div className="main-drag" data-tauri-drag-region />
          <SecureInputWarning />
          <React.Fragment key={routeKey(route)}>{page}</React.Fragment>
        </main>
      </div>
    </NavigationContext.Provider>
  );
};

/** App > Text size: the whole window scales, so spacing grows with the type. */
const TEXT_ZOOM = { default: 1, large: 1.08, larger: 1.16 } as const;

function textSizeStyle(size: keyof typeof TEXT_ZOOM | undefined) {
  const zoom = TEXT_ZOOM[size ?? "default"] ?? 1;
  if (zoom === 1) return undefined;
  // `zoom` scales viewport units too, so the height is divided back.
  return { zoom, height: `calc(100vh / ${zoom})` };
}
