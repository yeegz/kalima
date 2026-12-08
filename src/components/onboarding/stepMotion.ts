/** The last onboarding step change: which way it went, from where, and when. */
let lastMove: { forward: boolean; from: number; at: number } | null = null;

/** A screen that mounts this soon after a step change is that change's screen. */
const MOVE_WINDOW_MS = 800;

/** Called by the flow on every step change; the next screen to mount plays it. */
export const noteStepChange = (from: number, to: number) => {
  if (from < 0 || to < 0 || from === to) return;
  lastMove = { forward: to > from, from, at: performance.now() };
};

/**
 * The step change a mounting screen should play, if any. None while the
 * Demo ↔ Try it view transition (html[data-sflow]) is already moving it.
 */
export const recentStepChange = () => {
  const m = lastMove;
  if (!m || performance.now() - m.at > MOVE_WINDOW_MS) return null;
  if (document.documentElement.dataset.sflow !== undefined) return null;
  return m;
};
