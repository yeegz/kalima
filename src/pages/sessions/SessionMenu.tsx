import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands, type SessionKind } from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { ActionGlyph } from "@/components/shell/Glyph";
import { isComposingKeyEvent } from "@/lib/utils/keyboard";
import { Menu } from "./Menu";
import { KIND_GLYPH, KINDS, troubleText } from "./sessionFormat";

/** Says why a change didn't take, when one didn't. */
export const useChange = () => {
  const { t } = useTranslation();
  return async (
    runs: Promise<{ status: "ok" } | { status: "error"; error: string }>[],
  ) => {
    const failed = (await Promise.all(runs)).find((r) => r.status === "error");
    if (failed?.status === "error")
      notify({
        title: t("sessions.live.failed"),
        detail: troubleText(t, failed.error),
        level: "error",
      });
    return !failed;
  };
};

/** The folders of this kind, none, and a field to name a new one. */
export const FolderChoices: React.FC<{
  kind: SessionKind;
  /** The one it is in now, when that is one. */
  now?: string;
  /** It took the place of what had the focus. */
  autoFocus?: boolean;
  onPick: (folder: string) => void;
}> = ({ kind, now, autoFocus, onPick }) => {
  const { t } = useTranslation();
  const [folders, setFolders] = useState<string[]>([]);
  const [name, setName] = useState("");
  useEffect(() => {
    commands.listSessions().then((res) => {
      if (res.status === "ok")
        setFolders(
          [
            ...new Set(
              res.data.filter((s) => s.kind === kind).map((s) => s.folder),
            ),
          ]
            .filter(Boolean)
            .sort((a, b) => a.localeCompare(b)),
        );
    });
  }, [kind]);
  return (
    <>
      <input
        className="k-folder-new"
        autoFocus={autoFocus}
        dir="auto"
        maxLength={60}
        placeholder={t("sessions.manage.newFolder")}
        aria-label={t("sessions.manage.newFolder")}
        value={name}
        onChange={(e) => setName(e.target.value)}
        onKeyDown={(e) => {
          if (isComposingKeyEvent(e.nativeEvent)) return;
          if (e.key === "Enter" && name.trim()) onPick(name.trim());
        }}
      />
      {["", ...folders].map((folder) => (
        <button
          key={folder}
          type="button"
          role="menuitemradio"
          aria-checked={folder === now}
          className="mitem"
          onClick={() => onPick(folder)}
        >
          <ActionGlyph name={folder === now ? "check" : "folder"} />
          <span className="k-folder-name">
            <bdi>{folder || t("sessions.manage.noFolder")}</bdi>
          </span>
        </button>
      ))}
    </>
  );
};

type Doing = {
  id: string;
  kind: SessionKind;
  folder: string;
  onRename?: () => void;
  onRewrite?: () => void;
  onDropSound?: () => void;
  onDelete: () => void;
};

/** Everything that can be done with one recording, behind its "…". */
export const SessionMenu: React.FC<Doing> = (doing) => {
  const { t } = useTranslation();
  return (
    <Menu
      label={t("home.row.more")}
      className="iconbtn k-more"
      place="end"
      floating
      face={<ActionGlyph name="more" />}
    >
      {(close) => <Choices {...doing} close={close} />}
    </Menu>
  );
};

/** What the menu holds; the folders take its place when asked for. */
const Choices: React.FC<Doing & { close: () => void }> = ({
  id,
  kind,
  folder,
  onRename,
  onRewrite,
  onDropSound,
  onDelete,
  close,
}) => {
  const { t } = useTranslation();
  const change = useChange();
  const [filing, setFiling] = useState(false);

  const setKind = async (next: SessionKind) => {
    if (next === kind) return;
    // A lecture's notes are not a meeting's.
    if (await change([commands.setSessionKind(id, next)]))
      change([commands.summariseSession(id)]);
  };

  if (filing)
    return (
      <FolderChoices
        kind={kind}
        now={folder}
        autoFocus
        onPick={(next) => {
          close();
          if (next !== folder) change([commands.fileSession(id, next)]);
        }}
      />
    );

  const item = (
    glyph: React.ComponentProps<typeof ActionGlyph>["name"],
    words: string,
    run: () => void,
    tone = "",
  ) => (
    <button
      type="button"
      role="menuitem"
      className={`mitem${tone}`}
      onClick={() => {
        close();
        run();
      }}
    >
      <ActionGlyph name={glyph} />
      <span>{words}</span>
    </button>
  );
  return (
    <>
      {onRename && item("edit", t("sessions.view.rename"), onRename)}
      <button
        type="button"
        role="menuitem"
        className="mitem"
        onClick={() => setFiling(true)}
      >
        <ActionGlyph name="folder" />
        <span>{t("sessions.manage.folder")}</span>
      </button>
      {onRewrite && item("retry", t("sessions.view.rewrite"), onRewrite)}
      {onDropSound && item("wave", t("sessions.view.deleteSound"), onDropSound)}
      <div className="k-pop-kinds" role="group">
        {KINDS.map((k) => (
          <button
            key={k}
            type="button"
            role="menuitemradio"
            aria-checked={k === kind}
            className="mitem"
            onClick={() => {
              close();
              setKind(k);
            }}
          >
            <ActionGlyph name={KIND_GLYPH[k]} />
            <span>{t(`sessions.start.kinds.${k}`)}</span>
            {k === kind && <ActionGlyph name="check" className="ai k-pop-on" />}
          </button>
        ))}
      </div>
      {item("trash", t("sessions.view.delete"), onDelete, " danger")}
    </>
  );
};
