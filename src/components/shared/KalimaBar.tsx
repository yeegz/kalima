import React, { useEffect, useRef } from "react";
import "./kalimaBar.css";

/**
 * Kalima's bar: a 54x8 handle that grows to a 128x36 capsule while you talk,
 * its ten bars waking from the start outward; then an 88x14 working band with
 * a light sweep; on paste it folds back into the handle, rests, and fades.
 */
export type KalimaBarPhase = "hidden" | "talk" | "work" | "peek";

const BARS = 10;
const BASE_BAR_H = 4;
/** Bar heights for the reduced-motion still of a take. */
const STILL = [7, 11, 16, 20, 15, 19, 12, 16, 9, 6];
/** After the paste, the handle rests this long, then fades. */
const REST_MS = 1800;
const FADE_MS = 260;
const PASTE_MS = 130;
const DISMISS_MS = 220;

const clamp = (x: number) => Math.max(0, Math.min(1, x));
/** easeOutBack, the board's `back()`. */
const back = (p: number) => {
  const c1 = 1.3;
  const c3 = c1 + 1;
  return 1 + c3 * Math.pow(p - 1, 3) + c1 * Math.pow(p - 1, 2);
};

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

type Frame = {
  vis: number;
  w: number;
  h: number;
  rest: boolean;
  shadow: number;
  sweepX: number;
  sweepO: number;
  goals: number[];
  barO: number[];
};

type Inner = "rest" | "talk" | "work" | "paste" | "dismiss" | "peek" | "unpeek";

const frame = (
  phase: Inner,
  tp: number,
  idle: number,
  level: (ms: number) => number,
  fromDim: { w: number; h: number } = { w: 128, h: 36 },
  stay = false,
): Frame => {
  let k = 0;
  if (phase === "talk" || phase === "peek") k = back(clamp(tp / 200));
  else if (phase === "work") k = 1;
  else if (phase === "unpeek") k = 1 - (1 - Math.pow(1 - clamp(tp / 200), 3));
  let w = 54 + 74 * k;
  let h = 8 + 28 * k;
  let sweepX = -48;
  let sweepO = 0;
  if (phase === "work") {
    const e = 1 - Math.pow(1 - clamp(tp / 200), 3);
    w = 128 - 40 * e;
    h = 36 - 22 * e;
    sweepX = -48 + (w + 48) * Math.max(0, ((tp - 140) % 620) / 620);
    sweepO = tp > 140 ? 1 : 0;
  } else if (phase === "paste") {
    const e = Math.pow(clamp(tp / PASTE_MS), 2);
    w = 88 - 34 * e;
    h = 14 - 6 * e;
    k = 1 - e;
  } else if (phase === "dismiss") {
    // Smoothly fold from the exact current listening size back to the handle
    // (no snap to the working capsule size when nothing was detected).
    const e = 1 - Math.pow(1 - clamp(tp / DISMISS_MS), 3);
    w = fromDim.w + (54 - fromDim.w) * e;
    h = fromDim.h + (8 - fromDim.h) * e;
    k = 1 - e;
  }
  const goals: number[] = [];
  const barO: number[] = [];
  for (let i = 0; i < BARS; i++) {
    let goal = BASE_BAR_H;
    let o = 0;
    if (phase === "talk") {
      const wake = tp - 120 - i * 30;
      o = wake > 0 ? Math.min(1, 0.45 + wake / 120) : 0.45 * Math.min(1, k);
      const ripple = 0.5 + 0.5 * Math.cos(2 * Math.PI * (i / BARS - tp / 1100));
      goal =
        wake > 0
          ? BASE_BAR_H + level(tp - i * 30) * (8 + 15 * ripple)
          : BASE_BAR_H;
    } else if (phase === "work") o = Math.max(0, 1 - tp / 90);
    else if (phase === "dismiss") o = Math.max(0, 1 - tp / 110);
    // Hover on the resting handle: it opens and its dots wake left to right.
    else if (phase === "peek") o = clamp((tp - 60 - i * 30) / 120);
    else if (phase === "unpeek") o = Math.max(0, 1 - tp / 90);
    goals.push(goal);
    barO.push(o);
  }
  const vis =
    phase === "talk"
      ? clamp(tp / 90)
      : phase === "dismiss"
        ? stay
          ? 1
          : 1 - clamp((tp - 80) / (DISMISS_MS - 80))
        : phase !== "rest"
          ? 1
          : 1 - clamp((idle - REST_MS) / FADE_MS);
  return {
    vis,
    w,
    h,
    rest:
      phase === "rest" ||
      ((phase === "paste" || phase === "dismiss" || phase === "unpeek") &&
        k < 0.05),
    shadow: 0.24 * Math.min(1, k),
    sweepX,
    sweepO,
    goals,
    barO,
  };
};

