import React, { useEffect, useRef } from "react";
import { motionMs } from "@/lib/utils/motion";
import "./kalimaBar.css";

/**
 * Kalima's bar. A capsule opens while you talk: its ten bars wake from the
 * centre out once the microphone is really open, and carry the voice outward,
 * so the newest sound sits in the middle. Letting go smoothly settles the
 * bars down into dots, which turn into Kalima's diamonds while the words are
 * worked on:
 *   - written out: one crest runs along the row in reading order;
 *   - tidied up: the diamonds start scattered and a sweep sets them in line.
 * Both go on for as long as the work does, and stop the moment it ends.
 * A rewrite that lands opens to the app's colour from the middle and draws its
 * check; then it folds away at once.
 */
export type KalimaBarPhase = "hidden" | "talk" | "work" | "done" | "peek";
/** "ai": the words are being rewritten (the done fill and check). */
export type KalimaBarTone = "plain" | "ai";

/** The words are in: the bar holds its check this long before it folds. */
export const BAR_DONE_MS = 700;

const BARS = 10;
const BASE_BAR_H = 4;
/** How far a bar can rise above its dot while you talk: nearly the capsule. */
const TALK_RANGE = 32;
const HANDLE = { w: 54, h: 8 };
const TALK = { w: 140, h: 44 };
const WORK = { w: 112, h: 32 };
/** Bar heights for a demo's still picture (centre-weighted). */
const STILL = [8, 12, 18, 25, 31, 28, 22, 16, 11, 8];
/**
 * The engine's timings that have a motion token (kalima-tokens.css), read
 * each time the phase changes so CSS stays the one source. The fallbacks are
 * the token values.
 */
const T = {
  /** Folding away, after a take or with nothing to paste: as quick as the
   * labels round it leave, and quicker than opening (--dur-out). */
  fold: 150,
  /** Settling from talk to the work size (--dur-pop). */
  work: 220,
  /** A reduced-motion fade (--dur-micro). */
  fade: 120,
};
const readTimings = () => {
  T.fold = motionMs("--dur-out", 150);
  T.work = motionMs("--dur-pop", 220);
  T.fade = motionMs("--dur-micro", 120);
};
/** While talking, the bars keep a floor this long after a sound, so a
 * pause between syllables never reads as "stopped" (Wispr floors at ~40%). */
const SPEAKING_HOLD_MS = 450;
/** One crest across the diamonds, and one sweep that sets them in line. */
const CREST_MS = 1050;
const SWEEP_MS = 1500;
/** One slow breath of the resting row, for reduced motion: opacity only. */
const BREATH_MS = 2400;
/**
 * While the work goes on nothing but a few small marks move, so the row is
 * painted at most this often: smooth for them, and half the work of a display
 * that runs at 60, a quarter at 120.
 */
const WORK_FRAME_MS = 1000 / 30;
/** The same for the breath, which is slower still. */
const BREATH_FRAME_MS = 1000 / 12;
/** Where the diamonds sit before the sweep reaches them, in px off the line. */
const SCATTER = [-5, 4, -2.5, 6, -4.5, 3, -6, 4.5, -3, 5];

const clamp = (x: number) => Math.max(0, Math.min(1, x));
const outCubic = (p: number) => 1 - Math.pow(1 - clamp(p), 3);
const smoothstep = (p: number) => {
  const c = clamp(p);
  return c * c * (3 - 2 * c);
};
const inOutCubic = (p: number) => {
  const c = clamp(p);
  return c < 0.5 ? 4 * c * c * c : 1 - Math.pow(-2 * c + 2, 3) / 2;
};
/**
 * The `pill` spring (05 §8.6a, --spring-pill): response 0.22 s, damping 0.78.
 * 90% there by ~100 ms, a 2% overshoot, settled by ~280 ms.
 */
