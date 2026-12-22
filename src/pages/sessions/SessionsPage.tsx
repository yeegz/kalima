import React, { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  commands,
  type Session,
  type SessionKind,
  type SessionListItem,
} from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { ActionGlyph } from "@/components/shell/Glyph";
import { languageName } from "@/lib/constants/languages";
import { PageFrame } from "../PageFrame";
import { BoardSwitch, useFlip } from "../styles/controls";
import { AskBox } from "./AskBox";
import { SessionView } from "./SessionView";
import { useLiveSession } from "./useLiveSession";
import { LivePanel } from "./LivePanel";
import {
  clock,
  dayLabel,
  dayStart,
  KIND_GLYPH,
  timeOfDay,
} from "./sessionFormat";
import "./sessions.css";

const KINDS: SessionKind[] = ["meeting", "lecture", "note"];
const KIND_KEY = "kalima.sessions.kind";
const SYSTEM_KEY = "kalima.sessions.systemAudio";

/**
 * Sessions: keep the mic open for a meeting, a lecture or a note, and get
 * organised notes when it stops. The page starts one (or shows the one
 * running), searches and answers questions across all of them, and lists
 * them by day. `focus` opens one session.
 */
export const SessionsPage: React.FC<{ focus?: string }> = ({ focus }) => {
  const { t } = useTranslation();
  const { live, setLive, clockMs, levels, finished } = useLiveSession();
  const [open, setOpen] = useState<{ id: string; at: number | null } | null>(
    focus ? { id: focus, at: null } : null,
  );
  const [items, setItems] = useState<SessionListItem[] | null>(null);

  useEffect(() => {
    if (focus) setOpen({ id: focus, at: null });
  }, [focus]);

  useEffect(() => {
    commands.listSessions().then((res) => {
      if (res.status === "ok") setItems(res.data);
    });
  }, [finished, live?.id, open]);

  const openAt = (id: string, at: number | null) => setOpen({ id, at });

  if (open) {
    return (
      <SessionView
        id={open.id}
        jumpTo={open.at}
        live={live?.id === open.id ? live : null}
        clockMs={clockMs}
        levels={levels}
        onBack={() => setOpen(null)}
        onOpen={openAt}
        onDeleted={() => setOpen(null)}
      />
    );
  }

  const past = (items ?? []).filter((i) => i.id !== live?.id);

  return (
    <PageFrame title={t("shell.pages.sessions")}>
      {live ? (
        <LivePanel
          session={live}
          clockMs={clockMs}
          levels={levels}
          onOpen={() => openAt(live.id, null)}
        />
      ) : (
        <StartPanel onStarted={setLive} />
      )}

      {past.length > 0 && (
        <AskBox placeholder={t("sessions.find.placeholder")} onOpen={openAt} />
      )}

      {items && past.length === 0 && !live && (
        <div className="k-ses-empty">
          <p className="h">{t("sessions.list.emptyTitle")}</p>
          <p className="sub">{t("sessions.list.emptyLine")}</p>
        </div>
      )}

      <SessionList items={past} onOpen={(id) => openAt(id, null)} />
    </PageFrame>
  );
};

