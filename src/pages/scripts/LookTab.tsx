import React, {
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import {
  commands,
  type ReaderLook,
  type ReaderOptions,
  type ReaderPace,
  type ReaderState,
  type ReaderView,
  type Script,
} from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { Tabs } from "@/components/shell/Tabs";
import { useOsType } from "@/hooks/useOsType";
import { ACCENTS, onTop } from "@/lib/utils/look";
import { useReducedMotion } from "@/lib/utils/motion";
import { CLASSIC, onBlack, shows, wordColours } from "@/reader/look";
import { ReaderCard, type Size } from "@/reader/ReaderCard";
import { Row, Segmented, Slider, Swatches, Switch } from "../settings/rows";
import "../settings/settings.css";

const BARE = {
  show_status: false,
  show_buttons: false,
  show_progress: false,
  show_parts: false,
  show_notes: false,
} as const;

type Preset = { view: ReaderView; look: ReaderLook };
/** Ways to read that are nothing like each other. */
const PRESETS = {
  classic: { view: "words", look: CLASSIC },
  focused: {
    view: "sentence",
    look: { ...CLASSIC, ...BARE, text: 26, mark: "none", glow: "strong" },
  },
  big: {
    view: "words",
    look: { ...CLASSIC, text: 36, width: 680, lines: 2, mark: "box" },
  },
  alone: { view: "word", look: { ...CLASSIC, ...BARE, text: 26 } },
  minimal: {
    view: "words",
    look: {
      ...CLASSIC,
      ...BARE,
      text: 17,
      width: 400,
      // The next line is there before this one ends.
      lines: 2,
      mark: "none",
      glow: "off",
      motion: "calm",
    },
  },
} as const satisfies Record<string, Preset>;
type PresetId = keyof typeof PRESETS;

/** What is theirs rather than a preset's: it stays when one is picked. */
const theirs = ({
  colour,
  font,
  solid,
  mark_colour,
  glow_colour,
  glow_size,
  show_neighbours,
  show_time,
  mirror,
}: ReaderLook) => ({
  colour,
  font,
  solid,
  mark_colour,
  glow_colour,
  glow_size,
  show_neighbours,
  show_time,
  mirror,
});
const isLike = ({ view, look }: ReaderOptions, preset: Preset) => {
  const want: ReaderLook = { ...preset.look, ...theirs(look) };
  return (
    view === preset.view &&
    (Object.keys(want) as (keyof ReaderLook)[]).every(
      (key) => want[key] === look[key],
    )
  );
};

const COLOURS = [
  { id: "orange", hex: CLASSIC.colour },
  ...ACCENTS.filter(({ id }) => id !== "orange" && id !== "ink"),
  { id: "white", hex: "#ffffff" },
] as const;

/** Every way the reader's look can be changed, under a preview of it. */
export const LookTab: React.FC<{ state: ReaderState }> = ({ state }) => {
  const { t, i18n } = useTranslation();
  const l = (key: string, options?: Record<string, unknown>) =>
    t(`reader.look.${key}`, options);
  // Two changes in a row build on each other, told back yet or not.
  const latest = useRef(state.options);
  latest.current = state.options;
  const set = (change: Partial<ReaderOptions>) => {
    latest.current = { ...latest.current, ...change };
    void commands.readerSetOptions(latest.current);
  };
  const { view, look, pace, speed } = state.options;
  const os = useOsType();
  const direct = (n: number) =>
    os === "linux" ? undefined : (os === "macos" ? "⌃⌥" : "Ctrl + Alt + ") + n;
  const separate = look.mark_colour !== null || look.glow_colour !== null;
  const put = (change: Partial<ReaderLook>) =>
    set({ look: { ...latest.current.look, ...change } });

  const number = useMemo(
    () => new Intl.NumberFormat(i18n.language),
    [i18n.language],
  );
  const points = (n: number) => l("points", { n: number.format(n) });
  const count = (n: number) => number.format(n);
  const choose = <K extends keyof ReaderLook>(
    key: K,
    options: (ReaderLook[K] & string)[],
    label: string,
  ) => (
    <Segmented
      label={label}
      value={look[key] as ReaderLook[K] & string}
      options={options.map((value) => ({ value, label: l(value) }))}
      onChange={(value) => put({ [key]: value })}
    />
  );
  const colour = (
    key: "colour" | "mark_colour" | "glow_colour",
    name: string,
  ) => (
    <Swatches
      label={l(name)}
      value={look[key] ?? look.colour}
      options={COLOURS.map(({ id, hex }) => ({
        value: hex,
        label: t(`kalimaSettings.colours.${id}`),
        fill: hex,
        ink: onTop(hex),
      }))}
      own={{
        label: t("kalimaSettings.colours.own"),
        start: look[key] ?? look.colour,
      }}
      onChange={(value) => put({ [key]: value })}
    />
  );
  const slide = (
    key: "text" | "width" | "lines" | "mark_size" | "solid" | "glow_size",
    [min, max, step]: [number, number, number],
    format: (n: number) => string,
    label: string,
  ) => (
    <Slider
      label={label}
      value={look[key]}
      {...{ min, max, step, format }}
      onChange={(value) => put({ [key]: value })}
    />
  );
  const flip = (
    key:
      | "centered"
      | "focus"
      | "show_buttons"
      | "show_status"
      | "show_progress"
      | "show_parts"
      | "show_notes"
      | "show_cues"
      | "show_neighbours"
      | "show_time"
      | "mirror",
    name: string,
    detail?: string,
  ): RowItem => [
    name,
    <Switch
      on={look[key]}
      label={l(name)}
      onChange={(on) => put({ [key]: on })}
    />,
    detail,
  ];
  const lines = view === "words";
  const can = shows(look, view);

  return (
    <div className="k-lk">
      <Preview state={state} />
      <section className="set-group k-lk-pace">
        <h2 className="set-group-name">{l("pace")}</h2>
        <Tabs<ReaderPace>
          kind="radio"
          className="k-lk-views"
          label={l("pace")}
          value={pace}
          onChange={(next) => set({ pace: next })}
          items={[
            { id: "voice", label: l("voice") },
            { id: "steady", label: l("atPace") },
          ]}
        />
        <div className="card set-card">
          {pace === "steady" && (
            <Row
              first
              row={{
                id: "speed",
                name: l("speed"),
                control: (
                  // Its value is a few words: on one line, and always as
                  // wide, so the slider stays put under the pointer.
                  <span className="[&_.set-slider-value]:w-38! [&_.set-slider-value]:whitespace-nowrap">
                    <Slider
                      label={l("speed")}
                      value={speed}
                      min={60}
                      max={260}
                      step={5}
                      format={(n) => l("wpm", { n: number.format(n) })}
                      onChange={(next) => set({ speed: next })}
                    />
                  </span>
                ),
              }}
            />
          )}
          <Row
            first={pace !== "steady"}
            row={{
              id: "countdown",
              name: l("countdown"),
              detail: l("countdownLine"),
              control: (
                <Switch
                  on={state.options.countdown}
                  label={l("countdown")}
                  onChange={(countdown) => set({ countdown })}
                />
              ),
            }}
          />
        </div>
      </section>
      <section className="set-group">
        <h2 className="set-group-name" id="lk-presets">
          {l("presets")}
        </h2>
        <div
          className="k-lk-presets"
          role="group"
          aria-labelledby="lk-presets"
          style={wordColours(look) as React.CSSProperties}
        >
          {(Object.keys(PRESETS) as PresetId[]).map((id) => (
            <button
              key={id}
              type="button"
              className="k-lk-preset"
              aria-pressed={isLike(state.options, PRESETS[id])}
              onClick={() =>
                set({
                  view: PRESETS[id].view,
                  look: { ...PRESETS[id].look, ...theirs(look) },
                })
              }
            >
              <Picture of={id} neighbours={look.show_neighbours} />
              {l(id)}
            </button>
          ))}
        </div>
      </section>
      <Tabs<ReaderView>
        kind="radio"
        className="k-lk-views"
        label={l("shows")}
        value={view}
        onChange={(next) => set({ view: next })}
        items={[
          { id: "words", label: t("reader.page.words"), tip: direct(1) },
          { id: "sentence", label: t("reader.page.sentence"), tip: direct(2) },
          { id: "word", label: l("alone"), tip: direct(3) },
        ]}
      />
      <Group
        name={l("text")}
        rows={[
          ["size", slide("text", [14, 40, 1], points, l("size"))],
          ["width", slide("width", [360, 720, 20], points, l("width"))],
          lines && ["lines", slide("lines", [1, 6, 1], count, l("lines"))],
          ["font", choose("font", ["kalima", "system", "serif"], l("font"))],
          lines && flip("centered", "centered"),
          view === "word" && flip("show_neighbours", "neighbours"),
          flip("mirror", "mirror", l("mirrorLine")),
        ]}
      />
      <Group
        name={l("now")}
        rows={[
          ["colour", colour("colour", "colour")],
          [
            "separate",
            <Switch
              label={l("separate")}
              on={separate}
              onChange={(on) =>
                put({
                  mark_colour: on ? look.colour : null,
                  glow_colour: on ? look.colour : null,
                })
              }
            />,
          ],
          ["mark", choose("mark", ["underline", "box", "none"], l("mark"))],
          separate &&
            look.mark !== "none" && [
              "markColour",
              colour("mark_colour", "markColour"),
            ],
          look.mark === "underline" && [
            "thickness",
            slide("mark_size", [1, 6, 1], points, l("thickness")),
          ],
          ["glow", choose("glow", ["off", "soft", "strong"], l("glow"))],
          separate &&
            look.glow !== "off" && [
              "glowColour",
              colour("glow_colour", "glowColour"),
            ],
          look.glow !== "off" && [
            "spread",
            slide(
              "glow_size",
              [40, 160, 5],
              (n) => l("percent", { n: number.format(n) }),
              l("spread"),
            ),
          ],
        ]}
      />
      <Group
        name={l("around")}
        rows={[
          lines && flip("focus", "focus"),
          ["said", choose("said", ["dim", "keep", "hide"], l("said"))],
        ]}
      />
      <Group
        name={l("card")}
        rows={[
          flip("show_buttons", "buttons", l("buttonsLine")),
          flip("show_status", "status", l("statusLine")),
          flip("show_progress", "progress"),
          flip("show_time", "time"),
          can.parts && flip("show_parts", "parts"),
          can.notes && flip("show_notes", "notes"),
          flip("show_cues", "cues", l("cuesLine")),
        ]}
      />
      <Group
        name={l("feel")}
        rows={[
          ["motion", choose("motion", ["lively", "calm", "off"], l("motion"))],
          [
            "solid",
            slide(
              "solid",
              [50, 100, 5],
              (n) => l("percent", { n: number.format(n) }),
              l("solid"),
            ),
          ],
        ]}
      />
      <button
        type="button"
        className="act k-lk-reset"
        disabled={
          isLike(state.options, PRESETS.classic) &&
          JSON.stringify(theirs(look)) === JSON.stringify(theirs(CLASSIC))
        }
        onClick={() => set(PRESETS.classic)}
      >
        <ActionGlyph name="undo" />
        {l("reset")}
      </button>
    </div>
  );
};

type RowItem = [name: string, control: React.ReactNode, detail?: string];

const Group: React.FC<{ name: string; rows: (RowItem | false)[] }> = ({
  name,
  rows,
}) => {
  const { t } = useTranslation();
  const shown = rows.filter((row) => !!row);
  return (
    <section className="set-group">
      <h2 className="set-group-name">{name}</h2>
      <div className="card set-card">
        {shown.map(([id, control, detail], i) => (
          <Row
            key={id}
            first={i === 0}
            row={{ id, name: t(`reader.look.${id}`), detail, control }}
          />
        ))}
      </div>
    </section>
  );
};

/** A preset in a few strokes: the notch, its lines, and the word to say. */
const Picture: React.FC<{ of: PresetId; neighbours: boolean }> = ({
  of,
  neighbours,
}) => (
  <svg className="k-lk-pic" viewBox="0 0 104 60" aria-hidden="true">
    {
      {
        classic: (
          <>
            <path d="M8 0 H96 V32 A8 8 0 0 1 88 40 H16 A8 8 0 0 1 8 32 Z" />
            <path className="faint" d="M18 14 H70 M18 31 H78" />
            <path className="faint" d="M18 22.5 H36" />
            <path className="word" d="M42 21.5 H56" />
            <path className="line" d="M41 26.5 H57" />
            <path className="next" d="M62 22.5 H84" />
          </>
        ),
        focused: (
          <>
            <path d="M8 0 H96 V32 A8 8 0 0 1 88 40 H16 A8 8 0 0 1 8 32 Z" />
            <path className="faint" d="M24 16 H44" />
            <path className="light" d="M56 16 H76" />
            <path className="word" d="M57 16 H75" />
            <path className="next" d="M34 28 H70" />
          </>
        ),
        big: (
          <>
            <path d="M0 0 H104 V41 A9 9 0 0 1 95 50 H9 A9 9 0 0 1 0 41 Z" />
            <rect className="box" x="11" y="10" width="33" height="14" rx="4" />
            <path className="word thick" d="M17 17 H38" />
            <path className="next thick" d="M54 17 H90" />
            <path className="faint thick" d="M17 36 H74" />
          </>
        ),
        alone: (
          <>
            <path d="M8 0 H96 V28 A8 8 0 0 1 88 36 H16 A8 8 0 0 1 8 28 Z" />
            {neighbours && <path className="faint" d="M17 20 H28 M76 20 H87" />}
            <path className="light" d="M40 19 H64" />
            <path className="word thick" d="M40 19 H64" />
            <path className="line" d="M37 27.5 H67" />
          </>
        ),
        minimal: (
          <>
            <path d="M18 0 H86 V24 A7 7 0 0 1 79 31 H25 A7 7 0 0 1 18 24 Z" />
            <path className="word" d="M27 13 H38" />
            <path className="next" d="M44 13 H76" />
            <path className="faint" d="M27 21.5 H66" />
          </>
        ),
      }[of]
    }
  </svg>
);

/** The sample, read the way the backend reads a script. */
const sampleOf = (text: string, lang: string): Script => {
  const words: Script["words"] = [];
  const sections: string[] = [];
  const spaceless = /^(zh|ja|th)/.test(lang) && "Segmenter" in Intl;
  let sentence = 0;
  text.split("\n").forEach((raw, line) => {
    const heading = raw.startsWith("# ");
    if (heading) sections.push(raw.slice(2));
    let note = false;
    for (const piece of raw.replace(/^# /, "").split(/\s+/)) {
      const parts: string[] = [];
      if (spaceless) {
        const segments = new Intl.Segmenter(lang, { granularity: "word" });
        for (const { segment, isWordLike } of segments.segment(piece))
          if (isWordLike || !parts.length) parts.push(segment);
          else parts[parts.length - 1] += segment;
      } else parts.push(piece);
      parts.forEach((word, i) => {
        note ||= word.startsWith("[");
        words.push({
          text: word,
          spaced: i === 0,
          sentence,
          section: Math.max(0, sections.length - 1),
          line,
          silent: heading || note,
        });
        if (word.includes("]")) note = false;
        if (/[.!?؟。！？।։]$/.test(word)) sentence++;
      });
    }
    sentence++;
  });
  return { words, sections };
};

const NOTCH: [number, number] = [200, 32];
/** The preview's height, lower where the page is small, and the widest card
 * with room beside it. */
const STAGE = 236;
const LOWEST = 172;
const WIDEST = 768;
/** How far under the edge of the screen it floats. */
const AWAY = 46;
const BEFORE_PLAY = 480;
const A_WORD = 250;
/** At a steady pace: long enough to feel how fast it is. */
const PLAYED = 5000;
/** The sample is how a talk of about this many seconds begins. */
const TALK = 180;

/** What a Chinese or Japanese word counts for, by its characters. */
const inCharacters = (text: string) => {
  const kana = text.match(/[\u3040-\u30ff]/g)?.length ?? 0;
  const han = text.match(/[\u3400-\u4dbf\u4e00-\u9fff\uf900-\ufaff]/g)?.length;
  const all = kana * 0.4 + (han ?? 0) * 0.6;
  return all && /[a-z0-9]/i.test(text) ? all + 1 : all;
};

/** How long a word takes at a steady pace, as the backend has it (`beat`). */
const beatOf = ({ words }: Script, i: number, speed: number) => {
  const { text, sentence } = words[i];
  const long =
    inCharacters(text) * 0.8 || 0.55 + 0.06 * Math.min(16, text.length);
  const next = words[i + 1];
  const breath = next && next.sentence !== sentence ? 1.6 : 0;
  return (60000 / speed) * (long + breath);
};

/**
 * The real card on a piece of screen. A change is followed by a few words
 * being said, once; then it rests in the middle of a sentence.
 */
const Preview: React.FC<{ state: ReaderState }> = ({ state }) => {
  const { t, i18n } = useTranslation();
  const os = useOsType();
  const reduced = useReducedMotion();
  const { options } = state;
  const { look } = options;
  const text = t("reader.look.sample");
  const script = useMemo(
    () => sampleOf(text, i18n.language),
    [text, i18n.language],
  );
  const steady = options.pace === "steady";
  const [spoken, rest] = useMemo(() => {
    const spoken = script.words
      .map((w, i) => ({ ...w, i }))
      .filter((w) => !w.silent);
    // Most of the way through the first sentence: the part's name is above
    // it, a few words are said, and a note and more sentences follow.
    const all = spoken.filter((w) => w.sentence === spoken[0].sentence);
    return [spoken.map((w) => w.i), all[Math.floor(all.length * 0.7)]?.i ?? 0];
  }, [script]);

  const [place, setPlace] = useState(rest);
  useEffect(() => setPlace(rest), [rest]);
  const now = JSON.stringify([
    options.view,
    look,
    options.pace,
    steady && options.speed,
  ]);
  const seen = useRef(now);
  const still = reduced || look.motion === "off";
  useEffect(() => {
    if (seen.current === now) return;
    seen.current = now;
    if (still) return setPlace(rest);
    const timers: number[] = [];
    let at = 0;
    for (const i of spoken) {
      if (steady ? at > PLAYED : i > rest) break;
      timers.push(window.setTimeout(() => setPlace(i), BEFORE_PLAY + at));
      at += steady ? beatOf(script, i, options.speed) : A_WORD;
    }
    return () => timers.forEach((id) => window.clearTimeout(id));
  }, [now, still, spoken, rest, steady, options.speed, script]);

  // How solid it is only shows off the notch: changing it takes it there.
  const [off, setOff] = useState(false);
  const solid = useRef(look.solid);
  useEffect(() => {
    if (solid.current === look.solid) return;
    solid.current = look.solid;
    setOff(true);
  }, [look.solid]);
  const others = JSON.stringify([options.view, { ...look, solid: 0 }]);
  useEffect(() => setOff(false), [others]);
  const floating = !state.docked || off;

  const stage = useRef<HTMLDivElement>(null);
  /** 0 until it is known: the card is drawn at its size from the first. */
  const [wide, setWide] = useState(0);
  const [stageHeight, setStageHeight] = useState(STAGE);
  const [size, setSize] = useState<Size>({ width: 0, height: 0 });
  useLayoutEffect(() => {
    const el = stage.current;
    if (!el) return;
    const page = el.closest(".page");
    const measure = () => {
      setWide(el.offsetWidth);
      // The settings it shows are to have the larger part of the page.
      const room = Math.min(el.offsetWidth, page?.clientHeight ?? Infinity);
      setStageHeight(Math.min(STAGE, Math.max(LOWEST, Math.round(room / 3))));
    };
    measure();
    const watch = new ResizeObserver(measure);
    watch.observe(el);
    if (page) watch.observe(page);
    return () => watch.disconnect();
  }, []);
  // As large as in life where there is room, smaller together where not.
  const zoom = Math.min(
    1,
    wide / WIDEST,
    (stageHeight - 24 - (floating ? AWAY : 0)) / Math.max(1, size.height),
  );
  const notch = os === "macos" ? (state.notch ?? NOTCH) : null;

  return (
    <div className="k-lk-top">
      <div
        ref={stage}
        className="k-lk-stage"
        style={
          {
            height: stageHeight,
            "--c": onBlack(look.colour),
          } as React.CSSProperties
        }
        aria-hidden="true"
        // Something to look at: its buttons are not to be pressed.
        {...({ inert: "" } as object)}
      >
        {wide > 0 && (
          <div className="k-lk-screen" style={{ transform: `scale(${zoom})` }}>
            <span className="k-lk-menubar" />
            {notch && (
              <span
                className="k-lk-notch"
                style={{ width: notch[0], height: notch[1] }}
              />
            )}
            <div
              className="k-lk-place"
              style={{ translate: `0 ${floating ? AWAY / zoom : 0}px` }}
            >
              <ReaderCard
                state={{
                  open: true,
                  closing: false,
                  tucked: false,
                  version: 1,
                  id: null,
                  title: "",
                  place,
                  count: 0,
                  phase: steady ? "steady" : "listening",
                  left: Math.round(
                    TALK +
                      (spoken.filter((i) => i >= place).length * 60) /
                        (steady ? options.speed : 140),
                  ),
                  options,
                  docked: !floating,
                  notch,
                  answer: null,
                  answering: false,
                  trouble: null,
                  unheard: null,
                }}
                script={script}
                floating={floating}
                onSize={setSize}
              />
            </div>
          </div>
        )}
      </div>
    </div>
  );
};
