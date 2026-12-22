import React, { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import type { Session } from "@/bindings";
import { At } from "./NotesTab";
import { Fold } from "./Fold";

type Study = { front: string; back: string; at: number | null };

/** How far through the cards: kept while a card's moment is looked up. */
export type Revision = { of: string; queue: number[]; missed: number[] };

/** A lecture's cards, then its terms, as questions to test yourself with. */
export const studyCards = (session: Session): Study[] => [
  ...(session.notes?.cards ?? []).map((c) => ({
    front: c.front,
    back: c.back,
    at: c.at_ms ?? null,
  })),
  ...(session.notes?.terms ?? []).map((x) => ({
    front: x.term,
    back: x.meaning,
    at: null,
  })),
];

/**
 * One card at a time: think, turn it over, say whether you knew it. Cards you
 * didn't know come round again until you do. Space turns; the left and right
 * arrows answer.
 */
export const ReviseTab: React.FC<{
  session: Session;
  onJump: (atMs: number) => void;
  kept: Revision | null;
  onKeep: (revision: Revision) => void;
}> = ({ session, onJump, kept, onKeep }) => {
  const { t } = useTranslation();
  const cards = useMemo(() => studyCards(session), [session]);
  // Notes written again bring other cards: those start over.
  const of = cards.map((c) => c.front).join("\n");
  const { queue, missed }: Omit<Revision, "of"> =
    kept?.of === of ? kept : { queue: cards.map((_, i) => i), missed: [] };
  const [turned, setTurned] = useState(false);
  const [dealt, setDealt] = useState(0);

  const start = (which: number[]) => {
    onKeep({ of, queue: which, missed: [] });
    setTurned(false);
    setDealt((n) => n + 1);
  };

  const answer = useCallback(
    (knew: boolean) => {
      if (!turned || queue.length === 0) return;
      const [now, ...rest] = queue;
      onKeep({
        of,
        queue: knew ? rest : [...rest, now],
        missed: knew || missed.includes(now) ? missed : [...missed, now],
      });
      setTurned(false);
      setDealt((n) => n + 1);
    },
    [turned, queue, missed, of, onKeep],
  );

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement;
      if (el.closest("input, textarea, [contenteditable]")) return;
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      if (e.key === " " && !el.closest("button:not(.k-flip)")) {
        e.preventDefault();
        setTurned((v) => !v);
      } else if (e.key === "ArrowRight") answer(true);
      else if (e.key === "ArrowLeft") answer(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [answer]);

  const every = (
    <section className="k-every">
      <h2 className="k-every-title">{t("sessions.revise.every")}</h2>
      {cards.map((c, i) => (
        <Fold key={`${of}/${i}`} head={c.front} level="h3" shut>
          <p className="k-every-back" dir="auto">
            {c.back} <At ms={c.at} onJump={onJump} />
          </p>
        </Fold>
      ))}
    </section>
  );

  if (queue.length === 0) {
    return (
      <div className="k-revise">
        <div className="k-revised k-reveal" data-kind={session.kind}>
          <p className="k-revised-big">
            {missed.length === 0
              ? t("sessions.revise.all", { count: cards.length })
              : t("sessions.revise.some", {
                  knew: cards.length - missed.length,
                  total: cards.length,
                })}
          </p>
          <div className="k-revise-acts">
            {missed.length > 0 && (
              <button
                type="button"
                className="btn primary large"
                onClick={() => start(missed)}
              >
                {t("sessions.revise.missed")}
              </button>
            )}
            <button
              type="button"
              className={`btn large ${missed.length ? "secondary" : "primary"}`}
              onClick={() => start(cards.map((_, i) => i))}
            >
              {t("sessions.revise.restart")}
            </button>
          </div>
        </div>
        {every}
      </div>
    );
  }

  const card = cards[queue[0]];
  const known = cards.length - queue.length;
  return (
    <div className="k-revise">
      <div className="k-revise-top">
        <span className="k-revise-bar" aria-hidden="true">
          <span
            style={{
              translate: `calc(${known / cards.length - 1} * 100% * var(--k-dir, 1))`,
            }}
            data-kind={session.kind}
          />
        </span>
        <span className="k-time">
          {t("sessions.revise.left", { count: queue.length })}
        </span>
      </div>
      <button
        key={dealt}
        type="button"
        className="k-flip"
        data-turned={turned ? "1" : undefined}
        data-kind={session.kind}
        aria-label={turned ? card.back : card.front}
        aria-live="polite"
        onClick={() => setTurned((v) => !v)}
      >
        <span className="k-flip-in">
          <span className="k-face k-face-front" dir="auto">
            {card.front}
          </span>
          <span className="k-face k-face-back" dir="auto">
            {card.back}
          </span>
        </span>
      </button>
      <div className="k-revise-acts" data-turned={turned ? "1" : undefined}>
        {turned ? (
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
            onClick={() => setTurned(true)}
          >
            {t("sessions.revise.show")}
          </button>
        )}
      </div>
      {every}
    </div>
  );
};
