// The colours a user can pick stay readable. Run: bun src/lib/utils/look.test.ts
import assert from "node:assert/strict";
import {
  ACCENTS,
  accentVars,
  apart,
  barVars,
  contrast,
  DEFAULT_ACCENT,
  lookOf,
} from "./look";

const same = lookOf(null);
assert.deepEqual(accentVars(DEFAULT_ACCENT), {});
assert.deepEqual(barVars(same), {});
assert.deepEqual(accentVars("red; }"), {}, "only a hex colour is used");
assert.deepEqual(barVars({ ...same, bar: "url(x)" }), {});

// The offered colours, then every kind of one the user might pick.
const colours = ACCENTS.map((a) => a.hex as string);
for (const v of ["00", "55", "aa", "ff"])
  for (const g of ["00", "55", "aa", "ff"])
    for (const b of ["00", "55", "aa", "ff"]) colours.push(`#${v}${g}${b}`);

const hex = /^#[0-9a-f]{6}$/;
for (const colour of colours) {
  if (colour === DEFAULT_ACCENT) continue;
  const v = accentVars(colour);
  for (const [side, grounds] of [
    ["light", ["#ffffff", "#f7f6f5", "#efeeed"]],
    ["dark", ["#0d0c0b", "#181716", "#232121"]],
  ] as const) {
    const fill = v[`--${side}-color-background-ui`];
    const text = v[`--${side}-color-logo-primary`];
    assert.match(fill, hex);
    assert.ok(
      contrast(fill, v[`--${side}-color-on-ui`]) >= 4.5,
      `${colour}: words on a ${side} button`,
    );
    for (const ground of grounds) {
      assert.ok(contrast(text, ground) >= 4.5, `${colour}: text on ${ground}`);
      assert.ok(
        contrast(fill, ground) >= 1.4,
        `${colour}: button on ${ground}`,
      );
    }
  }
  for (const bar of ["black", "white", "app", colour])
    for (const accent of [DEFAULT_ACCENT, colour]) {
      const b = barVars({ ...same, accent, bar });
      const body = b["--bar-bottom"] ?? "#121110";
      const mark = b["--bar-mark"] ?? "#ffffff";
      const fill = b["--bar-fill"] ?? DEFAULT_ACCENT;
      const at = `${colour}, bar ${bar}, app ${accent}`;
      assert.ok(contrast(mark, body) >= 3.9, `${at}: the voice on the bar`);
      assert.ok(apart(fill, body) >= 0.12, `${at}: a rewrite shows`);
      assert.ok(
        contrast(b["--bar-fill-ink"] ?? "#1f0a03", fill) >= 3,
        `${at}: the check on a rewrite`,
      );
    }
}

// The bars' own colour shows on the bar, whatever its colour, and on the notch.
for (const colour of colours)
  for (const bar of ["black", "white", "app", colour])
    for (const mark of ["app", colour]) {
      const b = barVars({ ...same, accent: colour, bar, mark });
      const at = `${mark} bars, bar ${bar}, app ${colour}`;
      const body = b["--bar-bottom"] ?? "#121110";
      assert.ok(contrast(b["--bar-mark"], body) >= 2.6, `${at}: on the bar`);
      assert.ok(
        contrast(b["--bar-notch-mark"], "#000000") >= 3,
        `${at}: notch`,
      );
      const fill = b["--bar-notch-fill"] ?? DEFAULT_ACCENT;
      assert.ok(apart(fill, "#000000") >= 0.3, `${at}: a rewrite on the notch`);
      assert.ok(
        contrast(b["--bar-notch-ink"] ?? "#1f0a03", fill) >= 3,
        `${at}: its check`,
      );
    }
assert.match(
  barVars({ ...same, solid: 60 })["--bar-top"],
  /^rgba\(31, 30, 29, 0\.6\)$/,
);
assert.equal(barVars({ ...same, solid: 0 })["--bar-top"].includes("0.4"), true);
assert.deepEqual(barVars({ ...same, mark: "url(x)" }), {});

console.log(`look: ${colours.length} colours stay readable`);
