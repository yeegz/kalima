import React, { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { open as pickFile } from "@tauri-apps/plugin-dialog";
import { commands, type SessionKind, type SessionListItem } from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { ActionGlyph } from "@/components/shell/Glyph";
import { Tabs } from "@/components/shell/Tabs";
import { Tooltip } from "@/components/ui/Tooltip";
import { Choice } from "./Choice";
import { KIND_PAGE } from "@/components/shell/routes";
import { MEDIA_EXTENSIONS } from "@/components/settings/history/transcribeFiles";
import { languageName } from "@/lib/constants/languages";
import { PageFrame } from "../PageFrame";
import { AskDock } from "./AskDock";
import { SessionView, type Tab } from "./SessionView";
import { SessionList, type Look } from "./SessionList";
import { LivePanel } from "./LivePanel";
import { VoiceRibbon } from "./VoiceRibbon";
import { Menu } from "./Menu";
import { RenameField } from "./RenameField";
import { FolderChoices, SessionMenu, useChange } from "./SessionMenu";
import {
  PLACES,
  placeOf,
  setPlaceOf,
  setWantsSound,
  startNow,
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

const PLACE_GLYPH = {
  online: "screen",
  room: "people",
  hybrid: "hybrid",
} as const;

const leaveLive = () =>
  useSessionStore.setState(({ live }) => ({ leftLive: live?.id ?? null }));

/** The one that is open, and where in it. */
type Opened = { id: string; at: number | null; tab?: Tab };

const LOOK_KEY = "kalima.sessions.look";
const LOOKS = [
  { id: "cards", glyph: "grid" },
  { id: "list", glyph: "listI" },
] as const satisfies readonly { id: Look; glyph: string }[];

/**
 * Meetings, Lectures or Voice notes: one page for each kind. It starts one (or
 * shows the full transcript of the one running), searches and answers questions across them, and
 * keeps them by day and in folders. `focus` opens one; a new `visit` (the
 * sidebar clicked again) goes back to the list.
 */
export const SessionsPage: React.FC<{
  kind: SessionKind;
  visit: { focus?: string; recording?: string };
}> = ({ kind, visit }) => {
  const { focus } = visit;
  const { t } = useTranslation();
  const change = useChange();
  const live = useSessionStore((s) => s.live);
  const version = useSessionStore((s) => s.version);
  // One being recorded opens with all its words, until its page is left.
  const running = useSessionStore((s) =>
    s.live?.kind === kind && s.live.id !== s.leftLive ? s.live.id : null,
  );
  const [open, setOpen] = useState<Opened | null>(() => {
    const id = visit.recording ? null : (focus ?? running);
    return id ? { id, at: null } : null;
  });
  const [items, setItems] = useState<SessionListItem[] | null>(null);
  /** A recording picked, to write notes from. */
  const [file, setFile] = useState<string | null>(visit.recording ?? null);
  const shownFile = useRef(file);
  shownFile.current = file;
  const [folder, setFolder] = useState("");
  /** The ones picked, while picking; none otherwise. */
  const [look, setLook] = useState<Look>(() =>
    localStorage.getItem(LOOK_KEY) === "list" ? "list" : "cards",
  );
  const [picked, setPicked] = useState<Set<string> | null>(null);

  useEffect(followSessions, []);
  const seen = useRef(visit);
  useEffect(() => {
    if (seen.current === visit) return;
    seen.current = visit;
    setFile(visit.recording ?? null);
    if (!visit.focus) leaveLive();
    setOpen(visit.focus ? { id: visit.focus, at: null } : null);
  }, [visit]);
  useEffect(() => {
    if (running && !file) setOpen((now) => now ?? { id: running, at: null });
  }, [running, file]);

  useEffect(() => {
    if (open) return;
    let active = true;
    commands.listSessions().then((res) => {
      if (!active) return;
      if (res.status === "ok") setItems(res.data);
      else
        notify({
          title: t("sessions.live.failed"),
          detail: troubleText(t, res.error),
          level: "error",
        });
    });
    return () => {
      active = false;
    };
  }, [version, open, t]);

  if (open) {
    return (
      <SessionView
        key={open.id}
        id={open.id}
        jumpTo={open.at}
        openTab={open.tab}
        from={kind}
        onBack={() => {
          leaveLive();
          setOpen(null);
        }}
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
  const openAt = (id: string, at: number | null, tab?: Tab) =>
    setOpen({ id, at, tab });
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
            // Another one was picked while this one was read in.
            if (shownFile.current !== file) return;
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
        <div className="k-ses-none">
          <div className="k-ghosts" aria-hidden="true">
            {[3, 2].map((tasks) => (
              <div key={tasks} className="k-ghost">
                <i className="title" />
                <i />
                <i className="short" />
                {Array.from({ length: tasks }, (_, i) => (
                  <span key={i}>
                    <b />
                    <i />
                  </span>
                ))}
              </div>
            ))}
          </div>
          <p>{t("sessions.list.emptyLine")}</p>
        </div>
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
              <Tooltip key={id} text={t(`sessions.manage.${id}`)}>
                <button
                  type="button"
                  role="radio"
                  aria-checked={look === id}
                  aria-label={t(`sessions.manage.${id}`)}
                  className="iconbtn"
                  onClick={() => {
                    setLook(id);
                    localStorage.setItem(LOOK_KEY, id);
                  }}
                >
                  <ActionGlyph name={glyph} />
                </button>
              </Tooltip>
            ))}
          </div>
          <Tooltip text={t("sessions.tips.select")}>
            <button
              type="button"
              className="act quiet k-ses-select"
              aria-pressed={!!picked}
              onClick={() => setPicked(picked ? null : new Set())}
            >
              <ActionGlyph name={picked ? "close" : "check"} />
              {t(picked ? "home.select.done" : "home.select.start")}
            </button>
          </Tooltip>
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
        onOpen={(id, tab) => openAt(id, null, tab)}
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
    try {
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
    } catch {
      notify({ title: t("sessions.start.importFailed"), level: "error" });
    }
  };
  return (
    <Tooltip text={t("sessions.tips.import")} placement="below">
      <button type="button" className="btn secondary" onClick={pick}>
        <ActionGlyph name="upload" />
        {t("sessions.start.import")}
      </button>
    </Tooltip>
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
  const [place, setPlace] = useState(() => placeOf(kind));
  const [keep, setKeep] = useState(wantsSound);
  const [starting, setStarting] = useState(false);

  const start = async () => {
    setStarting(true);
    try {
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
    } catch {
      notify({
        title: t(
          file ? "sessions.start.importFailed" : "sessions.start.failed",
        ),
        level: "error",
      });
    } finally {
      setStarting(false);
    }
  };

  return (
    <section className="card k-start" data-kind={kind} aria-busy={starting}>
      {file ? (
        <div className="k-start-source">
          <ActionGlyph name="file" />
          <div>
            <h2 className="k-start-file">
              <bdi>{file.split(/[\\/]/).pop()}</bdi>
            </h2>
            <p className="k-source-detail">
              {t(`sessions.start.kindLines.${kind}`)}
            </p>
          </div>
        </div>
      ) : (
        <>
          <p className="k-start-line">
            {t(`sessions.start.kindLines.${kind}`)}
          </p>
          <VoiceRibbon split={false} state="idle" />
          {kind !== "note" && (
            <div className="k-input-choice">
              <Tabs
                kind="radio"
                className="k-place"
                label={t("sessions.start.place")}
                value={place}
                onChange={(next) => {
                  setPlace(next);
                  setPlaceOf(kind, next);
                }}
                items={PLACES.map((id) => ({
                  id,
                  label: t(`sessions.start.places.${id}`),
                  icon: <ActionGlyph name={PLACE_GLYPH[id]} />,
                }))}
              />
              <p className="k-source-detail" aria-live="polite">
                {t(`sessions.tips.places.${place}`)}
              </p>
            </div>
          )}
        </>
      )}
      <div className="k-start-foot">
        <div className="k-start-opts">
          {kind !== "note" && <VoicesSwitch />}
          <Choice
            glyph="wave"
            tip={t("sessions.tips.keep")}
            label={t("sessions.start.keepSound")}
            on={keep}
            onChange={(on) => {
              setKeep(on);
              setWantsSound(on);
            }}
          />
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
          <ActionGlyph name={file ? "file" : "record"} />
          <span role="status">
            {file
              ? t(
                  starting
                    ? "sessions.start.importing"
                    : "sessions.start.goFile",
                )
              : t(
                  starting
                    ? "sessions.start.starting"
                    : `sessions.start.go.${kind}`,
                )}
          </span>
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
