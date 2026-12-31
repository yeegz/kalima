import { create } from "zustand";
import {
  check,
  type DownloadEvent,
  type Update,
} from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { openUrl } from "@tauri-apps/plugin-opener";
import { areModelsLocked } from "@/stores/transcriptionJobsStore";
import { notify, useNoticeStore } from "@/stores/noticeStore";
import { PORTABLE_RELEASES_URL } from "@/components/update-checker/portableInstaller";
import { commands } from "@/bindings";
import i18n from "@/i18n";

export type UpdateStatus =
  | "idle"
  | "checking"
  | "up-to-date"
  | "available"
  | "downloading"
  | "installing"
  /** The check failed. */
  | "error"
  | "offline"
  | "install-failed";

export type UpdateErrorKind =
  | "offline"
  | "timeout"
  | "invalid_metadata"
  | "endpoint"
  | "busy"
  | null;

/** The one notice about updates: a new one takes the last one's place. */
export const UPDATE_NOTICE_KEY = "kalima-app-update";

const LAST_CHECKED_KEY = "kalima.updater.lastCheckedAt";
const DISMISSED_VERSION_KEY = "kalima.updater.dismissedVersion";
const AUTO_CHECK_INTERVAL_MS = 24 * 60 * 60 * 1000;

function readStorage(key: string): string | null {
  try {
    return typeof localStorage !== "undefined"
      ? localStorage.getItem(key)
      : null;
  } catch {
    return null;
  }
}

function writeStorage(key: string, value: string | null): void {
  try {
    if (typeof localStorage === "undefined") return;
    if (value === null) localStorage.removeItem(key);
    else localStorage.setItem(key, value);
  } catch {
    // Storage unavailable in restricted contexts.
  }
}

export function classifyUpdateError(err: unknown): UpdateErrorKind {
  if (typeof navigator !== "undefined" && navigator.onLine === false) {
    return "offline";
  }
  const msg = String(err ?? "").toLowerCase();
  if (msg.includes("timed out") || msg.includes("timeout")) {
    return "timeout";
  }
  if (
    msg.includes("network") ||
    msg.includes("dns") ||
    msg.includes("offline") ||
    msg.includes("failed to send request") ||
    msg.includes("connection refused")
  ) {
    return "offline";
  }
  if (
    msg.includes("signature") ||
    msg.includes("json") ||
    msg.includes("manifest") ||
    msg.includes("semver") ||
    msg.includes("invalid")
  ) {
    return "invalid_metadata";
  }
  return "endpoint";
}

interface UpdaterState {
  status: UpdateStatus;
  availableUpdate: Update | null;
  /** This copy came with a package manager (Flatpak, Snap, Nix) and can't replace
   * itself: an update is offered as a download instead. */
  managed: boolean;
  availableVersion: string | null;
  releaseNotes: string | null;
  /** `null` when contentLength is unknown (indeterminate progress); `0..100` when known. */
  downloadProgress: number | null;
  lastCheckedAt: string | null;
  dismissedVersion: string | null;
  errorKind: UpdateErrorKind;
  errorMessage: string | null;
  /** Run an update check. Manual checks always run; automatic checks respect the 24h cadence. */
  checkForUpdates: (opts: {
    manual: boolean;
    locked?: boolean;
  }) => Promise<Update | null>;
  /**
   * Download, verify, install, and relaunch the available update. Never cuts
   * off a dictation, a recording, a transcription or an open script: it says
   * so, and can be asked again. Says itself what went wrong; never throws.
   */
  installAvailableUpdate: () => Promise<void>;
  /** Suppress repeated automatic notifications for the currently available version. */
  dismissVersion: (version: string) => void;
}

/** Says what failed and offers the page to download the app from by hand. */
function tellInstallFailed(detail: string): void {
  notify({
    key: UPDATE_NOTICE_KEY,
    title: i18n.t("kalimaSettings.about.installFailed"),
    detail,
    action: {
      label: i18n.t("kalimaSettings.about.downloadPage"),
      onClick: () => {
        useNoticeStore.getState().clearLocal(UPDATE_NOTICE_KEY);
        void openUrl(PORTABLE_RELEASES_URL);
      },
    },
  });
}

/** Says that something is still going, and offers to install once it's over. */
function tellBusy(): void {
  notify({
    key: UPDATE_NOTICE_KEY,
    level: "warning",
    title: i18n.t("errors.updateBusy"),
    action: {
      label: i18n.t("kalimaSettings.about.install"),
      onClick: () => {
        useNoticeStore.getState().clearLocal(UPDATE_NOTICE_KEY);
        void useUpdaterStore.getState().installAvailableUpdate();
      },
    },
  });
}

/** Whether restarting now would cut something off. */
const busy = async () => areModelsLocked() || (await commands.updateMustWait());

const BUSY_CHECK_MS = 1000;

/** The update whose download is done: asked again, it only installs. */
let downloadedUpdate: Update | null = null;

