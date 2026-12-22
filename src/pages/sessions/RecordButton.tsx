import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import type { SessionKind } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { notify } from "@/stores/noticeStore";
import { Menu } from "./Menu";
import { startNow } from "./startSession";
import { stopLive, useSessionStore } from "./sessionStore";
import { clock, KIND_GLYPH, KINDS, troubleText } from "./sessionFormat";

/**
 * Record, from any page: pick what it is and the mic is open. While one runs
 * this is its clock, the way back to it, and Stop.
 */
export const RecordButton: React.FC<{
  onOpen: (kind: SessionKind) => void;
  /** The page has its own way to start. */
  quiet?: boolean;
}> = ({ onOpen, quiet }) => {
  const { t } = useTranslation();
  const live = useSessionStore((s) => s.live);
  const clockMs = useSessionStore((s) => s.clockMs);
  const [busy, setBusy] = useState(false);

  const start = async (kind: SessionKind) => {
    setBusy(true);
    if (await startNow(t, kind)) onOpen(kind);
    setBusy(false);
  };
  const stop = async () => {
    setBusy(true);
    const res = await stopLive();
    setBusy(false);
    if (res.status === "ok") return;
    notify({
      title: t("sessions.live.failed"),
      detail: troubleText(t, res.error),
      level: "error",
    });
  };

  if (live) {
    return (
      <div className="k-rec" data-kind={live.kind} data-state={live.status}>
        <button
          type="button"
          className="k-rec-open"
          onClick={() => onOpen(live.kind)}
        >
          <ActionGlyph name={KIND_GLYPH[live.kind]} />
          <span>{t(`sessions.start.kinds.${live.kind}`)}</span>
          <span className="k-rec-clock">{clock(clockMs)}</span>
        </button>
        <button
          type="button"
          className="k-rec-stop"
          aria-label={t("sessions.live.stop")}
          title={t("sessions.live.stop")}
          disabled={busy}
          onClick={stop}
        >
          <ActionGlyph name="stop" />
        </button>
      </div>
    );
  }
  return (
    <Menu
      label={t("sessions.start.record")}
      className="k-rec-go"
      quiet={quiet}
      disabled={busy}
      face={
        <>
          <ActionGlyph name="record" />
          <span>{t("sessions.start.record")}</span>
          <ActionGlyph name="down" className="ai k-rec-caret" />
        </>
      }
    >
      {(close) =>
        KINDS.map((kind) => (
          <button
            key={kind}
            type="button"
            role="menuitem"
            className="mitem k-rec-item"
            onClick={() => {
              close();
              start(kind);
            }}
          >
            <ActionGlyph name={KIND_GLYPH[kind]} />
            <span className="k-rec-item-text">
              <span className="k-rec-item-name">
                {t(`sessions.start.kinds.${kind}`)}
              </span>
              <span className="k-rec-item-line">
                {t(`sessions.start.kindLines.${kind}`)}
              </span>
            </span>
          </button>
        ))
      }
    </Menu>
  );
};