const PILL_W = (2 * Math.PI) / 0.22;
const PILL_Z = 0.78;
const PILL_ZR = Math.sqrt(1 - PILL_Z * PILL_Z);
const pillSpring = (ms: number) => {
  const t = Math.max(0, ms) / 1000;
  if (t >= 0.6) return 1;
  return (
    1 -
    Math.exp(-PILL_Z * PILL_W * t) *
      (Math.cos(PILL_W * PILL_ZR * t) +
        (PILL_Z / PILL_ZR) * Math.sin(PILL_W * PILL_ZR * t))
  );
};

/** The same move without the overshoot, for calm movement. */
const calmly = (ms: number) => 1 - Math.pow(1 - clamp(ms / 320), 3);

/** A voice-like level: syllables inside phrases, pauses between (the board's `voice()`). */
export const voiceLevel = (t: number, gain = 1) => {
  const phrase = t % 3400;
  if (phrase > 2600) return 0.08 * gain;
  const syl = Math.pow(Math.max(0, Math.sin(t / 95) * 0.5 + 0.5), 1.4);
  return Math.min(
    1,
    gain * (0.25 + 0.75 * syl) * (0.75 + 0.25 * Math.sin(t / 700)),
  );
};

type Dim = { w: number; h: number };

type Frame = {
  vis: number;
  w: number;
  h: number;
  scale: number;
  rest: boolean;
  shadow: number;
  /** The coloured fill of a finished rewrite, 0–1. */
  fill: number;
  /** How much of the check is drawn, 0–1, and how visible it is. */
  check: number;
  checkO: number;
  goals: number[];
  barO: number[];
  /** How far each mark sits off the line (up is negative). */
  lifts: number[];
  /** Dots (0) to diamonds (1). */
  turn: number;
  /** The fill's own opacity as the capsule folds with it. */
  fillO?: number;
};

type Inner =
  | "rest"
  | "talk"
  | "work"
  | "done"
  | "fold"
  | "dismiss"
  | "peek"
  | "unpeek";

/** How far bar `i` sits from the centre, 0 (middle) to 1 (an end). */
const fromMid = (i: number, count: number) => {
  const mid = (count - 1) / 2;
  return Math.abs(i - mid) / mid;
};

