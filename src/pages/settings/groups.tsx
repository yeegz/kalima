import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { getVersion } from "@tauri-apps/api/app";
import { openUrl } from "@tauri-apps/plugin-opener";
import { type, version as osVersion } from "@tauri-apps/plugin-os";
import { useUpdaterStore } from "@/stores/updaterStore";
import {
  commands,
  type BarShows,
  type ModelUnloadTimeout,
  type OverlayPosition,
  type PasteMethod,
  type RecordingRetentionPeriod,
  type SoundTheme,
  type Theme,
  type TranscribeAcceleratorSetting,
} from "@/bindings";
import { useModelRouting } from "@/hooks/useModelRouting";
import { useInputAccess } from "@/hooks/useInputAccess";
import { useSettings } from "@/hooks/useSettings";
import { keycapLabel, type OSType } from "@/lib/utils/keyboard";
import { menusFor } from "@/i18n";
import {
  ACCENTS,
  BAR_DEFAULTS,
  barVars,
  DEFAULT_ACCENT,
  isHex,
  lookOf,
  onTop,
  scaleOf,
  sideNeeded,
} from "@/lib/utils/look";
import { SHORTCUT_ROWS } from "@/lib/shortcutRows";
import { BarPreview } from "./BarPreview";
import { OverrideSteps } from "@/components/shared/OverrideSteps";
import type { SettingsGroupId } from "@/components/shell/routes";
import { DeleteAllHistory } from "@/pages/home/privacy/DeleteAllHistory";
import {
  ButtonAction,
  LinkAction,
  Pictures,
  Segmented,
  Select,
  ShortcutKeys,
  Slider,
  Swatches,
  TINTED,
  Switch,
  Value,
  type Option,
  type PicDef,
  type RowDef,
} from "./rows";

// The native windows share one preference. Never copy the temporary
// visibility of a live answer into the saved preference.
const CaptureSwitch = () => {
  const { t } = useTranslation();
  const [on, setOn] = useState<boolean | null>(null);
  useEffect(() => {
    const off = listen<Awaited<ReturnType<typeof commands.readerState>>>(
      "reader-state",
      ({ payload }) => setOn(payload.options.private),
    );
    void commands
      .readerState()
      .then((s) => setOn((current) => current ?? s.options.private));
    return () => {
      void off.then((stop) => stop());
    };
  }, []);
  const linux = type() === "linux";
  return (
    <Switch
      label={t("reader.page.private")}
      disabled={linux || on === null}
      on={!linux && (on ?? true)}
      onChange={async (next) => {
        const { options } = await commands.readerState();
        await commands.readerSetOptions({ ...options, private: next });
      }}
    />
  );
};

export const KALIMA_REPO = "https://github.com/yeegz/kalima";
const HANDY_REPO = "https://github.com/cjpais/Handy";

// Board PIC (app_script.js): window pictures for Appearance and Where it sits.
const THEME_PICS: PicDef[] = [
  { bg: "linear-gradient(90deg,#f7f6f5 50%,#0d0c0b 50%)", side: "transparent" },
  { bg: "#f7f6f5", side: "#e6e5e4" },
  { bg: "#0d0c0b", side: "#1a1918" },
];
const BAR_PICS: PicDef[] = [
  { bg: "var(--sunk)", side: "transparent", pillTop: 33 },
  { bg: "var(--sunk)", side: "transparent", pillTop: 5 },
  { bg: "var(--sunk)", side: "transparent", pillTop: 0, notch: true },
  { bg: "var(--sunk)", side: "transparent", pillTop: 19 },
];

/** The most the hold threshold does: the coordinator caps it here, so a quick
 * "yes" still counts (`effective_discard_below`). */
const MAX_HOLD_MS = 250;

/** "Soft" is Handy's marimba pair; Click and Pop are their own sounds. */
const SOUNDS: SoundTheme[] = ["marimba", "click", "pop"];

const isLocal = (baseUrl: string | undefined) =>
  !!baseUrl && /\/\/(localhost|127\.0\.0\.1|\[::1\])(:|\/|$)/.test(baseUrl);

/** Ollama answers these on its own servers (`runs_elsewhere` in local_llm.rs). */
const isOllamaCloud = (model: string) => /:([^:]*-)?cloud$/i.test(model.trim());

/** The bar's look when it was last on, for turning it back on. */
const BAR_STYLE_KEY = "kalima.bar.style";
const lastBarStyle = (fallback: "live" | "minimal") => {
  const kept = localStorage.getItem(BAR_STYLE_KEY);
  return kept === "live" || kept === "minimal" ? kept : fallback;
};

/** Opens the issue form with the macOS and Kalima versions filled in. */
const reportProblem = async () => {
  const app = await getVersion().catch(() => "");
  const body = `\n\n---\nKalima ${app}\n${type()} ${osVersion()}`;
  await openUrl(`${KALIMA_REPO}/issues/new?body=${encodeURIComponent(body)}`);
};

