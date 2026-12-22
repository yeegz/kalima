import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { commands, type Chapter, type Point, type Session } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { notify } from "@/stores/noticeStore";
import { Fold } from "./Fold";
import { clock, ownerName } from "./sessionFormat";

type Section = {
  key: string;
  title: string;
  points: Point[];
  terms?: { term: string; meaning: string }[];
};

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
  const topics = (chapters ?? [])
    .filter((c): c is { title: string; at_ms: number } => c.at_ms != null)
    .sort((a, b) => a.at_ms - b.at_ms);
  const plain = [{ topic: null, points }];
  if (points.length < 5 || topics.length < 2) return plain;
  const groups = topics.map((c) => ({
    topic: c.title as string | null,
    points: [] as Point[],
  }));
  for (const p of points) {
    let at = 0;
    topics.forEach((c, i) => {
      if (c.at_ms <= (p.at_ms ?? 0) + 500) at = i;
    });
    groups[at].points.push(p);
  }
  const filled = groups.filter((g) => g.points.length > 0);
  // A heading over every single point only gets in the way.
  return filled.length > 1 && filled.length * 1.5 <= points.length
    ? filled
    : plain;
};

/**
 * The notes as one page: the summary, questions worth asking, then a heading
 * for each kind of thing said, which folds. A time after a line opens that
 * moment of the transcript.
 */
export const NotesTab: React.FC<{
  session: Session;
  onJump: (atMs: number) => void;
  onAsk: (question: string) => void;
}> = ({ session, onJump, onAsk }) => {
  const { t } = useTranslation();
  const notes = session.notes;
  if (!notes) return null;
  const lecture = session.kind === "lecture";
  const sections: Section[] = [
    {
      key: "key",
      title: lecture
        ? t("sessions.view.mainIdeas")
        : t("sessions.view.keyPoints"),
      points: notes.key_points ?? [],
    },
    {
      key: "terms",
      title: t("sessions.view.terms"),
      points: [],
      terms: notes.terms ?? [],
    },
    {
      key: "decisions",
      title: t("sessions.view.decisions"),
      points: notes.decisions ?? [],
    },
    {
      key: "actions",
      title: lecture ? t("sessions.view.homework") : t("sessions.view.actions"),
      points: notes.action_items ?? [],
    },
    {
      key: "dates",
      title: t("sessions.view.dates"),
      points: notes.dates ?? [],
    },
    {
      key: "questions",
      title: lecture ? t("sessions.view.review") : t("sessions.view.questions"),
      points: notes.questions ?? [],
    },
    {
      key: "marks",
      title: t("sessions.view.marks"),
      points: (session.marks ?? []).filter((m) => m.text),
    },
  ].filter((c) => c.points.length + (c.terms?.length ?? 0) > 0);
  const asks = notes.suggested_questions ?? [];

  return (
    <article className="k-doc">
      <p className="k-callout k-reveal" dir="auto">
        {notes.overview}
      </p>
      {asks.length > 0 && (
        <div className="k-asks k-reveal">
          {asks.map((q) => (
            <button
              key={q}
              type="button"
              className="k-ask-chip"
              dir="auto"
              onClick={() => onAsk(q)}
            >
              {q}
            </button>
          ))}
        </div>
      )}

      {sections.map((section, order) => (
        <section
          key={section.key}
          className="k-reveal"
          style={{ "--i": order + 1 } as React.CSSProperties}
        >
          <Fold head={section.title} keep={`${session.id}/${section.key}`}>
            {section.terms ? (
              <dl className="k-terms">
                {section.terms.map((x) => (
                  <div key={x.term} className="k-term">
                    <dt dir="auto">{x.term}</dt>
                    <dd dir="auto">{x.meaning}</dd>
                  </div>
                ))}
              </dl>
            ) : section.key === "actions" ? (
              <Tasks session={session} onJump={onJump} />
            ) : (
              byTopic(
                section.points,
                section.key === "key" ? notes.chapters : [],
              ).map(({ topic, points }, g) => (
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
                          <Led text={p.text} />{" "}
                          <At ms={p.at_ms} onJump={onJump} />
                        </span>
                        {section.key === "questions" && (
                          <button
                            type="button"
                            className="act quiet k-point-ask"
                            aria-label={`${t("sessions.find.ask")}: ${p.text}`}
                            onClick={() => onAsk(p.text)}
                          >
                            {t("sessions.find.ask")}
                          </button>
                        )}
                      </li>
                    ))}
                  </ul>
                </React.Fragment>
              ))
            )}
          </Fold>
        </section>
      ))}

      <p className="k-notes-by">
        {!notes.made_by
          ? t("sessions.view.notesSimple")
          : notes.on_device
            ? t("sessions.view.notesByHere", { name: notes.made_by })
            : t("sessions.view.notesBy", { name: notes.made_by })}
      </p>
    </article>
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

/** What has to be done, ticked off here and kept with the session. */
const Tasks: React.FC<{
  session: Session;
  onJump: (atMs: number) => void;
}> = ({ session, onJump }) => {
  const { t } = useTranslation();
  const points = session.notes?.action_items ?? [];
  // Shown at once; the backend's `session-updated` then says the same.
  const [mine, setMine] = useState<Record<number, boolean>>({});
  const toggle = async (i: number, done: boolean) => {
    setMine((m) => ({ ...m, [i]: done }));
    const res = await commands.tickSessionAction(session.id, i, done);
    if (res.status === "error")
      notify({ title: t("sessions.view.tickFailed"), level: "error" });
    // The session has it now, and other notes may come with other tasks.
    setMine(({ [i]: _saved, ...rest }) => rest);
  };
  return (
    <ul className="k-points">
      {points.map((p, i) => {
        const done = mine[i] ?? p.done ?? false;
        return (
          <li
            key={i}
            className="k-point"
            dir="auto"
            data-done={done ? "1" : undefined}
          >
            <button
              type="button"
              role="checkbox"
              aria-checked={done}
              aria-label={p.text}
              className="k-tick"
              onClick={() => toggle(i, !done)}
            >
              <ActionGlyph name="check" />
            </button>
            <span className="k-point-text">
              {p.text}{" "}
              {p.owner && (
                <bdi className="k-point-owner">{ownerName(t, p.owner)}</bdi>
              )}{" "}
              <At ms={p.at_ms} onJump={onJump} />
            </span>
          </li>
        );
      })}
    </ul>
  );
};