const frame = (
  phase: Inner,
  tp: number,
  level: (ms: number) => number,
  tone: KalimaBarTone,
  start: Dim,
  stay: boolean,
  /** How much they are speaking right now, held through short pauses. */
  speaking = 0,
  /** Reduced motion: no morphs or crest; shapes cut, opacity fades, and the
   * bars still follow the voice (live data, not decoration). */
  reduced = false,
  /** When the microphone opened, on this phase's clock. */
  readyAt = 0,
  /** Calm movement: nothing overshoots or pops. */
  calm = false,
  count = BARS,
): Frame => {
  let k = 0;
  let w = HANDLE.w;
  let h = HANDLE.h;
  let scale = 1;
  let fill = 0;
  let check = 0;
  let checkO = 0;
  if (phase === "talk" || phase === "peek") {
    // From wherever the capsule is: a take can start while the last one is
    // still being written, or folding away.
    k = reduced ? 1 : calm ? calmly(tp) : pillSpring(tp);
    w = start.w + (TALK.w - start.w) * k;
    h = start.h + (TALK.h - start.h) * k;
  } else if (phase === "unpeek") {
    k = reduced ? 0 : 1 - smoothstep(tp / T.fold);
    w = HANDLE.w + (start.w - HANDLE.w) * k;
    h = HANDLE.h + (start.h - HANDLE.h) * k;
  } else if (phase === "work") {
    // Smoothly settle from wherever the capsule was (a short take may not be full).
    const e = reduced ? 1 : inOutCubic(tp / Math.max(T.work, 260));
    k = 1;
    w = start.w + (WORK.w - start.w) * e;
    h = start.h + (WORK.h - start.h) * e;
  } else if (phase === "done") {
    const e = reduced ? 1 : inOutCubic(tp / Math.max(T.work, 260));
    k = 1;
    w = start.w + (WORK.w - start.w) * e;
    h = start.h + (WORK.h - start.h) * e;
    // One soft pop as it lands, then still. Reduced: the fill and the check
    // fade in, nothing draws or pops.
    scale =
      reduced || calm ? 1 : 1 + 0.07 * Math.sin(Math.PI * clamp(tp / 280));
    const fadeIn = clamp(tp / T.fade);
    fill = tone === "ai" ? (reduced ? fadeIn : outCubic(tp / 220)) : 0;
    const progress = reduced ? 1 : clamp((tp - 30) / 280);
    check = progress * progress * (3 - 2 * progress);
    checkO = reduced ? fadeIn : clamp((tp - 40) / 80);
  } else if (phase === "fold" || phase === "dismiss") {
    const e = reduced ? 1 : smoothstep(tp / T.fold);
    w = start.w + (HANDLE.w - start.w) * e;
    h = start.h + (HANDLE.h - start.h) * e;
    k = 1 - e;
    // A finished rewrite keeps its fill and check via `previous` in tick().
    fill = 0;
    check = 0;
    checkO = 0;
  }

  const goals: number[] = [];
  const barO: number[] = [];
  const lifts: number[] = [];
  const tidying = phase === "work" && tone === "ai";
  // As fast along a shorter row, not as long.
  const cycle = ((tidying ? SWEEP_MS : CREST_MS) * (count + 4)) / (BARS + 4);
  const inCycle = Math.max(0, tp - 220) % cycle;
  // The crest's place along the dots, in bar widths (starts off one end).
  const crest = (inCycle / cycle) * (count + 4) - 2;
  const crestOn = reduced ? 0 : 1;
  // Nothing moves under reduced motion, but a row that stood still would read
  // as stuck, so it breathes.
  const breath = reduced
    ? 0.35 * (0.5 - 0.5 * Math.cos((2 * Math.PI * tp) / BREATH_MS))
    : 0;
  for (let i = 0; i < count; i++) {
    const d = fromMid(i, count);
    let goal = BASE_BAR_H;
    let o = 0;
    let lift = 0;
    if (phase === "talk") {
      // Centre first, the ends ~130 ms later.
      // Reduced: every bar is awake at once (no centre-out wave).
      const wake = reduced
        ? readyAt === Infinity
          ? -1
          : Infinity
        : tp - Math.max(110, readyAt) - d * 130;
      o = wake > 0 ? Math.min(1, 0.5 + wake / 120) : 0.4 * Math.min(1, k);
      if (wake > 0) {
        // The voice travels outward: an end shows what the middle showed
        // a moment ago, and the ends move less.
        // Lifted so quiet speech still moves the row, and loud speech fills
        // the capsule.
        const lv = Math.pow(level(tp - d * 140), 0.75);
        // Each bar breathes on its own beat, so the row never moves as one
        // flat block.
        const shimmer =
          0.78 +
          0.14 * Math.sin(tp / 120 + i * 1.9) +
          0.08 * Math.sin(tp / 53 + i * 3.7);
        const spread = 1 - 0.3 * d;
        goal = BASE_BAR_H + lv * spread * TALK_RANGE * shimmer;
        // Mid-sentence floor: the row dips between words but stays up.
        goal = Math.max(goal, BASE_BAR_H + speaking * spread * 9 * shimmer);
      }
    } else if (phase === "work") {
      const settled = reduced ? 1 : smoothstep((tp - 190) / 220);
      const bump = crestOn * Math.exp(-Math.pow(i - crest, 2) / 1.5) * settled;
      if (tidying) {
        // Ahead of the sweep the marks lie about; behind it they are in line.
        const ahead = clamp((i - crest + 0.6) / 1.4) * clamp(inCycle / 260);
        lift = SCATTER[i] * ahead * crestOn * settled;
        o = 0.95 - 0.5 * ahead * crestOn * settled;
      } else {
        lift = -4 * bump;
        o = 0.5 + 0.5 * Math.max(bump, 1 - settled);
      }
      o = Math.max(0, o - breath);
    } else if (phase === "done") o = Math.max(0, 1 - tp / 90);
    else if (phase === "dismiss") o = Math.max(0, 1 - tp / 60);
    // Hover on the resting handle: it opens and its dots wake from the centre.
    else if (phase === "peek")
      o = reduced ? clamp(tp / T.fade) : clamp((tp - 60 - d * 130) / 120);
    else if (phase === "unpeek") o = Math.max(0, 1 - tp / 90);
    goals.push(goal);
    barO.push(o);
    lifts.push(lift);
  }
  // Going away: the capsule shrinks and fades as one move.
  const gone = () => {
    const p = reduced ? clamp(tp / T.fade) : clamp((tp - 30) / (T.fold - 30));
    return stay ? 1 : 1 - p * p * (3 - 2 * p);
  };
  return {
    vis:
      phase === "talk"
        ? clamp(tp / (reduced ? T.fade : 90))
        : phase === "dismiss" || phase === "fold"
          ? gone()
          : phase === "rest" && !stay
            ? 0
            : 1,
    w,
    h,
    scale,
    rest:
      phase === "rest" ||
      ((phase === "fold" || phase === "dismiss" || phase === "unpeek") &&
        k < 0.05),
    shadow: 0.24 * Math.min(1, k),
    fill,
    check,
    checkO,
    goals,
    barO,
    lifts,
    turn: phase === "work" ? (reduced ? 1 : smoothstep((tp - 120) / 140)) : 0,
  };
};