/** Pick what kind of session, then Start. Remembers the last choice. */
const StartPanel: React.FC<{ onStarted: (s: Session) => void }> = ({
  onStarted,
}) => {
  const { t } = useTranslation();
  const [kind, setKind] = useState<SessionKind>(
    () => (localStorage.getItem(KIND_KEY) as SessionKind) || "meeting",
  );
  const [system, setSystem] = useState(
    () => localStorage.getItem(SYSTEM_KEY) !== "0",
  );
  const [starting, setStarting] = useState(false);
  const flip = useFlip();
  const index = Math.max(0, KINDS.indexOf(kind));

  const start = async () => {
    setStarting(true);
    localStorage.setItem(KIND_KEY, kind);
    localStorage.setItem(SYSTEM_KEY, system ? "1" : "0");
    const res = await commands.startSession(kind, system);
    setStarting(false);
    if (res.status === "ok") onStarted(res.data);
    else
      notify({
        title: t("sessions.start.failed"),
        detail: res.error,
        level: "error",
      });
  };

  return (
    <section className="card k-ses-start">
      <div className="k-ses-start-top">
        <h2 className="h">{t("sessions.start.title")}</h2>
        <div
          role="radiogroup"
          aria-label={t("sessions.start.title")}
          className="seg2 k-seg3 k-ses-kinds"
        >
          <span
            className="segthumb"
            style={{
              transform: `translateX(${index * 100 * (flip < 0 ? -1 : 1)}%)`,
            }}
          />
          {KINDS.map((k) => (
            <button
              key={k}
              type="button"
              role="radio"
              aria-checked={kind === k}
              className="segbtn"
              onClick={() => setKind(k)}
            >
              <ActionGlyph name={KIND_GLYPH[k]} />
              {t(`sessions.start.kinds.${k}`)}
            </button>
          ))}
        </div>
      </div>
      <div className="k-ses-start-bottom">
        <p className="sub">{t(`sessions.start.kindLines.${kind}`)}</p>
        {kind === "meeting" && (
          <label className="k-ses-system">
            <BoardSwitch
              on={system}
              label={t("sessions.start.systemAudio")}
              onChange={setSystem}
            />
            <span>{t("sessions.start.systemAudio")}</span>
          </label>
        )}
        <button
          type="button"
          className="btn primary large k-ses-go"
          onClick={start}
          disabled={starting}
        >
          <ActionGlyph name="wave" />
          {t("sessions.start.button")}
        </button>
      </div>
    </section>
  );
};

/** Past sessions by day, newest first. */
const SessionList: React.FC<{
  items: SessionListItem[];
  onOpen: (id: string) => void;
}> = ({ items, onOpen }) => {
  const { t, i18n } = useTranslation();
  const days = useMemo(() => {
    const groups = new Map<number, SessionListItem[]>();
    for (const item of items) {
      const day = dayStart(item.started_at);
      groups.set(day, [...(groups.get(day) ?? []), item]);
    }
    return [...groups.entries()];
  }, [items]);

  if (!items.length) return null;
  return (
    <div className="k-ses-days">
      {days.map(([day, list]) => (
        <section key={day} className="k-ses-day">
          <h3 className="k-ses-dayname">
            {dayLabel(day, i18n.language, t("home.today"), t("home.yesterday"))}
          </h3>
          <div className="card k-ses-rows">
            {list.map((item) => (
              <button
                key={item.id}
                type="button"
                className="k-ses-row"
                onClick={() => onOpen(item.id)}
              >
                <span className="k-ses-plate" data-kind={item.kind}>
                  <ActionGlyph name={KIND_GLYPH[item.kind]} />
                </span>
                <span className="k-ses-main">
                  <span className="k-ses-title" dir="auto">
                    {item.title}
                  </span>
                  {item.overview ? (
                    <span className="k-ses-overview" dir="auto">
                      {item.overview}
                    </span>
                  ) : item.status !== "done" ? (
                    <span className="k-ses-overview">
                      {t("sessions.list.writing")}
                    </span>
                  ) : null}
                </span>
                <span className="k-ses-meta">
                  <span>{timeOfDay(item.started_at, i18n.language)}</span>
                  <span>
                    {item.duration_ms < 60_000
                      ? t("sessions.list.underMinute")
                      : t("sessions.list.minutes", {
                          count: Math.round(item.duration_ms / 60_000),
                        })}
                  </span>
                  {item.action_count > 0 && (
                    <span>
                      {t("sessions.list.tasks", { count: item.action_count })}
                    </span>
                  )}
                  {item.languages.length > 0 && (
                    <span>
                      {item.languages
                        .slice(0, 2)
                        .map((l) => languageName(l, i18n.language))
                        .join(", ")}
                    </span>
                  )}
                </span>
              </button>
            ))}
          </div>
        </section>
      ))}
    </div>
  );
};
