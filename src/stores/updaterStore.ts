import { create } from "zustand";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

export type UpdateStatus =
  | "idle"
  | "checking"
  | "up-to-date"
  | "available"
  | "downloading"
  | "installing"
  | "error"
  | "offline";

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

function isLikelyOfflineError(err: unknown): boolean {
  if (typeof navigator !== "undefined" && navigator.onLine === false) {
    return true;
  }
  const msg = String(err ?? "").toLowerCase();
  return (
    msg.includes("network") ||
    msg.includes("dns") ||
    msg.includes("offline") ||
    msg.includes("failed to send request") ||
    msg.includes("connection refused") ||
    msg.includes("timed out")
  );
}

interface UpdaterState {
  status: UpdateStatus;
  availableUpdate: Update | null;
  availableVersion: string | null;
  releaseNotes: string | null;
  downloadProgress: number;
  lastCheckedAt: string | null;
  dismissedVersion: string | null;
  errorMessage: string | null;
  /** Run an update check. Manual checks always run; automatic checks respect the 24h cadence. */
  checkForUpdates: (opts: {
    manual: boolean;
    locked?: boolean;
  }) => Promise<Update | null>;
  /** Download, verify, install, and relaunch the available update. */
  installAvailableUpdate: () => Promise<void>;
  /** Suppress repeated automatic notifications for the currently available version. */
  dismissVersion: (version: string) => void;
}

export const useUpdaterStore = create<UpdaterState>((set, get) => ({
  status: "idle",
  availableUpdate: null,
  availableVersion: null,
  releaseNotes: null,
  downloadProgress: 0,
  lastCheckedAt: readStorage(LAST_CHECKED_KEY),
  dismissedVersion: readStorage(DISMISSED_VERSION_KEY),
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
        errorMessage: "No internet connection",
      });
      return null;
    }

    set({
      status: "checking",
      errorMessage: null,
    });

    try {
      const update = await check();
      const nowIso = new Date().toISOString();
      writeStorage(LAST_CHECKED_KEY, nowIso);

      if (update) {
        set({
          status: "available",
          availableUpdate: update,
          availableVersion: update.version,
          releaseNotes: update.body ?? null,
          lastCheckedAt: nowIso,
          errorMessage: null,
        });
        return update;
      }

      set({
        status: "up-to-date",
        availableUpdate: null,
        availableVersion: null,
        releaseNotes: null,
        lastCheckedAt: nowIso,
        errorMessage: null,
      });
      return null;
    } catch (err) {
      const offline = isLikelyOfflineError(err);
      set({
        status: offline ? "offline" : "error",
        errorMessage: err instanceof Error ? err.message : String(err),
      });
      return null;
    }
  },

  installAvailableUpdate: async () => {
    const { availableUpdate, status } = get();
    if (
      !availableUpdate ||
      status === "downloading" ||
      status === "installing"
    ) {
      return;
    }

    set({
      status: "downloading",
      downloadProgress: 0,
      errorMessage: null,
    });

    let total = 0;
    let downloaded = 0;
    try {
      await availableUpdate.downloadAndInstall((event) => {
        if (event.event === "Started") {
          total = event.data.contentLength ?? 0;
          downloaded = 0;
          set({ status: "downloading", downloadProgress: 0 });
        } else if (event.event === "Progress") {
          downloaded += event.data.chunkLength;
          const pct =
            total > 0
              ? Math.min(100, Math.round((downloaded / total) * 100))
              : 0;
          set({ status: "downloading", downloadProgress: pct });
        } else if (event.event === "Finished") {
          set({ status: "installing", downloadProgress: 100 });
        }
      });
      set({ status: "installing", downloadProgress: 100 });
      await relaunch();
    } catch (err) {
      set({
        status: isLikelyOfflineError(err) ? "offline" : "error",
        errorMessage: err instanceof Error ? err.message : String(err),
      });
      throw err;
    }
  },

  dismissVersion: (version: string) => {
    writeStorage(DISMISSED_VERSION_KEY, version);
    set({ dismissedVersion: version });
  },
}));
