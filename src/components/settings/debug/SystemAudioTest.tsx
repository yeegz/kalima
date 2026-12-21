import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import {
  commands,
  type ChannelReport,
  type SystemAudioTestReport,
} from "@/bindings";

const TEST_SECONDS = 10;

/**
 * Phase 0 of meetings: records the microphone and the sound the computer
 * plays side by side, saves both as WAVs and says what came through. It
 * proves system audio capture works on this machine before meetings use it.
 */
export const SystemAudioTest: React.FC = () => {
  const { t } = useTranslation();
  const [running, setRunning] = useState(false);
  const [report, setReport] = useState<SystemAudioTestReport | null>(null);
  const [error, setError] = useState<string | null>(null);

  const run = async () => {
    setRunning(true);
    setReport(null);
    setError(null);
    try {
      const result = await commands.runSystemAudioTest(TEST_SECONDS);
      if (result.status === "ok") setReport(result.data);
      else setError(result.error);
    } catch (e) {
      setError(String(e));
    } finally {
      setRunning(false);
    }
  };

  const line = (label: string, c: ChannelReport) => {
    if (c.error) {
      return t("settings.debug.systemAudioTest.channelFailed", {
        label,
        error: c.error,
      });
    }
    if (c.silent) {
      return t("settings.debug.systemAudioTest.channelSilent", {
        label,
        device: c.device ?? "",
      });
    }
    return t("settings.debug.systemAudioTest.channelOk", {
      label,
      device: c.device ?? "",
      seconds: c.seconds.toFixed(1),
      peak: Math.round(c.peak * 100),
    });
  };

  const firstPath = report?.system.path ?? report?.mic.path ?? null;

  return (
    <div className="p-4 space-y-2">
      <div className="flex justify-between items-center gap-2">
        <div>
          <p className="text-sm font-medium">
            {t("settings.debug.systemAudioTest.title")}
          </p>
          <p className="text-xs text-ink-3">
            {t("settings.debug.systemAudioTest.description")}
          </p>
        </div>
        <button
          type="button"
          onClick={run}
          disabled={running}
          className="px-2 py-1 text-sm font-semibold bg-wash border border-line-strong rounded cursor-pointer disabled:opacity-50 disabled:cursor-default whitespace-nowrap"
        >
          {t("settings.debug.systemAudioTest.run", { seconds: TEST_SECONDS })}
        </button>
      </div>
      {running && (
        <p className="text-sm" role="status">
          {t("settings.debug.systemAudioTest.running")}
        </p>
      )}
      {error !== null && (
        <p className="text-sm text-error">
          {t("settings.debug.systemAudioTest.failed", { error })}
        </p>
      )}
      {report !== null && (
        <div className="text-sm space-y-1">
          <p>{line(t("settings.debug.systemAudioTest.mic"), report.mic)}</p>
          <p>
            {line(t("settings.debug.systemAudioTest.system"), report.system)}
          </p>
          {report.system.silent && !report.system.error && (
            <p className="text-ink-3">
              {t("settings.debug.systemAudioTest.silentHint")}
            </p>
          )}
          {firstPath && (
            <button
              type="button"
              className="act"
              onClick={() => void revealItemInDir(firstPath)}
            >
              {t("settings.debug.systemAudioTest.showFiles")}
            </button>
          )}
        </div>
      )}
    </div>
  );
};
