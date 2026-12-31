import React, { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { open } from "@tauri-apps/plugin-dialog";
import {
  commands,
  type DictionarySnippet,
  type DictionaryWord,
} from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { notify } from "@/stores/noticeStore";
import { Tabs } from "@/components/shell/Tabs";
import { ActionGlyph } from "@/components/shell/Glyph";
import { isComposingKeyEvent } from "@/lib/utils/keyboard";
import { PageFrame } from "../PageFrame";
import { MePanel } from "./MePanel";
import { BoardSwitch, useFlip } from "../styles/controls";
import { DeleteConfirm } from "./DeleteConfirm";
import "../styles/styles.css";
import "./dictionary.css";

type Tab = "words" | "snips" | "me";
/** One row of either list: what's said or heard (a), what's written (b). */
type Pair = { a: string; b: string };
/** The row being edited: a new one, or the one at `index`. */
type Editing = { index: number | "new"; a: string; b: string };

const toPairs = (
  tab: Tab,
  words: DictionaryWord[],
  snips: DictionarySnippet[],
) =>
  tab === "words"
    ? words.map((w) => ({ a: w.heard, b: w.written }))
    : tab === "snips"
      ? snips.map((s) => ({ a: s.said, b: s.written }))
      : [];

const fileName = (path: string) => path.split(/[\\/]/).pop() || path;

/**
 * Dictionary (main-window board `isDict`): words Kalima should always write
 * right, snippets, and filler words. `focus` `add:<word>` opens "Add word"
 * with what Kalima heard filled in (Home's "Fix a word").
 */
export const DictionaryPage: React.FC<{ focus?: string }> = ({ focus }) => {
  const { t } = useTranslation();
  const { settings, updateSetting, refreshSettings } = useSettings();
  const flip = useFlip();
  const [tab, setTab] = useState<Tab>("words");
  const [editing, setEditing] = useState<Editing | null>(null);
  // Bumped by "Add detail" on the Me tab.
  const [meAdding, setMeAdding] = useState(0);
  const isMe = tab === "me";

  const words = settings?.dictionary_words ?? [];
  const snips = settings?.dictionary_snippets ?? [];
  const rows = toPairs(tab, words, snips);
  const isWords = tab === "words";

  useEffect(() => {
    if (focus?.startsWith("add:")) {
      setTab("words");
      setEditing({ index: "new", a: focus.slice(4), b: "" });
    }
  }, [focus]);

  const switchTab = (next: Tab) => {
    setTab(next);
    setEditing(null);
  };

  // The backend merges duplicates (any capitalisation) as it saves: show
  // what it kept, not the list as sent.
  const save = async (next: Pair[], which: Tab = tab) => {
    await (which === "words"
      ? updateSetting(
          "dictionary_words",
          next.map((p) => ({ heard: p.a, written: p.b })),
        )
      : updateSetting(
          "dictionary_snippets",
          next.map((p) => ({ said: p.a, written: p.b })),
        ));
    await refreshSettings();
  };

  const commit = (edit: Editing) => {
    const a = edit.a.trim();
    const b = isWords ? edit.b.trim() : edit.b.replace(/^\s+|\s+$/g, "");
    // A word needs one side (heard = written); a snippet needs both.
    if (isWords ? !a && !b : !a || !b) return;
    const pair = isWords ? { a: a || b, b: b || a } : { a, b };
    const next =
      edit.index === "new"
        ? [...rows, pair]
        : rows.map((r, i) => (i === edit.index ? pair : r));
    save(next);
    setEditing(null);
  };

  const remove = (index: number) => {
    save(rows.filter((_, i) => i !== index));
    setEditing(null);
  };

  const importFile = async () => {
    const path = await open({
      multiple: false,
      directory: false,
      filters: [
        { name: t("dictionary.importFilter"), extensions: ["txt", "csv"] },
      ],
    });
    if (typeof path !== "string") return;
    const file = fileName(path);
    const result = await commands.importDictionaryFile(
      path,
      isWords ? "words" : "snippets",
    );
    if (result.status === "error") {
      notify({ title: t("dictionary.importFailed", { file }), level: "error" });
      return;
    }
    await refreshSettings();
    // New rows show up in the table; only say so when nothing changed.
    if (result.data === 0)
      notify({ title: t("dictionary.importNothing", { file }) });
  };

  const addLabel = t(
    isMe
      ? "dictionary.me.add"
      : isWords
        ? "dictionary.addWord"
        : "dictionary.addSnippet",
  );
  const startAdd = () =>
    isMe
      ? setMeAdding((n) => n + 1)
      : setEditing({ index: "new", a: "", b: "" });
  const showTable = rows.length > 0 || editing !== null;

  return (
    <PageFrame
      title={t("shell.pages.dictionary")}
      aside={
        <div className="k-dict-actions">
          {!isMe && (
            <button
              type="button"
              className="btn secondary"
              onClick={importFile}
            >
              <ActionGlyph name="upload" />
              {t("dictionary.import")}
            </button>
          )}
          <button type="button" className="btn primary" onClick={startAdd}>
            <ActionGlyph name="plus" />
            {addLabel}
          </button>
        </div>
      }
    >
      <Tabs
        className="k-dict-tabs"
        label={t("shell.pages.dictionary")}
        value={tab}
        onChange={switchTab}
        items={[
          {
            id: "words",
            label: t("dictionary.words"),
            icon: <ActionGlyph name="book" />,
          },
          {
            id: "snips",
            label: t("dictionary.snippets"),
            icon: <ActionGlyph name="grow" />,
          },
          {
            id: "me",
            label: t("dictionary.me.tab"),
            icon: <ActionGlyph name="person" />,
          },
        ]}
      />

      {isMe ? (
        <MePanel adding={meAdding} />
      ) : showTable ? (
        <div className="card k-dict-table" role="table">
          <div className="k-dict-grid k-dict-colhead" role="row">
            <span role="columnheader">
              {t(isWords ? "dictionary.heardCol" : "dictionary.sayCol")}
            </span>
            <span />
            <span role="columnheader">{t("dictionary.writesCol")}</span>
            <span />
          </div>
          {editing?.index === "new" && (
            <EditorRow
              key={`new-${tab}`}
              edit={editing}
              snippet={!isWords}
              onChange={setEditing}
              onSave={commit}
              onCancel={() => setEditing(null)}
            />
          )}
          {rows.map((row, i) =>
            editing?.index === i ? (
              <EditorRow
                key={`${tab}-${i}`}
                edit={editing}
                snippet={!isWords}
                onChange={setEditing}
                onSave={commit}
                onCancel={() => setEditing(null)}
                onDelete={() => remove(i)}
              />
            ) : (
              <div
                key={`${tab}-${i}-${row.a}`}
                className="drow k-dict-grid"
                role="row"
                onDoubleClick={() =>
                  setEditing({ index: i, a: row.a, b: row.b })
                }
              >
                <span className="k-dict-a" role="cell">
                  <bdi>{row.a}</bdi>
                </span>
                <Arrow flip={flip} />
                <span className="k-dict-b" role="cell">
                  <bdi>{row.b}</bdi>
                </span>
                <span className="rowacts" role="cell">
                  <button
                    type="button"
                    className="iconbtn"
                    title={t("dictionary.edit")}
                    aria-label={`${t("dictionary.edit")}: ${row.a}`}
                    onClick={() => setEditing({ index: i, a: row.a, b: row.b })}
                  >
                    <ActionGlyph name="edit" />
                  </button>
                </span>
              </div>
            ),
          )}
        </div>
      ) : (
        <div className="card empty">
          <span className="etile">
            <ActionGlyph name="book" style={{ width: 18, height: 18 }} />
          </span>
          <span className="k-empty-title">
            {t(isWords ? "dictionary.emptyWords" : "dictionary.emptySnips")}
          </span>
          <span className="k-empty-line">
            {t(
              isWords
                ? "dictionary.emptyWordsLine"
                : "dictionary.emptySnipsLine",
            )}
          </span>
          <button
            type="button"
            className="btn primary"
            style={{ marginTop: 6 }}
            onClick={startAdd}
          >
            <ActionGlyph name="plus" />
            {addLabel}
          </button>
        </div>
      )}

      {isWords && <FillerCard />}
    </PageFrame>
  );
};

const Arrow: React.FC<{ flip: number }> = ({ flip }) => (
  <svg
    className="ai"
    viewBox="0 0 16 16"
    aria-hidden="true"
    style={{ color: "var(--ink3)", transform: `scaleX(${flip})` }}
  >
    <path d="M3 8 H12 M9 4.5 L12.5 8 L9 11.5" />
  </svg>
);

/** A row being added or edited, in place: two fields, save, cancel, delete. */
const EditorRow: React.FC<{
  edit: Editing;
  snippet: boolean;
  onChange: (edit: Editing) => void;
  onSave: (edit: Editing) => void;
  onCancel: () => void;
  onDelete?: () => void;
}> = ({ edit, snippet, onChange, onSave, onCancel, onDelete }) => {
  const { t } = useTranslation();
  const flip = useFlip();
  const first = useRef<HTMLInputElement>(null);
  const second = useRef<HTMLTextAreaElement & HTMLInputElement>(null);
  const [confirming, setConfirming] = useState(false);
  const [opened] = useState(edit);

  useLayoutEffect(() => {
    // Prefilled from Home: go straight to how it should be written.
    (edit.a && !edit.b ? second : first).current?.focus();
    // Only when the editor opens.
  }, []);

  // The snippet text grows with its lines.
  useLayoutEffect(() => {
    const el = second.current;
    if (snippet && el) {
      el.style.height = "auto";
      el.style.height = `${Math.min(el.scrollHeight, 160)}px`;
    }
  }, [edit.b, snippet]);

  const onKey = (e: React.KeyboardEvent) => {
    if (isComposingKeyEvent(e.nativeEvent)) return;
    if (e.key === "Escape") {
      e.preventDefault();
      onCancel();
    } else if (
      e.key === "Enter" &&
      !(e.target instanceof HTMLButtonElement) &&
      (!snippet || e.target === first.current || e.metaKey)
    ) {
      e.preventDefault();
      onSave(edit);
    }
  };

  const aLabel = t(snippet ? "dictionary.sayCol" : "dictionary.heardCol");
  const bLabel = t("dictionary.writesCol");
  return (
    <div
      className="k-dict-grid k-dict-edit expand"
      data-unsaved={edit.a !== opened.a || edit.b !== opened.b || undefined}
      role="row"
      onKeyDown={onKey}
    >
      <input
        ref={first}
        className="field"
        value={edit.a}
        aria-label={aLabel}
        placeholder={t(
          snippet ? "dictionary.sayPlaceholder" : "dictionary.heardPlaceholder",
        )}
        dir="auto"
        spellCheck={false}
        onChange={(e) => onChange({ ...edit, a: e.target.value })}
      />
      <Arrow flip={flip} />
      {snippet ? (
        <textarea
          ref={second}
          className="field k-dict-area"
          value={edit.b}
          rows={1}
          aria-label={bLabel}
          placeholder={t("dictionary.snippetPlaceholder")}
          dir="auto"
          onChange={(e) => onChange({ ...edit, b: e.target.value })}
        />
      ) : (
        <input
          ref={second}
          className="field"
          value={edit.b}
          aria-label={bLabel}
          placeholder={t("dictionary.writesPlaceholder")}
          dir="auto"
          spellCheck={false}
          onChange={(e) => onChange({ ...edit, b: e.target.value })}
        />
      )}
      <span className="k-dict-editacts">
        <button
          type="button"
          className="iconbtn k-save"
          title={t("dictionary.save")}
          aria-label={t("dictionary.save")}
          onClick={() => onSave(edit)}
        >
          <ActionGlyph name="check" />
        </button>
        <button
          type="button"
          className="iconbtn"
          title={t("dictionary.cancel")}
          aria-label={t("dictionary.cancel")}
          onClick={onCancel}
        >
          <ActionGlyph name="close" />
        </button>
        {onDelete && (
          <button
            type="button"
            className="iconbtn k-delete"
            title={t("dictionary.delete")}
            aria-label={t("dictionary.delete")}
            aria-expanded={confirming}
            onClick={() => setConfirming(true)}
          >
            <ActionGlyph name="trash" />
          </button>
        )}
      </span>
      {onDelete && confirming && (
        <DeleteConfirm
          question={t(
            snippet ? "dictionary.deleteSnippet" : "dictionary.deleteWord",
          )}
          onDelete={onDelete}
          onCancel={() => setConfirming(false)}
        />
      )}
    </div>
  );
};

/** "Remove filler words": the switch, the list, and "Edit list". */
const FillerCard: React.FC = () => {
  const { t } = useTranslation();
  const { settings, updateSetting } = useSettings();
  const on = settings?.filler_word_removal_enabled ?? true;
  const customList = settings?.custom_filler_words;
  // The words in use until there is a list of their own.
  const [builtIn, setBuiltIn] = useState<string[] | null>(null);
  useEffect(() => {
    let live = true;
    commands
      .defaultFillerWords()
      .then((words) => live && setBuiltIn(words))
      .catch(() => {});
    return () => {
      live = false;
    };
  }, []);
  const list = customList ?? builtIn ?? [];
  const sep = t("dictionary.listSeparator");
  const [draft, setDraft] = useState<string | null>(null);
  const field = useRef<HTMLInputElement>(null);

  const editingList = draft !== null;
  useEffect(() => {
    if (editingList) field.current?.focus();
  }, [editingList]);

  const done = () => {
    if (draft === null) return;
    const words = draft
      .split(/[,،、，\n]/)
      .map((w) => w.trim())
      .filter(Boolean);
    if (
      words.length !== list.length ||
      words.some((word, i) => word !== list[i])
    ) {
      updateSetting("custom_filler_words", words);
    }
    setDraft(null);
  };

  return (
    <div className="card k-fill">
      <div className="k-fill-text">
        <span className="k-fill-name">{t("dictionary.fillers")}</span>
        {draft === null ? (
          <span className="k-fill-list" dir="auto">
            {list.length
              ? list.join(sep)
              : customList && t("dictionary.fillersEmpty")}
          </span>
        ) : (
          <input
            ref={field}
            className="field k-fill-field"
            data-unsaved={draft !== list.join(sep) || undefined}
            value={draft}
            dir="auto"
            spellCheck={false}
            aria-label={t("dictionary.fillers")}
            onChange={(e) => setDraft(e.target.value)}
            onKeyDown={(e) => {
              if (isComposingKeyEvent(e.nativeEvent)) return;
              if (e.key === "Enter") done();
              if (e.key === "Escape") setDraft(null);
            }}
          />
        )}
      </div>
      <button
        type="button"
        className="act"
        disabled={!customList && !builtIn}
        onClick={() => (draft === null ? setDraft(list.join(sep)) : done())}
      >
        <ActionGlyph name={draft === null ? "edit" : "check"} />
        {t(draft === null ? "dictionary.editList" : "dictionary.done")}
      </button>
      {editingList && customList != null && (
        <button
          type="button"
          className="act"
          onClick={() => {
            updateSetting("custom_filler_words", null);
            setDraft(null);
          }}
        >
          {t("dictionary.useDefaultFillers")}
        </button>
      )}
      <BoardSwitch
        on={on}
        label={t("dictionary.fillers")}
        onChange={(next) => updateSetting("filler_word_removal_enabled", next)}
      />
    </div>
  );
};
