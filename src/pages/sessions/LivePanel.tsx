import React, { useEffect, useRef, useState } from "react";
import { Tooltip } from "@/components/ui/Tooltip";
import { useTranslation } from "react-i18next";
import { useOsType } from "@/hooks/useOsType";
import { commands, type Session } from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { ActionGlyph } from "@/components/shell/Glyph";
import { VoiceRibbon } from "./VoiceRibbon";
import { lineKey, LineWords } from "./Line";
import { VoiceNames } from "./Voices";
import { markNow, stopLive, useSessionStore } from "./sessionStore";
import {
  clock,
  personKey,
  sessionTitle,
  speakerOf,
  troubleText,
} from "./sessionFormat";

/**
 * The session being recorded: its clock, the voices in the room, the newest
 * words, a note for this moment, and Pause and Stop.
 */
export const LivePanel: React.FC<{
  session: Session;
  /** From the Sessions page: opens the session. Its own page has no such
      button and shows the whole transcript below. */
  onOpen?: () => void;
}> = ({ session, onOpen }) => {
  const { t } = useTranslation();
  const os = useOsType();
  const clockMs = useSessionStore((s) => s.clockMs);
  const [busy, setBusy] = useState(false);
  const [naming, setNaming] = useState<string | null>(null);
  const tailRef = useRef<HTMLDivElement>(null);
  // Two lanes only when both sides are recorded.
  const sides = session.system_audio;
  const paused = session.status === "paused";
  const segments = session.segments ?? [];
  // While a line is being corrected, it stays where it is.
  const [held, setHeld] = useState<number | null>(null);
  const from = held ?? Math.max(0, segments.length - 6);
  const shown = segments.slice(from);

  useEffect(() => {
    if (held != null) return;
    const el = tailRef.current;
    if (el) el.scrollTop = el.scrollHeight;
  }, [segments.length, held]);

  const act = async (
    run: () => Promise<{ status: string; error?: unknown }>,
  ) => {
    setBusy(true);
    const res = await run();
    setBusy(false);
    if (res.status === "error")
      notify({
        title: t("sessions.live.failed"),
        detail: troubleText(t, String(res.error)),
        level: "error",
      });
  };

  const stop = async () => {
    const res = await stopLive();
    if (res.status === "ok") onOpen?.();
    return res;
  };

  return (
    <section
      className="card k-live"
      data-kind={session.kind}
      data-state={session.status}
    >
      <div className="k-live-head">
        <div className="k-live-what">
          {/* Its own page has the title already. */}
          {onOpen && (
            <span className="k-live-title">
              <bdi>{sessionTitle(t, session)}</bdi>
            </span>
          )}
          <span
            className={onOpen ? "k-live-state" : "k-live-title"}
            key={session.status}
          >
            {paused ? t("sessions.live.paused") : t("sessions.live.recording")}
          </span>
        </div>
        <span className="k-live-clock" role="timer">
          {clock(clockMs)}
        </span>
      </div>

      <div className="k-live-room">
        {sides && (
          <div className="k-live-sides">
            <span className="k-spk-me">
              {session.room
                ? t("sessions.live.inRoom")
                : session.my_name || t("sessions.live.you")}
            </span>
            <span className="k-spk-others">{t("sessions.live.onCall")}</span>
          </div>
        )}
        <VoiceRibbon split={sides} state={paused ? "paused" : "live"} />
      </div>

      <VoiceNames session={session} naming={naming} onNaming={setNaming} />

      {session.warning && (
        <p className="k-live-warn" role="status">
          {troubleText(t, session.warning)}
          {session.warning === "call_silent" && os === "macos" && (
            <button
              type="button"
              className="btn sm"
              onClick={() => commands.openComputerSoundSettings()}
            >
              {t("onboarding.permissions.openSettings")}
            </button>
          )}
        </p>
      )}

      {onOpen && (
        <div className="k-live-tail" ref={tailRef} aria-live="polite">
          {segments.length === 0
            ? !paused && (
                <p className="k-live-wait">{t("sessions.live.waiting")}</p>
              )
            : shown.map((seg, i) => {
                const who = speakerOf(t, session, seg);
                const before = speakerOf(t, session, shown[i - 1]);
                return (
                  <div key={lineKey(seg)} className="k-live-line">
                    {who && who.name !== before?.name && (
                      // Named in the list above: this line soon moves off.
                      <button
                        type="button"
                        className={`k-spk ${who.tone}`}
                        onClick={() => setNaming(personKey(who))}
                      >
                        {who.name}
                      </button>
                    )}
                    <LineWords
                      session={session}
                      seg={seg}
                      onBusy={(on) => setHeld(on ? from : null)}
                      onNew={(next) =>
                        setNaming(
                          personKey({
                            speaker: seg.speaker,
                            voice: (next.voice_names ?? []).length,
                          }),
                        )
                      }
                    />
                  </div>
                );
              })}
        </div>
      )}

      <div className="k-live-acts">
        <MarkField />
        {onOpen && (
          <button type="button" className="btn secondary" onClick={onOpen}>
            {t("sessions.live.open")}
          </button>
        )}
        <button
          type="button"
          className="btn secondary"
          disabled={busy}
          onClick={() => act(() => commands.pauseSession(!paused))}
        >
          <ActionGlyph name={paused ? "play" : "pause"} />
          {paused ? t("sessions.live.resume") : t("sessions.live.pause")}
        </button>
        <button
          type="button"
          className="btn primary"
          disabled={busy}
          onClick={() => act(stop)}
        >
          <ActionGlyph name="stop" className="ai k-solid" />
          {t("sessions.live.stop")}
        </button>
      </div>
    </section>
  );
};

