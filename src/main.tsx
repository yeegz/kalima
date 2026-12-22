import React from "react";
import ReactDOM from "react-dom/client";
import { platform } from "@tauri-apps/plugin-os";
import App from "./App";
import { installCompatShims } from "./lib/compat";
import {
  applyTheme,
  getStoredTheme,
  syncThemeFromSettings,
} from "./lib/utils/theme";
import {
  applyLook,
  applyStoredLook,
  lookOf,
  syncLookFromSettings,
} from "./lib/utils/look";
import { useSettingsStore } from "./stores/settingsStore";

installCompatShims();

// Set platform before render so CSS can scope per-platform (e.g. scrollbar styles)
document.documentElement.dataset.platform = platform();

// Apply the last-known theme synchronously before render to avoid a flash of
// the wrong palette, then reconcile with the persisted setting once it loads.
applyTheme(getStoredTheme());
syncThemeFromSettings();
applyStoredLook();
syncLookFromSettings();
// A choice in Settings shows at once: the theme and the colours are on the
// page's root, out of React's reach.
useSettingsStore.subscribe(({ settings }, { settings: before }) => {
  if (!settings || settings === before) return;
  if (settings.theme !== before?.theme) applyTheme(settings.theme ?? "system");
  const look = lookOf(settings);
  if (JSON.stringify(look) !== JSON.stringify(lookOf(before))) applyLook(look);
});

// Initialize i18n
import "./i18n";

// Initialize model store (loads models and sets up event listeners)
import { useModelStore } from "./stores/modelStore";
import { useNoticeStore } from "./stores/noticeStore";
import { useTranscriptionJobsStore } from "./stores/transcriptionJobsStore";
useModelStore.getState().initialize();
useTranscriptionJobsStore.getState().initialize();
useNoticeStore.getState().initialize();

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
