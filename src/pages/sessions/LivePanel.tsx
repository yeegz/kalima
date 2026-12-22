import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands, type Session } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import type { Levels } from "./useLiveSession";
import { clock } from "./sessionFormat";

/** How loud a side is, 0 to 1, on a curve that suits speech. */
const loudness = (rms: number) => Math.min(1, Math.sqrt(rms) * 2.6);

/**
 * The session running: its clock, both sides' levels, the newest words, and
 * Pause / Stop. The card's light follows the voices in the room.
 */
export const LivePanel: React.FC<{
  session: Session;
  clockMs: number;
  levels: Levels;
  onOpen?: () => void;
}> = ({ session, clockMs, levels, onOpen }) => {
  const { t } = useTranslation();
  const [busy, setBusy] = useState(false);
  const tailRef = useRef<HTMLDivElement>(null);
  const capturing =
    session.status === "recording" || session.status === "paused";
  const meeting = session.kind === "meeting";
  const lvl = capturing
    ? Math.max(loudness(levels.me), loudness(levels.others))
    : 0;
  const segments = session.segments ?? [];
  const tail = segments.slice(-6);

  useEffect(() => {
    const el = tailRef.current;
    if (el) el.scrollTop = el.scrollHeight;
  }, [segments.length]);

  const state =
    session.status === "paused"
      ? t("sessions.live.paused")
      : session.status === "transcribing"
        ? t("sessions.live.transcribing")
        : session.status === "summarising"
          ? t("sessions.live.summarising")
          : t("sessions.live.recording");

  const act = async (run: () => Promise<unknown>) => {
    setBusy(true);
    await run();
    setBusy(false);
  };

  return (
    <section
      className="card k-live"
      data-state={session.status}
      style={{ "--lvl": lvl.toFixed(3) } as React.CSSProperties}
    >
      <div className="k-live-head">
        <div className="k-live-what">
          <span className="k-live-state">{state}</span>
          <span className="k-live-title" dir="auto">
            {session.title}
          </span>
        </div>
        <span className="k-live-clock">{clock(clockMs)}</span>
      </div>

      {capturing && (
        <div className="k-live-meters">
          <Meter label={t("sessions.live.you")} level={loudness(levels.me)} />
          {meeting && session.system_audio && (
            <Meter
              label={t("sessions.live.others")}
              level={loudness(levels.others)}
            />
          )}
        </div>
      )}

      {session.warning && (
        <p className="k-live-warn">{t("sessions.view.systemAudioWarning")}</p>
      )}

      <div className="k-live-tail" ref={tailRef} aria-live="polite">
        {tail.length === 0 ? (
          <p className="sub">{t("sessions.live.waiting")}</p>
        ) : (
          tail.map((seg) => (
            <p
              key={`${seg.start_ms}-${seg.speaker}`}
              className="k-live-line"
              dir="auto"
            >
              {meeting && (
                <span className={`k-spk k-spk-${seg.speaker}`}>
                  {seg.speaker === "me"
                    ? t("sessions.live.you")
                    : t("sessions.live.others")}
                </span>
              )}
              {seg.text}
            </p>
          ))
        )}
      </div>

      <div className="k-live-acts">
        {onOpen && (
          <button type="button" className="btn secondary" onClick={onOpen}>
            {t("sessions.live.open")}
          </button>
        )}
        {capturing && (
          <>
            <button
              type="button"
              className="btn secondary"
              disabled={busy}
              onClick={() =>
                act(() => commands.pauseSession(session.status !== "paused"))
              }
            >
              <ActionGlyph
                name={session.status === "paused" ? "play" : "pause"}
              />
              {session.status === "paused"
                ? t("sessions.live.resume")
                : t("sessions.live.pause")}
            </button>
            <button
              type="button"
              className="btn primary"
              disabled={busy}
              onClick={() => act(() => commands.stopSession())}
            >
              <ActionGlyph name="stop" />
              {t("sessions.live.stop")}
            </button>
          </>
        )}
      </div>
    </section>
  );
};

const Meter: React.FC<{ label: string; level: number }> = ({
  label,
  level,
}) => (
  <div className="k-meter">
    <span className="k-meter-label">{label}</span>
    <span className="k-meter-track" aria-hidden="true">
      <span
        className="k-meter-fill"
        style={{ transform: `scaleX(${Math.max(0.02, level)})` }}
      />
    </span>
  </div>
);
