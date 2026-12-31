import React, {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { open } from "@tauri-apps/plugin-dialog";
import {
  commands,
  type AppChoice,
  type AppKind,
  type AppStyle,
  type CategoryStyles,
  type EnhancementStage,
  type KalimaStyle,
  type LLMPrompt,
  type StyleCategory,
} from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { useOsType } from "@/hooks/useOsType";
import { useSettingsStore } from "@/stores/settingsStore";
import { ActionGlyph } from "@/components/shell/Glyph";
import { isComposingKeyEvent } from "@/lib/utils/keyboard";
import { PageFrame } from "../PageFrame";
import { spokenParts } from "./spoken";
import {
  AppIcon,
  BoardMenu,
  BoardSelect,
  BoardSwitch,
  useDismiss,
  type MenuItem,
} from "./controls";
import "./styles.css";

const CATEGORIES: StyleCategory[] = [
  "personal",
  "work",
  "email",
  "ai",
  "other",
];

/** Each kind's three styles, in the board's order. */
const STYLES: Record<StyleCategory, KalimaStyle[]> = {
  personal: ["personal_formal", "personal_casual", "personal_very_casual"],
  work: ["work_formal", "work_casual", "work_just_my_words"],
  email: ["email_formal", "email_friendly", "email_short"],
  ai: ["ai_prompt", "ai_clean", "ai_just_my_words"],
  other: ["other_clean", "other_list", "other_just_my_words"],
};

/** The board's category glyphs (`styleIcons`). */
const CATEGORY_GLYPHS: Record<StyleCategory, string> = {
  personal: "M3 3.5h10v7H7l-3 2v-2H3zM5.5 7h5",
  work: "M2.5 5h11v7.5h-11zM5.5 5V3h5v2m-8 3h11m-6.5 0v1.5h2V8",
  email: "M2.5 4.2h11v7.6h-11zM3 4.8l5 3.6 5-3.6",
  ai: "M2.5 3.5h11v9h-11zM5 6.5l2 1.5-2 1.5M8.5 10h2.5",
  other: "M3 4.2h10M3 8h10m-10 3.8h7",
};

const categoryOf = (style: KalimaStyle) => style.split("_")[0] as StyleCategory;

const DEFAULT_PICKS: CategoryStyles = {
  personal: "personal_casual",
  work: "work_formal",
  email: "email_formal",
  ai: "ai_prompt",
  other: "other_clean",
};

const APPLE = "apple_intelligence";
const LOCAL = "custom";
const LOCAL_SERVERS = {
  ollama: "http://127.0.0.1:11434/v1",
  lmStudio: "http://127.0.0.1:1234/v1",
} as const;
type LocalServer = keyof typeof LOCAL_SERVERS;
type Engine = "apple" | "local" | "cloud";

const serverOf = (url: string): LocalServer | null =>
  url.includes(":11434") ? "ollama" : url.includes(":1234") ? "lmStudio" : null;

/** What a style does, in a few words; styles that do the same share them. */
const ABOUT: Record<KalimaStyle, string> = {
  personal_formal: "formal",
  personal_casual: "casual",
  personal_very_casual: "very_casual",
  work_formal: "formal",
  work_casual: "casual",
  work_just_my_words: "words",
  email_formal: "email_formal",
  email_friendly: "email_friendly",
  email_short: "email_short",
  ai_prompt: "prompt",
  ai_clean: "clean",
  ai_just_my_words: "words",
  other_clean: "clean",
  other_list: "list",
  other_just_my_words: "words",
};

const KindGlyph: React.FC<{ kind: StyleCategory }> = ({ kind }) => (
  <svg className="ai" viewBox="0 0 16 16" aria-hidden="true">
    <path d={CATEGORY_GLYPHS[kind]} />
  </svg>
);

/** Shown on the right: a kind of place, a style of the person's own, or a new one. */
type Shown = { kind: StyleCategory } | { own: string } | { fresh: true };

/**
 * Styles: how Kalima writes in each place. The places are on the left with
 * what they use now; the open one shows the same words written every way it
 * can, to pick from by reading.
 */
export const StylesPage: React.FC<{ focus?: string }> = () => {
  const { t } = useTranslation();
  const os = useOsType();
  const { settings, updateSetting, refreshSettings } = useSettings();
  const [shown, setShown] = useState<Shown>({ kind: "personal" });
  const [running, setRunning] = useState<AppChoice[]>([]);

  useEffect(() => {
    let live = true;
    commands
      .listRunningApps()
      .then((list) => live && setRunning(list))
      .catch(() => {});
    return () => {
      live = false;
    };
  }, []);

  const on = settings?.post_process_enabled ?? false;
  // Settings from before the AI kind have no pick for it yet.
  const picks: CategoryStyles = settings?.category_styles
    ? { ...DEFAULT_PICKS, ...settings.category_styles }
    : DEFAULT_PICKS;
  const own = (settings?.post_process_prompts ?? []).filter((p) =>
    p.id.startsWith("prompt_"),
  );
  const mine = "own" in shown ? own.find((p) => p.id === shown.own) : undefined;
  const kind = "kind" in shown ? shown.kind : null;

  return (
    <PageFrame
      title={t("shell.pages.styles")}
      aside={
        <label className="k-tidy">
          {t("styles.tidy")}
          <BoardSwitch
            on={on}
            label={t("styles.tidy")}
            onChange={(next) => updateSetting("post_process_enabled", next)}
          />
        </label>
      }
    >
      {!on && <p className="k-styles-off">{t("styles.off")}</p>}
      <div className="k-styles">
        <nav className="k-places" aria-label={t("shell.pages.styles")}>
          {CATEGORIES.map((c) => (
            <button
              key={c}
              type="button"
              className="k-place"
              aria-current={kind === c || undefined}
              onClick={() => setShown({ kind: c })}
            >
              <KindGlyph kind={c} />
              <span className="k-place-text">
                <span className="k-place-name">{t(`styles.cats.${c}`)}</span>
                <span className="k-place-now">
                  {t(on ? `styles.names.${picks[c]}` : "styles.asSaid")}
                </span>
              </span>
            </button>
          ))}
          <h2 className="k-places-h">{t("styles.own.title")}</h2>
          {own.map((p) => (
            <button
              key={p.id}
              type="button"
              className="k-place"
              aria-current={mine?.id === p.id || undefined}
              onClick={() => setShown({ own: p.id })}
            >
              <ActionGlyph name="edit" />
              <span className="k-place-name">
                <bdi>{p.name}</bdi>
              </span>
            </button>
          ))}
          <button
            type="button"
            className="k-place k-place-new"
            aria-current={(!kind && !mine) || undefined}
            onClick={() => setShown({ fresh: true })}
          >
            <ActionGlyph name="plus" />
            <span className="k-place-name">{t("styles.own.new")}</span>
          </button>
        </nav>

        <div className="k-styles-main">
          {kind ? (
            <KindPanel
              key={kind}
              kind={kind}
              picks={picks}
              on={on}
              running={running}
              canAdd={os === "macos"}
              onStyle={(style) =>
                updateSetting("category_styles", { ...picks, [kind]: style })
              }
            />
          ) : (
            <OwnStyle
              key={mine?.id ?? "new"}
              saved={mine}
              onSaved={async (id) => {
                await refreshSettings();
                setShown({ own: id });
              }}
              onRemoved={async () => {
                await refreshSettings();
                setShown({ fresh: true });
              }}
            />
          )}
          <EngineCard />
        </div>
      </div>
    </PageFrame>
  );
};

/** One place: its words written every way it can, and the apps in it. */
const KindPanel: React.FC<{
  kind: StyleCategory;
  picks: CategoryStyles;
  on: boolean;
  running: AppChoice[];
  canAdd: boolean;
  onStyle: (style: KalimaStyle) => void;
}> = ({ kind, picks, on, running, canAdd, onStyle }) => {
  const { t } = useTranslation();
  const style = picks[kind] ?? STYLES[kind][0];
  const trial = useTrial();
  const example = t(`styles.speech.${kind}`);
  const said = trial.said ?? example;
  const writtenIn = (s: KalimaStyle) =>
    trial.said === null
      ? t(`styles.samples.${s}`)
      : s.endsWith("just_my_words")
        ? trial.said
        : trial.results[s]?.text;
  const chosen = writtenIn(style);
  const parts = useMemo(
    // A prompt is worded afresh: striking what it left out would mislead.
    () => spokenParts(said, style === "ai_prompt" || !chosen ? said : chosen),
    [said, chosen, style],
  );
  const run = (text: string) =>
    trial.run(
      text,
      [style, ...STYLES[kind].filter((s) => s !== style)].filter(
        (s) => !s.endsWith("just_my_words"),
      ),
    );

  return (
    <section className="card k-kind">
      <SaidBox
        said={said}
        trying={trial.said !== null}
        onRun={run}
        onReset={trial.reset}
      >
        {parts.map((part, i) =>
          /\S/.test(part.text) ? (
            <span key={i} data-gone={part.gone || undefined}>
              {part.text}
            </span>
          ) : (
            part.text
          ),
        )}
      </SaidBox>
      <div
        className="k-ways"
        role="radiogroup"
        aria-label={t("styles.tone")}
        data-off={!on || undefined}
      >
        {STYLES[kind].map((s) => {
          const text = writtenIn(s);
          const kept = trial.results[s]?.kept;
          return (
            <button
              key={s}
              type="button"
              role="radio"
              aria-checked={s === style}
              disabled={!on}
              className="k-way"
              onClick={() => onStyle(s)}
            >
              <span className="k-way-head">
                <span className="k-radio" aria-hidden="true" />
                <span className="k-way-name">{t(`styles.names.${s}`)}</span>
                <span className="k-way-about">
                  {t(`styles.about.${ABOUT[s]}`)}
                </span>
              </span>
              <span
                className="k-way-text"
                data-wait={text === undefined || undefined}
              >
                {text === undefined ? (
                  <Writing />
                ) : (
                  <bdi key={text} className="k-way-in">
                    {text}
                  </bdi>
                )}
              </span>
              {kept && (
                <span className="k-way-kept">{t("styles.try.kept")}</span>
              )}
            </button>
          );
        })}
      </div>
      <KindApps kind={kind} picks={picks} running={running} canAdd={canAdd} />
    </section>
  );
};

/** Three diamonds while the words are written. */
const Writing: React.FC = () => {
  const { t } = useTranslation();
  return (
    <span
      className="k-writing-dots"
      role="status"
      aria-label={t("styles.try.writing")}
    >
      <i />
      <i />
      <i />
    </span>
  );
};

/** The person's own words through one or more styles, the picked one first. */
const useTrial = () => {
  const [said, setSaid] = useState<string | null>(null);
  const [results, setResults] = useState<
    Record<string, { text: string; kept: boolean } | undefined>
  >({});
  const turn = useRef(0);
  useEffect(
    () => () => {
      turn.current = -1;
    },
    [],
  );
  const run = async (text: string, styles: string[], instructions?: string) => {
    const mine = ++turn.current;
    setSaid(text);
    setResults({});
    for (const style of styles) {
      const res = await commands
        .tryStyle(style, instructions ?? null, text)
        .catch(() => null);
      if (turn.current !== mine) return;
      const done = res?.status === "ok" ? res.data : null;
      setResults((r) => ({
        ...r,
        [style]: {
          text: done?.text ?? text,
          kept: !done || !WRITTEN.includes(done.stage),
        },
      }));
    }
  };
  const reset = () => {
    turn.current++;
    setSaid(null);
    setResults({});
  };
  return { said, results, run, reset };
};
/** The stages that mean the style wrote it, or found nothing to change. */
const WRITTEN: EnhancementStage[] = [
  "enhanced",
  "unchanged",
  "skipped_fast_path",
];

/** "You say": the example, or their own words to try. */
const SaidBox: React.FC<{
  said: string;
  trying: boolean;
  onRun: (text: string) => void;
  onReset: () => void;
  children: React.ReactNode;
}> = ({ said, trying, onRun, onReset, children }) => {
  const { t } = useTranslation();
  const [draft, setDraft] = useState<string | null>(null);
  const go = () => {
    const text = draft?.trim();
    if (!text) return;
    setDraft(null);
    onRun(text);
  };
  return (
    <div className="k-saidbox">
      <div className="k-saidbox-head">
        <h2 className="k-stage-h">{t("styles.said")}</h2>
        {draft === null && (
          <span className="k-saidbox-acts">
            {trying && (
              <button type="button" className="act quiet" onClick={onReset}>
                {t("styles.try.example")}
              </button>
            )}
            <button
              type="button"
              className="act"
              onClick={() => setDraft(trying ? said : "")}
            >
              <ActionGlyph name="edit" />
              {t("styles.try.own")}
            </button>
          </span>
        )}
      </div>
      {draft === null ? (
        <p className="k-said">
          <bdi>{children}</bdi>
        </p>
      ) : (
        <>
          <textarea
            className="field k-try"
            data-unsaved={!!draft.trim() || undefined}
            autoFocus
            rows={3}
            dir="auto"
            value={draft}
            maxLength={2000}
            aria-label={t("styles.try.own")}
            placeholder={t("styles.try.hint")}
            onChange={(e) => setDraft(e.target.value)}
            onKeyDown={(e) => {
              if (isComposingKeyEvent(e.nativeEvent)) return;
              if (e.key === "Enter" && !e.shiftKey) {
                e.preventDefault();
                go();
              } else if (e.key === "Escape") setDraft(null);
            }}
          />
          <div className="k-try-foot">
            <button
              type="button"
              className="btn secondary sm"
              onClick={() => setDraft(null)}
            >
              {t("sessions.view.cancel")}
            </button>
            <button
              type="button"
              className="btn primary sm"
              disabled={!draft.trim()}
              onClick={go}
            >
              {t("styles.try.go")}
            </button>
          </div>
        </>
      )}
    </div>
  );
};

/** Ways to begin a style of one's own. */
const STARTERS = ["bug", "study", "reply", "post", "research"] as const;

/** A style of the person's own: what it's called, what it does, and a try. */
const OwnStyle: React.FC<{
  saved?: LLMPrompt;
  onSaved: (id: string) => void;
  onRemoved: () => void;
}> = ({ saved, onSaved, onRemoved }) => {
  const { t } = useTranslation();
  const [name, setName] = useState(saved?.name ?? "");
  const [rules, setRules] = useState(saved?.prompt ?? "");
  const [sure, setSure] = useState(false);
  const trial = useTrial();
  const said = trial.said ?? t("styles.speech.other");
  const ready = name.trim() !== "" && rules.trim() !== "";
  const changed =
    name.trim() !== (saved?.name ?? "") ||
    rules.trim() !== (saved?.prompt ?? "");
  const result = trial.results.trial;

  const save = async () => {
    if (saved) {
      const res = await commands.updatePostProcessPrompt(
        saved.id,
        name.trim(),
        rules.trim(),
      );
      if (res.status === "ok") onSaved(saved.id);
    } else {
      const res = await commands.addPostProcessPrompt(
        name.trim(),
        rules.trim(),
      );
      if (res.status === "ok") onSaved(res.data.id);
    }
  };
  const remove = async () => {
    if (!saved) return;
    const res = await commands.deletePostProcessPrompt(saved.id);
    if (res.status === "ok") onRemoved();
  };

  return (
    <section className="card k-kind k-own" data-unsaved={changed || undefined}>
      {!saved && !rules && (
        <div className="k-starters">
          <span className="k-stage-h">{t("styles.own.start")}</span>
          <div className="k-starters-row">
            {STARTERS.map((s) => (
              <button
                key={s}
                type="button"
                className="btn secondary sm"
                onClick={() => {
                  setName(t(`styles.own.starters.${s}.name`));
                  setRules(t(`styles.own.starters.${s}.rules`));
                }}
              >
                {t(`styles.own.starters.${s}.name`)}
              </button>
            ))}
          </div>
        </div>
      )}
      <label className="flabel">
        {t("styles.own.name")}
        <input
          className="field"
          dir="auto"
          value={name}
          maxLength={40}
          onChange={(e) => setName(e.target.value)}
        />
      </label>
      <label className="flabel">
        {t("styles.own.rules")}
        <textarea
          className="field k-try"
          dir="auto"
          rows={5}
          value={rules}
          maxLength={2000}
          placeholder={t("styles.own.hint")}
          onChange={(e) => setRules(e.target.value)}
        />
      </label>
      {rules.trim() !== "" && (
        <div className="k-own-try">
          <SaidBox
            said={said}
            trying={trial.said !== null}
            onRun={(text) => trial.run(text, ["trial"], rules.trim())}
            onReset={trial.reset}
          >
            {said}
          </SaidBox>
          <div className="k-own-out">
            <h2 className="k-stage-h">{t("styles.writes")}</h2>
            {trial.said === null ? (
              <button
                type="button"
                className="btn secondary sm"
                onClick={() => trial.run(said, ["trial"], rules.trim())}
              >
                {t("styles.try.go")}
              </button>
            ) : result ? (
              <p className="k-way-text" dir="auto">
                {result.text}
              </p>
            ) : (
              <Writing />
            )}
            {result?.kept && (
              <span className="k-way-kept">{t("styles.try.kept")}</span>
            )}
          </div>
        </div>
      )}
      <div className="k-own-foot">
        <span className="k-own-use">{t("styles.own.use")}</span>
        {saved &&
          (sure ? (
            <button type="button" className="btn danger sm" onClick={remove}>
              <ActionGlyph name="trash" />
              {t("styles.own.removeSure")}
            </button>
          ) : (
            <button
              type="button"
              className="act danger"
              onClick={() => setSure(true)}
            >
              <ActionGlyph name="trash" />
              {t("styles.removeApp")}
            </button>
          ))}
        <button
          type="button"
          className="btn primary"
          disabled={!ready || !changed}
          onClick={save}
        >
          {t("styles.own.save")}
        </button>
      </div>
    </section>
  );
};

/** What each app is without a style of its own, by bundle id. */
const useAppKinds = (apps: AppStyle[]) => {
  const [kinds, setKinds] = useState<Record<string, AppKind>>({});
  const missing = apps.filter((app) => !(app.bundle_id in kinds));
  const key = missing.map((app) => app.bundle_id).join("\n");
  useEffect(() => {
    if (!key) return;
    let live = true;
    Promise.all(
      missing.map(
        async (app) =>
          [
            app.bundle_id,
            await commands.getAppKind(app.bundle_id, app.name),
          ] as const,
      ),
    )
      .then((found) => {
        if (live) setKinds((k) => ({ ...k, ...Object.fromEntries(found) }));
      })
      .catch(() => {});
    return () => {
      live = false;
    };
    // `key` stands for the apps still to look up.
  }, [key]);
  return kinds;
};

/**
 * The apps and websites of one kind: those that follow its style, then those
 * with a style of their own, added here or by picking one on the bar while
 * talking there. Adding by hand needs the Mac's app list.
 */
const KindApps: React.FC<{
  kind: StyleCategory;
  picks: CategoryStyles;
  running: AppChoice[];
  canAdd: boolean;
}> = ({ kind, picks, running: open_, canAdd }) => {
  const { t, i18n } = useTranslation();
  const { settings, updateSetting } = useSettings();
  const apps = settings?.app_styles ?? [];
  const appKinds = useAppKinds(apps);
  const [adding, setAdding] = useState(false);
  const [running, setRunning] = useState<AppChoice[] | null>(null);
  const addRef = useRef<HTMLDivElement>(null);
  const closeAdd = useCallback(() => setAdding(false), []);
  useDismiss(adding, addRef, closeAdd);

  useEffect(() => {
    if (!adding) return;
    let live = true;
    commands
      .listRunningApps()
      .then((list) => live && setRunning(list))
      .catch(() => live && setRunning([]));
    return () => {
      live = false;
    };
  }, [adding]);

  const save = (next: AppStyle[]) => updateSetting("app_styles", next);
  const add = (app: AppChoice) => {
    if (apps.some((a) => a.bundle_id === app.bundle_id)) return;
    save([
      ...apps,
      {
        bundle_id: app.bundle_id,
        name: app.name,
        style: picks[kind] ?? STYLES[kind][0],
      },
    ]);
  };
  const choose = async () => {
    const path = await open({
      multiple: false,
      directory: false,
      defaultPath: "/Applications",
      filters: [{ name: t("styles.addApp"), extensions: ["app"] }],
    });
    if (typeof path !== "string") return;
    const app = await commands.appFromPath(path);
    if (app.status === "ok") add(app.data);
  };

  // "Just my words" of Everything else also serves the kinds without one of
  // their own: it never moves an app out of its kind.
  const ownStyles = (settings?.post_process_prompts ?? []).filter((p) =>
    p.id.startsWith("prompt_"),
  );
  const ownOf = (app: AppStyle) => ownStyles.find((p) => p.id === app.own);
  const kindOf = (app: AppStyle): StyleCategory =>
    app.style === "other_just_my_words" || ownOf(app)
      ? (appKinds[app.bundle_id]?.category ?? "other")
      : categoryOf(app.style);
  const setStyle = (app: AppStyle, style: KalimaStyle, own: string | null) =>
    save(
      apps.map((a) =>
        a.bundle_id === app.bundle_id ? { ...a, style, own } : a,
      ),
    );
  const styleItems = (app: AppStyle): MenuItem[] => [
    ...CATEGORIES.flatMap<MenuItem>((cat) => {
      const shown = kindOf(app) === cat;
      const own = appKinds[app.bundle_id]?.category === cat;
      const styles =
        (own || shown) && !STYLES[cat].some((s) => s.endsWith("just_my_words"))
          ? [...STYLES[cat], "other_just_my_words" as const]
          : STYLES[cat];
      return [
        { kind: "group", key: cat, label: t(`styles.cats.${cat}`) },
        ...styles.map<MenuItem>((style) => ({
          key: `${cat}-${style}`,
          label: t(`styles.names.${style}`),
          spoken: `${t(`styles.cats.${cat}`)}: ${t(`styles.names.${style}`)}`,
          checked: shown && style === app.style && !ownOf(app),
          onPick: () => setStyle(app, style, null),
        })),
      ];
    }),
    ...(ownStyles.length
      ? [
          {
            kind: "group" as const,
            key: "own",
            label: t("styles.own.title"),
          },
          ...ownStyles.map<MenuItem>((p) => ({
            key: p.id,
            label: p.name,
            checked: app.own === p.id,
            onPick: () => setStyle(app, app.style, p.id),
          })),
        ]
      : []),
  ];

  const addItems: MenuItem[] = [
    ...(running ?? [])
      .filter((app) => !apps.some((a) => a.bundle_id === app.bundle_id))
      .map<MenuItem>((app) => ({
        key: app.bundle_id,
        label: app.name,
        icon: <AppIcon bundleId={app.bundle_id} name={app.name} size={18} />,
        onPick: () => add(app),
      })),
  ];
  if (addItems.length) addItems.push({ kind: "sep", key: "sep" });
  addItems.push({
    key: "choose",
    label: t("styles.chooseApp"),
    onPick: choose,
  });

  const here = apps.filter((app) => kindOf(app) === kind);
  const follow = open_
    .filter(
      (app) =>
        app.category === kind &&
        app.name !== "Kalima" &&
        !apps.some((o) => o.bundle_id === app.bundle_id),
    )
    .slice(0, 6);

  return (
    <div className="k-kindapps">
      <div className="k-kindapps-head">
        {follow.length > 0 && (
          <span className="k-usedin">
            <span className="k-usedin-icons">
              {follow.map((app) => (
                <AppIcon
                  key={app.bundle_id}
                  bundleId={app.bundle_id}
                  name={app.name}
                  size={20}
                />
              ))}
            </span>
            {t("styles.usedIn", {
              apps: new Intl.ListFormat(i18n.language, {
                type: "conjunction",
              }).format(follow.map((app) => app.name)),
            })}
          </span>
        )}
        {canAdd && (
          <div ref={addRef} className="k-select-wrap k-kindapps-add">
            <button
              type="button"
              className="act"
              aria-haspopup="menu"
              aria-expanded={adding}
              onClick={() => setAdding((a) => !a)}
            >
              <ActionGlyph name="plus" />
              {t("styles.addApp")}
            </button>
            {adding && running !== null && (
              <BoardMenu
                items={addItems}
                label={t("styles.addApp")}
                align="end"
                onClose={closeAdd}
              />
            )}
          </div>
        )}
      </div>
      {here.length > 0 && (
        <>
          <h2 className="k-stage-h k-kindapps-h">{t("styles.perApp")}</h2>
          {here.map((app) => (
            <div key={app.bundle_id} className="k-perapp-row">
              <AppIcon bundleId={app.bundle_id} name={app.name} size={24} />
              <span className="k-perapp-text">
                <span className="k-perapp-name">
                  <bdi>{app.name}</bdi>
                </span>
                {appKinds[app.bundle_id]?.browser && (
                  <span className="k-perapp-kind">
                    {t("styles.otherSites")}
                  </span>
                )}
              </span>
              <BoardSelect
                value={ownOf(app)?.name ?? t(`styles.names.${app.style}`)}
                label={app.name}
                align="end"
                items={[
                  ...styleItems(app),
                  { kind: "sep", key: "sep" },
                  {
                    key: "remove",
                    label: t("styles.follow", {
                      place: t(`styles.cats.${kind}`),
                    }),
                    onPick: () =>
                      save(apps.filter((a) => a.bundle_id !== app.bundle_id)),
                  },
                ]}
              />
            </div>
          ))}
        </>
      )}
    </div>
  );
};

type ModelsState =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "ok"; models: string[]; key: string }
  | { kind: "error"; badKey: boolean };

