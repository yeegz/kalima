import React, { useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  commands,
  type Chapter,
  type Point,
  type Session,
  type SessionNotes,
} from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import type { ActionGlyphName } from "@/components/shell/glyphs";
import { prefersReducedMotion } from "@/lib/utils/motion";
import { notify } from "@/stores/noticeStore";
import { Bones } from "./Bones";
import { Fold } from "./Fold";
import { useReading } from "./Outline";
import { clock, ownerName } from "./sessionFormat";
import { useSessionStore } from "./sessionStore";
import { topicAt, topicsOf } from "./topics";

/** What each part of the notes is for, which decides how it is laid out. */
type Part = {
  key: string;
  glyph: ActionGlyphName;
  title: string;
  count: number;
  body: React.ReactNode;
};

/** The parts nearly every recording of a kind ends up with. */
const EXPECTED: Record<Session["kind"], string[]> = {
  meeting: ["tasks", "points"],
  lecture: ["points", "terms"],
  note: ["points"],
};
const NO_NOTES: SessionNotes = { overview: "" };

/** "Three stages: glycolysis…" leads with what it is about. */
const Led: React.FC<{ text: string }> = ({ text }) => {
  const lead = /^([^.:;!?。：]{2,42}[:：])(\s*\S.*)$/su.exec(text);
  // A clock time or a ratio is not a lead.
  if (!lead || /\d[:：]$/.test(lead[1])) return <>{text}</>;
  return (
    <>
      <b>{lead[1]}</b>
      {lead[2]}
    </>
  );
};

/**
 * A long list of points under the topics they were made in. A short one, or
 * one with a single topic, stays a plain list.
 */
const byTopic = (
  points: Point[],
  chapters: Chapter[] | undefined,
): { topic: string | null; points: Point[] }[] => {
  const topics = topicsOf(chapters);
  const plain = [{ topic: null, points }];
  if (points.length < 5 || topics.length < 2) return plain;
  const groups = topics.map((c) => ({
    topic: c.title as string | null,
    points: [] as Point[],
  }));
  for (const p of points) groups[topicAt(topics, p.at_ms ?? 0)].points.push(p);
  const filled = groups.filter((g) => g.points.length > 0);
  // A heading over every single point only gets in the way.
  return filled.length > 1 && filled.length * 1.5 <= points.length
    ? filled
    : plain;
};

/**
 * The notes as one page. What was said reads as text; what there is to act on
 * or look up sits in blocks: decisions, tasks, dates, open questions, terms.
 * The parts are listed beside the page, and a time opens that moment of the
 * transcript.
 *
 * Before the notes are finished it is the same page: what has been found is
 * there already, and the rest keeps its place.
 */
