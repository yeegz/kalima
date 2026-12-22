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
  type KalimaStyle,
  type StyleCategory,
} from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { useOsType } from "@/hooks/useOsType";
import { useSettingsStore } from "@/stores/settingsStore";
import { ActionGlyph } from "@/components/shell/Glyph";
import { Tabs } from "@/components/shell/Tabs";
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

/** Styles: how Kalima writes in each kind of app, shown on a real sentence. */
export const StylesPage: React.FC<{ focus?: string }> = () => {
  const { t } = useTranslation();
  const os = useOsType();
  const { settings, updateSetting } = useSettings();
  const [cat, setCat] = useState<StyleCategory>("personal");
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

  const tidyOn = settings?.post_process_enabled ?? false;
  // Settings from before the AI kind have no pick for it yet.
  const picks: CategoryStyles = settings?.category_styles
    ? { ...DEFAULT_PICKS, ...settings.category_styles }
    : DEFAULT_PICKS;
  const own = settings?.app_styles ?? [];

  return (
    <PageFrame
      title={t("shell.pages.styles")}
      aside={
        <label className="k-tidy">
          {t("styles.tidy")}
          <BoardSwitch
            on={tidyOn}
            label={t("styles.tidy")}
            onChange={(on) => updateSetting("post_process_enabled", on)}
          />
        </label>
      }
    >
      <Tabs
        className="k-kinds"
        label={t("shell.pages.styles")}
        value={cat}
        onChange={setCat}
        items={CATEGORIES.map((c) => ({
          id: c,
          label: t(`styles.cats.${c}`),
          icon: (
            <svg className="ai" viewBox="0 0 16 16" aria-hidden="true">
              <path d={CATEGORY_GLYPHS[c]} />
            </svg>
          ),
        }))}
      />

      <Stage
        cat={cat}
        style={picks[cat] ?? STYLES[cat][0]}
        tidyOn={tidyOn}
        apps={running.filter(
          (app) =>
            app.category === cat &&
            app.name !== "Kalima" &&
            !own.some((o) => o.bundle_id === app.bundle_id),
        )}
        onStyle={(style) =>
          updateSetting("category_styles", { ...picks, [cat]: style })
        }
      />

      <div className="k-two">
        <PerAppCard picks={picks} canAdd={os === "macos"} />
        <EngineCard />
      </div>
    </PageFrame>
  );
};

/**
 * One sentence, twice: as it was said, with what Kalima takes out struck
 * through, and as Kalima writes it in the picked style.
 */
