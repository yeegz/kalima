import React, { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import type { Session } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { At } from "./NotesTab";
import { Fold } from "./Fold";
import { keepKnown, knownOf, mark } from "./revised";
import { topicAt, topicsOf } from "./topics";

type Study = { front: string; back: string; at: number | null; topic: string };

/** How far through the questions: kept while a moment is looked up. */
export type Revision = {
  of: string;
  topic: string;
  queue: number[];
  missed: number[];
};

export const countStudy = (session: Session): number =>
  (session.notes?.cards?.length ?? 0) + (session.notes?.terms?.length ?? 0);

/** A lecture's questions, then its terms, each with the topic it is from. */
const studyCards = (t: TFunction, session: Session): Study[] => {
  const topics = topicsOf(session.notes?.chapters);
  const raw = session.notes?.cards ?? [];
  const from = (at: number | null | undefined) =>
    at != null && topics.length > 1
      ? topics[topicAt(topics, at)].title
      : t("sessions.revise.questions");
  // A topic with a question or two of its own is a deck; one each is not.
  const sorted = new Set(raw.map((c) => from(c.at_ms))).size * 2 <= raw.length;
  const cards = raw.map((c) => ({
    front: c.front,
    back: c.back,
    at: c.at_ms ?? null,
    topic: sorted ? from(c.at_ms) : t("sessions.revise.questions"),
  }));
  return [
    ...cards.sort((a, b) => (a.at ?? Infinity) - (b.at ?? Infinity)),
    ...(session.notes?.terms ?? []).map((x) => ({
      front: t("sessions.revise.meaning", { term: x.term }),
      back: x.meaning,
      at: null,
      topic: t("sessions.view.terms"),
    })),
  ];
};

/**
 * One question at a time, about everything or one topic: think, show the
 * answer under it, say whether you knew it. Those you didn't come round
 * again, and those you did are left out next time. Space shows the answer;
 * the left and right arrows say how it went.
 */
export const ReviseTab: React.FC<{
  session: Session;
  onJump: (atMs: number) => void;
  kept: Revision | null;
  onKeep: (revision: Revision) => void;
}> = ({ session, onJump, kept, onKeep }) => {
  const { t, i18n } = useTranslation();
  const cards = useMemo(() => studyCards(t, session), [t, session]);
  const topics = useMemo(
    () => [...new Set(cards.map((c) => c.topic))],
    [cards],
  );
  const [known, setKnown] = useState(() => {
    const now = new Set(cards.map((c) => mark(c.front)));
    // Notes written again bring other questions.
    return new Set([...knownOf(session.id)].filter((k) => now.has(k)));
  });
  const [shown, setShown] = useState(false);

  const isKnown = (i: number) => known.has(mark(cards[i].front));
  const within = (topic: string) =>
    cards.flatMap((c, i) => (!topic || c.topic === topic ? [i] : []));
  const toGo = (topic: string) => within(topic).filter((i) => !isKnown(i));

  const of = cards.map((c) => c.front).join("\n");
  const { topic, queue, missed }: Omit<Revision, "of"> =
    kept?.of === of ? kept : { topic: "", queue: toGo(""), missed: [] };
  const deck = within(topic);

  const start = (next: string, which: number[]) => {
    onKeep({ of, topic: next, queue: which, missed: [] });
    setShown(false);
  };
  const remember = (next: Set<number>) => {
    setKnown(next);
    keepKnown(session.id, next);
  };
  const again = () => {
    const next = new Set(known);
    deck.forEach((i) => next.delete(mark(cards[i].front)));
    remember(next);
    start(topic, deck);
  };

  const answer = useCallback(
    (knew: boolean) => {
      if (!shown || queue.length === 0) return;
      const [now, ...rest] = queue;
      onKeep({
        of,
        topic,
        queue: knew ? rest : [...rest, now],
        missed: knew || missed.includes(now) ? missed : [...missed, now],
      });
      setKnown((before) => {
        const next = new Set(before);
        if (knew) next.add(mark(cards[now].front));
        keepKnown(session.id, next);
        return next;
      });
      setShown(false);
    },
    [shown, queue, missed, of, topic, onKeep, cards, session.id],
  );

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement;
      if (el.closest("input, textarea, [contenteditable]")) return;
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      if (e.key === " " && !el.closest("button:not([role=radio])")) {
        e.preventDefault();
        setShown((v) => !v);
      } else if (e.key === "ArrowRight") answer(true);
      else if (e.key === "ArrowLeft") answer(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [answer]);

  const nextTopic = topics.find((x) => x !== topic && toGo(x).length > 0);
  const card = cards[queue[0]];

  return (
    <div className="k-revise">
      {topics.length > 1 && (
        <div
          className="k-folders k-revise-topics"
          role="radiogroup"
          aria-label={t("sessions.view.timeline")}
        >
          {["", ...topics].map((name) => {
            const left = toGo(name).length;
            return (
              <button
                key={name}
                type="button"
                role="radio"
                aria-checked={name === topic}
                className="k-folder"
                onClick={() => name !== topic && start(name, toGo(name))}
              >
                <bdi>{name || t("sessions.manage.all")}</bdi>
                {left > 0 ? (
                  <span className="k-time">
                    {left.toLocaleString(i18n.language)}
                  </span>
                ) : (
                  <ActionGlyph name="check" />
                )}
              </button>
            );
          })}
        </div>
      )}

      {card ? (
        <section className="card k-quiz">
          <div className="k-quiz-top">
            <span dir="auto">{topics.length > 1 && card.topic}</span>
            <span>{t("sessions.revise.left", { count: queue.length })}</span>
          </div>
          <h2 className="k-quiz-ask" dir="auto">
            {card.front}
          </h2>
          <div className="k-quiz-answer" aria-live="polite">
            {shown && (
              <p key={queue[0]} dir="auto">
                {card.back} <At ms={card.at} onJump={onJump} />
              </p>
            )}
          </div>
          <div className="k-revise-acts">
            {shown ? (
              <>
                <button
                  type="button"
                  className="btn secondary large"
                  onClick={() => answer(false)}
                >
                  {t("sessions.revise.again")}
                </button>
                <button
                  type="button"
                  className="btn primary large"
                  onClick={() => answer(true)}
                >
                  {t("sessions.revise.knew")}
                </button>
              </>
            ) : (
              <button
                type="button"
                className="btn primary large"
                onClick={() => setShown(true)}
              >
                {t("sessions.revise.show")}
              </button>
            )}
          </div>
        </section>
      ) : (
        <section className="card k-quiz">
          <h2 className="k-quiz-ask">
            {missed.length === 0
              ? t("sessions.revise.all", { count: deck.length })
              : t("sessions.revise.some", {
                  knew: deck.length - missed.length,
                  total: deck.length,
                })}
          </h2>
          <div className="k-revise-acts">
            {missed.length > 0 ? (
              <button
                type="button"
                className="btn primary large"
                onClick={() => start(topic, missed)}
              >
                {t("sessions.revise.missed")}
              </button>
            ) : (
              nextTopic && (
                <button
                  type="button"
                  className="btn primary large"
                  onClick={() => start(nextTopic, toGo(nextTopic))}
                >
                  <bdi>{t("sessions.revise.next", { topic: nextTopic })}</bdi>
                </button>
              )
            )}
            <button
              type="button"
              className="btn secondary large"
              onClick={again}
            >
              {t("sessions.revise.restart")}
            </button>
          </div>
        </section>
      )}

      <section className="k-every">
        <h2 className="k-every-title">{t("sessions.revise.every")}</h2>
        {(topic ? [topic] : topics).map((name) => (
          <div key={name} className="k-every-topic">
            {topics.length > 1 && (
              <h3 className="k-topic" dir="auto">
                {name}
              </h3>
            )}
            <div className="k-block">
              {within(name).map((i) => (
                <Fold
                  key={`${of}/${i}`}
                  head={cards[i].front}
                  level="h3"
                  shut
                  aside={
                    isKnown(i) && (
                      <span className="k-known">
                        <ActionGlyph name="check" />
                        {t("sessions.revise.knew")}
                      </span>
                    )
                  }
                >
                  <p className="k-every-back" dir="auto">
                    {cards[i].back} <At ms={cards[i].at} onJump={onJump} />
                  </p>
                </Fold>
              ))}
            </div>
          </div>
        ))}
      </section>
    </div>
  );
};
