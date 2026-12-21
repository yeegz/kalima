import { useSyncExternalStore } from "react";

const REDUCE_QUERY = "(prefers-reduced-motion: reduce)";

/** The person asked their system for less motion. */
export const prefersReducedMotion = (): boolean =>
  typeof window !== "undefined" && matchMedia(REDUCE_QUERY).matches;

const subscribeReducedMotion = (onChange: () => void) => {
  if (typeof window === "undefined") return () => {};
  const query = matchMedia(REDUCE_QUERY);
  query.addEventListener("change", onChange);
  return () => query.removeEventListener("change", onChange);
};

/**
 * Reduced motion, read live: flipping the system setting while Kalima runs
 * re-renders whoever uses this (11 §5.5), no restart needed.
 */
export const useReducedMotion = (): boolean =>
  useSyncExternalStore(
    subscribeReducedMotion,
    prefersReducedMotion,
    () => false,
  );

/** A token's raw value from src/styles/kalima-tokens.css, or "". */
const tokenValue = (token: string): string =>
  typeof document === "undefined"
    ? ""
    : getComputedStyle(document.documentElement).getPropertyValue(token).trim();

/** Parses a CSS time ("120ms", "0.3s") to ms; NaN when it isn't one. */
export const parseCssTime = (raw: string): number => {
  const v = raw.trim();
  if (v.endsWith("ms")) return parseFloat(v);
  if (v.endsWith("s")) return parseFloat(v) * 1000;
  return NaN;
};

/**
 * A duration token in ms (motion v2, kalima-tokens.css), so JS timers and
 * WAAPI calls share the CSS source. Read at call time: reduced motion swaps
 * some tokens for the 120 ms fade. `fallback` covers a document without the
 * stylesheet (tests, a webview still loading).
 */
export const motionMs = (token: `--${string}`, fallback: number): number => {
  const n = parseCssTime(tokenValue(token));
  return Number.isFinite(n) ? n : fallback;
};

/** A curve token as a timing-function string for WAAPI (`el.animate`). */
export const motionEase = (token: `--${string}`, fallback: string): string =>
  tokenValue(token) || fallback;

/** A running View Transition. */
export type ViewTransition = {
  ready: Promise<void>;
  finished: Promise<void>;
  skipTransition: () => void;
};

/** `document`, with View Transitions where the webview has them. */
export type WithViewTransitions = Document & {
  startViewTransition?: (update: () => void) => ViewTransition;
};