/**
 * A note for this very moment. Return with nothing typed marks the moment on
 * its own; the notes are told to cover it either way.
 */
const MarkField: React.FC = () => {
  const { t } = useTranslation();
  const text = useSessionStore((s) => s.draft);
  const setText = (draft: string) => useSessionStore.setState({ draft });
  const [marks, setMarks] = useState(0);
  const [said, setSaid] = useState(false);
  useEffect(() => {
    if (!marks) return;
    setSaid(true);
    const timer = setTimeout(() => setSaid(false), 1600);
    return () => clearTimeout(timer);
  }, [marks]);
  const mark = async () => {
    const res = await markNow();
    if (res.status === "ok") setMarks((n) => n + 1);
    else
      notify({
        title: t("sessions.live.failed"),
        detail: troubleText(t, res.error),
        level: "error",
      });
  };
  return (
    <form
      className="k-mark"
      onSubmit={(e) => {
        e.preventDefault();
        mark();
      }}
    >
      <input
        className="field"
        dir={text ? "auto" : undefined}
        value={text}
        placeholder={t("sessions.live.notePlaceholder")}
        aria-label={t("sessions.live.notePlaceholder")}
        onChange={(e) => setText(e.target.value)}
      />
      <Tooltip text={t("sessions.tips.mark")}>
        <button
          type="submit"
          className="k-mark-go"
          data-said={said || undefined}
          aria-label={t("sessions.live.mark")}
        >
          <span className="k-dia" key={marks} />
          <span
            className="k-mark-word"
            key={said ? "said" : "ask"}
            role="status"
          >
            {said ? t("sessions.live.marked") : t("sessions.live.markWord")}
          </span>
        </button>
      </Tooltip>
    </form>
  );
};

/** Where each step starts on the line, and how much of it is its own. */
const STEPS: Record<string, [number, number]> = {
  transcribing: [0.06, 0.5],
  voices: [0.56, 0.08],
  summarising: [0.64, 0.36],
};

/** Between Stop and the finished notes: what is happening, and how far. */
export const WritingUp: React.FC<{ session: Session }> = ({ session }) => {
  const { t } = useTranslation();
  const done = useSessionStore((s) => s.progress[session.id] ?? 0);
  const [from, share] = STEPS[session.status] ?? [0, 0];
  // A recording brought in has all its words still to come.
  const step =
    session.status === "transcribing" && session.id.endsWith("-file")
      ? "reading"
      : session.status;
  return (
    <section className="card k-writing" data-kind={session.kind} role="status">
      <span className="k-writing-line" key={step}>
        {t(`sessions.live.${step}`)}
      </span>
      <span className="k-writing-track" aria-hidden="true">
        <span
          style={{
            // Slid in, not stretched: its round end stays round.
            translate: `calc(${from + done * share - 1} * 100% * var(--k-dir, 1))`,
          }}
        />
      </span>
    </section>
  );
};
