import React, { useRef } from "react";
import { useTranslation } from "react-i18next";
import { BYTES_PER_MB, formatModelSize } from "@/lib/utils/format";
import { useOnboardingStore } from "./onboardingStore";
import { G, Glyph } from "./icons";
import type { DownloadState, useOnboardingModels } from "./useOnboardingModels";
import type { CatalogModel } from "@/lib/models/catalog";

type Downloading = Extract<DownloadState, { state: "downloading" }>;

/** Formatters for a download's size, time left and speed. */
export const useDownloadWords = () => {
  const { t, i18n } = useTranslation();
  const bytes = (n: number) => formatModelSize(Math.max(n, 1) / BYTES_PER_MB);
  return {
    percent: (d: Downloading) => Math.min(99, Math.floor(d.progress * 100)),
    sizes: (d: Downloading, sizeMb: number | undefined) => ({
      done: bytes(d.downloaded),
      total: d.total > 0 ? bytes(d.total) : formatModelSize(sizeMb),
    }),
    time: (etaSeconds: number | null) => {
      if (etaSeconds == null) return null;
      const minutes = etaSeconds >= 60;
      return new Intl.NumberFormat(i18n.language, {
        style: "unit",
        unit: minutes ? "minute" : "second",
        unitDisplay: "short",
      }).format(Math.ceil(minutes ? etaSeconds / 60 : etaSeconds));
    },
    speed: (bytesPerSec: number | null) =>
      bytesPerSec == null
        ? null
        : t("modelSelector.downloadSpeed", {
            speed: (bytesPerSec / BYTES_PER_MB).toFixed(1),
          }),
  };
};

/**
 * Footer download status on Permissions and Shortcut:
 * "{model} · 42% · 12 s left" with a progress bar and Pause / Resume / Retry.
 * Only state changes are announced to screen readers, not every percent.
 */
export const DownloadStatus: React.FC<{
  models: ReturnType<typeof useOnboardingModels>;
  model: CatalogModel | undefined;
  onRetry?: () => void;
}> = ({ models, model, onRetry }) => {
  const { t } = useTranslation();
  const words = useDownloadWords();
  const preview = useOnboardingStore((s) => s.preview);
  const d = preview
    ? ({ state: "none" } as const)
    : models.downloadState(model);

  const loaded = useRef(false);
  if (
    d.state === "downloading" ||
    d.state === "checking" ||
    d.state === "paused"
  ) {
    loaded.current = true;
  }

  if (!model || d.state === "none" || (d.state === "ready" && !loaded.current))
    return null;

  const name = model.name;
  let line = "";
  let pct = 0;
  let showTrack = false;
  let action: React.ReactNode = null;
  let announce = "";

  switch (d.state) {
    case "downloading": {
      pct = words.percent(d);
      const time = words.time(d.etaSeconds);
      line = time
        ? t("onboarding.download.footerEta", { name, percent: pct, time })
        : t("onboarding.download.footerPct", { name, percent: pct });
      showTrack = true;
      announce = t("onboarding.download.downloading", { name });
      action = (
        <button
          type="button"
          className="text-action"
          onClick={() => models.pauseDownload(model)}
        >
          <Glyph d={G.pause} size={14} />
          {t("onboarding.download.pause")}
        </button>
      );
      break;
    }
    case "paused": {
      pct = Math.min(99, Math.round(d.progress * 100));
      line = t("onboarding.download.pausedAt", { name, percent: pct });
      showTrack = true;
      announce = line;
      action = (
        <button
          type="button"
          className="text-action"
          onClick={() => models.startDownload(model)}
        >
          <Glyph d={G.resume} size={14} />
          {t("onboarding.download.resume")}
        </button>
      );
      break;
    }
    case "checking": {
      pct = 100;
      line = t("onboarding.download.installing", { name });
      showTrack = true;
      announce = line;
      break;
    }
    case "failed": {
      line = t("onboarding.download.stopped", { name });
      announce = line;
      action = (
        <button
          type="button"
          className="text-action"
          onClick={() => (onRetry ? onRetry() : models.startDownload(model))}
        >
          <Glyph d={G.retry} size={14} />
          {t("onboarding.download.retry")}
        </button>
      );
      break;
    }
    case "ready": {
      line = t("onboarding.download.ready", { name });
      announce = line;
      break;
    }
  }

  return (
    <div className="download-status">
      <div>
        <span className="sr-only" role="status">
          {announce}
        </span>
        <div className="sub">{line}</div>
        {showTrack && (
          <span className="track" aria-hidden="true">
            <span style={{ "--p": pct / 100 } as React.CSSProperties} />
          </span>
        )}
      </div>
      {action}
    </div>
  );
};
