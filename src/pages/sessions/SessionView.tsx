import React, { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands, type Point, type Session } from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { ActionGlyph } from "@/components/shell/Glyph";
import { AskBox } from "./AskBox";
import { LivePanel } from "./LivePanel";
import type { Levels } from "./useLiveSession";
import { clock, fullDate, KIND_GLYPH } from "./sessionFormat";

const DONE_KEY = "kalima.sessions.done.";

/**
 * One session: a brief at the top (the overview, then questions to ask it),
 * the notes as cards in the order a reader wants them, a timeline of
 * chapters beside the transcript, and Ask, scoped to this session. Every
 * time on a card or in an answer glides to that line of the transcript.
 */
export const SessionView: React.FC<{
  id: string;
  jumpTo: number | null;
  live: Session | null;
  clockMs: number;
  levels: Levels;
  onBack: () => void;
  onOpen: (id: string, at: number | null) => void;
  onDeleted: () => void;
}> = ({ id, jumpTo, live, clockMs, levels, onBack, onOpen, onDeleted }) => {
  const { t, i18n } = useTranslation();
  const [stored, setStored] = useState<Session | null>(null);
  const [rewriting, setRewriting] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [lit, setLit] = useState<number | null>(null);
  const transcriptRef = useRef<HTMLDivElement>(null);
  const session = live ?? stored;

  useEffect(() => {
    let alive = true;
    commands.getSession(id).then((res) => {
      if (alive && res.status === "ok") setStored(res.data);
    });
    return () => {
      alive = false;
    };
  }, [id, live?.status]);

  const jump = useCallback((atMs: number) => {
    const root = transcriptRef.current;
    if (!root) return;
    const lines = [...root.querySelectorAll<HTMLElement>("[data-at]")];
    // The line that was being spoken at that moment.
    let target = lines[0];
    for (const line of lines) {
      if (Number(line.dataset.at) <= atMs + 500) target = line;
      else break;
    }
    if (!target) return;
    target.scrollIntoView({ behavior: "smooth", block: "center" });
    const at = Number(target.dataset.at);
    setLit(null);
    requestAnimationFrame(() => setLit(at));
  }, []);

  // Open at the moment a search hit or a citation pointed to.
  useEffect(() => {
    if (jumpTo != null && session) {
      const timer = setTimeout(() => jump(jumpTo), 60);
      return () => clearTimeout(timer);
    }
  }, [jumpTo, session?.id, jump]);

  if (!session) {
    return (
      <div className="page">
        <div className="page-inner">
          <BackButton label={t("sessions.view.back")} onBack={onBack} />
        </div>
      </div>
    );
  }

  const notes = session.notes ?? null;
  const lecture = session.kind === "lecture";
  const meeting = session.kind === "meeting";
  const segments = session.segments ?? [];
  const writingUp =
    session.status === "transcribing" || session.status === "summarising";
  const capturing =
    session.status === "recording" || session.status === "paused";

  const rewrite = async () => {
    setRewriting(true);
    const res = await commands.summariseSession(session.id);
    setRewriting(false);
    if (res.status === "ok") setStored(res.data);
    else
      notify({
        title: t("sessions.view.rewrite"),
        detail: res.error,
        level: "error",
      });
  };

  const copy = async () => {
    const res = await commands.sessionMarkdown(session.id);
    if (res.status !== "ok") return;
    await navigator.clipboard.writeText(res.data);
    notify({ title: t("sessions.view.copied") });
  };

  const remove = async () => {
    const res = await commands.deleteSession(session.id);
    if (res.status === "ok") onDeleted();
    else
      notify({
        title: t("sessions.view.delete"),
        detail: res.error,
        level: "error",
      });
  };

  const rename = async (title: string) => {
    const next = title.trim();
    if (!next || next === session.title) return;
    const res = await commands.renameSession(session.id, next);
    if (res.status === "ok")
      setStored({ ...session, title: next, named: true });
  };

  const cards: Array<{
    key: string;
    title: string;
    points: Point[];
    tick?: boolean;
  }> = notes
    ? [
        {
          key: "key",
          title: lecture
            ? t("sessions.view.mainIdeas")
            : t("sessions.view.keyPoints"),
          points: notes.key_points ?? [],
        },
        {
          key: "actions",
          title: lecture
            ? t("sessions.view.homework")
            : t("sessions.view.actions"),
          points: notes.action_items ?? [],
          tick: true,
        },
        {
          key: "decisions",
          title: t("sessions.view.decisions"),
          points: notes.decisions ?? [],
        },
        {
          key: "questions",
          title: lecture
            ? t("sessions.view.review")
            : t("sessions.view.questions"),
          points: notes.questions ?? [],
        },
      ].filter((c) => c.points.length > 0)
    : [];

  return (
    <div className="page k-sv" data-kind={session.kind}>
      <div className="page-inner">
        <div className="k-sv-bar">
          <BackButton label={t("sessions.view.back")} onBack={onBack} />
          {!capturing && (
            <div className="k-sv-acts">
              <button type="button" className="btn secondary sm" onClick={copy}>
                <ActionGlyph name="copy" />
                {t("sessions.view.copy")}
              </button>
              <button
                type="button"
                className="btn secondary sm"
                onClick={rewrite}
                disabled={rewriting || writingUp || segments.length === 0}
              >
                <ActionGlyph name="retry" />
                {rewriting
                  ? t("sessions.view.rewriting")
                  : t("sessions.view.rewrite")}
              </button>
            </div>
          )}
        </div>

        <header className="k-sv-head">
          <span className="k-ses-plate k-sv-plate" data-kind={session.kind}>
            <ActionGlyph name={KIND_GLYPH[session.kind]} />
          </span>
          <div className="k-sv-titles">
            <EditableTitle
              value={session.title}
              label={t("sessions.view.rename")}
              onSave={rename}
            />
            <p className="k-sv-when">
              {fullDate(session.started_at, i18n.language)}
              {" · "}
              {clock(capturing ? clockMs : session.duration_ms)}
              {" · "}
              {t(`sessions.start.kinds.${session.kind}`)}
            </p>
          </div>
        </header>

        {(capturing || writingUp) && live && (
          <LivePanel session={live} clockMs={clockMs} levels={levels} />
        )}

        {notes && (
          <section
            className="k-brief k-reveal"
            style={{ "--i": 0 } as React.CSSProperties}
          >
            <h2 className="k-card-title">{t("sessions.view.summary")}</h2>
            <p className="k-brief-text" dir="auto">
              {notes.overview}
            </p>
            {segments.length > 0 && (
              <AskBox
                sessionId={session.id}
                placeholder={t("sessions.view.askPlaceholder")}
                suggestions={notes.suggested_questions ?? []}
                onOpen={(sid, at) =>
                  sid === session.id && at != null ? jump(at) : onOpen(sid, at)
                }
              />
            )}
            <p className="k-brief-by">
              {notes.made_by
                ? t("sessions.view.notesBy", { name: notes.made_by }) +
                  (notes.on_device ? `, ${t("sessions.find.onDevice")}` : "")
                : t("sessions.view.notesSimple")}
            </p>
          </section>
        )}

        {!notes && !capturing && !writingUp && segments.length > 0 && (
          <p className="sub">{t("sessions.view.noNotes")}</p>
        )}

        {cards.length > 0 && (
          <div className="k-cards">
            {cards.map((card, i) => (
              <NoteCard
                key={card.key}
                index={i + 1}
                sessionId={session.id}
                id={card.key}
                title={card.title}
                points={card.points}
                tick={card.tick}
                onJump={jump}
              />
            ))}
            {notes && (notes.terms ?? []).length > 0 && (
              <section
                className="card k-note k-reveal k-note-terms"
                style={{ "--i": cards.length + 1 } as React.CSSProperties}
              >
                <h2 className="k-card-title">{t("sessions.view.terms")}</h2>
                <dl className="k-terms">
                  {(notes.terms ?? []).map((term) => (
                    <div key={term.term} className="k-term">
                      <dt dir="auto">{term.term}</dt>
                      <dd dir="auto">{term.meaning}</dd>
                    </div>
                  ))}
                </dl>
              </section>
            )}
          </div>
        )}

        {segments.length === 0 && !capturing && !writingUp ? (
          <p className="sub">{t("sessions.view.noWords")}</p>
        ) : (
          segments.length > 0 && (
            <div className="k-read">
              {notes && (notes.chapters ?? []).length > 1 && (
                <nav
                  className="k-timeline"
                  aria-label={t("sessions.view.timeline")}
                >
                  <h2 className="k-card-title">
                    {t("sessions.view.timeline")}
                  </h2>
                  <ol>
                    {(notes.chapters ?? []).map((ch, i) => (
                      <li key={i}>
                        <button
                          type="button"
                          className="k-chapter"
                          disabled={ch.at_ms == null}
                          onClick={() => ch.at_ms != null && jump(ch.at_ms)}
                        >
                          <span className="k-hit-where">
                            {ch.at_ms != null ? clock(ch.at_ms) : ""}
                          </span>
                          <span dir="auto">{ch.title}</span>
                        </button>
                      </li>
                    ))}
                  </ol>
                </nav>
              )}
              <section className="card k-transcript" ref={transcriptRef}>
                <h2 className="k-card-title">
                  {t("sessions.view.transcript")}
                </h2>
                {segments.map((seg) => (
                  <p
                    key={`${seg.start_ms}-${seg.speaker}`}
                    className="k-line"
                    data-at={seg.start_ms}
                    data-lit={lit === seg.start_ms ? "1" : undefined}
                    onAnimationEnd={() => setLit(null)}
                  >
                    <span className="k-line-at">{clock(seg.start_ms)}</span>
                    <span className="k-line-body">
                      {meeting && (
                        <span className={`k-spk k-spk-${seg.speaker}`}>
                          {seg.speaker === "me"
                            ? t("sessions.live.you")
                            : t("sessions.live.others")}
                        </span>
                      )}
                      <span dir="auto">{seg.text}</span>
                    </span>
                  </p>
                ))}
              </section>
            </div>
          )
        )}

        {!capturing && (
          <div className="k-sv-foot">
            {confirmDelete ? (
              <div className="k-confirm" role="alertdialog">
                <p className="sub">{t("sessions.view.deleteConfirm")}</p>
                <button
                  type="button"
                  className="btn danger sm"
                  onClick={remove}
                >
                  {t("sessions.view.deleteYes")}
                </button>
                <button
                  type="button"
                  className="btn secondary sm"
                  onClick={() => setConfirmDelete(false)}
                >
                  {t("sessions.view.cancel")}
                </button>
              </div>
            ) : (
              <button
                type="button"
                className="k-textlink k-danger-link"
                onClick={() => setConfirmDelete(true)}
              >
                {t("sessions.view.delete")}
              </button>
            )}
          </div>
        )}
      </div>
    </div>
  );
};

