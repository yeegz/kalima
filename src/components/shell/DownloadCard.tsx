import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useModelStore } from "@/stores/modelStore";
import { motionMs } from "@/lib/utils/motion";
import { ActionGlyph } from "./Glyph";

/** How long the finished card holds before it leaves; it leaves in --dur-quick. */
const DONE_HOLD_MS = 1400;

/**
 * The download card at the foot of the sidebar, on every page (main-window
 * board, dlCard). Shows the active download with Pause, a paused one with
 * Resume ("+N" when there are more), then "On your Mac" with a check when one
 * lands. Pausing stops the transfer and keeps the partial file; resuming
 * continues from it. A partial file on disk reads as paused after a restart.
 */
export const DownloadCard: React.FC<{ onOpen: (modelId: string) => void }> = ({
  onOpen,
}) => {
  const { t } = useTranslation();
  const models = useModelStore((s) => s.models);
  const downloading = useModelStore((s) => s.downloadingModels);
  const progress = useModelStore((s) => s.downloadProgress);
  const downloadModel = useModelStore((s) => s.downloadModel);
  const cancelDownload = useModelStore((s) => s.cancelDownload);

  // Paused this session (a stopped transfer with its partial file kept).
  const [paused, setPaused] = useState<Record<string, number>>({});
  const [done, setDone] = useState<{ id: string; out: boolean } | null>(null);
  const wasDownloading = useRef<Set<string>>(new Set());

  const byId = (id: string) => models.find((m) => m.id === id);

  // Spot a download that just finished: it left the set and is on disk.
  useEffect(() => {
    const now = new Set(Object.keys(downloading));
    for (const id of wasDownloading.current) {
      if (!now.has(id) && byId(id)?.is_downloaded) {
        setDone({ id, out: false });
        setPaused((p) => {
          const { [id]: _, ...rest } = p;
          return rest;
        });
      }
    }
    wasDownloading.current = now;
  }, [downloading, models]);

  useEffect(() => {
    if (!done || done.out) return;
    const a = window.setTimeout(
      () => setDone((d) => (d ? { ...d, out: true } : d)),
      DONE_HOLD_MS,
    );
    return () => window.clearTimeout(a);
  }, [done]);
  useEffect(() => {
    if (!done?.out) return;
    const b = window.setTimeout(
      () => setDone(null),
      motionMs("--dur-quick", 180),
    );
    return () => window.clearTimeout(b);
  }, [done]);

  const active = Object.keys(downloading);
  // Paused: stopped here this session, or any model with a partial file on
  // disk (it survives leaving the page and restarting the app).
  const onDiskPartial = models
    .filter((m) => m.partial_size > 0 && !m.is_downloaded)
    .map((m) => m.id);
  const pausedIds = [
    ...new Set([...Object.keys(paused), ...onDiskPartial]),
  ].filter((id) => !downloading[id] && !byId(id)?.is_downloaded);
  const partialPct = (id: string) => {
    const m = byId(id);
    return m && m.size_mb > 0
      ? Math.min(99, (m.partial_size / (m.size_mb * 1024 * 1024)) * 100)
      : 0;
  };
  const ids = [...active, ...pausedIds];

  if (done && byId(done.id) && !active.length) {
    const name = byId(done.id)!.name;
    return (
      <div
        className={`dl-card done${done.out ? " out" : ""}`}
        role="status"
        aria-label={t("shell.download.doneAria", { name })}
      >
        <button className="dl-card-text" onClick={() => onOpen(done.id)}>
          <b>{name}</b>
          <span>{t("shell.download.done")}</span>
        </button>
        <span className="dl-card-done">
          <ActionGlyph name="check" />
        </span>
        <span className="track">
          <span style={{ "--p": 1 } as React.CSSProperties} />
        </span>
      </div>
    );
  }
  if (!ids.length) return null;

  const id = active[0] ?? pausedIds[0];
  const isPaused = !downloading[id];
  const pct = Math.round(
    isPaused ? (paused[id] ?? partialPct(id)) : (progress[id]?.percentage ?? 0),
  );
  const name = byId(id)?.name ?? id;
  const more =
    ids.length > 1 ? t("shell.download.more", { count: ids.length - 1 }) : "";
  const line =
    (isPaused
      ? t("shell.download.paused", { pct })
      : t("shell.download.downloading", { pct })) + more;
  const actLabel = isPaused
    ? t("shell.download.resume", { name })
    : t("shell.download.pause", { name });

  const act = async () => {
    if (isPaused) {
      setPaused((p) => {
        const { [id]: _, ...rest } = p;
        return rest;
      });
      await downloadModel(id);
    } else {
      setPaused((p) => ({ ...p, [id]: pct }));
      await cancelDownload(id);
    }
  };

  return (
    <div className={`dl-card${isPaused ? " paused" : ""}`}>
      {/* Read out in 10 % steps, not every percent. */}
      <span className="sr-only" role="status">
        {`${name}: ${
          isPaused
            ? t("shell.download.paused", { pct })
            : t("shell.download.downloading", {
                pct: Math.floor(pct / 10) * 10,
              })
        }`}
      </span>
      <button className="dl-card-text" onClick={() => onOpen(id)}>
        <b>{name}</b>
        <span>{line}</span>
      </button>
      <button
        className="dl-card-btn"
        onClick={act}
        aria-label={actLabel}
        title={actLabel}
      >
        <ActionGlyph name={isPaused ? "download" : "pause"} />
      </button>
      <span className="track">
        <span style={{ "--p": pct / 100 } as React.CSSProperties} />
      </span>
    </div>
  );
};
