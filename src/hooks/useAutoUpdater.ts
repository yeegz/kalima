import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { useSettings } from "@/hooks/useSettings";
import { notify, useNoticeStore } from "@/stores/noticeStore";
import { useUpdaterStore } from "@/stores/updaterStore";

const UPDATE_NOTICE_KEY = "kalima-app-update";
const PERIODIC_WAKE_MS = 6 * 60 * 60 * 1000;

/**
 * Coordinates automatic background update checks (24h cadence when enabled)
 * and the native tray/menu bar "Check for updates…" action through the
 * centralized `useUpdaterStore`.
 */
export const useAutoUpdater = () => {
  const { t } = useTranslation();
  const { settings, updateChecksLocked } = useSettings();
  const checkedOnStart = useRef(false);

  const surfaceUpdateNotice = (manual: boolean) => {
    const state = useUpdaterStore.getState();
    if (state.status === "available" && state.availableVersion) {
      if (!manual && state.dismissedVersion === state.availableVersion) {
        return;
      }
      const version = state.availableVersion;
      let installingFromNotice = false;
      notify({
        key: UPDATE_NOTICE_KEY,
        title: t("kalimaSettings.about.available", { version }),
        detail: state.releaseNotes?.split("\n")[0]?.trim() || undefined,
        onDismiss: () => {
          if (!installingFromNotice) {
            useUpdaterStore.getState().dismissVersion(version);
          }
        },
        action: {
          label: t("footer.updateAvailableShort"),
          onClick: () => {
            installingFromNotice = true;
            useNoticeStore.getState().clearLocal(UPDATE_NOTICE_KEY);
            useUpdaterStore
              .getState()
              .installAvailableUpdate()
              .catch((err) => {
                console.error("Failed to install update:", err);
                notify({
                  title: t("kalimaSettings.about.checkFailed"),
                });
              });
          },
        },
      });
    } else if (manual) {
      if (state.status === "up-to-date") {
        notify({ title: t("kalimaSettings.rows.updatesNow.detail") });
      } else if (state.status === "offline" || state.status === "error") {
        notify({ title: t("kalimaSettings.about.checkFailed") });
      }
    }
  };

  // Automatic check once on startup (respecting 24h cadence) + lightweight 6h timer.
  useEffect(() => {
    if (updateChecksLocked !== false) return;
    if (!settings?.update_checks_enabled) return;

    const runAuto = async () => {
      await useUpdaterStore
        .getState()
        .checkForUpdates({ manual: false, locked: false });
      surfaceUpdateNotice(false);
    };

    if (!checkedOnStart.current) {
      checkedOnStart.current = true;
      runAuto();
    }

    const timer = window.setInterval(runAuto, PERIODIC_WAKE_MS);
    return () => window.clearInterval(timer);
  }, [settings?.update_checks_enabled, updateChecksLocked]);

  // Respond to the tray / menu bar "Check for updates…" item (works even when auto-checks are off).
  useEffect(() => {
    const unlisten = listen("check-for-updates", async () => {
      await useUpdaterStore
        .getState()
        .checkForUpdates({ manual: true, locked: updateChecksLocked === true });
      surfaceUpdateNotice(true);
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [updateChecksLocked]);
};
