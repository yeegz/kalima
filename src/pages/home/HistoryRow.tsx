import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands, type HistoryEntry } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { useNavigate } from "@/components/shell/navigation";
import { AudioPlayer } from "@/components/ui/AudioPlayer";
import { copyToClipboard } from "@/components/settings/history/clipboard";
import { useSettings } from "@/hooks/useSettings";
import { notify } from "@/stores/noticeStore";
import type { ActiveJobStatus } from "@/stores/transcriptionJobsStore";
import { AppIcon } from "./AppIcon";
import { LearnCorrection } from "./LearnCorrection";
import { saidText, shownText, writtenText } from "./homeModel";
import { useHomeFormat } from "./useHomeFormat";

const COPIED_MS = 1400;
/** "Fix a word" carries at most this much of a selection to Dictionary. */
const MAX_WORD = 60;

/** The board's "More" glyph: three dots. */
const MoreGlyph = () => (
  <svg className="ai" viewBox="0 0 16 16" aria-hidden="true">
    <path d="M3 8h.1M8 8h.1m4.9 0h.1" />
  </svg>
);

/** Copy with a check for a moment after. */
const useCopy = (text: string) => {
  const { t } = useTranslation();
  const [copied, setCopied] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout>>();
  useEffect(() => () => clearTimeout(timer.current), []);
  const copy = async () => {
    if (!text.trim()) return;
    if (!(await copyToClipboard(text))) {
      notify({ title: t("home.row.copyFailed") });
      return;
    }
    setCopied(true);
    clearTimeout(timer.current);
    timer.current = setTimeout(() => setCopied(false), COPIED_MS);
  };
  return { copied, copy };
};

interface HistoryRowProps {
  entry: HistoryEntry;
  /** Queued or being written in the background. */
  job?: ActiveJobStatus;
  open: boolean;
  details: boolean;
  /** Draw the hairline above (not on a group's first row or next to an open one). */
  line: boolean;
  onToggle: () => void;
  onToggleDetails: () => void;
  getAudioUrl: (fileName: string) => Promise<string | null>;
}

/**
 * One dictation in Home's history (main-window board, `.hitem`): app icon,
 * what Kalima wrote on one line, the app, the time and the clip length.
 * Copy shows on hover. Clicking opens it in place, lifted one layer, with
 * Copy, Paste again and More (what you said, Play, Use what I said, Fix a
 * word, the facts, Delete). A failed one says why and offers Try again.
 */
