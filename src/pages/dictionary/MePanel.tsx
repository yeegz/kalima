import React, {
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { commands, type PersonalItem, type PersonalKind } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { notify } from "@/stores/noticeStore";
import { ActionGlyph } from "@/components/shell/Glyph";
import { isComposingKeyEvent } from "@/lib/utils/keyboard";
import { BoardSwitch } from "../styles/controls";
import { Select } from "../settings/rows";
import { DeleteConfirm } from "./DeleteConfirm";
import "../settings/settings.css";

const KINDS: PersonalKind[] = [
  "name",
  "email",
  "phone",
  "link",
  "handle",
  "address",
  "text",
];

/** Kinds written over several lines. */
const MULTILINE: PersonalKind[] = ["address", "text"];

/** One-click starters for an empty list: a kind and the label to say. */
const STARTERS: { kind: PersonalKind; key: string }[] = [
  { kind: "name", key: "name" },
  { kind: "email", key: "email" },
  { kind: "phone", key: "phone" },
  { kind: "link", key: "linkedin" },
  { kind: "link", key: "website" },
  { kind: "address", key: "address" },
];

/** The item being edited: an index, or a new one. */
type Editing = { index: number | "new"; item: Item };

const blank = (kind: PersonalKind, label = ""): Item => ({
  id: "",
  kind,
  label,
  value: "",
  cues: [],
  enabled: true,
  use_as_context: kind === "name",
});

/** Fields the backend may leave out (serde defaults) filled in. */
type Item = PersonalItem & {
  cues: string[];
  enabled: boolean;
  use_as_context: boolean;
};
const normal = (i: PersonalItem): Item => ({
  ...i,
  cues: i.cues ?? [],
  enabled: i.enabled ?? true,
  use_as_context: i.use_as_context ?? false,
});

/** The kind a value looks like, for a new item whose kind wasn't picked. */
const guessKind = (value: string, fallback: PersonalKind): PersonalKind => {
  const v = value.trim();
  if (/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(v)) return "email";
  if (/^(https?:\/\/|www\.)\S+$/i.test(v)) return "link";
  if (/^@\w[\w.]*$/.test(v)) return "handle";
  if (/^\+?[\d\s().-]{6,}$/.test(v)) return "phone";
  if (v.includes("\n")) return "address";
  return fallback;
};

const splitCues = (text: string) =>
  text
    .split(/[,،、，\n]/)
    .map((c) => c.trim())
    .filter(Boolean);

/**
 * Dictionary › Me: facts about you, each with its own switch, under one
 * main switch. Kalima writes one when you hand it over ("here's my
 * LinkedIn"), never when you only mention it ("I updated my LinkedIn").
 */
export const MePanel: React.FC<{
  adding: number;
}> = ({ adding }) => {
  const { t } = useTranslation();
  const { settings, refreshSettings } = useSettings();
  const stored = settings?.personal_items;
  // Stable between renders, so the cue lookup below runs only when the
  // list changes.
  const items = useMemo(() => (stored ?? []).map(normal), [stored]);
  const allOn = settings?.personal_info_enabled ?? true;
  const [editing, setEditing] = useState<Editing | null>(null);
  const [defaults, setDefaults] = useState<Record<string, string[]>>({});
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const copyTimer = useRef<number | null>(null);

  useEffect(
    () => () => {
      if (copyTimer.current !== null) window.clearTimeout(copyTimer.current);
    },
    [],
  );

  const copyValue = async (key: string, value: string) => {
    const ok = await navigator.clipboard.writeText(value).then(
      () => true,
      () => false,
    );
    if (!ok) return;
    setCopiedId(key);
    if (copyTimer.current !== null) window.clearTimeout(copyTimer.current);
    copyTimer.current = window.setTimeout(() => setCopiedId(null), 1500);
  };

  // The page's "Add detail" button: only presses after this panel opened.
  const seenAdding = useRef(adding);
  useEffect(() => {
    if (adding === seenAdding.current) return;
    seenAdding.current = adding;
    setEditing({ index: "new", item: blank("text") });
  }, [adding]);

  // The list as last saved here, so two quick changes build on each other
  // instead of both starting from the same stale copy.
  const latest = useRef<Item[]>(items);
  const pending = useRef(0);
  useEffect(() => {
    if (pending.current === 0) latest.current = items;
  }, [items]);

  // What you can say for items without their own cues.
  useEffect(() => {
    let live = true;
    const wanted = items.filter((i) => i.cues.length === 0);
    Promise.all(
      wanted.map(async (i) => {
        const cues = await commands.personalDefaultCues(i.kind, i.label);
        return [`${i.kind}:${i.label}`, cues] as const;
      }),
    ).then((pairs) => {
      if (live) setDefaults(Object.fromEntries(pairs));
    });
    return () => {
      live = false;
    };
  }, [items]);

  const save = async (change: (list: Item[]) => Item[]) => {
    const next = change(latest.current);
    latest.current = next;
    pending.current += 1;
    try {
      const result = await commands.setPersonalItems(next);
      if (result.status === "error") {
        notify({ title: t("dictionary.me.saveFailed"), level: "error" });
      }
    } finally {
      pending.current -= 1;
    }
    if (pending.current === 0) await refreshSettings();
  };

  const setAll = async (on: boolean) => {
    await commands.setPersonalInfoEnabled(on);
    await refreshSettings();
  };

  const commit = (edit: Editing) => {
    const item = { ...edit.item, label: edit.item.label.trim() };
    if (!item.label || !item.value.trim()) return;
    save((list) =>
      edit.index === "new"
        ? [...list, item]
        : list.map((it, i) => (i === edit.index ? item : it)),
    );
    setEditing(null);
  };

  const remove = (index: number) => {
    save((list) => list.filter((_, i) => i !== index));
    setEditing(null);
  };

  const toggle = (index: number, enabled: boolean) =>
    save((list) =>
      list.map((it, i) => (i === index ? { ...it, enabled } : it)),
    );

  const cueLine = (item: Item) => {
    const cues = item.cues.length
      ? item.cues
      : (defaults[`${item.kind}:${item.label}`] ?? []);
    return cues.length ? cues[0] : null;
  };

  const showTable = items.length > 0 || editing !== null;
  const remainingStarters = useMemo(() => {
    const labels = new Set(items.map((i) => i.label.trim().toLowerCase()));
    return STARTERS.filter((s) => {
      const label = t(`dictionary.me.starters.${s.key}`).trim().toLowerCase();
      return !labels.has(label) && !labels.has(s.key);
    });
  }, [items, t]);

  return (
    <>
      <div className="card k-fill k-me-main">
        <div className="k-fill-text">
          <span className="k-fill-name">{t("dictionary.me.mainTitle")}</span>
          <span className="k-fill-list">{t("dictionary.me.mainLine")}</span>
        </div>
        <BoardSwitch
          on={allOn}
          label={t("dictionary.me.mainTitle")}
          onChange={setAll}
        />
      </div>

      {showTable ? (
        <div
          className={`card k-dict-table k-me-table${allOn ? "" : " k-me-off"}`}
          role="table"
          aria-label={t("dictionary.me.tab")}
        >
          <div className="k-me-grid k-dict-colhead" role="row">
            <span role="columnheader">{t("dictionary.me.labelCol")}</span>
            <span role="columnheader">{t("dictionary.me.valueCol")}</span>
            <span />
            <span />
          </div>
          {editing?.index === "new" && (
            <MeEditor
              key="new"
              edit={editing}
              defaults={[]}
              onChange={setEditing}
              onSave={commit}
              onCancel={() => setEditing(null)}
            />
          )}
          {items.map((item, i) =>
            editing?.index === i ? (
              <MeEditor
                key={item.id || i}
                edit={editing}
                defaults={defaults[`${item.kind}:${item.label}`] ?? []}
                onChange={setEditing}
                onSave={commit}
                onCancel={() => setEditing(null)}
                onDelete={() => remove(i)}
              />
            ) : (
              <div
                key={item.id || i}
                className={`drow k-me-grid${item.enabled ? "" : " k-me-dim"}`}
                role="row"
                onDoubleClick={() => setEditing({ index: i, item })}
              >
                <span className="k-me-label" role="cell">
                  <bdi>{item.label}</bdi>
                  {t(`dictionary.me.kinds.${item.kind}`).toLowerCase() !==
                    item.label.trim().toLowerCase() && (
                    <span className="k-me-kind">
                      {t(`dictionary.me.kinds.${item.kind}`)}
                    </span>
                  )}
                </span>
                <span className="k-me-value" role="cell">
                  <bdi dir="auto">{item.value}</bdi>
                  {cueLine(item) && (
                    <span className="k-me-cue">
                      {t("dictionary.me.sayHint", { cue: cueLine(item) })}
                    </span>
                  )}
                </span>
                <span role="cell">
                  <BoardSwitch
                    on={item.enabled}
                    label={item.label}
                    onChange={(on) => toggle(i, on)}
                  />
                </span>
                <span className="rowacts" role="cell">
                  <button
                    type="button"
                    className="iconbtn"
                    title={t("common.copy")}
                    aria-label={`${t("common.copy")}: ${item.label}`}
                    onClick={() => copyValue(item.id || String(i), item.value)}
                  >
                    <ActionGlyph
                      name={
                        copiedId === (item.id || String(i)) ? "check" : "copy"
                      }
                    />
                  </button>
                  <button
                    type="button"
                    className="iconbtn"
                    title={t("dictionary.edit")}
                    aria-label={`${t("dictionary.edit")}: ${item.label}`}
                    onClick={() => setEditing({ index: i, item })}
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
          <span className="k-empty-title">{t("dictionary.me.emptyTitle")}</span>
          <span className="k-empty-line">{t("dictionary.me.emptyLine")}</span>
          <div className="k-me-starters">
            {STARTERS.map((s) => (
              <button
                key={s.key}
                type="button"
                className="btn secondary"
                onClick={() =>
                  setEditing({
                    index: "new",
                    item: blank(s.kind, t(`dictionary.me.starters.${s.key}`)),
                  })
                }
              >
                <ActionGlyph name="plus" />
                {t(`dictionary.me.starters.${s.key}`)}
              </button>
            ))}
          </div>
        </div>
      )}

      {showTable && !editing && remainingStarters.length > 0 && (
        <div className="k-me-starters k-me-more">
          {remainingStarters.map((s) => (
            <button
              key={s.key}
              type="button"
              className="btn secondary sm"
              onClick={() =>
                setEditing({
                  index: "new",
                  item: blank(s.kind, t(`dictionary.me.starters.${s.key}`)),
                })
              }
            >
              <ActionGlyph name="plus" />
              {t(`dictionary.me.starters.${s.key}`)}
            </button>
          ))}
        </div>
      )}

      <p className="k-me-note">{t("dictionary.me.privacy")}</p>
    </>
  );
};

/** An item being added or edited, in place. */
const MeEditor: React.FC<{
  edit: Editing;
  defaults: string[];
  onChange: (edit: Editing) => void;
  onSave: (edit: Editing) => void;
  onCancel: () => void;
  onDelete?: () => void;
}> = ({ edit, defaults, onChange, onSave, onCancel, onDelete }) => {
  const { t } = useTranslation();
  const labelRef = useRef<HTMLInputElement>(null);
  const valueRef = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  const [confirming, setConfirming] = useState(false);
  const [cues, setCues] = useState(edit.item.cues.join(", "));
  // A new item takes the kind its value looks like, until one is picked.
  const [kindPicked, setKindPicked] = useState(edit.index !== "new");
  const item = edit.item;
  const [opened] = useState(edit.item);
  const multiline = MULTILINE.includes(item.kind);

  useLayoutEffect(() => {
    (item.label ? valueRef : labelRef).current?.focus();
    // Only when the editor opens.
  }, []);

  const set = (patch: Partial<Item>) =>
    onChange({ ...edit, item: { ...item, ...patch } });

  const saveNow = () =>
    onSave({
      ...edit,
      item: {
        ...item,
        kind: kindPicked ? item.kind : guessKind(item.value, item.kind),
        cues: splitCues(cues),
      },
    });

  const onKey = (e: React.KeyboardEvent) => {
    if (isComposingKeyEvent(e.nativeEvent)) return;
    if (e.key === "Escape") {
      e.preventDefault();
      onCancel();
    } else if (
      e.key === "Enter" &&
      !(e.target instanceof HTMLButtonElement) &&
      !(e.target instanceof HTMLSelectElement) &&
      // Shift+Return starts a new line in an address.
      !e.shiftKey
    ) {
      e.preventDefault();
      saveNow();
    }
  };

  const kindOptions = KINDS.map((k) => ({
    value: k,
    label: t(`dictionary.me.kinds.${k}`),
  }));
  const valueProps = {
    className: `field${multiline ? " k-dict-area k-me-area" : ""}`,
    value: item.value,
    "aria-label": t("dictionary.me.valueCol"),
    placeholder: t(`dictionary.me.valuePlaceholder.${item.kind}`),
    dir: "auto" as const,
    spellCheck: false,
  };

  return (
    <div
      className="k-me-edit expand"
      data-unsaved={
        item.value !== opened.value ||
        item.label !== opened.label ||
        cues !== opened.cues.join(", ") ||
        undefined
      }
      role="row"
      onKeyDown={onKey}
    >
      <div className="k-me-edit-row">
        <Select
          label={t("dictionary.me.kindLabel")}
          value={item.kind}
          options={kindOptions}
          onChange={(kind) => {
            setKindPicked(true);
            set({ kind });
          }}
        />
        <input
          ref={labelRef}
          className="field"
          value={item.label}
          aria-label={t("dictionary.me.labelCol")}
          placeholder={t("dictionary.me.labelPlaceholder")}
          dir="auto"
          onChange={(e) => set({ label: e.target.value })}
        />
      </div>
      {multiline ? (
        <textarea
          ref={valueRef}
          rows={3}
          {...valueProps}
          onChange={(e) => set({ value: e.target.value })}
        />
      ) : (
        <input
          ref={valueRef}
          {...valueProps}
          onChange={(e) => set({ value: e.target.value })}
        />
      )}
      <label className="k-me-field">
        <span>{t("dictionary.me.cuesLabel")}</span>
        <input
          className="field"
          value={cues}
          placeholder={
            defaults.length
              ? defaults.join(", ")
              : t("dictionary.me.cuesPlaceholder")
          }
          dir="auto"
          spellCheck={false}
          onChange={(e) => setCues(e.target.value)}
        />
      </label>
      <div className="k-me-edit-foot">
        <label className="k-me-check">
          <input
            type="checkbox"
            checked={item.use_as_context}
            onChange={(e) => set({ use_as_context: e.target.checked })}
          />
          <span>{t("dictionary.me.contextLabel")}</span>
        </label>
        <span className="k-dict-editacts">
          {onDelete && !confirming && (
            <button
              type="button"
              className="act danger"
              onClick={() => setConfirming(true)}
            >
              <ActionGlyph name="trash" />
              {t("dictionary.delete")}
            </button>
          )}
          <button type="button" className="act quiet" onClick={onCancel}>
            {t("dictionary.cancel")}
          </button>
          <button
            type="button"
            className="btn primary"
            disabled={!item.label.trim() || !item.value.trim()}
            onClick={saveNow}
          >
            <ActionGlyph name="check" />
            {t("dictionary.save")}
          </button>
        </span>
      </div>
      {onDelete && confirming && (
        <DeleteConfirm
          question={t("dictionary.me.deleteDetail")}
          onDelete={onDelete}
          onCancel={() => setConfirming(false)}
        />
      )}
    </div>
  );
};
