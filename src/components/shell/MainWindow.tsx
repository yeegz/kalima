import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { commands } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { useAutoUpdater } from "@/hooks/useAutoUpdater";
import { getLanguageDirection } from "@/lib/utils/rtl";
import SecureInputWarning from "@/components/SecureInputWarning";
import type { OnboardingStep } from "@/components/onboarding/onboardingStore";
import { HomePage } from "@/pages/home/HomePage";
import { ModelNotice } from "@/pages/home/ModelNotice";
import { StylesPage } from "@/pages/styles/StylesPage";
import { SessionsPage } from "@/pages/sessions/SessionsPage";
import { DictionaryPage } from "@/pages/dictionary/DictionaryPage";
import { ModelsPage } from "@/pages/models/ModelsPage";
import { SettingsPage } from "@/pages/settings/SettingsPage";
import { AppSidebar } from "./AppSidebar";
import { routeKey, type Route } from "./routes";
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
  const { i18n } = useTranslation();
  const { settings } = useSettings();
  const [route, setRoute] = useState<Route>({ kind: "page", page: "home" });
  const [query, setQuery] = useState("");
  useAppWindowFrame();
  useAutoUpdater();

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
      case "sessions":
        return <SessionsPage focus={route.focus} />;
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