export const useUpdaterStore = create<UpdaterState>((set, get) => ({
  status: "idle",
  availableUpdate: null,
  managed: false,
  availableVersion: null,
  releaseNotes: null,
  downloadProgress: null,
  lastCheckedAt: readStorage(LAST_CHECKED_KEY),
  dismissedVersion: readStorage(DISMISSED_VERSION_KEY),
  errorKind: null,
  errorMessage: null,

  checkForUpdates: async ({ manual, locked = false }) => {
    const state = get();
    if (locked) return null;
    if (
      state.status === "checking" ||
      state.status === "downloading" ||
      state.status === "installing"
    ) {
      return state.availableUpdate;
    }

    // Automatic checks respect a 24-hour cadence so we never hammer GitHub Releases.
    if (!manual && state.lastCheckedAt) {
      const elapsed = Date.now() - Date.parse(state.lastCheckedAt);
      if (Number.isFinite(elapsed) && elapsed < AUTO_CHECK_INTERVAL_MS) {
        return state.availableUpdate;
      }
    }

    if (typeof navigator !== "undefined" && navigator.onLine === false) {
      set({
        status: "offline",
        errorKind: "offline",
        errorMessage: "No internet connection",
      });
      return null;
    }

    set({
      status: "checking",
      errorKind: null,
      errorMessage: null,
    });

    try {
      const prev = get().availableUpdate;
      const update = await check();
      if (prev && prev !== update) {
        await prev.close().catch(() => {});
      }
      const nowIso = new Date().toISOString();
      // Only a check that found nothing waits a day: a found update lives in
      // memory, so after a restart the next check must find it again.
      if (!update) writeStorage(LAST_CHECKED_KEY, nowIso);

      if (update) {
        const mode = await commands
          .getUpdateInstallMode()
          .catch(() => "self_update" as const);
        set({
          status: "available",
          availableUpdate: update,
          managed: typeof mode === "object" && "package_manager" in mode,
          availableVersion: update.version,
          releaseNotes: update.body ?? null,
          downloadProgress: null,
          lastCheckedAt: nowIso,
          errorKind: null,
          errorMessage: null,
        });
        return update;
      }

      set({
        status: "up-to-date",
        availableUpdate: null,
        availableVersion: null,
        releaseNotes: null,
        downloadProgress: null,
        lastCheckedAt: nowIso,
        errorKind: null,
        errorMessage: null,
      });
      return null;
    } catch (err) {
      const kind = classifyUpdateError(err);
      set({
        status: kind === "offline" ? "offline" : "error",
        errorKind: kind,
        errorMessage: err instanceof Error ? err.message : String(err),
      });
      return null;
    }
  },

  installAvailableUpdate: async () => {
    const { availableUpdate, managed, status } = get();
    if (
      !availableUpdate ||
      status === "downloading" ||
      status === "installing"
    ) {
      return;
    }

    // Never overwrite what a package manager installed.
    if (managed) {
      void openUrl(PORTABLE_RELEASES_URL);
      return;
    }

    const wait = () => {
      set({ status: "available", errorKind: "busy", errorMessage: null });
      // The update notice has already closed: say why nothing happened.
      tellBusy();
    };

    set({
      status: "downloading",
      downloadProgress: null,
      errorKind: null,
      errorMessage: null,
    });

    let total = 0;
    let downloaded = 0;
    try {
      if (await busy()) return wait();
      const onDownload = (event: DownloadEvent) => {
        if (event.event === "Started") {
          total = event.data.contentLength ?? 0;
          downloaded = 0;
          set({
            status: "downloading",
            downloadProgress: total > 0 ? 0 : null,
          });
        } else if (event.event === "Progress") {
          downloaded += event.data.chunkLength;
          set({
            status: "downloading",
            downloadProgress:
              total > 0
                ? Math.min(100, Math.round((downloaded / total) * 100))
                : null,
          });
        } else if (event.event === "Finished") {
          set({ downloadProgress: 100 });
        }
      };
      if (downloadedUpdate !== availableUpdate) {
        await availableUpdate.download(onDownload);
        downloadedUpdate = availableUpdate;
      }
      // Something may have begun during the download. Installing ends the app
      // by itself on Windows, so this is the last moment to ask.
      if (await busy()) return wait();
      set({ status: "installing", downloadProgress: 100 });
      await availableUpdate.install();
      // The new version is in place; what began meanwhile may still finish.
      while (await busy())
        await new Promise((next) => setTimeout(next, BUSY_CHECK_MS));
      await relaunch();
    } catch (err) {
      console.error("Failed to install update:", err);
      const kind = classifyUpdateError(err);
      const errorMessage = err instanceof Error ? err.message : String(err);
      downloadedUpdate = null;
      set({ status: "install-failed", errorKind: kind, errorMessage });
      tellInstallFailed(errorMessage);
    }
  },

  dismissVersion: (version: string) => {
    writeStorage(DISMISSED_VERSION_KEY, version);
    set({ dismissedVersion: version });
  },
}));