export const KalimaBar: React.FC<{
  phase: KalimaBarPhase;
  /** "ai" while the words are rewritten: a rewrite that lands fills with colour. */
  tone?: KalimaBarTone;
  /** A demo under reduced motion: hold one still picture per phase. */
  still?: boolean;
  /** Stop where it is: the last frame stays and nothing runs. */
  held?: boolean;
  /** Reduced motion with a live voice: shapes cut and opacity fades, but the
   * bars keep following the level (11 §5.5). */
  reduced?: boolean;
  /** Calm movement (Settings › Bar): the same moves, softer and without
   * overshoot. */
  calm?: boolean;
  /** The voice level for a time in ms; defaults to a speaking voice. */
  level?: (ms: number) => number;
  className?: string;
  /** "Keep the bar on screen": after a take the handle stays instead of fading. */
  stay?: boolean;
  /** The microphone is open. Until then the row waits, dim. */
  ready?: boolean;
  /** Nothing has been heard for a while: the row dims. */
  quiet?: boolean;
  /** How many bars: fewer where there is little room (the notch). */
  count?: number;
  /** One for each bar, over the colour the bar has. */
  colours?: string[];
}> = ({
  phase,
  tone = "plain",
  still = false,
  held = false,
  reduced = false,
  calm = false,
  level = voiceLevel,
  className = "",
  stay = false,
  ready = true,
  quiet = false,
  count = BARS,
  colours,
}) => {
  const root = useRef<HTMLDivElement>(null);
  const bars = useRef<(HTMLSpanElement | null)[]>([]);
  const fillEl = useRef<HTMLSpanElement>(null);
  const checkEl = useRef<SVGSVGElement>(null);
  const checkPath = useRef<SVGPathElement>(null);
  const heights = useRef<number[]>(Array(BARS).fill(BASE_BAR_H));
  /** Each bar's speed, for the spring that moves it. */
  const speeds = useRef<number[]>(Array(BARS).fill(0));
  const lastDim = useRef<Dim>({ ...HANDLE });
  const lastPaint = useRef<Frame | null>(null);
  const prev = useRef<KalimaBarPhase>("hidden");
  const levelRef = useRef(level);
  levelRef.current = level;
  const toneRef = useRef(tone);
  toneRef.current = tone;
  const readyRef = useRef(ready);
  readyRef.current = ready;
  const quietRef = useRef(quiet);
  quietRef.current = quiet;
  const heldRef = useRef(held);
  heldRef.current = held;
  /** What the marks are at now, eased towards each frame's goal. */
  const lifts = useRef<number[]>(Array(BARS).fill(0));
  const turn = useRef(0);
  const dim = useRef(0);

  useEffect(() => {
    const el = root.current;
    if (!el) return;
    const paint = (f: Frame, hs: number[]) => {
      lastPaint.current = f;
      lastDim.current = { w: f.w, h: f.h };
      el.style.opacity = f.vis.toFixed(3);
      el.style.transform = `scale(${((0.92 + 0.08 * f.vis) * f.scale).toFixed(3)})`;
      el.style.width = `${f.w.toFixed(1)}px`;
      el.style.height = `${f.h.toFixed(1)}px`;
      el.style.setProperty("--bar-shadow", f.shadow.toFixed(3));
      // How loud the row is right now, 0–1: the capsule's light follows it.
      let voice = 0;
      for (let i = 0; i < f.barO.length; i++)
        voice += ((hs[i] - BASE_BAR_H) / TALK_RANGE) * f.barO[i];
      el.style.setProperty(
        "--bar-voice",
        Math.max(0, Math.min(1, (voice / f.barO.length) * 1.6)).toFixed(3),
      );
      el.toggleAttribute("data-rest", f.rest);
      bars.current.forEach((b, i) => {
        if (!b) return;
        // Rotate into a diamond only as each bar settles down to a dot, so tall
        // speech bars never tilt mid-collapse.
        const dotness = clamp(1 - (hs[i] - BASE_BAR_H) / 6);
        const barTurn = f.turn * dotness;
        b.style.height = `${hs[i].toFixed(2)}px`;
        b.style.opacity = f.barO[i].toFixed(3);
        b.style.transform = `translateY(${f.lifts[i].toFixed(2)}px) rotate(${(barTurn * 45).toFixed(1)}deg)`;
        b.style.setProperty("--bar-turn", barTurn.toFixed(2));
        b.style.borderRadius = `${(2 - barTurn).toFixed(2)}px`;
      });
      if (fillEl.current) {
        // Opens from the middle: a fade over black would pass through grey.
        fillEl.current.style.opacity =
          f.fill > 0 ? (f.fillO ?? 1).toFixed(3) : "0";
        fillEl.current.style.clipPath = `circle(${(reduced ? 100 : f.fill * 76).toFixed(1)}%)`;
      }
      if (checkEl.current) checkEl.current.style.opacity = f.checkO.toFixed(3);
      if (checkPath.current)
        checkPath.current.style.strokeDashoffset = (1 - f.check).toFixed(3);
    };

    const from = prev.current;
    prev.current = phase;
    readTimings();

    if (still) {
      const posed = (inner: Inner, tp: number, start: Dim) =>
        frame(
          inner,
          tp,
          () => 0,
          toneRef.current,
          start,
          stay,
          0,
          false,
          0,
          false,
          count,
        );
      if (phase === "talk") {
        const f = posed("talk", 1200, TALK);
        const cut = (BARS - count) / 2;
        paint(
          { ...f, barO: f.barO.map(() => 1) },
          STILL.slice(cut, cut + count),
        );
      } else if (phase === "work") {
        const f = posed("work", 400, WORK);
        paint(
          { ...f, barO: f.barO.map(() => 0.9) },
          Array(BARS).fill(BASE_BAR_H),
        );
      } else if (phase === "done") {
        paint(posed("done", 400, WORK), Array(BARS).fill(BASE_BAR_H));
      } else {
        paint(posed("rest", 0, HANDLE), Array(BARS).fill(BASE_BAR_H));
      }
      return;
    }

    // Hidden after a take: fold from the capsule into the handle, rest, fade.
    // Hidden straight from talk (nothing heard, or cancelled): fold from the
    // live size and fade with it.
    const start = { ...lastDim.current };
    const previous = lastPaint.current;
    let inner: Inner =
      phase === "hidden"
        ? from === "hidden"
          ? "rest"
          : from === "peek"
            ? "unpeek"
            : from === "talk"
              ? "dismiss"
              : "fold"
        : phase;
    if (inner === "rest") {
      if (stay)
        paint(
          frame("rest", 0, () => 0, toneRef.current, HANDLE, stay),
          Array(BARS).fill(BASE_BAR_H),
        );
      return;
    }
    // Let go: bleed off any upward kick immediately so the bars glide smoothly
    // down into dots instead of snapping in one frame or bouncing upward.
    if (inner === "work" && from === "talk") {
      for (let i = 0; i < BARS; i++) {
        speeds.current[i] = Math.min(0, speeds.current[i]);
      }
    }
    /** The phase `previous` hands over to; "rest" after a fold has its own. */
    const previousPhase = inner;
    let t0 = performance.now();
    let last = t0;
    /** When the working row may be painted next. */
    let due = 0;
    let readyAt = readyRef.current ? 0 : Infinity;
    let raf = 0;
    let speaking = 0;
    // The last half second of the voice: the ends of the row show what the
    // middle showed a moment ago, for a live mic as for the demo voice.
    const heard: { t: number; v: number }[] = [];
    const heardAt = (ms: number) => {
      for (let j = heard.length - 1; j >= 0; j--)
        if (heard[j].t <= ms) return heard[j].v;
      return heard.length ? heard[0].v : 0;
    };
    const tick = (now: number) => {
      // The row has settled and only the crest runs: skip the frames between.
      // A frame's slack, so a 60 Hz display lands on every second one.
      const settledWork =
        inner === "work" && now - t0 > (reduced ? T.fade : 700);
      if (settledWork && now < due - 4) {
        raf = requestAnimationFrame(tick);
        return;
      }
      due = now + (reduced ? BREATH_FRAME_MS : WORK_FRAME_MS);
      const dt = Math.min(64, Math.max(0, now - last));
      last = now;
      let tp = now - t0;
      if (
        (inner === "fold" && tp >= (reduced ? T.fade : T.fold)) ||
        (inner === "dismiss" && tp >= (reduced ? T.fade : T.fold)) ||
        (inner === "unpeek" && tp >= (reduced ? T.fade : T.fold))
      ) {
        if ((inner === "dismiss" || inner === "fold") && !stay) {
          paint(
            {
              ...frame("rest", 0, () => 0, "plain", HANDLE, stay),
              vis: 0,
            },
            Array(BARS).fill(BASE_BAR_H),
          );
          return;
        }
        inner = "rest";
        t0 = now;
        tp = 0;
      }
      if (inner === "talk") {
        if (readyRef.current && readyAt === Infinity) readyAt = tp;
        const lv = levelRef.current(tp);
        heard.push({ t: tp, v: lv });
        while (heard.length > 2 && heard[0].t < tp - 500) heard.shift();
        // Held peak of the voice: up at once, down over SPEAKING_HOLD_MS.
        speaking = Math.max(lv, speaking * Math.exp(-dt / SPEAKING_HOLD_MS));
      }
      const f: Frame = frame(
        inner,
        tp,
        heardAt,
        toneRef.current,
        start,
        stay,
        speaking,
        reduced,
        readyAt,
        calm,
        count,
      );
      // Eased, so a change of work (written out, then tidied) never jumps.
      const near = reduced ? 1 : 1 - Math.exp(-dt / 55);
      turn.current += (f.turn - turn.current) * near;
      f.turn = turn.current;
      f.lifts = f.lifts.map((goal, i) => {
        lifts.current[i] += (goal - lifts.current[i]) * near;
        return lifts.current[i];
      });
      dim.current +=
        ((inner === "talk" && quietRef.current ? 1 : 0) - dim.current) *
        (1 - Math.exp(-dt / 120));
      f.barO = f.barO.map((o) => o * (1 - 0.6 * dim.current));
      // Every state starts from what is on the screen, so one that cuts into
      // another never blinks or jumps.
      if (previous && previousPhase === inner) {
        const seen = previous.vis;
        const goingAway =
          inner === "fold" || inner === "dismiss" || inner === "unpeek";
        const into = clamp(tp / (reduced ? T.fade : 90));
        f.vis = goingAway ? f.vis * seen : seen + (1 - seen) * into;
        f.shadow = previous.shadow + (f.shadow - previous.shadow) * into;
        f.barO = f.barO.map(
          (o, i) => previous.barO[i] + (o - previous.barO[i]) * into,
        );
        if (inner === "talk" || inner === "work") {
          // A new take over a finished one: its fill and check fade off.
          f.scale = previous.scale + (f.scale - previous.scale) * into;
          f.fill = previous.fill;
          f.fillO = (previous.fillO ?? 1) * (1 - into);
          f.check = previous.check;
          f.checkO = previous.checkO * (1 - into);
        }
      }
      // Fold only what was actually painted. A plain paste has no check.
      if (inner === "fold" && previous) {
        const fade = 1 - clamp(tp / (reduced ? T.fade : T.fold));
        f.check = previous.check;
        // The check is gone before the capsule is small.
        f.checkO = previous.checkO * clamp(1 - tp / 70);
        f.fill = previous.fill;
        f.fillO = stay ? fade : 1;
        f.scale = 1 + (previous.scale - 1) * fade;
      }
      const hs = heights.current;
      for (let i = 0; i < count; i++) {
        const goal = f.goals[i];
        const vs = speeds.current;
        if (inner === "rest") {
          hs[i] = BASE_BAR_H;
          vs[i] = 0;
          continue;
        }
        // A spring, not an ease: a syllable kicks the bar up a hair past
        // its height and it settles back, like something with weight.
        // Stiff and lightly damped going up (speech attacks), softer and
        // fully damped coming down (it decays, no bounce at rest).
        const rising = goal > hs[i];
        const settling = inner === "work" && !rising;
        // Calm: critically damped both ways, so no bar ever passes its height.
        const stiffness = settling ? 460 : calm ? 200 : rising ? 900 : 260;
        const damping = settling ? 43 : calm ? 29 : rising ? 38 : 34;
        // Small steps keep it stable when a frame comes late.
        let left = Math.min(dt, 64) / 1000;
        while (left > 0) {
          const step = Math.min(left, 1 / 240);
          vs[i] += ((goal - hs[i]) * stiffness - vs[i] * damping) * step;
          hs[i] += vs[i] * step;
          left -= step;
        }
        hs[i] = Math.max(BASE_BAR_H, hs[i]);
        if (hs[i] === BASE_BAR_H && vs[i] < 0) vs[i] = 0;
      }
      paint(f, hs);
      // A take ends when it fades; done holds its last frame until the phase
      // changes; talk and work run until it does.
      if (inner === "rest" || heldRef.current) return;
      // Work has no end of its own: it runs until the phase says the words are
      // in, cancelled or failed. A clock here made slow work look stuck.
      if (inner === "done" && tp > 420) return;
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [phase, still, reduced, calm, stay, count]);

  return (
    <div
      ref={root}
      className={`kalima-bar ${className}`}
      data-tone={tone}
      data-phase={phase}
      style={{ opacity: 0, width: HANDLE.w, height: HANDLE.h }}
      aria-hidden="true"
    >
      <span ref={fillEl} className="kalima-bar-fill" />
      {Array.from({ length: count }, (_, i) => (
        <span
          key={i}
          ref={(b) => {
            bars.current[i] = b;
          }}
          className="kalima-bar-tick"
          style={colours && { backgroundColor: colours[i] }}
        />
      ))}
      <svg
        ref={checkEl}
        className="kalima-bar-check"
        width="16"
        height="16"
        viewBox="0 0 16 16"
      >
        <path
          ref={checkPath}
          d="M3.5 8.4 L6.6 11.3 L12.6 4.9"
          pathLength={1}
          fill="none"
          stroke="currentColor"
          strokeWidth="2.1"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      </svg>
    </div>
  );
};