export const HistoryRow: React.FC<HistoryRowProps> = ({
  entry,
  job,
  open,
  details,
  line,
  onToggle,
  onToggleDetails,
  getAudioUrl,
}) => {
  const { t } = useTranslation();
  const f = useHomeFormat();
  const { getSetting } = useSettings();
  const canLearn = getSetting("learn_from_fixes") ?? true;
  const go = useNavigate();
  const text = shownText(entry);
  const writing = job !== undefined;
  const failed = !writing && text.trim() === "";
  const ok = !writing && !failed;
  const { copied, copy } = useCopy(text);
  const selection = useRef("");
  const detailControls = useRef<HTMLDivElement>(null);
  const [stopping, setStopping] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const [correction, setCorrection] = useState<string | null>(null);
  const correctionLink = useRef<HTMLButtonElement>(null);
  const deleteLink = useRef<HTMLButtonElement>(null);
  const confirmButton = useRef<HTMLButtonElement>(null);
  const said = saidText(entry);
  const wasEdited = writtenText(entry).trim() !== said.trim();

  useEffect(() => {
    if (confirming) confirmButton.current?.focus();
  }, [confirming]);

  const isFile = entry.source_name != null;
  const appName = entry.app_name ?? entry.source_name ?? null;
  const length = entry.duration_ms != null ? f.clip(entry.duration_ms) : null;

  let line1 = text;
  if (writing) {
    line1 =
      job.state === "queued"
        ? t("home.row.waiting")
        : job.percent > 0
          ? t("home.row.writingPercent", { percent: job.percent })
          : t("home.row.writing");
  } else if (failed) {
    line1 = length
      ? t("home.row.notWritten", { length })
      : t("home.row.notWrittenNoLength");
  }

  const facts = [
    {
      glyph: "clock" as const,
      label: t("home.row.recordedAt"),
      value: f.clock(entry.timestamp),
    },
    ...(length
      ? [{ glyph: "wave" as const, label: t("home.row.length"), value: length }]
      : []),
  ];

  const failReason = isFile
    ? t("home.row.fileNotWritten")
    : entry.model_name
      ? t("home.row.failReason", { model: entry.model_name })
      : t("home.row.failReasonNoModel");

  const swap = async () => {
    try {
      const result = await commands.setHistoryUseSaid(
        entry.id,
        !entry.use_said,
      );
      if (result.status === "error") throw new Error(result.error);
    } catch (error) {
      console.error("Failed to swap the text:", error);
      notify({ title: t("home.row.swapFailed") });
    }
  };

  const retry = async () => {
    try {
      setStopping(false);
      await commands.retryHistoryEntryTranscription(entry.id);
    } catch (error) {
      console.error("Failed to retry:", error);
      notify({ title: t("home.row.retryFailed") });
    }
  };

  const stop = async () => {
    setStopping(true);
    try {
      await commands.cancelHistoryEntryTranscription(entry.id);
    } catch (error) {
      console.error("Failed to stop transcription:", error);
      setStopping(false);
      notify({ title: t("home.row.stopFailed") });
    }
  };

  const remove = async () => {
    setDeleting(true);
    try {
      const result = await commands.deleteHistoryEntry(entry.id);
      if (result.status === "error") throw new Error(result.error);
    } catch (error) {
      console.error("Failed to delete entry:", error);
      notify({ title: t("home.row.deleteFailed") });
      setDeleting(false);
    }
  };
  const cancelDelete = () => {
    setConfirming(false);
    requestAnimationFrame(() => deleteLink.current?.focus());
  };

  // A selection in the row is the word to fix; read before the click clears it.
  const grabSelection = () => {
    const picked = window.getSelection();
    if (!picked || !detailControls.current?.contains(picked.anchorNode)) {
      selection.current = "";
      return;
    }
    selection.current = picked
      .toString()
      .trim()
      .split(/\n/)[0]
      .slice(0, MAX_WORD);
  };
  const fixWord = () =>
    go({
      kind: "page",
      page: "dictionary",
      focus: `add:${selection.current}`,
    });

  const tidied = !!entry.post_processed_text;
  const aiRequested =
    entry.post_process_requested ||
    tidied ||
    !!entry.post_process_prompt ||
    !!entry.tidied_by;
  const aiStatus: "enhanced" | "unchanged" | "fallback" | null = !ok
    ? null
    : tidied && wasEdited
      ? "enhanced"
      : tidied && !wasEdited
        ? "unchanged"
        : aiRequested
          ? "fallback"
          : null;
  const recorded = entry.model_id != null;
  const hasFacts =
    (ok && entry.processing_ms != null) ||
    recorded ||
    entry.model_name != null ||
    entry.sent_to_cloud != null;
  const left =
    entry.sent_to_cloud == null
      ? null
      : entry.sent_to_cloud
        ? t(tidied ? "home.row.leftCloud" : "home.row.leftCloudFailed", {
            provider: entry.tidied_by ?? "",
          })
        : entry.tidied_by
          ? t("home.row.leftNothingTidied")
          : t("home.row.leftNothing");

  return (
    <div>
      <div
        className="home-line"
        style={{ background: line ? "var(--line)" : "transparent" }}
      />
      <div className={`hitem home-row${open ? " open" : ""}`}>
        <div className="home-row-head">
          <button
            type="button"
            className="hrow"
            onClick={() => {
              setConfirming(false);
              setCorrection(null);
              onToggle();
            }}
            aria-expanded={open}
          >
            <AppIcon
              appId={entry.app_id}
              name={appName ?? t("home.row.unknownApp")}
              file={isFile}
            />
            <span className="home-row-body">
              <span
                dir="auto"
                className="home-row-text"
                style={{
                  color: ok ? "var(--ink)" : "var(--ink2)",
                  whiteSpace: open ? "pre-line" : "nowrap",
                }}
              >
                {line1}
              </span>
              <span className="history-meta">
                {appName && <span className="history-app">{appName}</span>}
                {aiStatus && (
                  <span
                    className={`history-ai-badge history-ai-${aiStatus}`}
                    title={
                      aiStatus === "enhanced"
                        ? entry.tidied_by
                          ? t("home.row.aiEnhancedBy", {
                              provider: entry.tidied_by,
                            })
                          : t("home.row.aiEnhanced")
                        : aiStatus === "unchanged"
                          ? t("home.row.aiOriginalKept")
                          : t("home.row.aiOriginalUsed")
                    }
                  >
                    {aiStatus === "enhanced" && (
                      <svg
                        className="history-ai-sparkle"
                        width="10"
                        height="10"
                        viewBox="0 0 16 16"
                        fill="currentColor"
                        aria-hidden="true"
                      >
                        <path d="M8 1.2L9.65 6.35L14.8 8L9.65 9.65L8 14.8L6.35 9.65L1.2 8L6.35 6.35Z" />
                      </svg>
                    )}
                    <span>
                      {aiStatus === "enhanced"
                        ? entry.style_name
                          ? entry.style_name
                          : t("home.row.aiEnhanced")
                        : aiStatus === "unchanged"
                          ? t("home.row.aiOriginalKept")
                          : t("home.row.aiOriginalUsed")}
                    </span>
                  </span>
                )}
                {facts.map((fact) => {
                  const tip = t("home.row.fact", {
                    label: fact.label,
                    value: fact.value,
                  });
                  return (
                    <span
                      key={fact.glyph}
                      className="history-fact"
                      title={tip}
                      aria-label={tip}
                    >
                      <ActionGlyph name={fact.glyph} />
                      <bdi>{fact.value}</bdi>
                    </span>
                  );
                })}
              </span>
            </span>
          </button>
          {ok && (
            <span className="rowacts">
              <button
                type="button"
                className="iconbtn"
                onClick={copy}
                title={copied ? t("home.row.copied") : t("home.row.copy")}
                aria-label={copied ? t("home.row.copied") : t("home.row.copy")}
              >
                <ActionGlyph name={copied ? "check" : "copy"} />
              </button>
            </span>
          )}
        </div>

        {open && (
          <div className="expand home-expand">
            {failed && (
              <div className="home-failed">
                <span className="home-failed-reason">{failReason}</span>
                <div className="home-failed-actions">
                  <button
                    type="button"
                    className="btn primary"
                    style={{ height: 30 }}
                    onClick={retry}
                  >
                    <ActionGlyph name="retry" />
                    {t("home.row.tryAgain")}
                  </button>
                  <button
                    type="button"
                    className="btn secondary"
                    style={{ height: 30 }}
                    onClick={() => go({ kind: "page", page: "models" })}
                  >
                    {t("home.row.otherModel")}
                  </button>
                </div>
              </div>
            )}
            <div className="history-actions">
              {ok && (
                <button
                  type="button"
                  className="btn secondary sm"
                  onClick={copy}
                >
                  <ActionGlyph name={copied ? "check" : "copy"} />
                  {copied ? t("home.row.copied") : t("home.row.copy")}
                </button>
              )}
              {writing && (
                <button
                  type="button"
                  className="act"
                  disabled={stopping}
                  onClick={stop}
                >
                  <ActionGlyph name="close" />
                  {t("home.row.stop")}
                </button>
              )}
              <button
                type="button"
                className="act history-more"
                aria-expanded={details}
                onClick={() => {
                  setConfirming(false);
                  setCorrection(null);
                  onToggleDetails();
                }}
              >
                <MoreGlyph />
                {details ? t("home.row.less") : t("home.row.more")}
              </button>
            </div>
            {details && (
              <div className="history-details" ref={detailControls}>
                {ok && (
                  <>
                    <div className="well">
                      <span className="wlabel">{t("home.row.youSaid")}</span>
                      <span
                        dir="auto"
                        className="history-original home-selectable"
                      >
                        {said}
                      </span>
                    </div>
                    <div className="history-actions">
                      <AudioPlayer
                        onLoadRequest={() => getAudioUrl(entry.file_name)}
                        compact
                        onPlaybackError={() =>
                          notify({ title: t("home.row.audioUnavailable") })
                        }
                        playLabel={t("home.row.play")}
                        pauseLabel={t("home.row.pause")}
                      />
                      {(wasEdited || entry.use_said) && (
                        <button type="button" className="act" onClick={swap}>
                          <ActionGlyph name="undo" />
                          {entry.use_said
                            ? t("home.row.useKalima")
                            : t("home.row.useMine")}
                        </button>
                      )}
                      <button
                        type="button"
                        className="act"
                        onPointerDown={grabSelection}
                        onKeyDown={grabSelection}
                        onClick={fixWord}
                      >
                        <ActionGlyph name="book" />
                        {t("home.row.fixWord")}
                      </button>
                      {canLearn && !isFile && (
                        <button
                          ref={correctionLink}
                          type="button"
                          className="act"
                          aria-expanded={correction !== null}
                          onPointerDown={grabSelection}
                          onKeyDown={grabSelection}
                          onClick={() =>
                            setCorrection((current) =>
                              current === null ? selection.current : null,
                            )
                          }
                        >
                          {t("home.correction.action")}
                        </button>
                      )}
                    </div>
                    {canLearn && correction !== null && (
                      <LearnCorrection
                        initial={correction}
                        onClose={() => {
                          setCorrection(null);
                          correctionLink.current?.focus();
                        }}
                      />
                    )}
                  </>
                )}
                {hasFacts && (
                  <div className="history-technical">
                    {ok && entry.processing_ms != null && (
                      <span>
                        <ActionGlyph name="bolt" />
                        <b>{t("home.row.processing")}</b>{" "}
                        <bdi>{f.processing(entry.processing_ms)}</bdi>
                      </span>
                    )}
                    {recorded && (
                      <span>
                        <b>{t("home.row.style")}</b>{" "}
                        <bdi>
                          {(tidied && entry.style_name) ||
                            t("home.row.justMyWords")}
                        </bdi>
                      </span>
                    )}
                    {entry.model_name && (
                      <span>
                        {tidied && entry.tidied_by
                          ? t("home.row.heardAndTidied", {
                              model: entry.model_name,
                              tidier: entry.tidied_by,
                            })
                          : t("home.row.heardBy", { model: entry.model_name })}
                      </span>
                    )}
                    {left && (
                      <span>
                        <b>{t("home.row.leftMac")}</b> {left}
                      </span>
                    )}
                  </div>
                )}
                <button
                  type="button"
                  className="act danger history-delete"
                  onClick={() => setConfirming(true)}
                  ref={deleteLink}
                  hidden={confirming}
                >
                  <ActionGlyph name="trash" />
                  {t("home.row.delete")}
                </button>
                {confirming && (
                  <div
                    role="group"
                    aria-label={t("home.row.delete")}
                    className="home-confirm"
                    onKeyDown={(event) => {
                      if (event.key === "Escape" && !deleting) {
                        event.stopPropagation();
                        cancelDelete();
                      }
                    }}
                  >
                    <span>
                      {t(
                        isFile
                          ? "home.row.deleteConfirmFile"
                          : "home.row.deleteConfirm",
                      )}
                    </span>
                    <button
                      type="button"
                      className="btn danger sm"
                      disabled={deleting}
                      onClick={remove}
                      ref={confirmButton}
                    >
                      <ActionGlyph name="trash" />
                      {t("home.row.delete")}
                    </button>
                    <button
                      type="button"
                      className="act"
                      disabled={deleting}
                      onClick={cancelDelete}
                    >
                      {t("home.row.cancel")}
                    </button>
                  </div>
                )}
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  );
};

/** A file still being read, before it's an entry. */
export const ReadingRow: React.FC<{ name: string; line: boolean }> = ({
  name,
  line,
}) => {
  const { t } = useTranslation();
  return (
    <div>
      <div
        className="home-line"
        style={{ background: line ? "var(--line)" : "transparent" }}
      />
      <div className="hitem home-row">
        <div className="home-row-head">
          <div className="hrow" role="status">
            <AppIcon appId={null} name={name} file />
            <span className="home-row-body">
              <span
                dir="auto"
                className="home-row-text"
                style={{ color: "var(--ink2)", whiteSpace: "nowrap" }}
              >
                {t("home.row.reading", { name })}
              </span>
            </span>
          </div>
        </div>
      </div>
    </div>
  );
};
