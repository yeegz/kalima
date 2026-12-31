import React, {
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type { Phase, ReaderCommand, ReaderState, Script } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import type { ActionGlyphName } from "@/components/shell/glyphs";
import { languageName } from "@/lib/constants/languages";
import { useReducedMotion } from "@/lib/utils/motion";
import { isUnspaced } from "./beats";
import { deliveryCues } from "./cues";
import { clock, INSET, measure, shows, steadyTimes, wordColours } from "./look";
import { Swap, useFlight, type Id } from "./Swap";
import { Lines, OneWord, Sentence } from "./words";
import "./ReaderCard.css";

export type Size = { width: number; height: number };
export type CardState = Omit<ReaderState, "private">;

/** The top row where there is no notch to match. */
const ROW = 36;
/** Beside the notch when tucked away: one button. */
const EAR = 42;
/** Beside the notch when open: room for every button. */
const SIDE_ROW = 116;
/** In that, what isn't the status: the first key and the space around it. */
const BESIDE_STATUS = 46;
/** What the status says from one moment to the next. */
const PHASES = [
  "getting_ready",
  "listening",
  "steady",
  "aside",
  "paused",
  "finished",
  "no_microphone",
  "no_model",
] as const satisfies Phase[];
/** What pressing the view button shows next, in the backend's order. */
const NEXT = { words: "sentence", sentence: "word", word: "words" } as const;
const SHOW = {
  words: "reader.toWords",
  sentence: "reader.toSentence",
  word: "reader.look.toWord",
} as const;

/** The first key goes on, one way or another; only the last one closes. */
const PAUSE = { does: "pause", glyph: "pause", label: "reader.pause" } as const;
const RESUME = {
  does: "pause",
  glyph: "play",
  label: "reader.resume",
} as const;
const RESTART = {
  does: "restart",
  glyph: "retry",
  label: "reader.keys.restart",
} as const;

/** Heard this many words on, it reads through them rather than skipping. */
const NEAR = 6;
/** Between them, so the longest way takes less than a sixth of a second. */
const STEP = 30;

/**
 * The place to show: a short way forward is taken word by word, as it was
 * said. A newer place always wins; one picked by hand is gone to at once.
 */
const useSteps = (
  script: Script | null,
  version: number,
  place: number,
  straight: boolean,
) => {
  const [at, setAt] = useState({ version, place });
  const byHand = useRef(false);
  const from = at.version === version ? at.place : place;
  const words = script?.words ?? [];
  const way = place - from;
  // On to the next sentence before this one was finished: a key did that.
  const skips =
    way > 2 &&
    words[place]?.sentence !== words[from]?.sentence &&
    words[place]?.sentence !== words[place - 1]?.sentence;
  const walks =
    way > 1 &&
    way <= NEAR &&
    !straight &&
    !byHand.current &&
    !skips &&
    !words.slice(from, place).some((w) => w.silent);
  const walking = useRef(false);
  useEffect(() => {
    if (!walks) {
      walking.current = false;
      byHand.current = false;
      setAt({ version, place });
      return;
    }
    const id = window.setTimeout(
      () => setAt({ version, place: from + 1 }),
      walking.current ? STEP : 0,
    );
    walking.current = true;
    return () => window.clearTimeout(id);
  }, [walks, version, place, from]);
  return { at: walks ? from : place, byHand };
};

const pen = document.createElement("canvas").getContext("2d");
const STATUS = "500 11px Alexandria, -apple-system, system-ui, sans-serif";

/** The least width a status fits in, whole words on two lines at most. */
const widthOf = (text: string) => {
  if (!pen) return 0;
  pen.font = STATUS;
  const long = (part: string) => pen.measureText(part.trim()).width;
  const all = long(text);
  // Broken after a space, or anywhere in writing that has none.
  let least = all;
  for (let i = 1; i < text.length; i++)
    if (text[i - 1] === " " || isUnspaced(text[i]))
      least = Math.min(
        least,
        Math.max(long(text.slice(0, i)), long(text.slice(i))),
      );
  // Drawn, it is up to a letter off where a line may not begin with one.
  return Math.ceil(least + (least < all && isUnspaced(text) ? 11 : 2));
};

/**
 * Room for the status beside the notch. As much as the longest of what it
 * says while reading, in this language: a card that changed its width with
 * every word of it would never be still.
 */
const useRoom = (status: string) => {
  const { t, i18n } = useTranslation();
  const [loaded, setLoaded] = useState("");
  const { usual, all } = useMemo(() => {
    const texts = PHASES.map((phase) => t(`reader.phase.${phase}`));
    return {
      usual: Math.max(...texts.map(widthOf)),
      all: texts.join(""),
    };
    // Measured again in the right letters.
  }, [t, i18n.language, loaded]);
  const letters = all + status;
  useEffect(() => {
    let current = true;
    void document.fonts
      .load(STATUS, letters)
      .then(() => current && setLoaded(letters))
      .catch(() => {});
    return () => {
      current = false;
    };
  }, [letters]);
  // `loaded` is there for the same reason.
  const own = useMemo(() => widthOf(status), [status, loaded]);
  return Math.max(usual, own);
};

/** At most this often the time left changes, and by this much (seconds). */
const EVERY = 5;

/**
 * The time left, as it is shown. Followed by voice it is a guess, so it goes
 * in steps rather than ticking; at a steady pace it is a clock.
 */
const useLeft = (left: number, of: string, steady: boolean) => {
  const every = steady ? 1 : EVERY;
  const want = Math.ceil(left / every) * every;
  const [shown, setShown] = useState({ of, left: want });
  const since = useRef(0);
  const same = shown.of === of;
  useEffect(() => {
    if (same && shown.left === want) return;
    const wait = same ? since.current + every * 1000 - performance.now() : 0;
    const id = window.setTimeout(
      () => {
        since.current = performance.now();
        setShown({ of, left: want });
      },
      Math.max(0, wait),
    );
    return () => window.clearTimeout(id);
  }, [same, shown.left, want, of, every]);
  return same ? shown.left : want;
};

type Props = Omit<React.HTMLAttributes<HTMLElement>, "children"> & {
  state: CardState;
  /** The words of `state.version`, or null until they are here. */
  script: Script | null;
  /** Off the notch: being dragged, or put elsewhere. */
  floating: boolean;
  onDo?: (command: ReaderCommand) => void;
  onGoTo?: (place: number) => void;
  onSize?: (size: Size) => void;
  /** The answer of this version is all there is on the card. */
  onAnswer?: (version: number) => void;
};

/** The reader itself, for its window and for the preview of its look. */
export const ReaderCard: React.FC<Props> = ({
  state,
  script,
  floating,
  onDo,
  onGoTo,
  onSize,
  onAnswer,
  ...rest
}) => {
  const { t, i18n } = useTranslation();
  const number = useMemo(
    () => new Intl.NumberFormat(i18n.language),
    [i18n.language],
  );
  const { version, answer, notch: cut, docked, tucked, phase } = state;
  const { view, look, pace, speed } = state.options;
  const [grown, setGrown] = useState(false);
  const [near, setNear] = useState(false);
  const card = useRef<HTMLElement>(null);
  // Something that was under the pointer and is gone never tells it has left.
  useEffect(() => {
    if (!near) return;
    const root = document.documentElement;
    const away = () => setNear(false);
    const over = (e: PointerEvent) =>
      card.current?.contains(e.target as Node) || away();
    document.addEventListener("pointerover", over);
    root.addEventListener("pointerleave", away);
    return () => {
      document.removeEventListener("pointerover", over);
      root.removeEventListener("pointerleave", away);
    };
  }, [near]);
  const [blockHeight, setBlockHeight] = useState(0);
  const [alone, setAlone] = useState<Id | null>(null);
  const flight = useRef<HTMLDivElement>(null);
  const { carry, land } = useFlight(flight);
  const reduced = useReducedMotion();
  const still = look.motion === "off" || reduced;
  const previousView = useRef(view);
  const switching = previousView.current !== view;
  useLayoutEffect(() => {
    previousView.current = view;
  }, [view]);
  const { at, byHand } = useSteps(
    script,
    version,
    state.place,
    switching || still || !!answer,
  );
  const goTo = useCallback(
    (place: number) => {
      byHand.current = true;
      onGoTo?.(place);
    },
    [byHand, onGoTo],
  );

  // Never carry copies of private words across a content change.
  useLayoutEffect(() => land(), [version, land]);
  useLayoutEffect(() => {
    if (still) land();
  }, [still, land]);

  // Out of the notch on the frame after the first, so there is one to grow
  // from; and not before there is something to show.
  const running = !state.closing;
  const ready = !!script;
  useEffect(() => {
    if (!running) return setGrown(false);
    if (!ready) return;
    const id = requestAnimationFrame(() =>
      requestAnimationFrame(() => setGrown(true)),
    );
    return () => cancelAnimationFrame(id);
  }, [running, ready]);
  const mode = !grown ? "folded" : tucked ? "tucked" : "open";
  const open = mode === "open";

  // While the next words are fetched the card stays as it was, without words.
  const count = script?.words.length ?? 0;
  const lengths = measure(look, view);
  const last = useRef({ reading: false, said: 0 });
  const reading = script ? count > 0 && !answer : last.current.reading;
  const said = !script
    ? last.current.said
    : reading
      ? lengths.height
      : blockHeight;
  useLayoutEffect(() => {
    last.current = { reading, said };
  });

  // It moves by itself: nothing is listened to, so there is no question to
  // hear either. Without a script it is there for questions alone.
  const steady = pace === "steady" && reading;
  const times = useMemo(() => {
    const words = script?.words ?? [];
    const unspaced = words.filter((w) => !w.spaced).length > words.length / 2;
    return steadyTimes(speed, unspaced);
  }, [script, speed]);
  const timed = look.show_time && reading;
  const left = useLeft(state.left, `${version} ${pace}`, steady);

  // Three, two, one: over the words, which wait dimmed for it to end.
  const counting = reading && !!state.count && phase !== "getting_ready";
  const counted = useRef(-1);
  useLayoutEffect(() => {
    if (counting) counted.current = version;
  });
  const trouble =
    !!state.trouble ||
    !!state.unheard ||
    phase === "no_microphone" ||
    phase === "no_model";
  const start =
    phase === "paused" ? RESUME : phase === "finished" ? RESTART : PAUSE;
  // Hidden, the buttons come when they are reached for. What went wrong, and
  // that an answer is on its way, is said in any case.
  const buttons = look.show_buttons || near;
  const tells = look.show_status || trouble || state.answering;

  const cues = useMemo(
    () => (script && reading && look.show_cues ? deliveryCues(script) : null),
    [script, reading, look.show_cues],
  );
  const cue = cues?.[script?.words[at]?.sentence ?? -1];
  const tip = typeof cue === "string" ? t(`reader.cues.${cue}`) : cue?.custom;
  const status = state.trouble
    ? t(`reader.trouble.${state.trouble}`)
    : state.answering
      ? t("reader.answering")
      : state.unheard
        ? `${languageName(state.unheard, i18n.language)}: ${t("reader.phase.no_model")}`
        : t(
            `reader.phase.${counting && phase !== "paused" ? "getting_ready" : phase}`,
          );
  const room = useRoom(status);
  const notch = docked ? cut : null;
  const busy = buttons || tells;
  const row = notch ? Math.max(notch[1], 30) : busy || tucked ? ROW : 0;
  const side = Math.max(SIDE_ROW, tells ? BESIDE_STATUS + room : 0);
  const width = notch
    ? Math.max(look.width, notch[0] + (busy ? side * 2 : 32))
    : look.width;
  // Beside the notch the buttons come without moving the words.
  // Nor does something it has to say in between.
  const rowed = notch ? look.show_buttons || look.show_status : busy;
  const above = cues ? 26 : rowed ? 4 : notch ? 10 : 14;
  const below = timed ? 34 : look.show_progress && reading ? 18 : 14;
  const small = {
    width: notch ? notch[0] : 150,
    height: notch ? notch[1] : docked ? 0 : ROW,
  };
  const size: Size = {
    folded: small,
    tucked: { width: small.width + EAR * 2, height: notch ? notch[1] : ROW },
    open: { width, height: row + above + said + below },
  }[mode];
  useLayoutEffect(
    () => onSize?.({ width: size.width, height: size.height }),
    [onSize, size.width, size.height],
  );

  const block = `block-${version}`;
  const onlyAnswer = running && ready && !!answer && alone === block;
  useEffect(() => {
    if (onlyAnswer) onAnswer?.(version);
  }, [onlyAnswer, onAnswer, version]);

  // Whatever moves the words makes another text of them: the sentence being
  // said flies from the one to the other.
  let id: Id = `none-${version}`;
  let content: React.ReactNode = null;
  const text = script && { script, place: at, look, onGoTo: goTo };
  if (text && reading) {
    const { parts, notes } = shows(look, view);
    id = [
      version,
      view,
      look.text,
      look.width,
      look.font,
      ...(view === "words" ? [look.lines, look.centered] : []),
      // Only where they change what is on it.
      ...(parts ? [look.show_parts] : []),
      ...(notes ? [look.show_notes] : []),
    ].join();
    content =
      view === "words" ? (
        <Lines {...text} />
      ) : view === "sentence" ? (
        <Sentence {...text} />
      ) : (
        <OneWord {...text} />
      );
  } else if (text) {
    id = block;
    content = (
      <Block width={lengths.column} onHeight={setBlockHeight}>
        {answer ? (
          <>
            <p className="rd-seen">{t("reader.seen")}</p>
            <div className="rd-block">
              <p className="rd-asked" dir="auto">
                {answer.question}
              </p>
              <Lines {...text} whole />
            </div>
          </>
        ) : (
          <p className="rd-hint">{t("reader.askHint")}</p>
        )}
      </Block>
    );
  }

  return (
    <section
      {...rest}
      ref={card}
      className="rd-card"
      aria-label={state.title || t("reader.name")}
      data-floating={floating}
      data-clear={floating && look.solid < 100}
      data-mode={mode}
      data-view={view}
      data-phase={phase}
      data-mark={look.mark}
      data-glow={look.glow}
      data-cues={!!cues}
      data-said={answer ? "keep" : look.said}
      data-focus={look.focus}
      data-pace={steady ? "steady" : "voice"}
      data-mirror={look.mirror}
      data-timed={timed}
      data-counting={
        !counting && counted.current === version ? "over" : counting
      }
      data-motion={still ? "off" : look.motion}
      style={
        {
          ...size,
          "--card": `${width}px`,
          "--column": `${lengths.column}px`,
          "--in": `${INSET}px`,
          "--row": `${row}px`,
          "--above": `${above}px`,
          "--ear": `${(width - (notch?.[0] ?? 0)) / 2}px`,
          ...wordColours(look),
          "--thick": `${look.mark_size}px`,
          "--solid": look.solid / 100,
          ...(steady && {
            "--rd-beat": `${times.glide}ms`,
            "--rd-enter": `${times.enter}ms`,
            "--rd-leave": `${times.leave}ms`,
            "--rd-turn": `${times.wait}ms`,
          }),
        } as React.CSSProperties
      }
      onPointerEnter={() => setNear(true)}
      onPointerLeave={() => setNear(false)}
      onPointerDown={(e) => {
        setNear(true);
        rest.onPointerDown?.(e);
      }}
    >
      <div className="rd-clip">
        <header className="rd-row">
          <div className="rd-ear">
            <Key
              hidden={mode === "folded" || (open && !buttons)}
              gone={open && !buttons}
              className={start === PAUSE ? "" : "rd-start"}
              label={t(start.label)}
              onPress={() => onDo?.(start.does)}
            >
              <Glyph name={start.glyph} />
            </Key>
            <div
              className="rd-status"
              role="status"
              data-hidden={!tells || mode === "folded" || (!open && !!notch)}
              data-trouble={trouble}
            >
              <Swap id={status} by={5}>
                <span>{status}</span>
              </Swap>
            </div>
          </div>
          {notch && <span style={{ width: notch[0], flexShrink: 0 }} />}
          <div className="rd-ear rd-end">
            <Key
              hidden={!open || !buttons || steady}
              gone={steady}
              label={t(answer ? "reader.back" : "reader.answer")}
              onPress={() => onDo?.(answer ? "back" : "answer")}
            >
              <Glyph name={answer ? "back" : "voice"} />
            </Key>
            <Key
              hidden={!open || !buttons || !reading}
              gone={!reading}
              label={t(SHOW[NEXT[view]])}
              onPress={() => onDo?.("view")}
            >
              <ViewGlyph to={NEXT[view]} />
            </Key>
            <span className="rd-rule" data-hidden={!open || !buttons} />
            <Key
              className="rd-close"
              hidden={!open || !buttons}
              label={t("reader.close")}
              onPress={() => onDo?.("close")}
            >
              <Glyph name="close" />
            </Key>
            <Key
              className="rd-untuck"
              hidden={mode !== "tucked"}
              label={t(SHOW[view])}
              onPress={() => onDo?.("hide")}
            >
              <Glyph name="down" />
            </Key>
          </div>
        </header>
        <div className="rd-body" aria-hidden={!open}>
          {open && tip && (
            <div className="rd-cue" dir="auto">
              {tip}
            </div>
          )}
          <div className="rd-page">
            <div className="rd-words">
              <Swap
                key={version}
                id={id}
                onAlone={setAlone}
                onSwap={(was, now) =>
                  script && reading ? carry(was, now, script, at) : land()
                }
              >
                {content}
              </Swap>
              <div ref={flight} className="rd-flight" aria-hidden="true" />
            </div>
            {counting && open && (
              <span key={state.count} className="rd-count" role="timer">
                {number.format(state.count)}
              </span>
            )}
          </div>
        </div>
        <span className="rd-time" data-hidden={!timed || !open}>
          {t("reader.look.left", { time: clock(left) })}
        </span>
        <span
          className="rd-progress"
          data-hidden={!look.show_progress || !script || !reading || !open}
          style={{
            transform: `scaleX(${count ? state.place / count : 0})`,
          }}
        />
      </div>
    </section>
  );
};

const Key: React.FC<{
  label: string;
  onPress: () => void;
  className?: string;
  /** Not now: out of sight and out of reach. */
  hidden?: boolean;
  /** Its place too: the ones beside it close up. */
  gone?: boolean;
  children: React.ReactNode;
}> = ({ label, onPress, className = "", hidden, gone, children }) => (
  <button
    type="button"
    className={`rd-key ${className}`}
    aria-label={label}
    title={label}
    data-hidden={!!hidden}
    data-gone={!!gone}
    onPointerDown={(e) => e.stopPropagation()}
    onClick={onPress}
  >
    {children}
  </button>
);

const Glyph: React.FC<{ name: ActionGlyphName }> = ({ name }) => (
  <span key={name} className="rd-glyph" data-name={name}>
    <ActionGlyph name={name} />
  </span>
);

/**
 * What pressing it shows: three lines, which close into a frame around one,
 * which draws in to a single word with its neighbours.
 */
const ViewGlyph: React.FC<{ to: "words" | "sentence" | "word" }> = ({ to }) => (
  <span className="rd-glyph" data-to={to}>
    <svg viewBox="0 0 16 16" aria-hidden="true">
      <path className="rd-rails" d="M3.4 3.8 H12.6 M3.4 12.2 H12.6" />
      <path className="rd-mid" d="M3.4 8 H12.6" />
      <path
        className="rd-sides"
        d="M3.4 3.8 A1.4 1.4 0 0 0 2 5.2 V10.8 A1.4 1.4 0 0 0 3.4 12.2 M12.6 3.8 A1.4 1.4 0 0 1 14 5.2 V10.8 A1.4 1.4 0 0 1 12.6 12.2"
      />
      <path className="rd-beside" d="M1.6 8 H2.4 M13.6 8 H14.4" />
    </svg>
  </span>
);

/** Something as tall as its words: the card takes its height. */
const Block: React.FC<{
  width: number;
  onHeight: (height: number) => void;
  children: React.ReactNode;
}> = ({ width, onHeight, children }) => {
  const el = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const node = el.current;
    if (!node) return;
    const tell = () => onHeight(node.offsetHeight);
    tell();
    // Larger words, or the typeface arriving.
    const watch = new ResizeObserver(tell);
    watch.observe(node);
    return () => watch.disconnect();
  }, [onHeight]);
  return (
    <div ref={el} className="rd-answer" style={{ width }}>
      {children}
    </div>
  );
};
