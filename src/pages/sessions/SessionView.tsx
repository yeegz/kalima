import React, { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands, type Session, type SessionKind } from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { Tabs } from "@/components/shell/Tabs";
import { languageName } from "@/lib/constants/languages";
import { ActionGlyph } from "@/components/shell/Glyph";
import { KIND_PAGE } from "@/components/shell/routes";
import { AskDock, type AskHandle } from "./AskDock";
import { LivePanel, WritingUp } from "./LivePanel";
import { NotesTab } from "./NotesTab";
import { TranscriptTab, type Target } from "./TranscriptTab";
import { countStudy, ReviseTab, type Revision } from "./ReviseTab";
import { VoiceNames } from "./Voices";
import { Menu } from "./Menu";
import { SoundBar, useSound, type Sound } from "./Sound";
import { RenameField } from "./RenameField";
import { FolderChoices, SessionMenu, useChange } from "./SessionMenu";
import {
  capturing as isCapturing,
  forgetSession,
  useSessionStore,
} from "./sessionStore";
import {
  clock,
  fullDate,
  KIND_GLYPH,
  peopleIn,
  sessionTitle,
  troubleText,
} from "./sessionFormat";

export type Tab = "notes" | "transcript" | "revise";
const TAB_GLYPH = {
  notes: "notes",
  transcript: "said",
  revise: "cards",
} as const satisfies Record<Tab, string>;

/**
 * One session: its notes, its transcript and, for a lecture, cards to revise
 * from, with Ask at the foot of all three. Every time on a note or number in
 * an answer opens that line of the transcript; going back to the notes finds
 * them where they were left.
 */