/** Whether a provider turned the key down, from its answer's status. */
const refusedKey = (error: string) =>
  /request failed \(40[13]\b/i.test(error) ||
  // Some providers answer a bad key with "400 Bad Request" and say why.
  /request failed \(400\b.*api.?key/is.test(error);

/** Asks a provider for its models whenever `key` changes. */
const useModels = (providerId: string | null, key: string) => {
  const [state, setState] = useState<ModelsState>({ kind: "idle" });
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    if (!providerId) {
      setState({ kind: "idle" });
      return;
    }
    let live = true;
    setState({ kind: "loading" });
    commands
      .fetchPostProcessModels(providerId)
      .then((r) => {
        if (!live) return;
        setState(
          r.status === "ok"
            ? { kind: "ok", models: r.data, key }
            : { kind: "error", badKey: refusedKey(r.error) },
        );
      })
      .catch(() => live && setState({ kind: "error", badKey: false }));
    return () => {
      live = false;
    };
  }, [providerId, key, attempt]);
  return { state, retry: () => setAttempt((a) => a + 1) };
};

/** "Who tidies it up": Apple Intelligence, a model on this Mac, or a cloud provider. */
export const EngineCard: React.FC = () => {
  const { t } = useTranslation();
  const {
    settings,
    setPostProcessProvider,
    updatePostProcessBaseUrl,
    updatePostProcessApiKey,
    updatePostProcessModel,
  } = useSettings();
  const [appleReady, setAppleReady] = useState<boolean | null>(null);

  useEffect(() => {
    commands
      .checkAppleIntelligenceAvailable()
      .then(setAppleReady)
      .catch(() => setAppleReady(false));
  }, []);

  const providers = settings?.post_process_providers ?? [];
  const providerId = settings?.post_process_provider_id ?? "";
  const engine: Engine =
    providerId === APPLE ? "apple" : providerId === LOCAL ? "local" : "cloud";
  const cloud = useMemo(
    () => providers.filter((p) => p.id !== APPLE && p.id !== LOCAL),
    [providers],
  );
  const hasApple = providers.some((p) => p.id === APPLE);
  const keys = settings?.post_process_api_keys ?? {};
  const models = settings?.post_process_models ?? {};
  const localUrl = providers.find((p) => p.id === LOCAL)?.base_url ?? "";
  const server = serverOf(localUrl);

  const pick = async (next: Engine) => {
    if (next === engine) return;
    if (next === "apple") {
      await setPostProcessProvider(APPLE);
    } else if (next === "local") {
      if (!server) await updatePostProcessBaseUrl(LOCAL, LOCAL_SERVERS.ollama);
      await setPostProcessProvider(LOCAL);
    } else {
      const withKey = cloud.find((p) => (keys[p.id] ?? "").trim());
      const target = withKey ?? cloud.find((p) => p.id === "groq") ?? cloud[0];
      if (target) await setPostProcessProvider(target.id);
    }
  };

  const engines: { id: Engine; detail: string; disabled: boolean }[] = [
    ...(hasApple
      ? [
          {
            id: "apple" as const,
            detail:
              appleReady === false
                ? t("styles.engines.apple.unavailable")
                : t("styles.engines.apple.detail"),
            disabled: appleReady === false && engine !== "apple",
          },
        ]
      : []),
    { id: "local", detail: t("styles.engines.local.detail"), disabled: false },
    { id: "cloud", detail: t("styles.engines.cloud.detail"), disabled: false },
  ];

  const [choosing, setChoosing] = useState(false);
  // Nothing set up yet, or a model or key still to pick: show it open.
  const needs =
    engine === "apple"
      ? appleReady === false
      : !(models[providerId] ?? "").trim() ||
        (engine === "cloud" && !(keys[providerId] ?? "").trim());
  const opened = choosing || needs;

  return (
    <div className="card k-engine" data-open={opened || undefined}>
      <button
        type="button"
        className="k-engine-head"
        aria-expanded={opened}
        onClick={() => setChoosing(!opened)}
      >
        <span className="h">{t("styles.engine")}</span>
        <span className="k-engine-now">
          {engine === "cloud"
            ? (providers.find((p) => p.id === providerId)?.label ??
              t("styles.engines.cloud.name"))
            : t(`styles.engines.${engine}.name`)}
        </span>
        <ActionGlyph name="down" />
      </button>
      {opened && (
        <>
          <div
            role="radiogroup"
            aria-label={t("styles.engine")}
            className="k-erows"
          >
            {engines.map((e) => {
              const on = engine === e.id;
              return (
                <button
                  key={e.id}
                  type="button"
                  role="radio"
                  aria-checked={on}
                  aria-disabled={e.disabled || undefined}
                  className="k-erow"
                  onClick={() => !e.disabled && pick(e.id)}
                >
                  <span className="k-erow-text">
                    <span className="k-erow-name">
                      {t(`styles.engines.${e.id}.name`)}
                    </span>
                    <span className="k-erow-detail">{e.detail}</span>
                  </span>
                  <span className="k-radio" aria-hidden="true" />
                </button>
              );
            })}
          </div>
          {engine === "local" && (
            <LocalFields
              key="local"
              server={server}
              model={models[LOCAL] ?? ""}
              onServer={(s) =>
                updatePostProcessBaseUrl(LOCAL, LOCAL_SERVERS[s])
              }
              onModel={(m) => updatePostProcessModel(LOCAL, m)}
              url={localUrl}
            />
          )}
          {engine === "cloud" && (
            <CloudFields
              key="cloud"
              providerId={providerId}
              providers={cloud.map((p) => ({ id: p.id, label: p.label }))}
              apiKey={keys[providerId] ?? ""}
              model={models[providerId] ?? ""}
              onProvider={(id) => setPostProcessProvider(id)}
              onKey={(k) => updatePostProcessApiKey(providerId, k)}
              onModel={(m) => updatePostProcessModel(providerId, m)}
            />
          )}
        </>
      )}
    </div>
  );
};

