import React, { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  commands,
  type LineChange,
  type Segment,
  type Session,
} from "@/bindings";
import { isComposingKeyEvent } from "@/lib/utils/keyboard";
import { notify } from "@/stores/noticeStore";
import { ActionGlyph } from "@/components/shell/Glyph";
import { Tooltip } from "@/components/ui/Tooltip";
import { Menu } from "./Menu";
import {
  peopleIn,
  personKey,
  speakerOf,
  troubleText,
  type Person,
} from "./sessionFormat";

/**
 * What tells the lines of a transcript apart. Not where one ends: a line can
 * turn out to be two people while its words are being corrected.
 */
export const lineKey = (seg: Segment) => `${seg.start_ms}-${seg.speaker}`;

/** Corrects a line, and says so when that didn't take. */
const useCorrect = (id: string) => {
  const { t } = useTranslation();
  return async (seg: Segment, change: LineChange) => {
    const res = await commands.correctSessionLine(id, seg, change);
    if (res.status === "error")
      notify({
        title: t("sessions.line.failed"),
        detail: troubleText(t, res.error),
        level: "error",
      });
    return res.status === "ok" ? res.data : null;
  };
};

/**
 * What a line says, and the tools to put it right: who said it, its words,
 * where the next person starts, or that it shouldn't be there. The same while
 * it is recorded and after.
 */
export const LineWords: React.FC<{
  session: Session;
  seg: Segment;
  /** Something is being done with it: the page shouldn't move now. */
  onBusy: (busy: boolean) => void;
  /** It was given to someone new, who has no name yet. */
  onNew: (session: Session, seg: Segment) => void;
}> = ({ session, seg, onBusy, onNew }) => {
  const { t } = useTranslation();
  const correct = useCorrect(session.id);
  // The line as it was when its words were opened: what is typed is for that.
  const [editing, setEditing] = useState<Segment | null>(null);

  // A line can go while it is busy: nothing waits for it then.
  const release = useRef<(() => void) | null>(null);
  const busy = (on: boolean) => {
    release.current = on ? () => onBusy(false) : null;
    onBusy(on);
  };
  useEffect(() => () => release.current?.(), []);

  const edit = (on: boolean) => {
    setEditing(on ? seg : null);
    busy(on);
  };
  const remove = async () => {
    const removed = await correct(seg, { kind: "delete" });
    if (removed)
      notify({
        title: t("sessions.line.deleted"),
        action: {
          label: t("sessions.line.undo"),
          onClick: () => correct(seg, { kind: "restore" }),
        },
      });
  };

  if (editing)
    return (
      <Editor
        seg={editing}
        onDone={(change) => {
          edit(false);
          if (!change) return;
          if (change.kind === "words" && !change.text.trim()) remove();
          else correct(editing, change);
        }}
      />
    );
  return (
    <>
      <span className="k-line-text">
        <bdi>{seg.text}</bdi>
      </span>
      <Tooltip text={t("sessions.line.edit")} className="k-line-tools">
        <Menu
          label={t("sessions.line.edit")}
          className="iconbtn k-more"
          floating
          onOpen={busy}
          face={<ActionGlyph name="edit" />}
        >
          {(close) => (
            <Choices
              session={session}
              seg={seg}
              onChange={async (change) => {
                close();
                const next = await correct(seg, change);
                if (next && change.kind === "someone_new") onNew(next, seg);
              }}
              onEdit={() => {
                close();
                edit(true);
              }}
              onRemove={() => {
                close();
                remove();
              }}
            />
          )}
        </Menu>
      </Tooltip>
    </>
  );
};