export const SessionView: React.FC<{
  id: string;
  jumpTo: number | null;
  /** The tab to open at, unless a moment is being gone to. */
  openTab?: Tab;
  /** The page it was opened from. */
  from: SessionKind;
  onBack: () => void;
  onDeleted: () => void;
}> = ({ id, jumpTo, openTab = "notes", from, onBack, onDeleted }) => {
  const { t, i18n } = useTranslation();
  const [stored, setStored] = useState<Session | null>(null);
  const [gone, setGone] = useState(false);
  const latest = useSessionStore((s) => s.latest[id]);
  const session = latest ?? stored;
  const [tab, setTab] = useState<Tab>(jumpTo != null ? "transcript" : openTab);
  const [target, setTarget] = useState<Target | null>(
    jumpTo != null ? { at: jumpTo } : null,
  );
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [revision, setRevision] = useState<Revision | null>(null);
  const sound = useSound(session);
  const pageRef = useRef<HTMLDivElement>(null);
  const askRef = useRef<AskHandle>(null);
  const left = useRef<Partial<Record<Tab, number>>>({});

  useEffect(() => {
    let alive = true;
    setStored(null);
    setGone(false);
    commands.getSession(id).then((res) => {
      if (!alive) return;
      if (res.status === "ok") setStored(res.data);
      else setGone(true);
    });
    return () => {
      alive = false;
    };
  }, [id]);

  // Nothing needs to say its notes are ready while this shows them.
  useEffect(() => {
    useSessionStore.setState({ viewing: id });
    return () => useSessionStore.setState({ viewing: null });
  }, [id]);

  const show = (next: Tab) => {
    if (next === tab) return;
    if (pageRef.current) left.current[tab] = pageRef.current.scrollTop;
    setTab(next);
  };
  const jump = (at: number) => {
    show("transcript");
    setTarget({ at });
  };
  // A tab opens where it was left, unless a line is being gone to.
  useLayoutEffect(() => {
    if (pageRef.current && !target)
      pageRef.current.scrollTop = left.current[tab] ?? 0;
  }, [tab]);

  if (!session) {
    return (
      <div className="page">
        <div className="page-inner">
          <BackButton from={from} onBack={onBack} />
          {gone && <p className="k-ses-none">{t("sessions.view.gone")}</p>}
        </div>
      </div>
    );
  }

  const segments = session.segments ?? [];
  const capturing = isCapturing(session);
  const writing = !capturing && session.status !== "done";
  const cards = countStudy(session);
  const tabs: Tab[] = [
    ...((session.notes && segments.length) || writing
      ? (["notes"] as const)
      : []),
    ...(segments.length ? (["transcript"] as const) : []),
    ...(session.notes && cards > 1 && session.kind === "lecture"
      ? (["revise"] as const)
      : []),
  ];
  const now: Tab | undefined = tabs.includes(tab) ? tab : tabs[0];

  const rewrite = async () => {
    const res = await commands.summariseSession(session.id);
    if (res.status === "ok") {
      setStored(res.data);
      setRevision(null);
    } else
      notify({
        title: t("sessions.view.rewriteFailed"),
        detail: troubleText(t, res.error),
        level: "error",
      });
  };

  const copy = async () => {
    const res = await commands.sessionMarkdown(session.id);
    const copied =
      res.status === "ok" &&
      (await navigator.clipboard.writeText(res.data).then(
        () => true,
        () => false,
      ));
    notify(
      copied
        ? { title: t("sessions.view.copied") }
        : { title: t("sessions.view.copyFailed"), level: "error" },
    );
  };

  const dropSound = async () => {
    const res = await commands.deleteSessionSound(session.id);
    if (res.status === "error")
      notify({
        title: t("sessions.live.failed"),
        detail: troubleText(t, res.error),
        level: "error",
      });
  };

  const remove = async () => {
    const res = await commands.deleteSession(session.id);
    if (res.status === "ok") {
      forgetSession(session.id);
      onDeleted();
    } else
      notify({
        title: t("sessions.view.deleteFailed"),
        detail: troubleText(t, res.error),
        level: "error",
      });
  };

  const rename = async (title: string) => {
    const next = title.trim();
    if (!next || next === sessionTitle(t, session)) return;
    setStored({ ...session, title: next, named: true });
    const res = await commands.renameSession(session.id, next);
    if (res.status === "error") {
      setStored(session);
      notify({
        title: t("sessions.view.renameFailed"),
        detail: troubleText(t, res.error),
        level: "error",
      });
    }
  };

  return (
    <div className="page k-sv" data-kind={session.kind} ref={pageRef}>
      <div className="page-inner">
        <div className="k-sv-bar">
          <BackButton from={from} onBack={onBack} />
          {!capturing && !writing && (
            <div className="k-sv-acts">
              {segments.length > 0 && (
                <button
                  type="button"
                  className="btn secondary sm"
                  onClick={copy}
                >
                  <ActionGlyph name="copy" />
                  {t("sessions.view.copy")}
                </button>
              )}
              <SessionMenu
                id={session.id}
                kind={session.kind}
                folder={session.folder ?? ""}
                onRewrite={
                  segments.length > 0 || session.warning === "part_failed"
                    ? rewrite
                    : undefined
                }
                onDropSound={sound ? dropSound : undefined}
                onDelete={() => setConfirmDelete(true)}
              />
            </div>
          )}
        </div>
        {confirmDelete && (
          <div className="card k-confirm k-sv-sure" role="alertdialog">
            <p>{t("sessions.view.deleteConfirm")}</p>
            <button
              type="button"
              className="btn danger sm"
              autoFocus
              onClick={remove}
            >
              {t("sessions.view.deleteYes")}
            </button>
            <button
              type="button"
              className="btn secondary sm"
              onClick={() => setConfirmDelete(false)}
            >
              {t("sessions.view.cancel")}
            </button>
          </div>
        )}

        <header className="k-sv-head">
          <div className="k-sv-name">
            <ActionGlyph
              name={KIND_GLYPH[session.kind]}
              className="ai k-sv-kind"
            />
            <EditableTitle
              value={sessionTitle(t, session)}
              label={t("sessions.view.rename")}
              onSave={rename}
            />
          </div>
          <Details session={session} running={capturing} sound={sound} />
        </header>

        {capturing && <LivePanel session={session} />}
        {writing && <WritingUp session={session} />}
        {!capturing && session.warning && (
          <p className="k-sv-warn" role="status">
            {troubleText(t, session.warning)}
          </p>
        )}

        {session.status === "done" &&
          session.notes &&
          (session.corrected ?? []).length > 0 && (
            <p className="k-sv-warn k-sv-old" role="status">
              {t("sessions.line.notesOld")}
              <button
                type="button"
                className="btn secondary sm"
                onClick={rewrite}
              >
                <ActionGlyph name="retry" />
                {t("sessions.view.rewrite")}
              </button>
            </p>
          )}

        {tabs.length > 1 && now && (
          <Tabs
            items={tabs.map((id) => ({
              id,
              label: t(`sessions.view.tabs.${id}`),
              icon: <ActionGlyph name={TAB_GLYPH[id]} />,
            }))}
            value={now}
            onChange={(next) => {
              setTarget(null);
              show(next);
            }}
          />
        )}

        {now === "notes" && (
          <NotesTab
            session={session}
            onJump={jump}
            onAsk={(q) => askRef.current?.ask(q)}
          />
        )}
        {now === "transcript" && (
          <TranscriptTab
            session={session}
            target={target}
            sound={sound}
            onWork={() => setTab("transcript")}
          />
        )}
        {now === "revise" && (
          <ReviseTab
            session={session}
            onJump={jump}
            kept={revision}
            onKeep={setRevision}
          />
        )}
        {!now &&
          session.status === "done" &&
          (!session.warning || session.warning === "other_microphone") && (
            <p className="k-ses-none">{t("sessions.view.noWords")}</p>
          )}
        {session.status === "recording" && segments.length === 0 && (
          <p className="k-live-wait">{t("sessions.live.waiting")}</p>
        )}

        {segments.length > 0 && now !== "revise" && (
          <AskDock
            ref={askRef}
            docked
            among={[session.id]}
            placeholder={t(`sessions.view.askThis.${session.kind}`)}
            onOpen={(_, at) => (at != null ? jump(at) : show("notes"))}
          />
        )}
      </div>
    </div>
  );
};

