import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { useSettings } from "@/hooks/useSettings";
import { notify, useNoticeStore } from "@/stores/noticeStore";

const UPDATE_NOTICE_KEY = "kalima-app-update";

/** Download, install, and relaunch a Tauri updater update. */
export async function installAppUpdate(
  update: Update,
  onProgress?: (pct: number) => void,
): Promise<void> {
  let total = 0;
  let downloaded = 0;
  await update.downloadAndInstall((event) => {
    if (event.event === "Started") {
      total = event.data.contentLength ?? 0;
      downloaded = 0;
      onProgress?.(0);
    } else if (event.event === "Progress") {
      downloaded += event.data.chunkLength;
      if (total > 0) {
        onProgress?.(Math.min(100, Math.round((downloaded / total) * 100)));
      }
    } else if (event.event === "Finished") {
      onProgress?.(100);
    }
  });
  await relaunch();
}

/**
 * Automatic update checks on startup (when enabled) plus the tray menu's
 * "Check for updates…" event. Surfaces an actionable notice to install and
 * relaunch when a newer signed release is published.
 */
export const useAutoUpdater = () => {
  const { t } = useTranslation();
  const { settings, updateChecksLocked } = useSettings();
  const checkedOnStart = useRef(false);
  const busy = useRef(false);

  const runCheck = async (manual: boolean) => {
    if (busy.current || updateChecksLocked) return;
    busy.current = true;
    try {
      const update = await check();
      if (update) {
        notify({
          key: UPDATE_NOTICE_KEY,
          title: t("kalimaSettings.about.available", {
            version: update.version,
          }),
          detail: update.body?.split("\n")[0]?.trim() || undefined,
          action: {
            label: t("footer.updateAvailableShort"),
            onClick: () => {
              useNoticeStore.getState().clearLocal(UPDATE_NOTICE_KEY);
              installAppUpdate(update).catch((err) => {
                console.error("Failed to install update:", err);
                notify({
                  title: t("kalimaSettings.about.checkFailed"),
                });
              });
            },
          },
        });
      } else if (manual) {
        notify({
          title: t("kalimaSettings.rows.updatesNow.detail"),
        });
      }
    } catch (err) {
      console.error("Update check failed:", err);
      if (manual) {
        notify({
          title: t("kalimaSettings.about.checkFailed"),
        });
      }
    } finally {
      busy.current = false;
    }
  };

  // Check once on startup when automatic updates are enabled.
  useEffect(() => {
    if (checkedOnStart.current) return;
    if (updateChecksLocked !== false) return;
    if (!settings?.update_checks_enabled) return;
    checkedOnStart.current = true;
    runCheck(false);
  }, [settings?.update_checks_enabled, updateChecksLocked]);

  // Respond to the tray menu's "Check for updates…" item.
  useEffect(() => {
    const unlisten = listen("check-for-updates", () => {
      runCheck(true);
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [updateChecksLocked]);
};