export const NotesTab: React.FC<{
  session: Session;
  onJump: (atMs: number) => void;
  onAsk: (question: string) => void;
}> = ({ session, onJump, onAsk }) => {
  const { t, i18n } = useTranslation();
  const rootRef = useRef<HTMLDivElement>(null);
  const coming = !session.notes && session.status !== "done";
  const notes = session.notes ?? (coming ? (session.so_far ?? NO_NOTES) : null);
  const beat = useSessionStore((s) => s.progress[session.id] ?? 0);

  const parts = useMemo((): Part[] => {
    if (!notes) return [];
    const lecture = session.kind === "lecture";
    const facts = (points: Point[], ask = false) => (
      <ul className="k-block">
        {points.map((p, i) => (
          <li key={i} className="k-fact" dir="auto">
            <span className="k-point-text">{p.text}</span>
            {ask && (
              <button
                type="button"
                className="act quiet k-point-ask"
                aria-label={`${t("sessions.find.ask")}: ${p.text}`}
                onClick={() => onAsk(p.text)}
              >
                {t("sessions.find.ask")}
              </button>
            )}
            {p.owner && (
              <bdi className="k-point-owner">{ownerName(t, p.owner)}</bdi>
            )}
            <At ms={p.at_ms} onJump={onJump} />
          </li>
        ))}
      </ul>
    );
    const points = notes.key_points ?? [];
    const terms = notes.terms ?? [];
    const decisions = notes.decisions ?? [];
    const tasks = notes.action_items ?? [];
    const dates = notes.dates ?? [];
    const questions = notes.questions ?? [];
    const marks = (session.marks ?? []).filter((m) => m.text);
    const all: Record<string, Part> = {
      points: {
        key: "key",
        glyph: "lines",
        title: t(
          lecture ? "sessions.view.mainIdeas" : "sessions.view.keyPoints",
        ),
        count: points.length,
        body: byTopic(points, notes.chapters).map(({ topic, points }, g) => (
          <React.Fragment key={g}>
            {topic && (
              <h3 className="k-topic" dir="auto">
                {topic}
              </h3>
            )}
            <ul className="k-points">
              {points.map((p, i) => (
                <li key={i} className="k-point" dir="auto">
                  <span className="k-dia" aria-hidden="true" />
                  <span className="k-point-text">
                    <Led text={p.text} /> <At ms={p.at_ms} onJump={onJump} />
                  </span>
                </li>
              ))}
            </ul>
          </React.Fragment>
        )),
      },
      terms: {
        key: "terms",
        glyph: "book",
        title: t("sessions.view.terms"),
        count: terms.length,
        body: (
          <dl className="k-block k-terms">
            {terms.map((x) => (
              <div key={x.term} className="k-term">
                <dt dir="auto">{x.term}</dt>
                <dd dir="auto">{x.meaning}</dd>
              </div>
            ))}
          </dl>
        ),
      },
      decisions: {
        key: "decisions",
        glyph: "flag",
        title: t("sessions.view.decisions"),
        count: decisions.length,
        body: facts(decisions),
      },
      tasks: {
        key: "actions",
        glyph: "check",
        title: t(lecture ? "sessions.view.homework" : "sessions.view.actions"),
        count: tasks.length,
        // They can be ticked off once they are all there.
        body: coming ? (
          facts(tasks)
        ) : (
          <Tasks session={session} onJump={onJump} />
        ),
      },
      dates: {
        key: "dates",
        glyph: "calendar",
        title: t("sessions.view.dates"),
        count: dates.length,
        // Word for word, so a date is never got wrong: shown as a quote.
        body: (
          <ul className="k-block">
            {dates.map((p, i) => (
              <li key={i} className="k-fact" dir="auto">
                <ActionGlyph name="calendar" className="ai k-fact-glyph" />
                <q className="k-point-text">{p.text}</q>
                <At ms={p.at_ms} onJump={onJump} />
              </li>
            ))}
          </ul>
        ),
      },
      questions: {
        key: "questions",
        glyph: "said",
        title: t(lecture ? "sessions.view.review" : "sessions.view.questions"),
        count: questions.length,
        body: facts(questions, true),
      },
      marks: {
        key: "marks",
        glyph: "edit",
        title: t("sessions.view.marks"),
        count: marks.length,
        body: facts(marks),
      },
    };
    // A meeting is read for what comes next, a lecture for what was taught.
    const order =
      session.kind === "meeting"
        ? "decisions tasks dates questions points terms marks"
        : session.kind === "lecture"
          ? "points terms tasks dates questions marks decisions"
          : "points tasks dates decisions questions terms marks";
    return order
      .split(" ")
      .filter(
        (name) =>
          all[name].count > 0 ||
          (coming && EXPECTED[session.kind].includes(name)),
      )
      .map((name) => all[name]);
  }, [notes, coming, session, t, onAsk, onJump]);

  const listed = parts.length > 2 && !coming;
  const reading = useReading(rootRef, listed, parts);
  if (!notes) return null;
  const asks = notes.suggested_questions ?? [];

  const goTo = (i: number) =>
    rootRef.current?.querySelector(`[data-part="${i}"]`)?.scrollIntoView({
      behavior: prefersReducedMotion() ? "auto" : "smooth",
      block: "start",
    });

  return (
    <div
      className="k-read"
      data-chapters={listed ? "1" : undefined}
      ref={rootRef}
    >
      {listed && (
        <nav className="k-timeline" aria-label={t("sessions.view.onPage")}>
          {parts.map((part, i) => (
            <button
              key={part.key}
              type="button"
              className="k-chapter k-part"
              aria-current={i === reading ? "true" : undefined}
              onClick={() => goTo(i)}
            >
              <ActionGlyph name={part.glyph} />
              <span>{part.title}</span>
              <span className="k-time">
                {part.count.toLocaleString(i18n.language)}
              </span>
            </button>
          ))}
        </nav>
      )}
      <article className="k-doc">
        {coming ? (
          <Bones lines={[96, 100, 58]} beat={beat} className="k-bones-lead" />
        ) : (
          <p className="k-lead" dir="auto">
            {notes.overview}
          </p>
        )}
        {parts.map((part, i) => (
          <section key={part.key} data-part={i} className="k-part-body">
            <Fold head={part.title} keep={`${session.id}/${part.key}`}>
              {part.count > 0 ? (
                part.body
              ) : (
                <>
                  <span className="sr-only">{t("sessions.list.writing")}</span>
                  <Bones lines={[88, 72, 94]} beat={beat} />
                </>
              )}
            </Fold>
          </section>
        ))}

        {asks.length > 0 && (
          <section className="k-asks">
            <h2>{t(`sessions.view.askAbout.${session.kind}`)}</h2>
            <div className="k-block">
              {asks.map((q) => (
                <button
                  key={q}
                  type="button"
                  className="k-fact k-ask-row"
                  dir="auto"
                  onClick={() => onAsk(q)}
                >
                  <ActionGlyph name="search" />
                  <span className="k-point-text">{q}</span>
                </button>
              ))}
            </div>
          </section>
        )}

        {!coming && (
          <p className="k-notes-by">
            {!notes.made_by
              ? t("sessions.view.notesSimple")
              : notes.on_device
                ? t("sessions.view.notesByHere", { name: notes.made_by })
                : t("sessions.view.notesBy", { name: notes.made_by })}
          </p>
        )}
      </article>
    </div>
  );
};

