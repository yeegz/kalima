import React, { useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ListedTask, SessionListItem } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { languageName } from "@/lib/constants/languages";
import { Bones } from "./Bones";
import { Tick, useTicks } from "./NotesTab";
import { RenameField } from "./RenameField";
import { SessionMenu } from "./SessionMenu";
import type { Tab } from "./SessionView";
import { knownOf } from "./revised";
import { useSessionStore } from "./sessionStore";
import {
  dayLabel,
  dayStart,
  KIND_GLYPH,
  ownerName,
  sessionTitle,
  timeOfDay,
} from "./sessionFormat";

/** Recordings as cards with what's in them, or as a list by day. */
export type Look = "cards" | "list";

type Shared = {
  /** All from one folder, so none says which. */
  inFolder: boolean;
  picked: Set<string> | null;
  onPick: (id: string) => void;
  onOpen: (id: string, tab?: Tab) => void;
  onRename: (id: string, title: string) => void;
  onDelete: (id: string) => void;
};

/** Tasks a card has room for. */
const SHOWN_TASKS = 3;

/**
 * Past ones, newest first. Cards come in two groups: those that still ask
 * something of you, then the rest. A card stays in its group while its last
 * task is ticked, and is sorted again the next time the page opens.
 */
export const SessionList: React.FC<
  { items: SessionListItem[]; look: Look } & Shared
> = ({ items, look, ...shared }) => {
  const { t, i18n } = useTranslation();
  const groupOf = useRef(new Map<string, "toDo" | "clear">());
  const days = useMemo(() => {
    const groups = new Map<number, SessionListItem[]>();
    for (const item of items) {
      const day = dayStart(item.started_at);
      groups.set(day, [...(groups.get(day) ?? []), item]);
    }
    return [...groups.entries()];
  }, [items]);

  if (!items.length) return null;

  if (look === "list")
    return (
      <div className="k-ses-days">
        {days.map(([day, list]) => (
          <section key={day} className="k-ses-day">
            <h2 className="k-ses-dayname">
              {dayLabel(
                day,
                i18n.language,
                t("home.today"),
                t("home.yesterday"),
              )}
            </h2>
            <div className="k-ses-rows">
              {list.map((item) => (
                <Recording key={item.id} item={item} {...shared} />
              ))}
            </div>
          </section>
        ))}
      </div>
    );

  for (const item of items) {
    // Its tasks aren't known until its notes are written.
    if (item.status !== "done") groupOf.current.delete(item.id);
    else if (!groupOf.current.has(item.id))
      groupOf.current.set(
        item.id,
        item.tasks.some((task) => !task.done) ? "toDo" : "clear",
      );
  }
  const groups = (["toDo", "clear"] as const)
    .map((name) => ({
      name,
      list: items.filter(
        (item) => (groupOf.current.get(item.id) ?? "toDo") === name,
      ),
    }))
    .filter(({ list }) => list.length > 0);
  return (
    <div className="k-ses-days">
      {groups.map(({ name, list }) => (
        <section key={name} className="k-ses-day">
          <h2 className="k-ses-dayname">{t(`sessions.list.${name}`)}</h2>
          <div className="k-ses-cards">
            {list.map((item) => (
              <Recording key={item.id} item={item} card {...shared} />
            ))}
          </div>
        </section>
      ))}
    </div>
  );
};

/** One of them: click to open, "…" for the rest. */
const Recording: React.FC<
  { item: SessionListItem; card?: boolean } & Shared
