import React, {
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type { Session } from "@/bindings";
import { prefersReducedMotion } from "@/lib/utils/motion";
import { capturing } from "./sessionStore";
import { ActionGlyph } from "@/components/shell/Glyph";
import type { Sound } from "./Sound";
import { useReading } from "./Outline";
import { topicsOf } from "./topics";
import { clock, speakerOf } from "./sessionFormat";
import { lineKey, LineWords } from "./Line";
import { PersonName } from "./Voices";

/** Where to go in the transcript. A new object goes there again. */
export type Target = { at: number };

/**
 * Everything said, with the chapters as headings in it and beside it. The
 * chapter being read is picked out as the page scrolls. `target` glides to
 * the line spoken at that moment and lights it.
 */
export const TranscriptTab: React.FC<{
  session: Session;
  target: Target | null;
  /** When it was kept: a line's time then plays it. */
  sound?: Sound | null;
  /** A line or a name is being put right here: stay when the notes start. */
  onWork?: () => void;
}> = ({ session, target, sound, onWork }) => {
  const { t } = useTranslation();
  const rootRef = useRef<HTMLDivElement>(null);
  const [lit, setLit] = useState<number | null>(null);
  /** The line whose speaker is being named. */
  const [naming, setNaming] = useState<string | null>(null);
  const segments = session.segments ?? [];
  const marks = session.marks ?? [];

  const chapters = useMemo(
    () => topicsOf(session.notes?.chapters),
    [session.notes],
  );
  const showChapters = chapters.length > 1;
  // The chapter at the top of the window.
  const reading = useReading(rootRef, showChapters, segments.length);

  const goTo = (atMs: number) => {
    const lines = [
      ...(rootRef.current?.querySelectorAll<HTMLElement>("[data-at]") ?? []),
    ];
    // The line that was being spoken at that moment.
    let line = lines[0];
    for (const l of lines) {
      if (Number(l.dataset.at) <= atMs + 500) line = l;
      else break;
    }
    if (!line) return;
    const far =
      Math.abs(line.getBoundingClientRect().top) > window.innerHeight * 2;
    line.scrollIntoView({
      behavior: far || prefersReducedMotion() ? "auto" : "smooth",
      block: "center",
    });
    // Lines far off have an estimated height until they are drawn.
    if (far)
      requestAnimationFrame(() =>
        line.scrollIntoView({ behavior: "auto", block: "center" }),
      );
    const at = Number(line.dataset.at);
    setLit(null);
    requestAnimationFrame(() => setLit(at));
  };

  useEffect(() => {
    if (!target) return;
    const frame = requestAnimationFrame(() => goTo(target.at));
    return () => cancelAnimationFrame(frame);
  }, [target]);

  // While it is recorded the newest words are what matters: the page opens at
  // them and stays with them, unless it was scrolled away.
  const live = capturing(session);
  const atEnd = useRef(!target);
  // Nor while a line is being corrected: it stays under the pointer.
  const busy = useRef(false);
  useEffect(() => {
    const page = rootRef.current?.closest(".page");
    if (!page || !live) return;
    const onScroll = () => {
      atEnd.current =
        page.scrollHeight - page.scrollTop - page.clientHeight < 80;
    };
    page.addEventListener("scroll", onScroll, { passive: true });
    return () => page.removeEventListener("scroll", onScroll);
  }, [live]);
  useLayoutEffect(() => {
    if (!live || !atEnd.current || busy.current) return;
    // Someone in it is being named; that line can go too.
    if (naming && segments.some((seg) => lineKey(seg) === naming)) return;
    const frame = requestAnimationFrame(() => {
      const page = rootRef.current?.closest(".page");
      page?.scrollTo({ top: page.scrollHeight });
    });
    return () => cancelAnimationFrame(frame);
  }, [live, segments.length]);

  let nextChapter = 0;
  let nextMark = 0;
  return (
    <div className="k-read" data-chapters={showChapters ? "1" : undefined}>
      {showChapters && (
        <nav className="k-timeline" aria-label={t("sessions.view.timeline")}>
          {chapters.map((ch, i) => (
            <button
              key={i}
              type="button"
              className="k-chapter"
              aria-current={reading === i ? "true" : undefined}
              onClick={() => goTo(ch.at_ms)}
            >
              <span>
                <bdi>{ch.title}</bdi>
              </span>
              <span className="k-time">{clock(ch.at_ms)}</span>
            </button>
          ))}
        </nav>
      )}
      <div className="k-transcript" data-live={live || undefined} ref={rootRef}>
        {segments.map((seg, i) => {
          const before: React.ReactNode[] = [];
          let headed = false;
          while (
            showChapters &&
            nextChapter < chapters.length &&
            chapters[nextChapter].at_ms <= seg.start_ms + 500
          ) {
            before.push(
              <h3
                key={`c${nextChapter}`}
                className="k-chapter-head"
                data-part={nextChapter}
              >
                <bdi>{chapters[nextChapter].title}</bdi>
              </h3>,
            );
            nextChapter += 1;
            headed = true;
          }
          const until = segments[i + 1]?.start_ms ?? Infinity;
          const after: React.ReactNode[] = [];
          while (
            nextMark < marks.length &&
            (marks[nextMark].at_ms ?? 0) < until
          ) {
            after.push(
              <p key={`m${nextMark}`} className="k-marked">
                <span className="k-dia" aria-hidden="true" />
                <span>
                  <bdi>{marks[nextMark].text || t("sessions.view.marked")}</bdi>
                </span>
              </p>,
            );
            nextMark += 1;
          }
          const who = speakerOf(t, session, seg);
          const hearing =
            !!sound?.playing &&
            sound.at >= seg.start_ms - 50 &&
            sound.at < Math.min(until, seg.end_ms + 1500);
          const says =
            who &&
            (headed ||
              who.name !== speakerOf(t, session, segments[i - 1])?.name);
          return (
            <React.Fragment key={lineKey(seg)}>
              {before}
              {says && (
                <div className={`k-says ${who.tone}`}>
                  <PersonName
                    session={session}
                    who={who}
                    editing={naming === lineKey(seg)}
                    onEdit={(on) => {
                      if (on) onWork?.();
                      setNaming(on ? lineKey(seg) : null);
                    }}
                    tip={t("sessions.tips.name")}
                  />
                </div>
              )}
              <div
                className="k-line"
                data-at={seg.start_ms}
                data-hearing={hearing || undefined}
                data-lit={lit === seg.start_ms ? "1" : undefined}
                onAnimationEnd={(e) =>
                  e.animationName === "k-lit" && setLit(null)
                }
              >
                {sound ? (
                  <button
                    type="button"
                    className="k-time k-hear"
                    aria-label={`${t(hearing ? "home.row.pause" : "home.row.play")} ${clock(seg.start_ms)}`}
                    onClick={() =>
                      hearing ? sound.toggle() : sound.playFrom(seg.start_ms)
                    }
                  >
                    <ActionGlyph name={hearing ? "pause" : "play"} />
                    <span>{clock(seg.start_ms)}</span>
                  </button>
                ) : (
                  <span className="k-time">{clock(seg.start_ms)}</span>
                )}
                <LineWords
                  session={session}
                  seg={seg}
                  onBusy={(on) => {
                    if (on) onWork?.();
                    busy.current = on;
                  }}
                  onNew={() => setNaming(lineKey(seg))}
                />
              </div>
              {after}
            </React.Fragment>
          );
        })}
      </div>
    </div>
  );
};
