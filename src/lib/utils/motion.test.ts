// Motion v2 guard (docs/study/meetings-2026-12/11 §5.1). Run: bun src/lib/utils/motion.test.ts
import assert from "node:assert/strict";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { motionMs, parseCssTime } from "./motion";

const ROOT = fileURLToPath(new URL("../../..", import.meta.url));
const TOKENS = join(ROOT, "src/styles/kalima-tokens.css");

// parseCssTime
assert.equal(parseCssTime("120ms"), 120);
assert.equal(parseCssTime(" 0.3s "), 300);
assert.equal(parseCssTime("0ms"), 0);
assert.ok(Number.isNaN(parseCssTime("")));
assert.ok(Number.isNaN(parseCssTime("ease")));

// No document here: motionMs falls back to the value it was given.
assert.equal(motionMs("--dur-step", 130), 130);

// The token table holds the spec's values.
const tokens = readFileSync(TOKENS, "utf8");
const rootBlock = tokens.slice(0, tokens.indexOf("@supports"));
const token = (name: string) => {
  const m = rootBlock.match(new RegExp(`${name}:\\s*([^;]+);`));
  assert.ok(m, `${name} is defined in kalima-tokens.css`);
  return m![1]
    .replace(/\s+/g, " ")
    .replace(/\( /g, "(")
    .replace(/ \)/g, ")")
    .trim();
};
const expected: Record<string, string> = {
  "--dur-instant": "0ms",
  "--dur-press": "80ms",
  "--dur-release": "160ms",
  "--dur-micro": "120ms",
  "--dur-out": "150ms",
  "--dur-quick": "180ms",
  "--dur-step": "130ms",
  "--dur-pop": "220ms",
  "--dur-layout": "520ms",
  "--dur-morph": "560ms",
  "--cap-wait": "8000ms",
  "--ease-out": "cubic-bezier(0.23, 1, 0.32, 1)",
  "--ease-move": "cubic-bezier(0.2, 0.8, 0.2, 1)",
  "--ease-exit": "cubic-bezier(0.4, 0, 1, 1)",
  "--ease-out-soft": "cubic-bezier(0.25, 0.46, 0.45, 0.94)",
};
for (const [name, value] of Object.entries(expected))
  assert.equal(token(name), value, name);
// Exits are shorter than entrances: the folding pill against the pop.
assert.ok(parseCssTime(token("--dur-step")) < parseCssTime(token("--dur-pop")));

// Every spring has a cubic stand-in for webviews without linear().
const springs = [...rootBlock.matchAll(/(--spring-[a-z]+):\s*linear\(/g)].map(
  (m) => m[1],
);
assert.ok(springs.length >= 6, "springs are defined once, in the tokens");
const fallback = tokens.slice(
  tokens.indexOf("@supports not (transition-timing-function: linear(0, 1))"),
);
for (const s of springs)
  assert.match(fallback, new RegExp(`${s}: cubic-bezier\\(`), `${s} fallback`);

// The ratchet: no curve or duration literal outside the token file. The
// allow list holds the documented exceptions only; never grow it.
const ALLOWED = new Set([
  // A shortcut slot breathing while it waits for a key; it ends on capture.
  "src/App.css:--animate-key-slot: key-slot 1.2s var(--ease-layout) infinite;",
  // Onboarding's blunt reduced-motion override (11 §1.3 item 4).
  "src/App.css:animation-duration: 1ms !important;",
  "src/App.css:transition-duration: 1ms !important;",
]);
// Another engineer owns the dictionary page; it is outside this guard.
const SKIP = ["src/pages/dictionary/"];
const cssFiles = (dir: string): string[] =>
  readdirSync(dir).flatMap((name) => {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) return cssFiles(p);
    return p.endsWith(".css") ? [p] : [];
  });
const offenders: string[] = [];
for (const file of cssFiles(join(ROOT, "src"))) {
  const rel = relative(ROOT, file);
  if (file === TOKENS || SKIP.some((s) => rel.startsWith(s))) continue;
  const text = readFileSync(file, "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
  for (const raw of text.split("\n")) {
    const line = raw.trim();
    if (!/cubic-bezier\(|linear\(\s*0|\b\d+(\.\d+)?m?s\b/.test(line)) continue;
    if (/^--spring-|^@supports/.test(line)) continue;
    if (!ALLOWED.has(`${rel}:${line}`)) offenders.push(`${rel}: ${line}`);
  }
}
assert.deepEqual(offenders, [], "motion literals outside kalima-tokens.css");

// Retired names stay retired.
for (const file of cssFiles(join(ROOT, "src"))) {
  const text = readFileSync(file, "utf8");
  assert.ok(!text.includes("--ease-glide"), `${file} uses --ease-glide`);
  assert.ok(!/scale:\s*0\.94/.test(text), `${file} presses to 0.94`);
}

// The overlay's window cuts off a shadow that reaches its edge, which shows as
// a square behind the pill: every shadow stays in the room the stage keeps.
const overlay = readFileSync(
  join(ROOT, "src/overlay/RecordingOverlay.css"),
  "utf8",
);
const bar = readFileSync(
  join(ROOT, "src/components/shared/kalimaBar.css"),
  "utf8",
);
const room = (name: string) => {
  const m = overlay.match(new RegExp(`--kp-${name}:\\s*(\\d+)px`));
  assert.ok(m, `--kp-${name} is set`);
  return Number(m![1]);
};
let shadows = 0;
for (const css of [overlay, bar]) {
  for (const [, y, blur] of css.matchAll(
    /^\s+(?:box-shadow:\s*)?0 (-?\d+)(?:px)? (?:calc\()?(\d+)px(?! rgba?\([^)]*\) inset)/gm,
  )) {
    shadows += 1;
    assert.ok(
      Number(y) + Number(blur) < room("below") && Number(blur) < room("side"),
      `a shadow of ${y}px and ${blur}px leaves the overlay's window`,
    );
  }
}
assert.ok(shadows >= 6, `only ${shadows} overlay shadows were found`);

console.log("motion: all checks passed");