export const KalimaBar: React.FC<{
  phase: KalimaBarPhase;
  /** Reduced motion: hold one still picture per phase. */
  still?: boolean;
  /** The voice level for a time in ms; defaults to a speaking voice. */
  level?: (ms: number) => number;
  className?: string;
  /** "Keep the bar on screen": after a take the handle stays instead of fading. */
  stay?: boolean;
}> = ({
  phase,
  still = false,
  level = voiceLevel,
  className = "",
  stay = false,
}) => {
  const root = useRef<HTMLDivElement>(null);
  const bars = useRef<(HTMLSpanElement | null)[]>([]);
  const sweep = useRef<HTMLSpanElement>(null);
  const heights = useRef<number[]>(Array(BARS).fill(BASE_BAR_H));
  const lastDim = useRef<{ w: number; h: number }>({ w: 54, h: 8 });
  const prev = useRef<KalimaBarPhase>("hidden");
  const levelRef = useRef(level);
  levelRef.current = level;

  useEffect(() => {
    const el = root.current;
    if (!el) return;
    const paint = (f: Frame, hs: number[]) => {
      lastDim.current = { w: f.w, h: f.h };
      el.style.opacity = f.vis.toFixed(3);
      el.style.transform = `scale(${(0.92 + 0.08 * f.vis).toFixed(3)})`;
      el.style.width = `${f.w.toFixed(1)}px`;
      el.style.height = `${f.h.toFixed(1)}px`;
      el.style.setProperty("--bar-shadow", f.shadow.toFixed(3));
      el.toggleAttribute("data-rest", f.rest);
      bars.current.forEach((b, i) => {
        if (!b) return;
        b.style.height = `${hs[i].toFixed(2)}px`;
        b.style.opacity = f.barO[i].toFixed(3);
      });
      if (sweep.current) {
        sweep.current.style.opacity = String(f.sweepO);
        sweep.current.style.transform = `translateX(${f.sweepX.toFixed(1)}px)`;
      }
    };

    const from = prev.current;
    prev.current = phase;

    if (still) {
      if (phase === "talk") {
        const f = frame("talk", 1200, 0, () => 0);
        paint(
          { ...f, barO: f.barO.map(() => 1) },
          STILL.map((h) => h),
        );
      } else if (phase === "work") {
        paint(
          { ...frame("work", 400, 0, () => 0), sweepO: 0 },
          Array(BARS).fill(BASE_BAR_H),
        );
      } else {
        paint(
          { ...frame("rest", 0, Infinity, () => 0) },
          Array(BARS).fill(BASE_BAR_H),
        );
      }
      return;
    }

    // Hidden after a take: fold from work into the handle, rest, fade.
    // Hidden directly from talk (nothing detected / cancelled): smoothly fold
    // from the live pill size without snapping to the work capsule dimensions.
    const startDim = { ...lastDim.current };
    let inner: Inner =
      phase === "hidden"
        ? from === "hidden"
          ? "rest"
          : from === "peek"
            ? "unpeek"
            : from === "talk"
              ? "dismiss"
              : "paste"
        : phase;
    if (inner === "rest") {
      if (stay)
        paint(
          frame("rest", 0, 0, () => 0),
          Array(BARS).fill(BASE_BAR_H),
        );
      return;
    }
    let t0 = performance.now();
    let last = t0;
    let restAt = 0;
    let raf = 0;
    const tick = (now: number) => {
      const dt = Math.min(64, Math.max(0, now - last));
      last = now;
      let tp = now - t0;
      if (
        (inner === "paste" && tp >= PASTE_MS) ||
        (inner === "dismiss" && tp >= DISMISS_MS) ||
        (inner === "unpeek" && tp >= 200)
      ) {
        if (inner === "dismiss" && !stay) {
          paint(
            {
              ...frame("rest", 0, Infinity, () => 0),
              vis: 0,
            },
            Array(BARS).fill(BASE_BAR_H),
          );
          return;
        }
        inner = "rest";
        restAt = now;
        t0 = now;
        tp = 0;
      }
      const f = frame(
        inner,
        tp,
        stay ? 0 : now - restAt,
        levelRef.current,
        startDim,
        stay,
      );
      const hs = heights.current;
      for (let i = 0; i < BARS; i++) {
        const goal = f.goals[i];
        const tau = goal > hs[i] ? 70 : 140;
        hs[i] =
          inner === "rest"
            ? BASE_BAR_H
            : hs[i] + (goal - hs[i]) * (1 - Math.exp(-dt / tau));
      }
      paint(f, hs);
      // A take ends when it fades; talk and work run until the phase changes.
      if (inner === "rest" && (f.vis <= 0 || stay)) return;
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [phase, still, stay]);

  return (
    <div
      ref={root}
      className={`kalima-bar ${className}`}
      style={{ opacity: 0, width: 54, height: 8 }}
      aria-hidden="true"
    >
      {Array.from({ length: BARS }, (_, i) => (
        <span
          key={i}
          ref={(b) => {
            bars.current[i] = b;
          }}
          className="kalima-bar-tick"
        />
      ))}
      <span ref={sweep} className="kalima-bar-sweep" />
    </div>
  );
};