const ModelSelect: React.FC<{
  state: ModelsState;
  model: string;
  onModel: (model: string) => void;
}> = ({ state, model, onModel }) => {
  const { t } = useTranslation();
  const list = state.kind === "ok" ? state.models : [];
  const value =
    model ||
    (state.kind === "loading"
      ? t("styles.modelsLoading")
      : list.length
        ? t("styles.pickModel")
        : t("styles.noModels"));
  return (
    <label className="flabel">
      {t("styles.model")}
      <BoardSelect
        value={value}
        label={t("styles.model")}
        height={32}
        wide
        disabled={state.kind === "loading" || list.length === 0}
        items={list.map((m) => ({
          key: m,
          label: m,
          checked: m === model,
          onPick: () => onModel(m),
        }))}
      />
    </label>
  );
};

const LocalFields: React.FC<{
  server: LocalServer | null;
  url: string;
  model: string;
  onServer: (s: LocalServer) => void;
  onModel: (m: string) => void;
}> = ({ server, url, model, onServer, onModel }) => {
  const { t } = useTranslation();
  const { state, retry } = useModels(LOCAL, url);
  const appName = server ? t(`styles.${server}`) : url;

  // No model picked yet: use the first one the app has, once per server
  // (switching servers clears the model). Only from this server's own list:
  // the previous server's can still be on screen for a moment.
  const pickedFor = useRef<string | null>(null);
  useEffect(() => {
    if (
      !model &&
      pickedFor.current !== url &&
      state.kind === "ok" &&
      state.key === url &&
      state.models.length
    ) {
      pickedFor.current = url;
      onModel(state.models[0]);
    }
  }, [model, state, url, onModel]);

  return (
    <div className="expand k-fields">
      <label className="flabel">
        {t("styles.localApp")}
        <BoardSelect
          value={appName}
          label={t("styles.localApp")}
          height={32}
          wide
          items={(Object.keys(LOCAL_SERVERS) as LocalServer[]).map((s) => ({
            key: s,
            label: t(`styles.${s}`),
            checked: s === server,
            onPick: () => s !== server && onServer(s),
          }))}
        />
      </label>
      <ModelSelect state={state} model={model} onModel={onModel} />
      {state.kind === "error" && (
        <span className="k-note k-span2">
          {t("styles.noServer", { app: appName })}
          <button type="button" className="act" onClick={retry}>
            <ActionGlyph name="retry" />
            {t("styles.retry")}
          </button>
        </span>
      )}
    </div>
  );
};