/** A time that opens that moment in the transcript. */
export const At: React.FC<{
  ms: number | null | undefined;
  onJump: (atMs: number) => void;
}> = ({ ms, onJump }) => {
  const { t } = useTranslation();
  if (ms == null) return null;
  return (
    <button
      type="button"
      className="k-at"
      title={t("sessions.view.jump", { time: clock(ms) })}
      aria-label={t("sessions.view.jump", { time: clock(ms) })}
      onClick={() => onJump(ms)}
    >
      {clock(ms)}
    </button>
  );
};

/** A box to tick. */
export const Tick: React.FC<{
  done: boolean;
  label: string;
  onChange: (done: boolean) => void;
}> = ({ done, label, onChange }) => (
  <button
    type="button"
    role="checkbox"
    aria-checked={done}
    aria-label={label}
    className="k-tick"
    onClick={() => onChange(!done)}
  >
    <ActionGlyph name="check" />
  </button>
);

/**
 * Ticks a task off, shown at once: the backend's `session-updated` then says
 * the same. `mine` holds the ticks it hasn't confirmed yet.
 */
export const useTicks = (id: string) => {
  const { t } = useTranslation();
  const [mine, setMine] = useState<Record<number, boolean>>({});
  const tick = async (i: number, done: boolean) => {
    setMine((m) => ({ ...m, [i]: done }));
    const res = await commands.tickSessionAction(id, i, done);
    if (res.status === "error")
      notify({ title: t("sessions.view.tickFailed"), level: "error" });
    // The session has it now, and other notes may come with other tasks.
    setMine(({ [i]: _saved, ...rest }) => rest);
  };
  return { mine, tick };
};

/** What has to be done, ticked off here and kept with the session. */
const Tasks: React.FC<{
  session: Session;
  onJump: (atMs: number) => void;
}> = ({ session, onJump }) => {
  const { t } = useTranslation();
  const { mine, tick } = useTicks(session.id);
  return (
    <ul className="k-block">
      {(session.notes?.action_items ?? []).map((p, i) => {
        const done = mine[i] ?? p.done ?? false;
        return (
          <li
            key={i}
            className="k-fact k-task"
            dir="auto"
            data-done={done ? "1" : undefined}
          >
            <Tick done={done} label={p.text} onChange={(on) => tick(i, on)} />
            <span className="k-point-text">{p.text}</span>
            {p.owner && (
              <bdi className="k-point-owner">{ownerName(t, p.owner)}</bdi>
            )}
            <At ms={p.at_ms} onJump={onJump} />
          </li>
        );
      })}
    </ul>
  );
};