> = ({ item, card, inFolder, picked, onPick, onOpen, onRename, onDelete }) => {
  const { t, i18n } = useTranslation();
  const [doing, setDoing] = useState<"rename" | "delete" | null>(null);
  const title = sessionTitle(t, item);
  const on = !!picked?.has(item.id);
  const ready = item.status === "done";
  const beat = useSessionStore((s) => s.progress[item.id] ?? 0);
  const left = item.tasks.filter((task) => !task.done).length;

  const length =
    item.duration_ms < 60_000
      ? t("sessions.list.underMinute")
      : t("sessions.list.minutes", {
          count: Math.round(item.duration_ms / 60_000),
        });
  const meta = (
    card
      ? [
          dayLabel(
            item.started_at,
            i18n.language,
            t("home.today"),
            t("home.yesterday"),
          ),
          length,
        ]
      : [
          !inFolder && item.folder,
          length,
          left > 0 && t("sessions.list.tasks", { count: left }),
          ...item.languages
            .slice(0, 2)
            .map((l) => languageName(l, i18n.language)),
        ]
  )
    .filter(Boolean)
    // Each keeps its own direction beside the others.
    .map((part) => `\u2068${part}\u2069`)
    .join(" · ");

  const pick = picked && (
    <span className="k-ses-plate k-ses-pick" data-on={on || undefined}>
      {on && <ActionGlyph name="check" />}
    </span>
  );
  const name =
    doing === "rename" ? (
      <RenameField
        className="k-ses-title k-ses-rename"
        label={t("sessions.view.rename")}
        value={title}
        onDone={(next) => {
          setDoing(null);
          if (next) onRename(item.id, next);
        }}
      />
    ) : (
      <span className="k-ses-title" dir="auto">
        {title}
      </span>
    );
  const about =
    doing === "delete" ? (
      <span className="k-confirm k-ses-sure" role="alertdialog">
        <p>{t("sessions.view.deleteConfirm")}</p>
        <button
          type="button"
          className="btn danger sm"
          autoFocus
          onClick={() => onDelete(item.id)}
        >
          {t("sessions.view.deleteYes")}
        </button>
        <button
          type="button"
          className="btn secondary sm"
          onClick={() => setDoing(null)}
        >
          {t("sessions.view.cancel")}
        </button>
      </span>
    ) : (
      <span className="k-ses-overview" dir="auto">
        {!ready
          ? t("sessions.list.writing")
          : (card ? item.takeaway : item.overview) ||
            t("sessions.view.noWords")}
      </span>
    );
  const bones = !ready &&
    item.status !== "recording" &&
    item.status !== "paused" && (
      <Bones lines={card ? [94, 62] : [70]} beat={beat} />
    );
  const menu = !picked && ready && (
    <SessionMenu
      id={item.id}
      kind={item.kind}
      folder={item.folder}
      onRename={() => setDoing("rename")}
      onDelete={() => setDoing("delete")}
    />
  );
  const cover = (
    <button
      type="button"
      className="k-ses-open"
      aria-label={title}
      aria-pressed={picked ? on : undefined}
      onClick={() => (picked ? onPick(item.id) : onOpen(item.id))}
    />
  );

  if (card)
    return (
      <article className="k-ses-row k-past" data-picked={on || undefined}>
        {cover}
        <div className="k-past-top">
          {pick}
          {!inFolder && item.folder && (
            <span className="k-past-folder">
              <ActionGlyph name="folder" />
              <bdi>{item.folder}</bdi>
            </span>
          )}
          <span className="k-ses-meta">{meta}</span>
          <span className="k-past-more">{menu}</span>
        </div>
        {name}
        {about}
        {bones}
        {ready && (
          // Kept in place under the question, so the cards below don't jump up.
          <div
            className="k-past-facts"
            data-away={doing === "delete" || undefined}
          >
            <CardFacts
              // Other notes come with other tasks.
              key={item.tasks.map((task) => task.text).join("\n")}
              item={item}
              busy={!!picked}
              onRevise={() => onOpen(item.id, "revise")}
            />
          </div>
        )}
      </article>
    );
  return (
    <div className="k-ses-row" data-picked={on || undefined}>
      {cover}
      {pick || (
        <span className="k-ses-plate" data-kind={item.kind}>
          <ActionGlyph name={KIND_GLYPH[item.kind]} />
        </span>
      )}
      <span className="k-ses-main">
        {name}
        {about}
        {bones}
        <span className="k-ses-meta">{meta}</span>
      </span>
      <span className="k-ses-end">
        <span className="k-time">
          {timeOfDay(item.started_at, i18n.language)}
        </span>
        {menu}
      </span>
    </div>
  );
};

/**
 * What the recording left behind: what was settled, what to do (ticked off
 * right here), and what is open or worth going over.
 */
const CardFacts: React.FC<{
  item: SessionListItem;
  /** Picking cards, so nothing on them answers a click. */
  busy: boolean;
  onRevise: () => void;
}> = ({ item, busy, onRevise }) => {
  const { t } = useTranslation();
  const { mine, tick } = useTicks(item.id);
  // The ones open when the page came up stay, ticked or not.
  const [open] = useState(() =>
    item.tasks.filter((task) => !task.done).map((task) => task.index),
  );
  const tasks = open
    .slice(0, SHOWN_TASKS)
    .map((i) => item.tasks.find((task) => task.index === i))
    .filter((task): task is ListedTask => !!task);
  const more = open.length - tasks.length;
  const due = tasks.length === 0 ? item.due : null;
  const revise =
    item.kind === "lecture" && item.to_revise > 1
      ? Math.max(0, item.to_revise - knownOf(item.id).size)
      : 0;
  const asked = item.kind === "lecture" ? 0 : item.open_questions;

  return (
    <>
      {item.decided && (
        <p className="k-past-fact">
          <span>{t("sessions.list.decided")}</span>
          <bdi>{item.decided}</bdi>
        </p>
      )}
      {due && (
        <p className="k-past-fact">
          <span>{t("sessions.view.dates")}</span>
          <bdi>{due}</bdi>
        </p>
      )}
      {tasks.length > 0 && (
        <ul className="k-past-tasks">
          {tasks.map((task) => {
            const done = mine[task.index] ?? task.done;
            return (
              <li
                key={task.index}
                className="k-task"
                dir="auto"
                data-done={done ? "1" : undefined}
              >
                <Tick
                  done={done}
                  label={task.text}
                  onChange={(on) => !busy && tick(task.index, on)}
                />
                <span className="k-point-text">{task.text}</span>
                {task.owner && (
                  <bdi className="k-point-owner">
                    {ownerName(t, task.owner)}
                  </bdi>
                )}
              </li>
            );
          })}
        </ul>
      )}
      {(more > 0 || asked > 0 || revise > 0) && (
        <div className="k-past-foot">
          {more > 0 && <span>{t("sessions.list.more", { count: more })}</span>}
          {asked > 0 && (
            <span>{t("sessions.list.open", { count: asked })}</span>
          )}
          {revise > 0 && (
            <button
              type="button"
              className="btn secondary sm"
              disabled={busy}
              onClick={onRevise}
            >
              <ActionGlyph name="cards" />
              {t("sessions.list.revise", { count: revise })}
            </button>
          )}
        </div>
      )}
    </>
  );
};
