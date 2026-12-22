import React, { useEffect, useRef } from "react";
import { motionMs, useReducedMotion } from "@/lib/utils/motion";
import { onBeat, recentBeats, type Beat } from "./sessionStore";

const BAR = 3;
const STEP = 6;
/** How often the backend sends a level. */
const BEAT_MS = 200;

/** How tall a voice draws, 0 to 1, on a curve that suits speech. */
const height = (rms: number) => Math.min(1, Math.sqrt(rms) * 2.7);

/**
 * The room's voices as they come: a bar every fifth of a second, newest at
 * the end. In a meeting the bars above the line are you and those below are
 * the others, so who is talking shows at a glance. Diamonds are the moments
 * you marked. Without a session it is Kalima's row of dots, waiting.
 */
export const VoiceRibbon: React.FC<{
  /** Two sides (you above, the others below), or one voice, centred. */
  split: boolean;
  state: "idle" | "live" | "paused";
}> = ({ split, state }) => {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const reduced = useReducedMotion();

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const draw = () => {
      const width = canvas.clientWidth;
      const tall = canvas.clientHeight;
      if (!width || !tall) return;
      const ratio = window.devicePixelRatio || 1;
      if (canvas.width !== Math.round(width * ratio)) {
        canvas.width = Math.round(width * ratio);
        canvas.height = Math.round(tall * ratio);
      }
      const ctx = canvas.getContext("2d");
      if (!ctx) return;
      const style = getComputedStyle(canvas);
      const me = style.getPropertyValue("--ribbon-me").trim();
      const others = style.getPropertyValue("--ribbon-others").trim();
      const rest = style.getPropertyValue("--ribbon-rest").trim();
      const mark = style.getPropertyValue("--ink").trim();
      const rtl = style.direction === "rtl";
      ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
      ctx.clearRect(0, 0, width, tall);

      const beats: readonly Beat[] = state === "idle" ? [] : recentBeats();
      const slots = Math.ceil(width / STEP);
      const middle = tall / 2;
      const room = middle - 6;
      const bar = (x: number, y: number, h: number, colour: string) => {
        ctx.fillStyle = colour;
        ctx.beginPath();
        ctx.roundRect(x, y, BAR, h, BAR / 2);
        ctx.fill();
      };
      for (let i = 0; i < slots; i++) {
        const beat = beats[beats.length - 1 - i];
        const from = width - (i + 1) * STEP;
        const x = rtl ? width - from - BAR : from;
        if (beat === undefined) {
          bar(x, middle - BAR / 2, BAR, rest);
        } else if (beat === "mark") {
          ctx.fillStyle = mark;
          ctx.beginPath();
          const cx = x + BAR / 2;
          ctx.moveTo(cx, middle - 6);
          ctx.lineTo(cx + 6, middle);
          ctx.lineTo(cx, middle + 6);
          ctx.lineTo(cx - 6, middle);
          ctx.fill();
        } else if (split) {
          const up = Math.max(BAR / 2, height(beat.me) * room);
          const down = Math.max(BAR / 2, height(beat.others) * room);
          bar(x, middle - 1 - up, up, up > BAR ? me : rest);
          bar(x, middle + 1, down, down > BAR ? others : rest);
        } else {
          const h = Math.max(BAR, height(beat.me) * room * 2);
          bar(x, middle - h / 2, h, h > BAR + 1 ? me : rest);
        }
      }
    };

    draw();
    const size = new ResizeObserver(draw);
    size.observe(canvas);
    // The theme can change under it.
    const theme = new MutationObserver(draw);
    theme.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ["data-theme", "style"],
    });
    const off = onBeat(() => {
      draw();
      // Each beat slides in over the time until the next one.
      if (!reduced && motionMs("--dur-layout", BEAT_MS) > 0) {
        const flip = getComputedStyle(canvas).direction === "rtl" ? -1 : 1;
        canvas.animate(
          [
            { transform: `translateX(${STEP * flip}px)` },
            { transform: "translateX(0)" },
          ],
          { duration: BEAT_MS, easing: "linear" },
        );
      }
    });
    return () => {
      off();
      size.disconnect();
      theme.disconnect();
    };
  }, [split, state, reduced]);

  return (
    <div
      className="k-ribbon"
      data-state={state}
      data-split={split || undefined}
      aria-hidden="true"
    >
      <canvas ref={canvasRef} />
    </div>
  );
};