const BackButton: React.FC<{ label: string; onBack: () => void }> = ({
  label,
  onBack,
}) => (
  <button type="button" className="k-back" onClick={onBack}>
    <ActionGlyph name="back" />
    {label}
  </button>
);

/** The title, renamed in place: click, type, Return. */
const EditableTitle: React.FC<{
  value: string;
  label: string;
  onSave: (v: string) => void;
}> = ({ value, label, onSave }) => {
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(value);
  useEffect(() => setDraft(value), [value]);
  if (!editing) {
    return (
      <h1 className="pagetitle k-sv-title" dir="auto">
        <button
          type="button"
          className="k-sv-titlebtn"
          title={label}
          onClick={() => setEditing(true)}
        >
          {value}
        </button>
      </h1>
    );
  }
  return (
    <input
      className="field k-sv-titlefield"
      aria-label={label}
      dir="auto"
      autoFocus
      value={draft}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={() => {
        setEditing(false);
        onSave(draft);
      }}
      onKeyDown={(e) => {
        if (e.key === "Enter") (e.target as HTMLInputElement).blur();
        if (e.key === "Escape") {
          e.stopPropagation();
          setDraft(value);
          setEditing(false);
        }
      }}
    />
  );
};

/** One card of notes. Each point carries its time; tasks can be ticked off. */
const NoteCard: React.FC<{
  index: number;
  sessionId: string;
  id: string;
  title: string;
  points: Point[];
  tick?: boolean;
  onJump: (at: number) => void;
}> = ({ index, sessionId, id, title, points, tick, onJump }) => {
  const { t } = useTranslation();
  const storeKey = `${DONE_KEY}${sessionId}.${id}`;
  const [done, setDone] = useState<Set<number>>(() => {
    try {
      return new Set(JSON.parse(localStorage.getItem(storeKey) ?? "[]"));
    } catch {
      return new Set();
    }
  });
  const toggle = (i: number) => {
    setDone((cur) => {
      const next = new Set(cur);
      if (next.has(i)) next.delete(i);
      else next.add(i);
      localStorage.setItem(storeKey, JSON.stringify([...next]));
      return next;
    });
  };

  return (
    <section
      className={`card k-note k-reveal k-note-${id}`}
      style={{ "--i": index } as React.CSSProperties}
    >
      <h2 className="k-card-title">
        {title}
        <span className="k-card-count">{points.length}</span>
      </h2>
      <ul className="k-points">
        {points.map((p, i) => (
          <li
            key={i}
            className="k-point"
            data-done={done.has(i) ? "1" : undefined}
          >
            {tick && (
              <button
                type="button"
                role="checkbox"
                aria-checked={done.has(i)}
                aria-label={p.text}
                className="k-tick"
                onClick={() => toggle(i)}
              >
                <ActionGlyph name="check" />
              </button>
            )}
            <span className="k-point-body">
              <span className="k-point-text" dir="auto">
                {p.text}
              </span>
              {p.owner && <span className="k-point-owner">{p.owner}</span>}
            </span>
            {p.at_ms != null && (
              <button
                type="button"
                className="k-at"
                title={t("sessions.view.jump", { time: clock(p.at_ms) })}
                onClick={() => onJump(p.at_ms as number)}
              >
                {clock(p.at_ms)}
              </button>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
};