const CloudFields: React.FC<{
  providerId: string;
  providers: { id: string; label: string }[];
  apiKey: string;
  model: string;
  onProvider: (id: string) => void;
  onKey: (key: string) => void;
  onModel: (m: string) => void;
}> = ({ providerId, providers, apiKey, model, onProvider, onKey, onModel }) => {
  const { t } = useTranslation();
  const [draft, setDraft] = useState(apiKey);
  useEffect(() => setDraft(apiKey), [apiKey, providerId]);
  const hasKey = apiKey.trim() !== "";
  const { state, retry } = useModels(hasKey ? providerId : null, apiKey);
  const label = providers.find((p) => p.id === providerId)?.label ?? providerId;
  const commit = () => {
    if (draft !== apiKey) onKey(draft.trim());
  };
  // Model options are cached per provider in the store for other screens.
  const setOptions = useSettingsStore((s) => s.setPostProcessModelOptions);
  useEffect(() => {
    if (state.kind === "ok") setOptions(providerId, state.models);
  }, [state, providerId, setOptions]);

  return (
    <div className="expand k-fields">
      <label className="flabel">
        {t("styles.provider")}
        <BoardSelect
          value={label}
          label={t("styles.provider")}
          height={32}
          wide
          items={providers.map((p) => ({
            key: p.id,
            label: p.label,
            checked: p.id === providerId,
            onPick: () => p.id !== providerId && onProvider(p.id),
          }))}
        />
      </label>
      <label className="flabel">
        {t("styles.apiKey")}
        <input
          className="field"
          type="password"
          value={draft}
          autoComplete="off"
          spellCheck={false}
          aria-label={t("styles.apiKey")}
          style={{ height: 32 }}
          onChange={(e) => setDraft(e.target.value)}
          onBlur={commit}
          onKeyDown={(e) => e.key === "Enter" && commit()}
        />
      </label>
      {!hasKey ? (
        <span className="k-note k-span2 k-warn" role="status">
          {t("styles.addKey")}
        </span>
      ) : state.kind === "error" ? (
        <span className="k-note k-span2 k-warn" role="status">
          {t(state.badKey ? "styles.badKey" : "styles.noModels")}
          <button type="button" className="act" onClick={retry}>
            <ActionGlyph name="retry" />
            {t("styles.retry")}
          </button>
        </span>
      ) : (
        <div className="k-span2">
          <ModelSelect state={state} model={model} onModel={onModel} />
        </div>
      )}
      <span className="k-note k-span2">{t("styles.cloudNote")}</span>
    </div>
  );
};
