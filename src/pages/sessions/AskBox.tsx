import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands, type Answer, type SearchHit } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { clock, splitCitations } from "./sessionFormat";

/**
 * Search and Ask in one field, across every session or inside one. Typing
 * searches as you go (titles, notes and every transcript line); Return or
 * Ask sends the words as a question, and the answer cites the moments it
 * comes from: each [n] opens the session at that point.
 */
export const AskBox: React.FC<{
  /** Inside one session: search and ask only there. */
  sessionId?: string;
  placeholder: string;
  /** Questions to offer before anything is typed. */
  suggestions?: string[];
  onOpen: (sessionId: string, atMs: number | null) => void;
}> = ({ sessionId, placeholder, suggestions = [], onOpen }) => {
  const { t } = useTranslation();
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<SearchHit[]>([]);
  const [answer, setAnswer] = useState<Answer | null>(null);
  const [asking, setAsking] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  const asked = useRef("");

  // Search as you type, a beat after the last key.
  useEffect(() => {
    const q = query.trim();
    if (!q) {
      setHits([]);
      return;
    }
    let live = true;
    const timer = setTimeout(() => {
      commands.searchSessions(q).then((all) => {
        if (!live) return;
        setHits(
          sessionId ? all.filter((h) => h.session_id === sessionId) : all,
        );
      });
    }, 180);
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [query, sessionId]);

  const ask = async (question: string) => {
    const q = question.trim();
    if (!q || asking) return;
    asked.current = q;
    setQuery(q);
    setAsking(true);
    setFailed(null);
    setAnswer(null);
    const res = await commands.askSessions(sessionId ?? null, q);
    if (asked.current !== q) return;
    setAsking(false);
    if (res.status === "ok") setAnswer(res.data);
    else setFailed(res.error);
  };

  const clear = () => {
    asked.current = "";
    setQuery("");
    setAnswer(null);
    setFailed(null);
    setAsking(false);
  };

  const showSuggestions = !query && !answer && suggestions.length > 0;
  const bySession = sessionId
    ? null
    : hits.reduce<Map<string, SearchHit[]>>((groups, hit) => {
        const list = groups.get(hit.session_id) ?? [];
        list.push(hit);
        groups.set(hit.session_id, list);
        return groups;
      }, new Map());

  return (
    <div className="k-ask">
      <form
        className="k-ask-bar"
        onSubmit={(e) => {
          e.preventDefault();
          ask(query);
        }}
      >
        <label className="sfield k-ask-field">
          <ActionGlyph name="search" style={{ color: "var(--ink3)" }} />
          <input
            type="text"
            dir="auto"
            value={query}
            placeholder={placeholder}
            aria-label={placeholder}
            onChange={(e) => {
              setQuery(e.target.value);
              if (answer || failed) {
                setAnswer(null);
                setFailed(null);
              }
            }}
            onKeyDown={(e) => {
              if (e.key === "Escape" && query) {
                e.stopPropagation();
                clear();
              }
            }}
          />
        </label>
        <button
          type="submit"
          className="btn primary k-ask-go"
          disabled={!query.trim() || asking}
        >
          {asking ? t("sessions.find.asking") : t("sessions.find.ask")}
        </button>
      </form>

      {showSuggestions && (
        <div className="k-ask-suggest">
          {suggestions.map((q) => (
            <button
              key={q}
              type="button"
              className="k-ask-chip"
              dir="auto"
              onClick={() => ask(q)}
            >
              {q}
            </button>
          ))}
        </div>
      )}

      {failed && <p className="k-ask-note">{failed}</p>}

      {answer && (
        <AnswerCard answer={answer} onOpen={onOpen} single={!!sessionId} />
      )}

      {!answer && !asking && query.trim() && (
        <div className="k-hits">
          {hits.length === 0 ? (
            <p className="k-ask-note">{t("sessions.find.nothing")}</p>
          ) : (
            <>
              <p className="k-hits-count">
                {t("sessions.find.results", { count: hits.length })}
              </p>
              {bySession
                ? [...bySession.entries()].slice(0, 12).map(([id, list]) => (
                    <div className="k-hits-group" key={id}>
                      <button
                        type="button"
                        className="k-hits-title"
                        onClick={() => onOpen(id, null)}
                      >
                        {list[0].title}
                      </button>
                      {list.slice(0, 4).map((hit, i) => (
                        <HitRow
                          key={i}
                          hit={hit}
                          query={query}
                          onOpen={onOpen}
                        />
                      ))}
                    </div>
                  ))
                : hits
                    .slice(0, 30)
                    .map((hit, i) => (
                      <HitRow key={i} hit={hit} query={query} onOpen={onOpen} />
                    ))}
            </>
          )}
        </div>
      )}
    </div>
  );
};

const HitRow: React.FC<{
  hit: SearchHit;
  query: string;
  onOpen: (sessionId: string, atMs: number | null) => void;
}> = ({ hit, query, onOpen }) => {
  const { t } = useTranslation();
  const where =
    hit.found_in === "title"
      ? t("sessions.find.inTitle")
      : hit.found_in === "notes"
        ? t("sessions.find.inNotes")
        : t("sessions.find.inTranscript");
  return (
    <button
      type="button"
      className="k-hit"
      onClick={() => onOpen(hit.session_id, hit.at_ms ?? null)}
    >
      <span className="k-hit-where">
        {hit.at_ms != null ? clock(hit.at_ms) : where}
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

const AnswerCard: React.FC<{
  answer: Answer;
  single: boolean;
  onOpen: (sessionId: string, atMs: number | null) => void;
}> = ({ answer, single, onOpen }) => {
  const { t } = useTranslation();
  const cite = (n: number) => answer.sources[n - 1];
  const cited = answer.cited
    .map((n) => ({ n, source: cite(n) }))
    .filter((c) => c.source);
  return (
    <div className="k-answer">
      {answer.text ? (
        <p className="k-answer-text" dir="auto">
          {splitCitations(answer.text).map((part, i) =>
            "text" in part ? (
              <React.Fragment key={i}>{part.text}</React.Fragment>
            ) : (
              part.cites.map((n) =>
                cite(n) ? (
                  <button
                    key={`${i}-${n}`}
                    type="button"
                    className="k-cite"
                    title={t("sessions.view.jump", {
                      time: clock(cite(n).at_ms),
                    })}
                    onClick={() => onOpen(cite(n).session_id, cite(n).at_ms)}
                  >
                    {n}
                  </button>
                ) : null,
              )
            ),
          )}
        </p>
      ) : (
        <p className="k-ask-note">
          {answer.made_by
            ? t("sessions.find.nothing")
            : t("sessions.find.noModel")}
        </p>
      )}
      {cited.length > 0 && (
        <ol className="k-sources">
          {cited.map(({ n, source }) => (
            <li key={n}>
              <button
                type="button"
                className="k-source"
                onClick={() => onOpen(source.session_id, source.at_ms)}
              >
                <span className="k-cite k-cite-static">{n}</span>
                <span className="k-source-body">
                  {!single && (
                    <span className="k-source-title">{source.title}</span>
                  )}
                  <span className="k-source-quote" dir="auto">
                    {source.quote}
                  </span>
                </span>
                <span className="k-hit-where">{clock(source.at_ms)}</span>
              </button>
            </li>
          ))}
        </ol>
      )}
      {answer.made_by && answer.text && (
        <p className="k-answer-by">
          {t("sessions.find.answeredBy", { name: answer.made_by })}
          {answer.on_device ? `, ${t("sessions.find.onDevice")}` : ""}
        </p>
      )}
    </div>
  );
};
