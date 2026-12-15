import { create } from "zustand";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { areModelsLocked } from "@/stores/transcriptionJobsStore";
import { notify } from "@/stores/noticeStore";
import i18n from "@/i18n";

export type UpdateStatus =
  | "idle"
  | "checking"
  | "up-to-date"
  | "available"
  | "downloading"
  | "installing"
  | "error"
  | "offline";

export type UpdateErrorKind =
  | "offline"
  | "timeout"
  | "invalid_metadata"
  | "endpoint"
  | "busy"
  | null;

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
  /** Download, verify, install, and relaunch the available update. Refuses if a transcription is active. */
  installAvailableUpdate: () => Promise<void>;
  /** Suppress repeated automatic notifications for the currently available version. */
  dismissVersion: (version: string) => void;
}

export const useUpdaterStore = create<UpdaterState>((set, get) => ({
  status: "idle",
  availableUpdate: null,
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
        set({
          status: "available",
          availableUpdate: update,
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
    const { availableUpdate, status } = get();
    if (
      !availableUpdate ||
      status === "downloading" ||
      status === "installing"
    ) {
      return;
    }

    // Never interrupt an active transcription job.
    if (areModelsLocked()) {
      set({
        errorKind: "busy",
        errorMessage:
          "Wait for the active transcription to finish before updating.",
      });
      // The update notice has already closed: say why nothing happened.
      notify({ title: i18n.t("errors.updateBusy") });
      return;
    }

    // Never attempt to overwrite an externally managed Linux package (.deb, .rpm, Flatpak, Nix, Snap).
    try {
      const { commands } = await import("@/bindings");
      const mode = await commands.getUpdateInstallMode();
      if (typeof mode === "object" && "package_manager" in mode) {
        set({
          status: "error",
          errorKind: "endpoint",
          errorMessage: `Kalima is managed by ${mode.package_manager.manager}. Update through your package manager instead.`,
        });
        return;
      }
    } catch {
      // Proceed with standard Tauri updater if install-mode detection is unavailable.
    }

    set({
      status: "downloading",
      downloadProgress: null,
      errorKind: null,
      errorMessage: null,
    });

    let total = 0;
    let downloaded = 0;
    try {
      await availableUpdate.downloadAndInstall((event) => {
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
          set({ status: "installing", downloadProgress: 100 });
        }
      });
      set({ status: "installing", downloadProgress: 100 });
      await relaunch();
    } catch (err) {
      const kind = classifyUpdateError(err);
      set({
        status: kind === "offline" ? "offline" : "error",
        errorKind: kind,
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