const Stage: React.FC<{
  cat: StyleCategory;
  style: KalimaStyle;
  tidyOn: boolean;
  apps: AppChoice[];
  onStyle: (style: KalimaStyle) => void;
}> = ({ cat, style, tidyOn, apps, onStyle }) => {
  const { t, i18n } = useTranslation();
  const said = t(`styles.speech.${cat}`);
  const written = t(`styles.samples.${style}`);
  const parts = useMemo(
    () => spokenParts(said, tidyOn ? written : said),
    [said, written, tidyOn],
  );
  const shown = apps.slice(0, 4);
  const names = new Intl.ListFormat(i18n.language, {
    type: "conjunction",
  }).format(shown.map((app) => app.name));

  return (
    <section className="card k-stage">
      <div className="k-stage-pair">
        <div className="k-said">
          <h2 className="k-stage-h">{t("styles.said")}</h2>
          <p key={cat}>
            <bdi>
              {parts.map((part, i) =>
                /\S/.test(part.text) ? (
                  <span key={i} data-gone={part.gone || undefined}>
                    {part.text}
                  </span>
                ) : (
                  part.text
                ),
              )}
            </bdi>
          </p>
        </div>
        <div className="k-writes">
          <h2 className="k-stage-h">{t("styles.writes")}</h2>
          {tidyOn ? (
            // Every style of the kind holds the space, so nothing below
            // moves when another one is picked.
            <div className="k-writes-stack">
              {STYLES[cat].map((s) => (
                <p key={s} data-on={s === style} aria-hidden={s !== style}>
                  <bdi>{t(`styles.samples.${s}`)}</bdi>
                </p>
              ))}
            </div>
          ) : (
            <p className="k-writes-off">{t("styles.off")}</p>
          )}
        </div>
      </div>
      <div className="k-stage-foot">
        {shown.length > 0 && (
          <span className="k-usedin">
            <span className="k-usedin-icons">
              {shown.map((app) => (
                <AppIcon
                  key={app.bundle_id}
                  bundleId={app.bundle_id}
                  name={app.name}
                  size={20}
                />
              ))}
            </span>
            {t("styles.usedIn", { apps: names })}
          </span>
        )}
        <fieldset className="k-tones" disabled={!tidyOn}>
          <Tabs
            kind="radio"
            label={t("styles.tone")}
            value={style}
            onChange={onStyle}
            items={STYLES[cat].map((s) => ({
              id: s,
              label: t(`styles.names.${s}`),
            }))}
          />
        </fieldset>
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
 * "For each app": apps and websites with their own style, added here or by
 * picking the same style twice in the pill. Adding by hand needs the Mac app
 * list.
 */
const PerAppCard: React.FC<{ picks: CategoryStyles; canAdd: boolean }> = ({
  picks,
  canAdd,
}) => {
  const { t } = useTranslation();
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
        style: picks[app.category] ?? STYLES[app.category][0],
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
  const kindOf = (app: AppStyle): StyleCategory =>
    app.style === "other_just_my_words"
      ? (appKinds[app.bundle_id]?.category ?? "other")
      : categoryOf(app.style);
  const kindLabel = (app: AppStyle) => {
    const kind = kindOf(app);
    if (!appKinds[app.bundle_id]?.browser) return t(`styles.cats.${kind}`);
    // A browser's own style: sites Kalima knows follow their own kind.
    return kind === "other"
      ? t("styles.otherSites")
      : `${t("styles.otherSites")} · ${t(`styles.cats.${kind}`)}`;
  };
  const styleItems = (app: AppStyle): MenuItem[] =>
    CATEGORIES.flatMap<MenuItem>((cat) => {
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
          checked: shown && style === app.style,
          onPick: () =>
            save(
              apps.map((a) =>
                a.bundle_id === app.bundle_id ? { ...a, style } : a,
              ),
            ),
        })),
      ];
    });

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

  return (
    <div className="card k-perapp">
      <div className="k-perapp-head">
        <h2 className="h">{t("styles.perApp")}</h2>
        {canAdd && (
          <div ref={addRef} className="k-select-wrap">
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
      {apps.length === 0 ? (
        <p className="k-perapp-empty">{t("styles.noApps")}</p>
      ) : (
        apps.map((app) => (
          <div key={app.bundle_id} className="k-perapp-row">
            <AppIcon bundleId={app.bundle_id} name={app.name} size={28} />
            <span className="k-perapp-text">
              <span className="k-perapp-name">
                <bdi>{app.name}</bdi>
              </span>
              <span className="k-perapp-kind">{kindLabel(app)}</span>
            </span>
            <BoardSelect
              value={t(`styles.names.${app.style}`)}
              label={app.name}
              align="end"
              items={[
                ...styleItems(app),
                { kind: "sep", key: "sep" },
                {
                  key: "remove",
                  label: t("styles.removeApp"),
                  danger: true,
                  onPick: () =>
                    save(apps.filter((a) => a.bundle_id !== app.bundle_id)),
                },
              ]}
            />
          </div>
        ))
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

  return (
    <div className="card k-engine">
      <h2 className="h">{t("styles.engine")}</h2>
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
          onServer={(s) => updatePostProcessBaseUrl(LOCAL, LOCAL_SERVERS[s])}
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
