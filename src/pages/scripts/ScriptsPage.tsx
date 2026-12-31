import React, {
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { flushSync } from "react-dom";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { arch } from "@tauri-apps/plugin-os";
import {
  commands,
  type ReaderLibrary,
  type ReaderOptions,
  type ReaderState,
  type SavedScript,
  type VoiceProfile,
} from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { Tabs } from "@/components/shell/Tabs";
import { useOsType } from "@/hooks/useOsType";
import { useSettings } from "@/hooks/useSettings";
import { keycapLabel, keycapLabels, type OSType } from "@/lib/utils/keyboard";
import { motionEase, motionMs, prefersReducedMotion } from "@/lib/utils/motion";
import { notify } from "@/stores/noticeStore";
import { PageFrame } from "../PageFrame";
import { BoardSwitch } from "../styles/controls";
import { DeleteConfirm, SETTLE } from "../dictionary/DeleteConfirm";
import { ShortcutKeys } from "../settings/rows";
import { DOCUMENT_TYPES, importScripts } from "./importScripts";
import { lineTop } from "./lineTop";
import { LookTab } from "./LookTab";
import {
  canMove,
  minutesOf,
  moveSection,
  sectionsOf,
  spokenWords,
} from "./outline";
import { PhoneRemote } from "./PhoneRemote";
import { runningId } from "./running";
import { draftOf, useAutosave } from "./useAutosave";
import "../settings/settings.css";
import "../styles/styles.css";
import "../dictionary/dictionary.css";
import "./scripts.css";

/** The start of a text, to say which one is meant. */
const opening = (text: string, most = 30) =>
  `${[...text.trim().slice(0, 80)].slice(0, most).join("").trim()}…`;
const short = (name: string, most: number) =>
  [...name].length > most ? opening(name, most) : name;

/** Why `name` isn't saved, in words. */
const useTrouble = () => {
  const { t } = useTranslation();
  return useCallback(
    (error: string, name: string) =>
      t(
        error === "too_big"
          ? "reader.import.too_big"
          : "reader.import.save_failed",
        { file: short(name, 40) || t("reader.page.untitled") },
      ),
    [t],
  );
};

/** What a command gave back, or a notice of why `name` wasn't kept. */
const useKept = () => {
  const trouble = useTrouble();
  return useCallback(
    <T,>(
      result: { status: "ok"; data: T } | { status: "error"; error: string },
      name: string,
      quiet = false,
    ): T | null => {
      if (result.status === "ok") return result.data;
      console.warn("Script not saved", result.error);
      if (quiet) return null;
      notify({ title: trouble(result.error, name), level: "error" });
      return null;
    },
    [trouble],
  );
};

/** Opens a script to read out, or says that it didn't open. */
const useRead = () => {
  const { t } = useTranslation();
  return async (id: string, title: string) => {
    const result = await commands.readerOpen(id);
    if (result.status === "ok") return;
    const file = short(title, 40) || t("reader.page.untitled");
    notify({ title: t("reader.import.unreadable", { file }), level: "error" });
  };
};

/**
 * Asks in the place of the button that was pressed. `ask` shows the question;
 * `keep` takes it back, and focus returns to the button.
 */
const useAsk = () => {
  const [asking, setAsking] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  return {
    asking,
    button,
    ask: () => setAsking(true),
    keep: () => {
      flushSync(() => setAsking(false));
      button.current?.focus();
    },
  };
};

/** One of two labels in the room of the wider one: what is beside the button
    stays where it is when they change. */
const Either: React.FC<{
  second: boolean;
  children: [React.ReactNode, React.ReactNode];
}> = ({ second, children }) => (
  <span className="k-sc-either">
    <span aria-hidden={second}>{children[0]}</span>
    <span aria-hidden={!second}>{children[1]}</span>
  </span>
);

/**
 * Starts the reader, or ends it. The two never look alike, and the second half
 * of a double click on one doesn't press the other.
 */
const StartEnd: React.FC<{
  live: boolean;
  label: string;
  /** Which script, where there are many. */
  of?: string;
  disabled?: boolean;
  onStart: () => void;
}> = ({ live, label, of, disabled, onStart }) => {
  const { t } = useTranslation();
  const was = useRef(false);
  const since = useRef(-SETTLE);
  useLayoutEffect(() => {
    if (live !== was.current) since.current = performance.now();
    was.current = live;
  }, [live]);
  const start = of ? "secondary" : "primary";
  return (
    <button
      type="button"
      className={`btn k-sc-startend ${live ? "k-sc-end" : start} ${of ? "sm" : ""}`}
      aria-label={of && `${live ? t("reader.end") : label}: ${of}`}
      disabled={!live && disabled}
      // Nor does holding Return down.
      onKeyDown={(e) => e.repeat && e.preventDefault()}
      onClick={() => {
        if (performance.now() - since.current < SETTLE) return;
        if (live) void commands.readerClose();
        else onStart();
      }}
    >
      <Either second={live}>
        <>
          <ActionGlyph name="play" className="ai k-solid" />
          {label}
        </>
        <>
          <ActionGlyph name="stop" className="ai k-solid" />
          {t("reader.end")}
        </>
      </Either>
    </button>
  );
};

type Tab = "scripts" | "look" | "answers";

/**
 * Scripts: what to read out, at the top of the screen while you talk, and
 * what Kalima may draw on to suggest an answer. A new `visit` opens its
 * `focus`, a script, or goes back to the list.
 */
export const ScriptsPage: React.FC<{ visit: { focus?: string } }> = ({
  visit,
}) => {
  const { t } = useTranslation();
  const kept = useKept();
  const [tab, setTab] = useState<Tab>("scripts");
  const [library, setLibrary] = useState<ReaderLibrary | null>(null);
  const [state, setState] = useState<ReaderState | null>(null);
  const [editing, setEditing] = useState<string | null>(visit.focus ?? null);
  const [reading, setReading] = useState(false);
  const [voice, setVoice] = useState<VoiceProfile | null>(null);
  const list = useRef<HTMLUListElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  /** Where in the list the script being edited was, to go back there. */
  const from = useRef<{ id: string; at: number; top: number } | null>(null);

  const load = useCallback(() => commands.readerLibrary().then(setLibrary), []);
  useEffect(() => {
    void load();
    void commands.readerState().then(setState);
    const off = listen<ReaderState>("reader-state", (e) => setState(e.payload));
    return () => {
      off.then((fn) => fn());
    };
  }, [load]);

  const scripts = useMemo(
    () => library?.scripts.filter((s) => !s.notes) ?? [],
    [library],
  );
  const latest = useRef(scripts);
  latest.current = scripts;
  const edit = useCallback((id: string) => {
    from.current = {
      id,
      at: latest.current.findIndex((s) => s.id === id),
      top: list.current?.closest(".page")?.scrollTop ?? 0,
    };
    setEditing(id);
  }, []);
  // Back at the row it was opened from. One that was changed or read is now
  // the first; in the place of one that was deleted is the next.
  useLayoutEffect(() => {
    const was = from.current;
    if (editing || !was) return;
    from.current = null;
    const now = latest.current.findIndex((s) => s.id === was.id);
    const page = document.querySelector(".kalima-app .page");
    if (page && (now === was.at || now < 0)) page.scrollTop = was.top;
    const at = now < 0 ? Math.min(was.at, latest.current.length - 1) : now;
    const row = list.current?.children[at] ?? page;
    row
      ?.querySelector<HTMLElement>(".k-sc-open, .k-dict-actions .primary")
      ?.focus({ preventScroll: now >= 0 });
  }, [editing]);

  // Another tab fades in, like another page. The first one came with its page.
  const shown = useRef(tab);
  useLayoutEffect(() => {
    if (shown.current === tab) return;
    shown.current = tab;
    panel.current?.animate(
      { opacity: [0, 1] },
      {
        duration: motionMs("--dur-micro", 120),
        easing: motionEase("--ease-out", "ease-out"),
      },
    );
  }, [tab]);

  // A document dropped on this page is another visit to it.
  const seen = useRef(visit);
  useEffect(() => {
    if (seen.current === visit) return;
    seen.current = visit;
    void load().then(() => {
      if (seen.current !== visit) return;
      if (visit.focus) setTab("scripts");
      from.current = null;
      setEditing(visit.focus ?? null);
    });
  }, [visit, load]);
  /** The one just saved is the first, as it is in the file. */
  const keep = useCallback(
    (script: SavedScript) =>
      setLibrary((now) => {
        if (!now) return now;
        const others = now.scripts.filter((s) => s.id !== script.id);
        return { ...now, scripts: [script, ...others] };
      }),
    [],
  );

  const importFile = async () => {
    const picked = await open({
      multiple: true,
      filters: [{ name: t("reader.import.files"), extensions: DOCUMENT_TYPES }],
    });
    if (!picked) return;
    setReading(true);
    const id = await importScripts(t, [picked].flat());
    // All at once, or the button changes back just before the page goes.
    const now = await commands.readerLibrary();
    setLibrary(now);
    setReading(false);
    if (id) edit(id);
  };
  const add = async () => {
    const made = kept(await commands.readerSave(null, "", "", false), "");
    const now = await commands.readerLibrary();
    setLibrary(now);
    if (made) edit(made.id);
  };

  if (!library || !state) return null;
  const running = runningId(state);
  const script = scripts.find((s) => s.id === editing);
  if (script) {
    return (
      <Editor
        key={script.id}
        script={script}
        live={running === script.id}
        onSaved={keep}
        onBack={async () => {
          const now = await commands.readerLibrary();
          setLibrary(now);
          setEditing(null);
        }}
      />
    );
  }
  const actions = (
    <div className="k-dict-actions">
      <button
        type="button"
        className="btn secondary"
        onClick={importFile}
        disabled={reading}
        aria-busy={reading}
      >
        <ActionGlyph name="upload" />
        {t(reading ? "reader.import.reading" : "reader.import.button")}
      </button>
      <button type="button" className="btn primary" onClick={add}>
        <ActionGlyph name="plus" />
        {t("reader.page.new")}
      </button>
    </div>
  );

  return (
    <PageFrame
      title={t("shell.pages.scripts")}
      aside={tab === "scripts" && scripts.length > 0 ? actions : undefined}
    >
      <Tabs
        className="k-dict-tabs"
        label={t("shell.pages.scripts")}
        value={tab}
        onChange={setTab}
        items={[
          {
            id: "scripts",
            label: t("reader.page.scripts"),
            icon: <ActionGlyph name="notes" />,
          },
          {
            id: "look",
            label: t("reader.look.tab"),
            icon: <ActionGlyph name="look" />,
          },
          {
            id: "answers",
            label: t("reader.page.answers"),
            icon: <ActionGlyph name="voice" />,
          },
        ]}
      />
      <div ref={panel} className="k-sc-panel">
        {tab === "answers" ? (
          <Answers
            library={library}
            state={state}
            voice={voice}
            onVoice={setVoice}
            onSaved={keep}
          />
        ) : tab === "look" ? (
          <LookTab state={state} />
        ) : (
          <>
            {scripts.length ? (
              <ul ref={list} className="card k-sc-list">
                {scripts.map((s) => (
                  <Row
                    key={s.id}
                    script={s}
                    live={running === s.id}
                    onOpen={edit}
                  />
                ))}
              </ul>
            ) : (
              <div className="card empty">
                <span className="etile">
                  <ActionGlyph name="notes" style={{ width: 18, height: 18 }} />
                </span>
                <span className="k-empty-title">{t("reader.page.empty")}</span>
                <span className="k-empty-line">
                  {t("reader.page.emptyLine")}
                </span>
                <div style={{ marginTop: 6 }}>{actions}</div>
              </div>
            )}
            <Display state={state} />
          </>
        )}
      </div>
    </PageFrame>
  );
};

/** How long a text takes to say. Counted again only when the text changes. */
const Length = React.memo<{ text: string }>(({ text }) => {
  const { t, i18n } = useTranslation();
  const words = spokenWords(text);
  const as = (n: number) => n.toLocaleString(i18n.language);
  return (
    <span className="k-sc-length">
      {words
        ? t("reader.page.length", {
            minutes: as(minutesOf(words)),
            words: as(words),
          })
        : t("reader.page.blank")}
    </span>
  );
});
Length.displayName = "Length";

const Row = React.memo<{
  script: SavedScript;
  live: boolean;
  onOpen: (id: string) => void;
}>(({ script, live, onOpen }) => {
  const { t } = useTranslation();
  const read = useRead();
  const title = script.title || t("reader.page.untitled");
  return (
    <li className="k-sc-row">
      <button
        type="button"
        className="k-sc-open"
        onClick={() => onOpen(script.id)}
      >
        <bdi className="k-sc-title">{title}</bdi>
        <Length text={script.text} />
      </button>
      <StartEnd
        live={live}
        label={t("reader.page.read")}
        of={title}
        disabled={!script.text.trim()}
        onStart={() => void read(script.id, script.title)}
      />
    </li>
  );
});
Row.displayName = "Row";

/** Parts by name, so that a row keeps its button when it moves. */
const keysOf = (titles: string[]) => {
  const seen = new Map<string, number>();
  return titles.map((title) => {
    const n = seen.get(title) ?? 0;
    seen.set(title, n + 1);
    return `${n}-${title}`;
  });
};
/** A hand that presses again without moving away is never quite still. */
const STILL = 8;

const Editor: React.FC<{
  script: SavedScript;
  live: boolean;
  onSaved: (script: SavedScript) => void;
  onBack: () => void;
}> = ({ script, live, onSaved, onBack }) => {
  const { t } = useTranslation();
  const kept = useKept();
  const say = useTrouble();
  const read = useRead();
  const [first] = useState(() => draftOf(script.id) ?? script);
  const [title, setTitle] = useState(first.title);
  const [text, setText] = useState(first.text);
  const deletion = useAsk();
  const area = useRef<HTMLTextAreaElement>(null);
  const latest = useRef(text);
  latest.current = text;
  /** The text before it was tidied, until it is changed again. */
  const [tidied, setTidied] = useState<{ from: string; to: string }>();
  const canUndo = tidied?.to === text;

  const { save, remove, trouble } = useAutosave(
    script.id,
    { title, text },
    script,
    async (now, quiet) => {
      const result = await commands.readerSave(
        script.id,
        now.title,
        now.text,
        false,
      );
      const saved = kept(result, now.title, quiet);
      if (saved) onSaved(saved);
      return result.status === "error" ? result.error : null;
    },
  );

  const sections = useMemo(() => sectionsOf(text), [text]);
  const keys = useMemo(() => keysOf(sections.map((s) => s.title)), [sections]);
  const outline = useRef<HTMLOListElement>(null);
  const moved = useRef<{ to: number; by: -1 | 1 } | null>(null);
  /** The part the last press moved, for another press on the same spot. */
  const carried = useRef<{
    text: string;
    from: number;
    to: number;
    by: -1 | 1;
    x: number;
    y: number;
  } | null>(null);
  const move = (e: React.MouseEvent, row: number, by: -1 | 1) => {
    const { detail, clientX: x, clientY: y } = e;
    const c = carried.current;
    // Another part is under the pointer now, but the same one is meant.
    const again =
      detail > 0 &&
      c?.text === text &&
      c.by === by &&
      (row === c.from || row === c.to) &&
      Math.hypot(x - c.x, y - c.y) <= STILL;
    const at = again ? c.to : row;
    if (!canMove(sections, at, by)) return;
    const to = at + by;
    const next = moveSection(text, at, by);
    moved.current = { to, by };
    carried.current = {
      text: next,
      from: again ? c.from : row,
      to,
      by,
      x,
      y,
    };
    setText(next);
  };
  const showPart = (at: number, how: ScrollBehavior) => {
    const el = area.current;
    if (el)
      el.scrollTo({ top: lineTop(el, sections[at].start), behavior: how });
  };
  // The two parts change places where it can be seen, the text goes along, and
  // so does focus, with the button that was pressed.
  useLayoutEffect(() => {
    if (!moved.current) return;
    const { to, by } = moved.current;
    moved.current = null;
    const rows = outline.current?.children ?? [];
    const row = rows[to] as HTMLElement | undefined;
    const other = rows[to - by] as HTMLElement | undefined;
    const [up, down] =
      row?.querySelectorAll<HTMLButtonElement>(".iconbtn") ?? [];
    const [pressed, back] = by < 0 ? [up, down] : [down, up];
    (pressed?.disabled ? back : pressed)?.focus();
    showPart(to, "instant");
    if (!row || !other || prefersReducedMotion()) return;
    const far = other.offsetTop - row.offsetTop;
    for (const [el, y] of [
      [row, far],
      [other, -far],
    ] as const) {
      el.animate(
        { translate: [`0 ${y}px`, "0 0"] },
        {
          duration: motionMs("--dur-snappy", 240),
          easing: motionEase("--spring-snappy", "ease-out"),
        },
      );
    }
  }, [text]);
  const goTo = (at: number) => {
    const el = area.current;
    if (!el) return;
    const { start } = sections[at];
    el.focus({ preventScroll: true });
    el.setSelectionRange(start, start);
    showPart(at, prefersReducedMotion() ? "instant" : "smooth");
  };
  const back = async () => {
    if (await save()) onBack();
  };

  return (
    <div
      className="page"
      style={{ overflow: "hidden" }}
      data-unsaved={trouble !== null || undefined}
    >
      <div className="page-inner k-sc-editor">
        <header className="k-sc-head">
          <button
            type="button"
            className="iconbtn k-sc-back"
            aria-label={`${t("onboarding.shell.back")}: ${t("reader.page.back")}`}
            onClick={back}
          >
            <ActionGlyph name="back" />
          </button>
          <input
            className="pagetitle k-sc-name"
            // An empty one counts as English, and its hint isn't.
            dir={title ? "auto" : undefined}
            value={title}
            placeholder={t("reader.page.untitled")}
            aria-label={t("reader.page.name")}
            onChange={(e) => setTitle(e.target.value)}
          />
          <StartEnd
            live={live}
            label={t("reader.page.read")}
            disabled={!text.trim()}
            onStart={async () => {
              if (await save()) await read(script.id, title);
            }}
          />
        </header>
        <div className="k-sc-cols">
          <textarea
            ref={area}
            className="card k-sc-text"
            dir={text ? "auto" : undefined}
            autoFocus={!script.text}
            value={text}
            placeholder={t("reader.page.placeholder")}
            aria-label={t("reader.page.text")}
            onChange={(e) => setText(e.target.value)}
          />
          <aside className="k-sc-side">
            {sections.some((s) => s.title) && (
              <ol
                ref={outline}
                className="k-sc-outline"
                aria-label={t("reader.page.parts")}
                onPointerLeave={() => (carried.current = null)}
              >
                {sections.map((s, i) => (
                  <li key={keys[i]}>
                    <button
                      type="button"
                      className="k-sc-part"
                      onClick={() => goTo(i)}
                    >
                      <bdi>{s.title || t("reader.page.start")}</bdi>
                    </button>
                    <button
                      type="button"
                      className="iconbtn"
                      disabled={!canMove(sections, i, -1)}
                      aria-label={t("reader.page.up", {
                        part: short(s.title, 18) || t("reader.page.start"),
                      })}
                      onClick={(e) => move(e, i, -1)}
                    >
                      <ActionGlyph name="up" />
                    </button>
                    <button
                      type="button"
                      className="iconbtn"
                      disabled={!canMove(sections, i, 1)}
                      aria-label={t("reader.page.down", {
                        part: short(s.title, 18) || t("reader.page.start"),
                      })}
                      onClick={(e) => move(e, i, 1)}
                    >
                      <ActionGlyph name="down" />
                    </button>
                  </li>
                ))}
              </ol>
            )}
            <p className="k-sc-help">{t("reader.page.marks")}</p>
            <span className="k-sc-fill" />
            {deletion.asking ? (
              <DeleteConfirm
                question={t("reader.page.deleteAsk")}
                onCancel={deletion.keep}
                onDelete={async () => {
                  const gone = await remove(async () => {
                    const result = await commands.readerDelete(script.id);
                    return result.status === "ok";
                  });
                  if (gone) return onBack();
                  deletion.keep();
                  notify({ title: t("home.row.deleteFailed"), level: "error" });
                }}
              />
            ) : (
              <>
                {trouble === null ? (
                  <Length text={text} />
                ) : (
                  <span className="k-sc-length k-sc-trouble" role="status">
                    {say(trouble, title)}
                  </span>
                )}
                <div className="k-sc-acts">
                  <button
                    type="button"
                    className="btn secondary sm"
                    disabled={!text.trim()}
                    onClick={async () => {
                      if (canUndo) return setText(tidied.from);
                      const to = kept(await commands.readerTidy(text), title);
                      if (to === null || to === text || latest.current !== text)
                        return;
                      setTidied({ from: text, to });
                      setText(to);
                    }}
                  >
                    <Either second={canUndo}>
                      <>
                        <ActionGlyph name="nib" />
                        {t("reader.page.tidy")}
                      </>
                      <>
                        <ActionGlyph name="undo" />
                        {t("sessions.line.undo")}
                      </>
                    </Either>
                  </button>
                  <button
                    ref={deletion.button}
                    type="button"
                    className="btn secondary sm"
                    onClick={deletion.ask}
                  >
                    <ActionGlyph name="trash" />
                    {t("dictionary.delete")}
                  </button>
                </div>
              </>
            )}
          </aside>
        </div>
      </div>
    </div>
  );
};

const setOptions = (options: ReaderOptions) =>
  void commands.readerSetOptions(options);

/** Keys as they are printed: `⌃⌥R`, but `⌥ Space` where one has a name. */
const printed = (binding: string, os: OSType) => {
  const caps = keycapLabels(binding, os);
  return os === "macos" && caps.every((c) => [...c].length === 1)
    ? caps.join("")
    : keycapLabel(binding, os);
};

/** Who can see it, and the keys that move it. */
const Display: React.FC<{ state: ReaderState }> = ({ state }) => {
  const { t } = useTranslation();
  const os = useOsType();
  const { settings } = useSettings();
  const { options } = state;
  const mac = os === "macos";
  const held = mac ? "⌃⌥" : "Ctrl + Alt + ";
  const start = settings?.bindings?.read_script?.current_binding;
  const keys: [string, string][] = [
    ["start", start ? printed(start, os) : ""],
    ["move", `${held}← →`],
    ["restart", `${held}↑`],
    ["pause", `${held}P`],
    ["view", `${held}W`],
    ["page.words", `${held}1`],
    ["page.sentence", `${held}2`],
    ["look.alone", `${held}3`],
    ["place", `${held}D`],
    ["hide", `${held}H`],
    ["end", `${held}X`],
  ];
  return (
    <>
      <div className="card k-sc-options">
        <div className="k-sc-option">
          <span>
            {t("reader.page.private")}
            <small>
              {t(
                os === "linux"
                  ? "reader.page.privateLinux"
                  : "reader.page.privateLine",
              )}
            </small>
          </span>
          <BoardSwitch
            on={options.private && os !== "linux"}
            disabled={os === "linux"}
            label={t("reader.page.private")}
            onChange={(on) => setOptions({ ...options, private: on })}
          />
        </div>
        <PhoneRemote open={state.open && !state.closing} />
      </div>
      <dl className="k-sc-keys">
        {keys
          .filter(([id, key]) => key && (os !== "linux" || id === "start"))
          .map(([id, key]) => (
            <div key={id} data-end={id === "end" || undefined}>
              <dt>
                {t(id.includes(".") ? `reader.${id}` : `reader.keys.${id}`)}
              </dt>
              <dd>
                <kbd className="key" dir="ltr">
                  {key}
                </kbd>
              </dd>
            </div>
          ))}
      </dl>
    </>
  );
};

const FACTS = "facts";

/** What answers are written from: facts, and how the person talks. */
const Answers: React.FC<{
  library: ReaderLibrary;
  state: ReaderState;
  voice: VoiceProfile | null;
  onVoice: (voice: VoiceProfile) => void;
  onSaved: (script: SavedScript) => void;
}> = ({ library, state, voice, onVoice, onSaved }) => {
  const { t, i18n } = useTranslation();
  const os = useOsType();
  const { settings } = useSettings();
  const { options } = state;
  const kept = useKept();
  const facts = library.scripts.find((s) => s.notes);
  const id = useRef(facts?.id ?? null);
  id.current ??= facts?.id ?? null;
  const [text, setText] = useState(() => (draftOf(FACTS) ?? facts)?.text ?? "");
  const [sample, setSample] = useState("");
  const say = useTrouble();
  const notes = useRef<HTMLTextAreaElement>(null);
  const wrote = useRef<HTMLTextAreaElement>(null);
  const forgetting = useAsk();
  const as = (n: number) => n.toLocaleString(i18n.language);
  const live = state.open && !state.closing;
  // Who would write the answers. Looked up again on coming back to the window:
  // it may have been installed or turned on meanwhile.
  const [writer, setWriter] = useState<string | null | undefined>();
  useEffect(() => {
    const look = () => void commands.readerWriter().then(setWriter);
    look();
    window.addEventListener("focus", look);
    return () => window.removeEventListener("focus", look);
  }, []);
  // A question asked over a call, which only this switch lets it hear.
  const missed =
    live && state.trouble === "heard_nothing" && !options.hear_call;
  const key = settings?.bindings?.answer_question?.current_binding;

  useEffect(() => {
    void commands.readerVoice().then(onVoice);
  }, [options.learn, onVoice]);
  const { save, trouble } = useAutosave(
    FACTS,
    { title: "", text },
    { title: "", text: facts?.text ?? "" },
    async (now, quiet) => {
      const result = await commands.readerSave(id.current, "", now.text, true);
      const saved = kept(result, t("reader.answers.facts"), quiet);
      if (saved) {
        id.current = saved.id;
        onSaved(saved);
      }
      return result.status === "error" ? result.error : null;
    },
  );

  return (
    <>
      <div className="card k-sc-ask">
        <div className="k-sc-asked">
          <div>
            <h2 className="h">{t("reader.answers.title")}</h2>
            {key ? (
              <p>
                {t("reader.answers.how", {
                  // Kept in their order where the sentence runs the other way.
                  keys: `\u2066${printed(key, os)}\u2069`,
                })}
              </p>
            ) : (
              settings && (
                <>
                  <p>{t("reader.askHint")}</p>
                  <div className="k-sc-addkeys">
                    <ShortcutKeys bindingId="answer_question" binding="" />
                  </div>
                </>
              )
            )}
            <p>{t("reader.answers.seen")}</p>
            {writer === null ? (
              <p className="k-sc-trouble">
                {t(
                  os === "macos" && arch() === "aarch64"
                    ? "reader.answers.noWriter"
                    : "reader.answers.noWriterServer",
                )}
              </p>
            ) : (
              <p>
                {writer
                  ? t("reader.answers.writer", { name: writer })
                  : "\u00a0"}
              </p>
            )}
          </div>
          <StartEnd
            live={live}
            label={t("reader.answers.start")}
            onStart={async () => {
              // There is no answer without them.
              if (!text.trim()) {
                notes.current?.focus({ preventScroll: true });
                notes.current?.scrollIntoView({
                  block: "center",
                  behavior: prefersReducedMotion() ? "instant" : "smooth",
                });
                return;
              }
              if (!(await save())) return;
              const result = await commands.readerOpen(null);
              if (result.status === "ok") return;
              notify({ title: t("sessions.live.failed"), level: "error" });
            }}
          />
        </div>
        <div className="k-sc-option">
          <span>
            {t("reader.answers.call")}
            {missed ? (
              <small className="k-sc-trouble" role="status">
                {t("reader.trouble.heard_nothing")}
              </small>
            ) : (
              <small>{t("reader.answers.callLine")}</small>
            )}
          </span>
          <BoardSwitch
            on={options.hear_call}
            label={t("reader.answers.call")}
            onChange={async (on) => {
              setOptions({ ...options, hear_call: on });
              // Refused before: only the system's settings can change it.
              if (on && (await commands.askComputerSoundAccess()) === "refused")
                await commands.openComputerSoundSettings();
            }}
          />
        </div>
      </div>
      <section
        className="k-sc-block"
        data-unsaved={trouble !== null || undefined}
      >
        <div className="k-sc-blockhead">
          <h2 className="h">{t("reader.answers.facts")}</h2>
          {trouble !== null && (
            <span className="k-sc-length k-sc-trouble" role="status">
              {say(trouble, t("reader.answers.facts"))}
            </span>
          )}
        </div>
        <textarea
          ref={notes}
          className="card k-sc-text k-sc-facts"
          dir={text ? "auto" : undefined}
          value={text}
          placeholder={t("reader.answers.factsHint")}
          aria-label={t("reader.answers.facts")}
          onChange={(e) => setText(e.target.value)}
        />
      </section>
      <section className="card k-sc-voice">
        <div className="k-sc-option">
          <span>
            {t("reader.voice.title")}
            <small>
              {!voice
                ? "\u00a0"
                : voice.words
                  ? t(
                      voice.enough
                        ? "reader.voice.known"
                        : "reader.voice.little",
                      {
                        words: as(voice.words),
                        length: as(voice.sentence_words),
                      },
                    )
                  : t("reader.voice.none")}
            </small>
          </span>
          <BoardSwitch
            on={options.learn}
            label={t("reader.voice.title")}
            onChange={(learn) => setOptions({ ...options, learn })}
          />
        </div>
        {!!voice?.phrases.length && (
          <ul className="k-sc-phrases" aria-label={t("reader.voice.phrases")}>
            {voice.phrases.map((p) => (
              <li key={p}>
                <bdi>{p}</bdi>
              </li>
            ))}
          </ul>
        )}
        <div className="k-sc-teach">
          <textarea
            ref={wrote}
            className="field k-dict-area"
            dir={sample ? "auto" : undefined}
            value={sample}
            placeholder={t("reader.voice.sample")}
            aria-label={t("reader.voice.sample")}
            onChange={(e) => setSample(e.target.value)}
          />
          {forgetting.asking ? (
            <DeleteConfirm
              question={t("reader.voice.forget")}
              onCancel={forgetting.keep}
              onDelete={async () => {
                onVoice(await commands.readerForgetVoice());
                forgetting.keep();
                wrote.current?.focus();
              }}
            />
          ) : (
            <>
              <button
                type="button"
                className="btn secondary"
                disabled={!sample.trim()}
                onClick={async () => {
                  const learned = kept(
                    await commands.readerTeach(sample),
                    opening(sample),
                  );
                  if (!learned) return;
                  onVoice(learned);
                  setSample((now) => (now === sample ? "" : now));
                }}
              >
                {t("reader.voice.teach")}
              </button>
              {!!voice?.words && (
                <button
                  ref={forgetting.button}
                  type="button"
                  className="act danger"
                  onClick={forgetting.ask}
                >
                  {t("reader.voice.forget")}
                </button>
              )}
            </>
          )}
        </div>
      </section>
    </>
  );
};