const Choices: React.FC<{
  session: Session;
  seg: Segment;
  onChange: (change: LineChange) => void;
  onEdit: () => void;
  onRemove: () => void;
}> = ({ session, seg, onChange, onEdit, onRemove }) => {
  const { t } = useTranslation();
  const [all, setAll] = useState(false);
  const now = speakerOf(t, session, seg);
  const people: Person[] = peopleIn(t, session);
  // You may have said nothing yet that was heard as yours.
  const you = speakerOf(t, session, { ...seg, speaker: "me", voice: null });
  if (
    you &&
    !session.room &&
    !people.some((p) => personKey(p) === personKey(you))
  )
    people.push(you);
  const isNow = (p: Person) =>
    !!now &&
    (now.given ? p.given === now.given : personKey(p) === personKey(now));
  const others =
    !!seg.voice &&
    (session.segments ?? []).filter((s) => s.voice === seg.voice).length > 1;
  return (
    <>
      <p className="k-pop-head">{t("sessions.line.who")}</p>
      {others && now && (
        <button
          type="button"
          role="menuitemcheckbox"
          aria-checked={all}
          className="mitem k-line-all"
          onClick={() => setAll(!all)}
        >
          <span className="k-box" aria-hidden="true">
            {all && <ActionGlyph name="check" />}
          </span>
          <bdi>{t("sessions.line.all", { name: now.name })}</bdi>
        </button>
      )}
      {people.map((p) => (
        <button
          key={personKey(p)}
          type="button"
          role="menuitemradio"
          aria-checked={isNow(p)}
          className="mitem"
          onClick={() =>
            onChange({ kind: "who", speaker: p.speaker, voice: p.voice, all })
          }
        >
          <ActionGlyph name="person" className={`ai ${p.tone}`} />
          <bdi className={p.tone}>{p.name}</bdi>
          {isNow(p) && <ActionGlyph name="check" className="ai k-pop-on" />}
        </button>
      ))}
      <button
        type="button"
        role="menuitem"
        className="mitem"
        onClick={() => onChange({ kind: "someone_new" })}
      >
        <ActionGlyph name="plus" />
        {t("sessions.line.someoneNew")}
      </button>
      <div className="k-pop-more">
        <button
          type="button"
          role="menuitem"
          className="mitem"
          onClick={onEdit}
        >
          <ActionGlyph name="edit" />
          {t("sessions.line.words")}
        </button>
        <button
          type="button"
          role="menuitem"
          className="mitem danger"
          onClick={onRemove}
        >
          <ActionGlyph name="trash" />
          {t("sessions.view.delete")}
        </button>
      </div>
    </>
  );
};

/** The words of a line, to correct or to cut in two. */
const Editor: React.FC<{
  seg: Segment;
  onDone: (change: LineChange | null) => void;
}> = ({ seg, onDone }) => {
  const { t } = useTranslation();
  const [text, setText] = useState(seg.text);
  const [caret, setCaret] = useState(seg.text.length);
  const ref = useRef<HTMLTextAreaElement>(null);

  // As tall as its words.
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    el.style.height = "auto";
    el.style.height = `${el.scrollHeight}px`;
  }, [text]);

  const halves = [text.slice(0, caret), text.slice(caret)];
  const splits = halves.every((h) => h.trim());
  const save = () =>
    onDone(text.trim() === seg.text.trim() ? null : { kind: "words", text });
  return (
    <div
      className="k-line-edit"
      data-unsaved={text !== seg.text ? "" : undefined}
    >
      <textarea
        ref={ref}
        className="field"
        dir="auto"
        rows={1}
        autoFocus
        value={text}
        aria-label={t("sessions.line.words")}
        onFocus={(e) => {
          const end = e.target.value.length;
          e.target.setSelectionRange(end, end);
        }}
        onChange={(e) => {
          setText(e.target.value);
          setCaret(e.target.selectionStart);
        }}
        onSelect={(e) => setCaret(e.currentTarget.selectionStart)}
        onKeyDown={(e) => {
          if (isComposingKeyEvent(e.nativeEvent)) return;
          if (e.key === "Enter") {
            e.preventDefault();
            save();
          } else if (e.key === "Escape") {
            e.stopPropagation();
            onDone(null);
          }
        }}
      />
      <div className="k-line-acts">
        <button type="button" className="btn primary sm" onClick={save}>
          {t("sessions.line.save")}
        </button>
        <Tooltip text={t("sessions.tips.split")}>
          <button
            type="button"
            className="btn secondary sm"
            aria-disabled={!splits}
            onClick={() =>
              splits &&
              onDone({ kind: "split", first: halves[0], second: halves[1] })
            }
          >
            <ActionGlyph name="split" />
            {t("sessions.line.split")}
          </button>
        </Tooltip>
        <button
          type="button"
          className="btn secondary sm"
          onClick={() => onDone(null)}
        >
          {t("sessions.view.cancel")}
        </button>
      </div>
    </div>
  );
};