/** What the page is about: when, how long, where it's kept, who and in what. */
const Details: React.FC<{
  session: Session;
  running: boolean;
  sound: Sound | null;
}> = ({ session, running, sound }) => {
  const { t, i18n } = useTranslation();
  const change = useChange();
  const folder = session.folder ?? "";
  const heard = new Map<string, number>();
  for (const s of session.segments ?? [])
    if (s.language)
      heard.set(s.language, (heard.get(s.language) ?? 0) + s.text.length);
  const languages = [...heard]
    .sort((a, b) => b[1] - a[1])
    .slice(0, 3)
    .map(([code]) => languageName(code, i18n.language));
  const fact = (
    glyph: React.ComponentProps<typeof ActionGlyph>["name"],
    name: string,
    value: React.ReactNode,
    wide = false,
  ) => (
    <div className="k-detail" data-wide={wide || undefined}>
      <dt title={name}>
        <ActionGlyph name={glyph} />
        <span className="sr-only">{name}</span>
      </dt>
      <dd>{value}</dd>
    </div>
  );
  return (
    <dl className="k-details">
      {fact(
        "calendar",
        t("sessions.details.date"),
        fullDate(session.started_at, i18n.language),
      )}
      {!running &&
        fact("clock", t("sessions.details.length"), clock(session.duration_ms))}
      {languages.length > 0 &&
        fact("globe2", t("sessions.details.language"), languages.join(", "))}
      {session.status === "done" &&
        fact(
          "folder",
          t("sessions.details.folder"),
          <Menu
            label={t("sessions.manage.folder")}
            className="k-detail-btn"
            face={
              <bdi data-none={!folder || undefined}>
                {folder || t("sessions.manage.noFolder")}
              </bdi>
            }
          >
            {(close) => (
              <FolderChoices
                kind={session.kind}
                now={folder}
                onPick={(next) => {
                  close();
                  if (next !== folder)
                    change([commands.fileSession(session.id, next)]);
                }}
              />
            )}
          </Menu>,
        )}
      {session.status === "done" &&
        peopleIn(t, session).length > 0 &&
        fact(
          "people",
          t("sessions.voices.title"),
          <VoiceNames session={session} />,
          true,
        )}
      {sound &&
        fact(
          "wave",
          t("sessions.details.sound"),
          <SoundBar sound={sound} length={session.duration_ms} />,
          true,
        )}
    </dl>
  );
};

const BackButton: React.FC<{ from: SessionKind; onBack: () => void }> = ({
  from,
  onBack,
}) => {
  const { t } = useTranslation();
  return (
    <button type="button" className="k-back" onClick={onBack}>
      <ActionGlyph name="back" />
      {t(`shell.pages.${KIND_PAGE[from]}`)}
    </button>
  );
};

/** The title, renamed in place: click, type, Return. */
const EditableTitle: React.FC<{
  value: string;
  label: string;
  onSave: (v: string) => void;
}> = ({ value, label, onSave }) => {
  const [editing, setEditing] = useState(false);
  if (editing)
    return (
      <RenameField
        className="pagetitle k-sv-titlefield"
        label={label}
        value={value}
        onDone={(name) => {
          setEditing(false);
          if (name) onSave(name);
        }}
      />
    );
  return (
    <h1 className="pagetitle k-sv-title">
      <button
        type="button"
        className="k-sv-titlebtn"
        title={label}
        onClick={() => setEditing(true)}
      >
        <bdi>{value}</bdi>
      </button>
    </h1>
  );
};