export type SettingsGroupDef = {
  id: SettingsGroupId;
  rows: RowDef[];
  /** A group's own component instead of rows (Languages, Debug). */
  custom?: React.ReactNode;
  /** Shown over the rows (the bar as picked). */
  lead?: React.ReactNode;
  /** A second card under its own name (how the bar looks). */
  more?: { name: string; rows: RowDef[]; action?: React.ReactNode };
  note?: string;
};

/**
 * Every settings group as rows, so the page can show one group or search
 * across all of them (board `G`, `results`).
 */
export const useSettingsGroups = (extra: {
  languages?: React.ReactNode;
  debug?: React.ReactNode;
}): SettingsGroupDef[] => {
  const { t, i18n } = useTranslation();
  const s = useSettings();
  const { getSetting, updateSetting, audioDevices, outputDevices } = s;
  const os = type();
  const isMac = os === "macos";
  const debug = getSetting("debug_mode") ?? false;

  const [accelerators, setAccelerators] = useState<Option<string>[]>([]);
  const [dataDir, setDataDir] = useState("");
  const [appVersion, setAppVersion] = useState("");
  const [hasLid, setHasLid] = useState(false);
  const updater = useUpdaterStore();
  const access = useInputAccess();
  const [allowing, setAllowing] = useState(false);

  useEffect(() => {
    commands.getAvailableAccelerators().then((available) => {
      const opts: Option<string>[] = [];
      if (available.transcribe.includes("auto"))
        opts.push({
          value: "auto",
          label: t(
            isMac
              ? "kalimaSettings.advanced.autoMetal"
              : "kalimaSettings.advanced.autoVulkan",
          ),
        });
      if (available.transcribe.includes("gpu"))
        for (const dev of available.gpu_devices)
          opts.push({ value: `gpu:${dev.id}`, label: dev.name });
      if (available.transcribe.includes("cpu"))
        opts.push({ value: "cpu", label: t("kalimaSettings.advanced.cpu") });
      setAccelerators(opts);
    });
    commands.getAppDirPath().then((r) => {
      if (r.status === "ok") setDataDir(r.data);
    });
    getVersion()
      .then(setAppVersion)
      .catch(() => {});
    if (isMac)
      commands
        .isLaptop()
        .then((r) => setHasLid(r.status === "ok" && r.data))
        .catch(() => {});
  }, [t, isMac]);

  const sw = (
    id: string,
    key: Parameters<typeof getSetting>[0],
    fallback: boolean,
    detail?: string,
    invert = false,
    disabled = false,
  ): RowDef => {
    const raw = (getSetting(key) as boolean | undefined) ?? fallback;
    const on = invert ? !raw : raw;
    const name = t(`kalimaSettings.rows.${id}.name`);
    return {
      id,
      name,
      detail,
      control: (
        <Switch
          on={on}
          label={name}
          disabled={disabled}
          onChange={(v) =>
            updateSetting(key, (invert ? !v : v) as never).catch(() => {})
          }
        />
      ),
    };
  };
  const d = (id: string) => t(`kalimaSettings.rows.${id}.detail`);
  const n = (id: string) => t(`kalimaSettings.rows.${id}.name`);

  // ---- Shortcuts -----------------------------------------------------------
  // Translate runs on whichever model hears the recording. English needs no
  // translating, so its model doesn't count.
  const routing = useModelRouting();
  const heardIn = routing.automatic
    ? routing.languages
    : [getSetting("selected_language") ?? "auto"];
  const cantTranslate = (heardIn.length ? heardIn : ["auto"])
    .filter((code) => !/^en\b/i.test(code))
    .some((code) => {
      const own = routing.assignments[code];
      const id =
        own && routing.phaseOf(own).phase === "ready"
          ? own
          : getSetting("selected_model");
      return routing.byId.get(id ?? "")?.info.supports_translation === false;
    });
  const bindings = getSetting("bindings") ?? {};
  const shortcuts: RowDef[] = SHORTCUT_ROWS.filter(
    ([binding]) => binding !== "cancel" || os !== "linux",
  )
    .filter(([binding]) => bindings[binding])
    .map(([binding, id]) => ({
      id,
      name: n(id),
      // Other keys while macOS keeps these from working (27.3).
      detail: access?.stand_ins[binding]
        ? t("kalimaSettings.access.standIn", {
            // Left to right in a right-to-left line too.
            keys: `\u2066${keycapLabel(access.stand_ins[binding], os as OSType)}\u2069`,
          })
        : id !== "tr"
          ? d(id)
          : cantTranslate
            ? t("kalimaSettings.rows.tr.needsModel")
            : undefined,
      control: (
        <ShortcutKeys
          bindingId={binding}
          binding={bindings[binding]?.current_binding ?? ""}
        />
      ),
    }));
  const holdMs = Math.min(
    getSetting("hold_threshold_ms") ?? MAX_HOLD_MS,
    MAX_HOLD_MS,
  );
  shortcuts.push({
    id: "holdThreshold",
    name: n("holdThreshold"),
    detail: d("holdThreshold"),
    control: (
      <Slider
        label={n("holdThreshold")}
        value={holdMs}
        min={100}
        max={MAX_HOLD_MS}
        step={25}
        format={(v) => t("kalimaSettings.units.ms", { count: v })}
        onChange={(v) => updateSetting("hold_threshold_ms", v)}
      />
    ),
  });

  // ---- Microphone ----------------------------------------------------------
  const micOptions = audioDevices.map((dev) => ({
    value: dev.name,
    label: dev.name === "Default" ? t("kalimaSettings.mic.system") : dev.name,
  }));
  const selectedMic = getSetting("selected_microphone");
  const clamshellMic = getSetting("clamshell_microphone");
  const bufferMs = getSetting("extra_recording_buffer_ms") ?? 200;
  const microphone: RowDef[] = [
    {
      id: "mic",
      name: n("mic"),
      detail: d("mic"),
      control: (
        <Select
          label={n("mic")}
          value={
            !selectedMic || selectedMic === "default" ? "Default" : selectedMic
          }
          options={micOptions}
          onChange={(v) => updateSetting("selected_microphone", v)}
        />
      ),
    },
    ...(hasLid
      ? [
          {
            id: "lid",
            name: n("lid"),
            detail: d("lid"),
            control: (
              <Select
                label={n("lid")}
                value={clamshellMic || "Default"}
                // Without one of its own, it's the microphone chosen above.
                options={micOptions.map((o) =>
                  o.value === "Default"
                    ? { ...o, label: t("kalimaSettings.mic.sameAsAbove") }
                    : o,
                )}
                onChange={(v) => updateSetting("clamshell_microphone", v)}
              />
            ),
          },
        ]
      : []),
    sw("ready", "always_on_microphone", false, d("ready")),
    ...(isMac ? [sw("airpods", "airpods_mode", true, d("airpods"))] : []),
    sw("mute", "mute_while_recording", true, d("mute")),
    {
      id: "buffer",
      name: n("buffer"),
      detail: d("buffer"),
      control: (
        <Slider
          label={n("buffer")}
          value={bufferMs}
          min={0}
          max={1000}
          step={100}
          format={(v) =>
            t("kalimaSettings.units.seconds", { value: (v / 1000).toFixed(1) })
          }
          onChange={(v) => updateSetting("extra_recording_buffer_ms", v)}
        />
      ),
    },
  ];

  // ---- Bar -----------------------------------------------------------------
  const overlayStyle = getSetting("overlay_style") ?? "live";
  const barOn = overlayStyle !== "none";
  const position = getSetting("overlay_position") ?? "bottom";
  const look = lookOf(s.settings);
  const appHex = isHex(look.accent) ? look.accent : DEFAULT_ACCENT;
  // Black or white, as reads on the bar.
  const autoMark =
    position === "notch"
      ? "#ffffff"
      : (barVars({ ...look, mark: "auto" })["--bar-mark"] ?? "#ffffff");
  const shows: BarShows | "none" =
    (getSetting("overlay_show_chips") ?? true)
      ? (getSetting("bar_shows") ?? "both")
      : "none";
  const bar: RowDef[] = [
    {
      id: "bar",
      name: n("bar"),
      detail: d("bar"),
      control: (
        <Switch
          on={barOn}
          label={n("bar")}
          onChange={(on) => {
            if (!on) localStorage.setItem(BAR_STYLE_KEY, overlayStyle);
            updateSetting(
              "overlay_style",
              // Linux starts without the bar, so without live words too.
              on ? lastBarStyle(os === "linux" ? "minimal" : "live") : "none",
            );
          }}
        />
      ),
    },
    ...(barOn
      ? [
          {
            id: "pos",
            name: n("pos"),
            control: (
              <Pictures<OverlayPosition>
                label={n("pos")}
                value={position}
                onChange={(v) => updateSetting("overlay_position", v)}
                // Near the text follows the text caret, which only macOS
                // reports, and only a Mac has a notch.
                options={(["bottom", "top", "notch", "near_text"] as const)
                  .map((value, i) => ({
                    value,
                    label: t(`kalimaSettings.bar.${value}`),
                    pic: BAR_PICS[i],
                  }))
                  .filter(
                    (o) =>
                      os === "macos" ||
                      o.value === "bottom" ||
                      o.value === "top",
                  )}
              />
            ),
          },
          {
            id: "live",
            name: n("live"),
            detail: d("live"),
            control: (
              <Switch
                on={overlayStyle === "live"}
                label={n("live")}
                onChange={(on) =>
                  updateSetting("overlay_style", on ? "live" : "minimal")
                }
              />
            ),
          },
          {
            id: "above",
            name: n("above"),
            control: (
              <Segmented<BarShows | "none">
                label={n("above")}
                value={shows}
                onChange={async (v) => {
                  if (v !== "none") await updateSetting("bar_shows", v);
                  await updateSetting("overlay_show_chips", v !== "none");
                }}
                options={(["both", "app", "style", "none"] as const).map(
                  (value) => ({
                    value,
                    label: t(`kalimaSettings.above.${value}`),
                  }),
                )}
              />
            ),
          },
          sw("handle", "overlay_keep_on_screen", false, d("handle")),
        ]
      : []),
  ];

  // How the bar looks. The notch's own black can't be another colour or let
  // the desktop through, so there the first and the solidity have no say.
  const inNotch = position === "notch";
  const barMotion = getSetting("bar_motion") ?? "lively";
  const side = getSetting("bar_side") ?? BAR_DEFAULTS.bar_side;
  const line = getSetting("bar_line") ?? BAR_DEFAULTS.bar_line;
  const barLook: RowDef[] = [
    ...(inNotch
      ? []
      : [
          {
            id: "barcolour",
            name: n("colour"),
            control: (
              <Swatches
                label={n("colour")}
                value={look.bar}
                onChange={(v) => updateSetting("bar_color", v)}
                options={[
                  { value: "black", fill: "#171615", ink: "#ffffff" },
                  { value: "white", fill: "#ffffff", ink: "#151413" },
                  {
                    value: "app",
                    fill: "var(--btnBg)",
                    ink: "var(--btnInk)",
                  },
                ].map((o) => ({
                  ...o,
                  label: t(`kalimaSettings.colours.${o.value}`),
                }))}
                own={{ label: t("kalimaSettings.colours.own"), start: appHex }}
              />
            ),
          },
        ]),
    {
      id: "barMark",
      name: n("barMark"),
      detail: inNotch ? d("barMark") : undefined,
      control: (
        <Swatches
          label={n("barMark")}
          value={look.mark}
          onChange={(v) => updateSetting("bar_mark", v)}
          options={[
            {
              value: "auto",
              label: t("languages.detection.automatic"),
              fill: inNotch ? TINTED : autoMark,
              ink: onTop(inNotch ? "#f08a5d" : autoMark),
            },
            // "Automatic" is white off the notch, and the app's colours in it.
            ...(inNotch
              ? [
                  {
                    value: "#ffffff",
                    label: t("kalimaSettings.colours.white"),
                    fill: "#ffffff",
                    ink: "#151413",
                  },
                ]
              : []),
            {
              value: "app",
              label: t("kalimaSettings.colours.app"),
              fill: "var(--btnBg)",
              ink: "var(--btnInk)",
            },
          ]}
          own={{ label: t("kalimaSettings.colours.own"), start: appHex }}
        />
      ),
    },
    {
      id: "barWeight",
      name: n("barWeight"),
      control: (
        <Segmented
          label={n("barWeight")}
          value={look.weight}
          onChange={(v) => updateSetting("bar_weight", v)}
          options={(["fine", "regular", "bold"] as const).map((value) => ({
            value,
            label: t(`kalimaSettings.bar.${value}`),
          }))}
        />
      ),
    },
    {
      id: "barsize",
      name: n("barsize"),
      control: (
        <Slider
          label={n("barsize")}
          value={Math.round(scaleOf(look) * 100)}
          min={70}
          max={140}
          step={5}
          format={(value) => t("reader.look.percent", { n: value })}
          onChange={(v) => updateSetting("bar_scale", v)}
        />
      ),
    },
    ...(inNotch
      ? [
          {
            id: "barSide",
            name: t("reader.look.width"),
            control: (
              <Slider
                label={t("reader.look.width")}
                value={Math.max(side, sideNeeded(scaleOf(look)))}
                min={sideNeeded(scaleOf(look))}
                max={120}
                step={4}
                format={(value) => t("reader.look.points", { n: value })}
                onChange={(v) => updateSetting("bar_side", v)}
              />
            ),
          },
          {
            id: "barLine",
            name: n("barLine"),
            control: (
              <Segmented
                label={n("barLine")}
                value={line}
                onChange={(v) => updateSetting("bar_line", v)}
                options={(["needed", "always"] as const).map((value) => ({
                  value,
                  label: t(`kalimaSettings.bar.${value}`),
                }))}
              />
            ),
          },
        ]
      : []),
    {
      id: "barGlow",
      name: t("reader.look.glow"),
      control: (
        <Segmented
          label={t("reader.look.glow")}
          value={look.glow}
          onChange={(v) => updateSetting("bar_glow", v)}
          options={(["off", "soft", "strong"] as const).map((value) => ({
            value,
            label: t(`reader.look.${value}`),
          }))}
        />
      ),
    },
    ...(inNotch
      ? []
      : [
          {
            id: "barSolid",
            name: n("barSolid"),
            control: (
              <Slider
                label={n("barSolid")}
                value={look.solid}
                min={40}
                max={100}
                step={5}
                format={(value) => t("reader.look.percent", { n: value })}
                onChange={(v) => updateSetting("bar_solid", v)}
              />
            ),
          },
        ]),
    {
      id: "barMotion",
      name: t("reader.look.motion"),
      control: (
        <Segmented
          label={t("reader.look.motion")}
          value={barMotion}
          onChange={(v) => updateSetting("bar_motion", v)}
          options={(["lively", "calm", "off"] as const).map((value) => ({
            value,
            label: t(`reader.look.${value}`),
          }))}
        />
      ),
    },
    ...(overlayStyle === "live"
      ? [
          {
            id: "barText",
            name: n("barText"),
            control: (
              <Segmented
                label={n("barText")}
                value={look.text}
                onChange={(v) => updateSetting("bar_text", v)}
                options={(["small", "regular", "large"] as const).map(
                  (value) => ({
                    value,
                    label: t(`kalimaSettings.bar.${value}`),
                  }),
                )}
              />
            ),
          },
        ]
      : []),
  ];
  // Only what has a row now: what suits another place is left as it is there.
  const unseen: string[] = [
    ...(inNotch ? ["bar_color", "bar_solid"] : ["bar_side", "bar_line"]),
    ...(overlayStyle === "live" ? [] : ["bar_text"]),
  ];
  const barKeys = (
    Object.keys(BAR_DEFAULTS) as (keyof typeof BAR_DEFAULTS)[]
  ).filter((key) => !unseen.includes(key));
  // The slider put back by hand is no change, though it is a size picked.
  const barChanged =
    scaleOf(look) !== 1 ||
    barKeys.some(
      (key) =>
        key !== "bar_scale" &&
        key !== "bar_size" &&
        (getSetting(key) ?? BAR_DEFAULTS[key]) !== BAR_DEFAULTS[key],
    );
  const resetBar = async () => {
    for (const key of barKeys)
      if ((getSetting(key) ?? BAR_DEFAULTS[key]) !== BAR_DEFAULTS[key])
        await updateSetting(key, BAR_DEFAULTS[key]);
  };

  // ---- Sound ---------------------------------------------------------------
  const soundsOn = getSetting("audio_feedback") ?? true;
  const theme = getSetting("sound_theme") ?? "marimba";
  const volume = getSetting("audio_feedback_volume") ?? 0.6;
  const outputOptions = outputDevices.map((dev) => ({
    value: dev.name,
    label:
      dev.name === "Default" ? t("kalimaSettings.sound.sameAsMac") : dev.name,
  }));
  const sound: RowDef[] = [
    sw("sounds", "audio_feedback", true, d("sounds")),
    ...(soundsOn
      ? [
          {
            id: "sound",
            name: n("sound"),
            control: (
              <Segmented<SoundTheme>
                label={n("sound")}
                value={SOUNDS.includes(theme) ? theme : "marimba"}
                onChange={(v) => updateSetting("sound_theme", v)}
                options={SOUNDS.map((value) => ({
                  value,
                  label: t(`kalimaSettings.sound.${value}`),
                }))}
              />
            ),
          },
          {
            id: "volume",
            name: n("volume"),
            control: (
              <Slider
                label={n("volume")}
                value={Math.round(volume * 100)}
                min={0}
                max={100}
                step={5}
                format={(v) => t("kalimaSettings.units.percent", { value: v })}
                onChange={(v) =>
                  updateSetting("audio_feedback_volume", v / 100)
                }
              />
            ),
          },
          {
            id: "out",
            name: n("out"),
            control: (
              <Select
                label={n("out")}
                value={getSetting("selected_output_device") || "Default"}
                options={outputOptions}
                onChange={(v) => updateSetting("selected_output_device", v)}
              />
            ),
          },
        ]
      : []),
  ];

  // ---- Pasting -------------------------------------------------------------
  const pasteMethod = getSetting("paste_method") ?? "ctrl_v";
  const pasteChoice: PasteMethod =
    pasteMethod === "direct" || pasteMethod === "none" ? pasteMethod : "ctrl_v";
  const pasting: RowDef[] = [
    // macOS 27.3 and later: for every app, some or none, and the way there.
    ...(access?.can_choose_apps
      ? [
          {
            id: "access",
            name: t("onboarding.permissions.accessibility.boardName"),
            detail: t(
              `kalimaSettings.access.${access.access === "chosen" ? "some" : access.access}`,
            ),
            help: allowing && access.access !== "full" && (
              <OverrideSteps chosen={access.access === "chosen"} />
            ),
            control: (
              <LinkAction
                icon="keys"
                label={t("onboarding.permissions.openSettings")}
                onClick={() => {
                  setAllowing(true);
                  void commands.openAccessibilityPrivacySettings();
                }}
              />
            ),
          },
        ]
      : []),
    {
      id: "paste",
      name: n("paste"),
      detail: d("paste"),
      control: (
        <Segmented<PasteMethod>
          label={n("paste")}
          value={pasteChoice}
          onChange={(v) => updateSetting("paste_method", v)}
          options={[
            { value: "ctrl_v", label: t("kalimaSettings.paste.paste") },
            { value: "direct", label: t("kalimaSettings.paste.type") },
            { value: "none", label: t("kalimaSettings.paste.copy") },
          ]}
        />
      ),
    },
    // Putting the clipboard back only matters when the words go in by
    // pasting; Enter, the space and waiting for the app need the words to go
    // in at all (not just onto the clipboard).
    ...(pasteChoice === "ctrl_v"
      ? [
          {
            id: "restore",
            name: n("restore"),
            detail: d("restore"),
            control: (
              <Switch
                on={getSetting("clipboard_handling") !== "copy_to_clipboard"}
                label={n("restore")}
                onChange={(on) =>
                  updateSetting(
                    "clipboard_handling",
                    on ? "dont_modify" : "copy_to_clipboard",
                  )
                }
              />
            ),
          },
        ]
      : []),
    ...(pasteChoice !== "none"
      ? [sw("enter", "auto_submit", true, d("enter"))]
      : []),
    // The space is added to copied words too.
    sw("space", "append_trailing_space", true, d("space")),
    ...(pasteChoice !== "none"
      ? [sw("wait", "paste_where_started", true, d("wait"))]
      : []),
  ];

  // ---- Privacy -------------------------------------------------------------
  const providerId = getSetting("post_process_provider_id");
  const provider = getSetting("post_process_providers")?.find(
    (p) => p.id === providerId,
  );
  const tidyOn = getSetting("post_process_enabled") ?? false;
  // Voice edit, session notes and a style picked in the bar use the provider
  // even with tidy-up off. Without a model it's never asked.
  const model =
    provider && getSetting("post_process_models")?.[provider.id]?.trim();
  const cloud =
    !provider || !model || provider.id === "apple_intelligence"
      ? undefined
      : !isLocal(provider.base_url)
        ? provider.label
        : isOllamaCloud(model)
          ? "Ollama"
          : undefined;
  const historyLimit = getSetting("history_limit") ?? 500;
  const HISTORY_LIMITS = [50, 200, 500, 2000, 10000];
  const privacy: RowDef[] = [
    {
      id: "screenCapture",
      name: t("reader.page.private"),
      detail: t(
        os === "linux" ? "reader.page.privateLinux" : "reader.page.privateLine",
      ),
      control: <CaptureSwitch />,
    },
    {
      id: "leaves",
      name: n("leaves"),
      detail: !cloud
        ? d("leaves")
        : tidyOn
          ? t("kalimaSettings.privacy.sendsAll")
          : t("kalimaSettings.privacy.sendsAsked"),
      control: (
        <Value>
          {cloud
            ? t("kalimaSettings.privacy.textTo", { provider: cloud })
            : t("kalimaSettings.privacy.nothing")}
        </Value>
      ),
    },
    {
      id: "keepHistory",
      name: n("keepHistory"),
      detail: d("keepHistory"),
      control: (
        <Select
          label={n("keepHistory")}
          value={String(historyLimit)}
          options={[
            ...new Set([...HISTORY_LIMITS, historyLimit].sort((a, b) => a - b)),
          ].map((v) => ({
            value: String(v),
            label: t("kalimaSettings.privacy.last", {
              count: v,
              formatted: v.toLocaleString(),
            }),
          }))}
          onChange={(v) => updateSetting("history_limit", Number(v))}
        />
      ),
    },
    {
      id: "keepRecordings",
      name: n("keepRecordings"),
      detail: d("keepRecordings"),
      control: (
        <Select<RecordingRetentionPeriod>
          label={n("keepRecordings")}
          value={getSetting("recording_retention_period") ?? "weeks_2"}
          options={(
            [
              "days_3",
              "weeks_2",
              "months_3",
              "preserve_limit",
              "never",
            ] as const
          ).map((value) => ({
            value,
            label: t(`kalimaSettings.privacy.retention.${value}`),
          }))}
          onChange={(v) => updateSetting("recording_retention_period", v)}
        />
      ),
    },
    {
      id: "countWords",
      name: t("home.privacy.countWords"),
      detail: d("stats"),
      control: (
        <Switch
          on={getSetting("count_words_for_home") ?? true}
          label={t("home.privacy.countWords")}
          onChange={(on) => updateSetting("count_words_for_home", on)}
        />
      ),
    },
    sw("siteIcons", "fetch_website_icons", true, d("siteIcons")),
    {
      id: "deleteHistory",
      name: t("home.privacy.deleteName"),
      detail: t("home.privacy.deleteDetail"),
      control: <DeleteAllHistory />,
    },
  ];

  // ---- App -----------------------------------------------------------------
  const appLanguage = getSetting("app_language") ?? "en";
  const followsMain = getSetting("app_language_follows_main") ?? true;
  const spoken = getSetting("spoken_languages") ?? [];
  const mainUiLanguage = () =>
    menusFor(spoken[0] ?? "en", {
      menus: appLanguage,
      script: getSetting("chinese_script"),
    }) ?? "en";
  const uiChoice = followsMain ? "main" : appLanguage === "ar" ? "ar" : "en";
  const themeValue = getSetting("theme") ?? "system";
  const textSize = getSetting("text_size") ?? "default";

  const updaterBusy =
    updater.status === "checking" ||
    updater.status === "downloading" ||
    updater.status === "installing";

  const formatLastChecked = (iso: string | null): string | null => {
    if (!iso) return null;
    const ms = Date.parse(iso);
    if (!Number.isFinite(ms)) return null;
    try {
      return new Intl.DateTimeFormat(i18n.language, {
        month: "short",
        day: "numeric",
        hour: "numeric",
        minute: "2-digit",
      }).format(new Date(ms));
    } catch {
      return null;
    }
  };

  const updateStatusDetail = (() => {
    const versionPrefix = appVersion ? `v${appVersion} · ` : "";
    const lastChecked = formatLastChecked(updater.lastCheckedAt);
    switch (updater.status) {
      case "checking":
        return `${versionPrefix}${t("footer.checkingUpdates")}`;
      case "available":
        return `${versionPrefix}${t("kalimaSettings.about.available", {
          version: updater.availableVersion ?? "",
        })}${updater.managed ? ` ${t("kalimaSettings.about.cannotUpdate")}` : ""}`;
      case "downloading":
        return updater.downloadProgress !== null
          ? t("footer.downloading", {
              progress: updater.downloadProgress,
            })
          : t("footer.preparing");
      case "installing":
        return t("footer.installing");
      case "up-to-date":
        return `${versionPrefix}${d("updatesNow")}`;
      case "offline":
      case "error":
        return `${versionPrefix}${t("kalimaSettings.about.checkFailed")}`;
      case "install-failed":
        return `${versionPrefix}${t("kalimaSettings.about.installFailed")}`;
      default:
        return `${versionPrefix}${
          lastChecked
            ? t("kalimaSettings.about.lastChecked", { when: lastChecked })
            : t("kalimaSettings.about.notChecked")
        }`;
    }
  })();

  const handleUpdateAction = async () => {
    if (s.updateChecksLocked) return;
    if (updater.availableUpdate) {
      await updater.installAvailableUpdate();
      return;
    }
    await updater.checkForUpdates({
      manual: true,
      locked: false,
    });
  };

  const updateActionRow = (id: string): RowDef => ({
    id,
    name: n("updatesNow"),
    detail: updateStatusDetail,
    control: (
      <ButtonAction
        icon={
          !updater.availableUpdate
            ? "retry"
            : updater.managed
              ? "ext"
              : "download"
        }
        label={t(
          !updater.availableUpdate
            ? "kalimaSettings.about.checkNow"
            : updater.managed
              ? "kalimaSettings.about.downloadPage"
              : "kalimaSettings.about.install",
        )}
        onClick={handleUpdateAction}
        disabled={updaterBusy || s.updateChecksLocked === true}
      />
    ),
  });

  const app: RowDef[] = [
    {
      id: "uilang",
      name: n("uilang"),
      detail: d("uilang"),
      control: (
        <Segmented<string>
          label={n("uilang")}
          value={uiChoice}
          options={[
            { value: "main", label: t("kalimaSettings.app.main") },
            { value: "en", label: "English" },
            { value: "ar", label: "العربية" },
          ]}
          onChange={async (v) => {
            await updateSetting("app_language_follows_main", v === "main");
            await updateSetting(
              "app_language",
              v === "main" ? mainUiLanguage() : v,
            );
          }}
        />
      ),
    },
    {
      id: "appearance",
      name: n("appearance"),
      control: (
        <Pictures<Theme>
          label={n("appearance")}
          value={themeValue}
          onChange={(v) => updateSetting("theme", v)}
          options={(["system", "light", "dark"] as const).map((value, i) => ({
            value,
            label: t(`kalimaSettings.app.${value}`),
            pic: THEME_PICS[i],
          }))}
        />
      ),
    },
    {
      id: "colour",
      name: n("colour"),
      control: (
        <Swatches
          label={n("colour")}
          value={appHex}
          onChange={(v) => updateSetting("accent_color", v)}
          options={ACCENTS.map(({ id, hex }) => ({
            value: hex,
            label: t(`kalimaSettings.colours.${id}`),
            fill: id === "ink" ? "var(--on)" : hex,
            ink: id === "ink" ? "var(--knob)" : onTop(hex),
          }))}
          own={{ label: t("kalimaSettings.colours.own"), start: appHex }}
        />
      ),
    },
    {
      id: "textsize",
      name: n("textsize"),
      control: (
        <Segmented<string>
          label={n("textsize")}
          value={textSize}
          onChange={(v) => updateSetting("text_size", v as never)}
          options={(["default", "large", "larger"] as const).map((value) => ({
            value,
            label: t(`kalimaSettings.app.size.${value}`),
          }))}
        />
      ),
    },
    sw("login", "autostart_enabled", true),
    sw("window", "start_hidden", true, undefined, true),
    sw(
      isMac ? "menubar" : "tray",
      "show_tray_icon",
      true,
      t(
        isMac
          ? "kalimaSettings.rows.menubar.detail"
          : "kalimaSettings.rows.menubar.detailTray",
      ),
    ),
    sw(
      "updates",
      "update_checks_enabled",
      true,
      d("updates"),
      false,
      s.updateChecksLocked === true,
    ),
  ];

  // ---- Advanced ------------------------------------------------------------
  const accelerator = getSetting("transcribe_accelerator") ?? "auto";
  const gpuDevice = getSetting("transcribe_gpu_device") ?? null;
  const accelValue =
    accelerator === "gpu" && gpuDevice ? `gpu:${gpuDevice}` : accelerator;
  const unload = (getSetting("model_unload_timeout") ??
    "min15") as ModelUnloadTimeout;
  const UNLOADS = [
    "never",
    "immediately",
    "min2",
    "min5",
    "min10",
    "min15",
    "hour1",
    ...(debug ? ["sec15"] : []),
  ];
  const advanced: RowDef[] = [
    {
      id: "accel",
      name: n("accel"),
      detail: d("accel"),
      control: (
        <Select
          label={n("accel")}
          value={
            accelerators.some((o) => o.value === accelValue)
              ? accelValue
              : "auto"
          }
          options={
            accelerators.length
              ? accelerators
              : [
                  {
                    value: "auto",
                    label: t(
                      isMac
                        ? "kalimaSettings.advanced.autoMetal"
                        : "kalimaSettings.advanced.autoVulkan",
                    ),
                  },
                ]
          }
          onChange={async (v) => {
            // A card's id has colons of its own.
            const card = v.startsWith("gpu:") ? v.slice(4) : null;
            await updateSetting("transcribe_gpu_device", card);
            await updateSetting(
              "transcribe_accelerator",
              (card === null ? v : "gpu") as TranscribeAcceleratorSetting,
            );
          }}
        />
      ),
    },
    sw("vad", "vad_enabled", true, d("vad")),
    sw("chunks", "long_form_chunking", true, d("chunks")),
    {
      id: "unload",
      name: n("unload"),
      detail: d("unload"),
      control: (
        <Select<ModelUnloadTimeout>
          label={n("unload")}
          value={unload}
          options={UNLOADS.map((value) => ({
            value: value as ModelUnloadTimeout,
            label: t(`kalimaSettings.advanced.unloadOptions.${value}`),
          }))}
          onChange={(v) =>
            commands.setModelUnloadTimeout(v).then(() => s.refreshSettings())
          }
        />
      ),
    },
    {
      id: "data",
      name: n("data"),
      detail: dataDir || undefined,
      control: (
        <LinkAction
          icon="folder"
          label={t("kalimaSettings.open")}
          onClick={() => commands.openAppDataDir()}
        />
      ),
    },
    {
      id: "logs",
      name: n("logs"),
      detail: d("logs"),
      control: (
        <LinkAction
          icon="file"
          label={t("kalimaSettings.openLogs")}
          onClick={() => commands.openLogDir()}
        />
      ),
    },
  ];

  // ---- About ---------------------------------------------------------------
  const about: RowDef[] = [
    {
      id: "version",
      name: n("version"),
      control: (
        <Value>
          {t("kalimaSettings.about.version", { version: appVersion })}
        </Value>
      ),
    },
    updateActionRow("updatesNow"),
    {
      id: "licence",
      name: n("licence"),
      detail: d("licence"),
      control: <Value>{t("kalimaSettings.about.mit")}</Value>,
    },
    {
      id: "builtOn",
      name: n("builtOn"),
      detail: d("builtOn"),
      control: (
        <LinkAction
          icon="ext"
          label={t("kalimaSettings.about.handy")}
          onClick={() => openUrl(HANDY_REPO)}
        />
      ),
    },
    {
      id: "source",
      name: n("source"),
      control: (
        <LinkAction
          icon="code"
          label={t("kalimaSettings.about.viewSource")}
          onClick={() => openUrl(KALIMA_REPO)}
        />
      ),
    },
    {
      id: "help",
      name: n("help"),
      detail: d("help"),
      control: (
        <LinkAction
          icon="flag"
          label={t("kalimaSettings.about.report")}
          onClick={reportProblem}
        />
      ),
    },
  ];

  const groups: SettingsGroupDef[] = [
    { id: "shortcuts", rows: shortcuts },
    { id: "languages", rows: [], custom: extra.languages },
    { id: "microphone", rows: microphone },
    {
      id: "bar",
      rows: bar,
      lead: barOn && (
        <BarPreview
          shows={shows}
          position={position}
          motion={barMotion}
          size={scaleOf(look)}
          side={side}
          line={line}
          tinted={look.mark === "auto"}
          live={overlayStyle === "live"}
          look={JSON.stringify([look, position, barMotion, side, line])}
        />
      ),
      more: barOn
        ? {
            name: t("reader.look.tab"),
            rows: barLook,
            action: barChanged && (
              <button type="button" className="act" onClick={resetBar}>
                {t("reader.look.reset")}
              </button>
            ),
          }
        : undefined,
    },
    { id: "sound", rows: sound },
    { id: "pasting", rows: pasting },
    { id: "privacy", rows: privacy },
    { id: "app", rows: app },
    {
      id: "advanced",
      rows: advanced,
      note: t("kalimaSettings.debugNote", {
        keys: isMac ? "⌘⇧D" : "Ctrl+Shift+D",
      }),
    },
    { id: "about", rows: about },
  ];
  if (debug) groups.push({ id: "debug", rows: [], custom: extra.debug });
  return groups;
};
