import React, { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { open as pickFile } from "@tauri-apps/plugin-dialog";
import { commands, type SessionKind, type SessionListItem } from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { ActionGlyph } from "@/components/shell/Glyph";
import { KIND_PAGE } from "@/components/shell/routes";
import { MEDIA_EXTENSIONS } from "@/components/settings/history/transcribeFiles";
import { languageName } from "@/lib/constants/languages";
import { PageFrame } from "../PageFrame";
import { BoardSwitch } from "../styles/controls";
import { AskDock } from "./AskDock";
import { SessionView } from "./SessionView";
import { LivePanel } from "./LivePanel";
import { VoiceRibbon } from "./VoiceRibbon";
import { Menu } from "./Menu";
import { RenameField } from "./RenameField";
import { FolderChoices, SessionMenu, useChange } from "./SessionMenu";
import {
  setWantsCallSound,
  setWantsSound,
  startNow,
  wantsCallSound,
  wantsSound,
} from "./startSession";
import { followSessions, forgetSession, useSessionStore } from "./sessionStore";
import {
  dayLabel,
  sessionTitle,
  dayStart,
  KIND_GLYPH,
  timeOfDay,
  troubleText,
} from "./sessionFormat";
import { VoicesSwitch, wantsVoices } from "./Voices";
import "./sessions.css";

/** Recordings as cards with what's in them, or as a list by day. */
type Look = "cards" | "list";
const LOOK_KEY = "kalima.sessions.look";
const LOOKS = [
  { id: "cards", glyph: "grid" },
  { id: "list", glyph: "listI" },
] as const satisfies readonly { id: Look; glyph: string }[];

/**
 * Meetings, Lectures or Voice notes: one page for each kind. It starts one (or
 * shows the one running), searches and answers questions across them, and
 * keeps them by day and in folders. `focus` opens one; a new `visit` (the
 * sidebar clicked again) goes back to the list.
 */
export const SessionsPage: React.FC<{
  kind: SessionKind;
  visit: { focus?: string };
}> = ({ kind, visit }) => {
  const { focus } = visit;
  const { t } = useTranslation();
  const change = useChange();
  const live = useSessionStore((s) => s.live);
  const version = useSessionStore((s) => s.version);
  const [open, setOpen] = useState<{ id: string; at: number | null } | null>(
    focus ? { id: focus, at: null } : null,
  );
  const [items, setItems] = useState<SessionListItem[] | null>(null);
  /** A recording picked, to write notes from. */
  const [file, setFile] = useState<string | null>(null);
  const [folder, setFolder] = useState("");
  /** The ones picked, while picking; none otherwise. */
  const [look, setLook] = useState<Look>(() =>
    localStorage.getItem(LOOK_KEY) === "list" ? "list" : "cards",
  );
  const [picked, setPicked] = useState<Set<string> | null>(null);

  useEffect(followSessions, []);
  useEffect(() => {
    setOpen(visit.focus ? { id: visit.focus, at: null } : null);
  }, [visit]);

  useEffect(() => {
    if (open) return;
    commands.listSessions().then((res) => {
      if (res.status === "ok") setItems(res.data);
    });
  }, [version, open]);

  if (open) {
    return (
      <SessionView
        key={open.id}
        id={open.id}
        jumpTo={open.at}
        from={kind}
        onBack={() => setOpen(null)}
        onDeleted={() => setOpen(null)}
      />
    );
  }

  const past = (items ?? []).filter(
    (i) => i.kind === kind && i.id !== live?.id,
  );
  const folders = [...new Set(past.map((i) => i.folder).filter(Boolean))].sort(
    (a, b) => a.localeCompare(b),
  );
  // A folder is gone once nothing is in it.
  const inFolder = folders.includes(folder) ? folder : "";
  const shown = inFolder ? past.filter((i) => i.folder === inFolder) : past;
  const openAt = (id: string, at: number | null) => setOpen({ id, at });
  const here = live?.kind === kind;

  const remove = async (ids: string[]) => {
    await change(
      ids.map(async (id) => {
        const res = await commands.deleteSession(id);
        if (res.status === "ok") forgetSession(id);
        return res;
      }),
    );
  };
  const moveTo = (ids: string[], next: string) =>
    change(ids.map((id) => commands.fileSession(id, next)));

  return (
    <PageFrame
      title={t(`shell.pages.${KIND_PAGE[kind]}`)}
      aside={<ImportButton onPicked={setFile} />}
    >
      {live && here && (
        <LivePanel session={live} onOpen={() => openAt(live.id, null)} />
      )}
      {(file || !live) && (
        <StartPanel
          key={file}
          kind={kind}
          file={file}
          onCancel={() => setFile(null)}
          onImported={(id) => {
            setFile(null);
            openAt(id, null);
          }}
        />
      )}

      {past.length > 0 && (
        <AskDock
          among={shown.map((i) => i.id)}
          placeholder={t("sessions.find.placeholder")}
          onOpen={openAt}
        />
      )}

      {items && past.length === 0 && !here && (
        <p className="k-ses-none">{t("sessions.list.emptyLine")}</p>
      )}

      {past.length > 0 && (
        <div className="k-ses-tools">
          {folders.length > 0 && (
            <div
              className="k-folders"
              role="radiogroup"
              aria-label={t("sessions.manage.folder")}
            >
              {["", ...folders].map((name) => (
                <button
                  key={name}
                  type="button"
                  role="radio"
                  aria-checked={name === inFolder}
                  className="k-folder"
                  onClick={() => setFolder(name)}
                >
                  {name && <ActionGlyph name="folder" />}
                  <bdi>{name || t("sessions.manage.all")}</bdi>
                </button>
              ))}
            </div>
          )}
          <div
            className="k-look"
            role="radiogroup"
            aria-label={t("sessions.manage.look")}
          >
            {LOOKS.map(({ id, glyph }) => (
              <button
                key={id}
                type="button"
                role="radio"
                aria-checked={look === id}
                aria-label={t(`sessions.manage.${id}`)}
                title={t(`sessions.manage.${id}`)}
                className="iconbtn"
                onClick={() => {
                  setLook(id);
                  localStorage.setItem(LOOK_KEY, id);
                }}
              >
                <ActionGlyph name={glyph} />
              </button>
            ))}
          </div>
          <button
            type="button"
            className="act quiet k-ses-select"
            aria-pressed={!!picked}
            onClick={() => setPicked(picked ? null : new Set())}
          >
            <ActionGlyph name={picked ? "close" : "check"} />
            {t(picked ? "home.select.done" : "home.select.start")}
          </button>
        </div>
      )}

      <SessionList
        items={shown}
        look={look}
        inFolder={!!inFolder}
        picked={picked}
        onPick={(id) => {
          const next = new Set(picked);
          if (!next.delete(id)) next.add(id);
          setPicked(next);
        }}
        onOpen={(id) => openAt(id, null)}
        onRename={(id, title) => change([commands.renameSession(id, title)])}
        onDelete={(id) => remove([id])}
      />

      {picked && picked.size > 0 && (
        <PickedBar
          kind={kind}
          count={picked.size}
          onFile={(next) => {
            moveTo([...picked], next);
            setPicked(null);
          }}
          onDelete={() => {
            remove([...picked]);
            setPicked(null);
          }}
        />
      )}
    </PageFrame>
  );
};

/** Notes from a voice memo or a call recorded somewhere else. */
const ImportButton: React.FC<{ onPicked: (path: string) => void }> = ({
  onPicked,
}) => {
  const { t } = useTranslation();
  const pick = async () => {
    const path = await pickFile({
      multiple: false,
      directory: false,
      filters: [
        {
          name: t("settings.history.mediaFiles"),
          extensions: MEDIA_EXTENSIONS,
        },
      ],
    });
    if (typeof path === "string") onPicked(path);
  };
  return (
    <button type="button" className="btn secondary" onClick={pick}>
      <ActionGlyph name="upload" />
      {t("sessions.start.import")}
    </button>
  );
};

/**
 * Start, with the choices this kind has. Its row of dots becomes the voices
 * once it runs. With a `file` it writes notes from a recording instead.
 */
const StartPanel: React.FC<{
  kind: SessionKind;
  file: string | null;
  onCancel: () => void;
  onImported: (id: string) => void;
}> = ({ kind, file, onCancel, onImported }) => {
  const { t } = useTranslation();
  const [system, setSystem] = useState(wantsCallSound);
  const [keep, setKeep] = useState(wantsSound);
  const [starting, setStarting] = useState(false);

  const start = async () => {
    setStarting(true);
    if (file) {
      const res = await commands.importSession(
        kind,
        file,
        wantsVoices(),
        wantsSound(),
      );
      if (res.status === "ok") onImported(res.data.id);
      else
        notify({
          title: t("sessions.start.importFailed"),
          detail: troubleText(t, res.error),
          level: "error",
        });
    } else await startNow(t, kind);
    setStarting(false);
  };

  return (
    <section className="card k-start" data-kind={kind}>
      {file ? (
        <h2 className="k-start-file">
          <bdi>{file.split(/[\\/]/).pop()}</bdi>
        </h2>
      ) : (
        <>
          <p className="k-start-line">
            {t(`sessions.start.kindLines.${kind}`)}
          </p>
          <VoiceRibbon split={false} state="idle" />
        </>
      )}
      <div className="k-start-foot">
        <div className="k-start-opts">
          {kind === "meeting" && !file && (
            <label className="k-start-system">
              <BoardSwitch
                on={system}
                label={t("sessions.start.systemAudio")}
                onChange={(on) => {
                  setSystem(on);
                  setWantsCallSound(on);
                }}
              />
              <span>{t("sessions.start.systemAudio")}</span>
            </label>
          )}
          {kind !== "note" && <VoicesSwitch />}
          <label className="k-start-system">
            <BoardSwitch
              on={keep}
              label={t("sessions.start.keepSound")}
              onChange={(on) => {
                setKeep(on);
                setWantsSound(on);
              }}
            />
            <span>{t("sessions.start.keepSound")}</span>
          </label>
        </div>
        {file && (
          <button
            type="button"
            className="btn secondary large"
            onClick={onCancel}
            disabled={starting}
          >
            {t("sessions.view.cancel")}
          </button>
        )}
        <button
          type="button"
          className="btn primary large k-start-go"
          onClick={start}
          disabled={starting}
        >
          {file
            ? t(starting ? "sessions.start.importing" : "sessions.start.goFile")
            : t(
                starting
                  ? "sessions.start.starting"
                  : `sessions.start.go.${kind}`,
              )}
        </button>
      </div>
    </section>
  );
};

/** What to do with the ones picked. */
const PickedBar: React.FC<{
  kind: SessionKind;
  count: number;
  onFile: (folder: string) => void;
  onDelete: () => void;
}> = ({ kind, count, onFile, onDelete }) => {
  const { t, i18n } = useTranslation();
  const [sure, setSure] = useState(false);
  return (
    <div className="k-picked" role="toolbar">
      {sure ? (
        <>
          <span className="k-picked-count">
            {t("sessions.manage.deleteMany")}
          </span>
          <button type="button" className="btn danger sm" onClick={onDelete}>
            <ActionGlyph name="trash" />
            {t("sessions.view.delete")}
          </button>
          <button type="button" className="act" onClick={() => setSure(false)}>
            {t("sessions.view.cancel")}
          </button>
        </>
      ) : (
        <>
          <span className="k-picked-count">
            {t("home.select.count", {
              count,
              n: count.toLocaleString(i18n.language),
            })}
          </span>
          <Menu
            label={t("sessions.manage.folder")}
            className="btn secondary sm"
            place="up end"
            face={
              <>
                <ActionGlyph name="folder" />
                {t("sessions.manage.folder")}
              </>
            }
          >
            {(close) => (
              <FolderChoices
                kind={kind}
                onPick={(folder) => {
                  close();
                  onFile(folder);
                }}
              />
            )}
          </Menu>
          <button
            type="button"
            className="act danger"
            onClick={() => setSure(true)}
          >
            <ActionGlyph name="trash" />
            {t("sessions.view.delete")}
          </button>
        </>
      )}
    </div>
  );
};

/** Past ones by day, newest first. */
const SessionList: React.FC<{
  items: SessionListItem[];
  look: Look;
  /** All from one folder, so no row says which. */
  inFolder: boolean;
  picked: Set<string> | null;
  onPick: (id: string) => void;
  onOpen: (id: string) => void;
  onRename: (id: string, title: string) => void;
  onDelete: (id: string) => void;
}> = ({ items, look, ...row }) => {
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
  if (look === "cards")
    return (
      <div className="k-ses-cards">
        {items.map((item) => (
          <SessionRow key={item.id} item={item} dated {...row} />
        ))}
      </div>
    );
  return (
    <div className="k-ses-days">
      {days.map(([day, list]) => (
        <section key={day} className="k-ses-day">
          <h3 className="k-ses-dayname">
            {dayLabel(day, i18n.language, t("home.today"), t("home.yesterday"))}
          </h3>
          <div className="k-ses-rows">
            {list.map((item) => (
              <SessionRow key={item.id} item={item} {...row} />
            ))}
          </div>
        </section>
      ))}
    </div>
  );
};

/** One of them: click to open, "…" for the rest. */
const SessionRow: React.FC<{
  item: SessionListItem;
  /** Says the day, where no heading does. */
  dated?: boolean;
  inFolder: boolean;
  picked: Set<string> | null;
  onPick: (id: string) => void;
  onOpen: (id: string) => void;
  onRename: (id: string, title: string) => void;
  onDelete: (id: string) => void;
}> = ({
  item,
  dated,
  inFolder,
  picked,
  onPick,
  onOpen,
  onRename,
  onDelete,
}) => {
  const { t, i18n } = useTranslation();
  const [doing, setDoing] = useState<"rename" | "delete" | null>(null);
  const title = sessionTitle(t, item);
  const on = !!picked?.has(item.id);
  return (
    <div className="k-ses-row" data-picked={on || undefined}>
      <button
        type="button"
        className="k-ses-open"
        aria-label={title}
        aria-pressed={picked ? on : undefined}
        onClick={() => (picked ? onPick(item.id) : onOpen(item.id))}
      />
      {picked ? (
        <span className="k-ses-plate k-ses-pick" data-on={on || undefined}>
          {on && <ActionGlyph name="check" />}
        </span>
      ) : (
        <span className="k-ses-plate" data-kind={item.kind}>
          <ActionGlyph name={KIND_GLYPH[item.kind]} />
        </span>
      )}
      <span className="k-ses-main">
        {doing === "rename" ? (
          <RenameField
            className="k-ses-title k-ses-rename"
            label={t("sessions.view.rename")}
            value={title}
            onDone={(name) => {
              setDoing(null);
              if (name) onRename(item.id, name);
            }}
          />
        ) : (
          <span className="k-ses-title">
            <bdi>{title}</bdi>
          </span>
        )}
        {doing === "delete" ? (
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
          <span className="k-ses-overview">
            <bdi>
              {item.status !== "done"
                ? t("sessions.list.writing")
                : item.overview || t("sessions.view.noWords")}
            </bdi>
          </span>
        )}
        <span className="k-ses-meta">
          {[
            !inFolder && item.folder,
            item.duration_ms < 60_000
              ? t("sessions.list.underMinute")
              : t("sessions.list.minutes", {
                  count: Math.round(item.duration_ms / 60_000),
                }),
            item.action_count > 0 &&
              t("sessions.list.tasks", { count: item.action_count }),
            ...item.languages
              .slice(0, 2)
              .map((l) => languageName(l, i18n.language)),
          ]
            .filter(Boolean)
            // Each keeps its own direction beside the others.
            .map((part) => `\u2068${part}\u2069`)
            .join(" · ")}
        </span>
      </span>
      <span className="k-ses-end">
        <span className="k-time">
          {dated
            ? dayLabel(
                item.started_at,
                i18n.language,
                t("home.today"),
                t("home.yesterday"),
              )
            : timeOfDay(item.started_at, i18n.language)}
        </span>
        {!picked && item.status === "done" && (
          <SessionMenu
            id={item.id}
            kind={item.kind}
            folder={item.folder}
            onRename={() => setDoing("rename")}
            onDelete={() => setDoing("delete")}
          />
        )}
      </span>
    </div>
  );
};
