import React, {
  forwardRef,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { commands, type Answer, type SearchHit } from "@/bindings";
import { motionMs } from "@/lib/utils/motion";
import { ActionGlyph } from "@/components/shell/Glyph";
import { clock, splitCitations, troubleText } from "./sessionFormat";

type Exchange = {
  id: number;
  question: string;
  answer: Answer | null;
  error: string | null;
};

export type AskHandle = { ask: (question: string) => void };

type Open = (sessionId: string, atMs: number | null) => void;

/**
 * Search and Ask in one field, across every session or inside one. Typing
 * finds the words as you go; Return asks. The conversation stays above the
 * field, so a follow-up ("and who does that?") knows what came before, and
 * each number in an answer opens the moment it comes from.
 */
export const AskDock = forwardRef<
  AskHandle,
  {
    /** The sessions to search and ask: one, or a page's. */
    among: string[];
    /** Sticks to the foot of the page (a session), or sits in it (the list). */
    docked?: boolean;
    placeholder: string;
    onOpen: Open;
  }
>(({ among, docked, placeholder, onOpen }, ref) => {
  const { t } = useTranslation();
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<SearchHit[] | null>(null);
  const [thread, setThread] = useState<Exchange[]>([]);
  const [shown, setShown] = useState(true);
  const nextId = useRef(0);
  const listRef = useRef<HTMLDivElement>(null);
  const waiting = thread.some((x) => !x.answer && !x.error);

  // Search as you type, a beat after the last key.
  useEffect(() => {
    const q = query.trim();
    if (!q) {
      setHits(null);
      return;
    }
    let live = true;
    const timer = setTimeout(
      () => {
        commands.searchSessions(among, q).then((found) => {
          if (live) setHits(found);
        });
      },
      motionMs("--dur-quick", 180),
    );
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [query, among.join()]);

  const ask = async (question: string) => {
    const q = question.trim();
    if (!q) return;
    // One at a time: show the one being answered.
    if (waiting) {
      setShown(true);
      return;
    }
    const id = nextId.current++;
    const previous = thread
      .filter((x) => x.answer?.text)
      .map((x) => ({ question: x.question, answer: x.answer?.text ?? "" }));
    setQuery("");
    setShown(true);
    setThread((all) => [
      ...all,
      { id, question: q, answer: null, error: null },
    ]);
    const res = await commands.askSessions(among, q, previous);
    // Cleared meanwhile: there is nothing to put it in.
    setThread((all) =>
      all.map((x) =>
        x.id !== id
          ? x
          : res.status === "ok"
            ? { ...x, answer: res.data }
            : { ...x, error: res.error },
      ),
    );
  };
  useImperativeHandle(ref, () => ({ ask }));

  // The newest question starts at the top of what shows.
  useEffect(() => {
    const el = listRef.current;
    const last = el?.lastElementChild as HTMLElement | null;
    if (el && last) el.scrollTop = last.offsetTop - el.offsetTop;
  }, [thread]);

  const open: Open = (id, at) => {
    // Out of the way of the transcript it leads to.
    if (docked) {
      setShown(false);
      setQuery("");
    }
    onOpen(id, at);
  };

  const searching = query.trim().length > 0 && hits !== null;
  const talking = !searching && thread.length > 0 && shown;

  return (
    <div className="k-dock" data-docked={docked ? "1" : undefined}>
      {(searching || talking) && (
        <div className="k-dock-panel">
          {talking && (
            <div className="k-dock-bar">
              <button
                type="button"
                className="k-quiet"
                onClick={() => setThread([])}
              >
                {t("sessions.find.clear")}
              </button>
              {docked && (
                <button
                  type="button"
                  className="k-quiet"
                  onClick={() => setShown(false)}
                >
                  {t("sessions.find.hide")}
                </button>
              )}
            </div>
          )}
          <div className="k-dock-scroll" ref={listRef}>
            {searching ? (
              <Hits
                hits={hits}
                query={query}
                single={among.length === 1}
                onOpen={open}
              />
            ) : (
              thread.map((x) => (
                <article key={x.id} className="k-turn">
                  <h3 className="k-turn-q" dir="auto">
                    {x.question}
                  </h3>
                  {x.error ? (
                    <p className="k-ask-note" role="alert">
                      {troubleText(t, x.error)}
                    </p>
                  ) : x.answer ? (
                    <AnswerText
                      answer={x.answer}
                      single={among.length === 1}
                      onOpen={open}
                    />
                  ) : (
                    <Thinking />
                  )}
                </article>
              ))
            )}
          </div>
        </div>
      )}
      <form
        className="k-dock-field"
        onSubmit={(e) => {
          e.preventDefault();
          ask(query);
        }}
      >
        <ActionGlyph name="search" />
        <input
          type="text"
          dir={query ? "auto" : undefined}
          value={query}
          placeholder={
            thread.length ? t("sessions.find.followUp") : placeholder
          }
          aria-label={placeholder}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Escape" && query) {
              e.stopPropagation();
              setQuery("");
            }
          }}
        />
        {thread.length > 0 && !shown && !query && (
          <button
            type="button"
            className="btn secondary sm"
            onClick={() => setShown(true)}
          >
            {t("sessions.find.show")}
          </button>
        )}
        {query.trim() && (
          <button
            type="submit"
            className="btn primary sm k-dock-go"
            disabled={waiting}
          >
            {t("sessions.find.ask")}
          </button>
        )}
      </form>
    </div>
  );
});
AskDock.displayName = "AskDock";

