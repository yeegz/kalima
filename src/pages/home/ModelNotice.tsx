import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { ActionGlyph } from "@/components/shell/Glyph";
import { useModelRouting } from "@/hooks/useModelRouting";
import { languageList } from "@/lib/constants/languages";
import { formatSize } from "@/lib/models/rating";
import { motionMs } from "@/lib/utils/motion";

/** How long "<language> is ready" stays before it folds away. */
const READY_MS = 4700;
/** The fold (board .fold.out, --dur-pop), then it's gone. */
const foldMs = () => motionMs("--dur-pop", 220) + 20;

/**
 * Home's model notice (main-window board, modelNote): one of your languages
 * can't be dictated until its model is on this Mac. It offers the download,
 * follows it (Pause / Resume), then says the language is ready and folds its
 * height away so the list below slides up. Clicking it opens Models on that
 * model. Renders nothing when every language has its model.
 */
export const ModelNotice: React.FC<{ onOpenModel: (id: string) => void }> = ({
  onOpenModel,
}) => {
  const { t, i18n } = useTranslation();
  const ui = i18n.language;
  const routing = useModelRouting();
  const { languages, targets, byId, phaseOf, languagesOf } = routing;

  const missing = languages.filter((code) => {
    const id = targets[code];
    return !!id && byId.has(id) && phaseOf(id).phase !== "ready";
  });
  const targetId = targets[missing[0]] ?? undefined;
  const affected = missing.filter((code) => targets[code] === targetId);
  const target = targetId ? byId.get(targetId) : undefined;
  const phase = targetId ? phaseOf(targetId) : undefined;
  const going =
    phase?.phase === "downloading" || phase?.phase === "paused"
      ? phase
      : undefined;

  // A model that was downloading here and has landed: say it's ready.
  const [ready, setReady] = useState<{ id: string; out: boolean } | null>(null);
  const wasGoing = useRef<string | undefined>(undefined);
  useEffect(() => {
    const prev = wasGoing.current;
    if (prev && prev !== (going ? targetId : undefined)) {
      if (phaseOf(prev).phase === "ready") setReady({ id: prev, out: false });
    }
    wasGoing.current = going ? targetId : undefined;
  }, [going, targetId, phaseOf]);

  useEffect(() => {
    if (!ready || ready.out) return;
    const fold = window.setTimeout(
      () => setReady((r) => (r ? { ...r, out: true } : r)),
      READY_MS,
    );
    const gone = window.setTimeout(() => setReady(null), READY_MS + foldMs());
    return () => {
      window.clearTimeout(fold);
      window.clearTimeout(gone);
    };
    // Keyed on the model only, so the fold doesn't restart the clock.
  }, [ready?.id]);

  if (target && phase) {
    const names = languageList(affected, ui);
    const count = affected.length;
    const size = formatSize(target.sizeMib, ui);
    const paused = going?.phase === "paused";
    const pct = going?.pct ?? 0;
    return (
      <div className="fold">
        <div className={`model-note${paused ? " paused" : ""}`} role="status">
          <span className="model-note-ic">
            <ActionGlyph name="download" />
          </span>
          <button
            className="model-note-text"
            onClick={() => onOpenModel(target.id)}
          >
            <b>
              {going
                ? t("models.notice.getting", { languages: names })
                : t("models.notice.needs", { languages: names, count })}
            </b>
            <span>
              {!going
                ? t("models.notice.needsSub", { model: target.name, size })
                : paused
                  ? t("models.notice.pausedSub", { model: target.name, pct })
                  : t("models.notice.gettingSub", {
                      model: target.name,
                      pct,
                      size,
                    })}
            </span>
            {going && (
              <span
                className="track"
                role="progressbar"
                aria-valuenow={pct}
                aria-valuemin={0}
                aria-valuemax={100}
                aria-label={target.name}
              >
                <span style={{ "--p": pct / 100 } as React.CSSProperties} />
              </span>
            )}
          </button>
          <button
            className="btn secondary sm"
            onClick={() =>
              !going
                ? routing.download(target.id)
                : paused
                  ? routing.resume(target.id)
                  : routing.pause(target.id)
            }
          >
            <ActionGlyph name={going && !paused ? "pause" : "download"} />
            {!going
              ? t("models.notice.download")
              : paused
                ? t("models.detail.resume")
                : t("models.detail.pause")}
          </button>
        </div>
      </div>
    );
  }

  const done = ready ? byId.get(ready.id) : undefined;
  if (!ready || !done) return null;
  const usedBy = languagesOf(done.id);
  return (
    <div className={`fold${ready.out ? " out" : ""}`}>
      <div className="model-note ready" role="status">
        <span className="model-note-ic">
          <ActionGlyph name="check" />
        </span>
        <button
          className="model-note-text"
          onClick={() => onOpenModel(done.id)}
        >
          <b>
            {usedBy.length
              ? t("models.notice.ready", {
                  languages: languageList(usedBy, ui),
                  count: usedBy.length,
                })
              : t("models.notice.onMac", { model: done.name })}
          </b>
          <span>
            {usedBy.length
              ? t("models.notice.readySub", { model: done.name })
              : t("models.notice.pickIt")}
          </span>
        </button>
      </div>
    </div>
  );
};