/** Kalima's three diamonds, settling into words when it takes long. */
const Thinking: React.FC = () => {
  const { t } = useTranslation();
  const [long, setLong] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setLong(true), motionMs("--cap-wait", 8000));
    return () => clearTimeout(timer);
  }, []);
  return (
    <p className="k-thinking" role="status">
      <span className="k-thinking-dias" aria-hidden="true">
        <span className="k-dia" />
        <span className="k-dia" />
        <span className="k-dia" />
      </span>
      {long ? t("sessions.find.askingLong") : t("sessions.find.asking")}
    </p>
  );
};

const Hits: React.FC<{
  hits: SearchHit[];
  query: string;
  single: boolean;
  onOpen: Open;
}> = ({ hits, query, single, onOpen }) => {
  const { t } = useTranslation();
  if (hits.length === 0)
    return (
      <p className="k-ask-note">
        {single ? t("sessions.find.nothingHere") : t("sessions.find.nothing")}
      </p>
    );
  if (single)
    return (
      <>
        {hits.slice(0, 40).map((hit, i) => (
          <HitRow key={i} hit={hit} query={query} onOpen={onOpen} />
        ))}
      </>
    );
  const bySession = new Map<string, SearchHit[]>();
  for (const hit of hits)
    bySession.set(hit.session_id, [
      ...(bySession.get(hit.session_id) ?? []),
      hit,
    ]);
  return (
    <>
      {[...bySession.entries()].slice(0, 12).map(([id, list]) => (
        <div className="k-hits-group" key={id}>
          <button
            type="button"
            className="k-hits-title"
            dir="auto"
            onClick={() => onOpen(id, null)}
          >
            <Marked text={list[0].title} query={query} />
          </button>
          {list
            .filter((hit) => hit.found_in !== "title")
            .slice(0, 4)
            .map((hit, i) => (
              <HitRow key={i} hit={hit} query={query} onOpen={onOpen} />
            ))}
        </div>
      ))}
    </>
  );
};

const HitRow: React.FC<{ hit: SearchHit; query: string; onOpen: Open }> = ({
  hit,
  query,
  onOpen,
}) => {
  const { t } = useTranslation();
  return (
    <button
      type="button"
      className="k-hit"
      onClick={() => onOpen(hit.session_id, hit.at_ms ?? null)}
    >
      <span className="k-time">
        {hit.at_ms != null ? clock(hit.at_ms) : t("sessions.find.inNotes")}
      </span>
      <span className="k-hit-text" dir="auto">
        <Marked text={hit.snippet} query={query} />
      </span>
    </button>
  );
};

/** The snippet with the searched words picked out. */
const Marked: React.FC<{ text: string; query: string }> = ({ text, query }) => {
  const words = query
    .trim()
    .split(/\s+/)
    .filter((w) => w.length > 1)
    .map((w) => w.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  if (!words.length) return <>{text}</>;
  const re = new RegExp(`(${words.join("|")})`, "giu");
  return (
    <>
      {text
        .split(re)
        .map((part, i) => (i % 2 === 1 ? <mark key={i}>{part}</mark> : part))}
    </>
  );
};

/** An answer, its numbers leading to the lines quoted under it. */
const AnswerText: React.FC<{
  answer: Answer;
  single: boolean;
  onOpen: Open;
}> = ({ answer, single, onOpen }) => {
  const { t } = useTranslation();
  // Numbered as they come up in the answer: 1, 2, 3.
  const order: number[] = [];
  const parts = splitCitations(answer.text);
  for (const part of parts)
    if ("cites" in part)
      for (const n of part.cites)
        if (answer.sources[n - 1] && !order.includes(n)) order.push(n);
  // Without a model there is no text: the matching lines are the answer.
  const sources = (
    answer.text ? order : answer.sources.map((_, i) => i + 1)
  ).map((n) => answer.sources[n - 1]);

  return (
    <div className="k-answer">
      {answer.text ? (
        <p className="k-answer-text" dir="auto">
          {parts.map((part, i) =>
            "text" in part ? (
              <React.Fragment key={i}>
                {/* The number follows its word, not a space. */}
                {parts[i + 1] ? part.text.trimEnd() : part.text}
              </React.Fragment>
            ) : (
              part.cites
                .filter((n) => order.includes(n))
                .map((n) => {
                  const source = answer.sources[n - 1];
                  return (
                    <button
                      key={`${i}-${n}`}
                      type="button"
                      className="k-cite"
                      title={source.quote}
                      onClick={() =>
                        onOpen(source.session_id, source.at_ms ?? null)
                      }
                    >
                      {order.indexOf(n) + 1}
                    </button>
                  );
                })
            ),
          )}
        </p>
      ) : (
        <p className="k-ask-note">
          {answer.made_by
            ? t("sessions.find.noAnswer")
            : sources.length
              ? t("sessions.find.noModel")
              : t("sessions.find.nothing")}
        </p>
      )}
      {sources.length > 0 && (
        <ol className="k-sources">
          {sources.map((source, i) => (
            <li key={i}>
              <button
                type="button"
                className="k-source"
                onClick={() => onOpen(source.session_id, source.at_ms ?? null)}
              >
                <span className="k-cite" aria-hidden="true">
                  {i + 1}
                </span>
                <span className="k-source-body">
                  {!single && (
                    <span className="k-source-title" dir="auto">
                      {source.title}
                    </span>
                  )}
                  <span className="k-source-quote" dir="auto">
                    {source.quote}
                  </span>
                </span>
                <span className="k-time">
                  {source.at_ms != null
                    ? clock(source.at_ms)
                    : t("sessions.find.inNotes")}
                </span>
              </button>
            </li>
          ))}
        </ol>
      )}
      {answer.made_by && answer.text && (
        <p className="k-answer-by">
          {answer.on_device
            ? t("sessions.find.answeredHere", { name: answer.made_by })
            : t("sessions.find.answeredBy", { name: answer.made_by })}
        </p>
      )}
    </div>
  );
};
