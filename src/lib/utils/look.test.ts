// The colours a user can pick stay readable. Run: bun src/lib/utils/look.test.ts
import assert from "node:assert/strict";
import {
  ACCENTS,
  accentVars,
  apart,
  barVars,
  contrast,
  DEFAULT_ACCENT,
} from "./look";

const same = { accent: DEFAULT_ACCENT, bar: "black", size: "regular" } as const;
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
      const b = barVars({ accent, bar, size: "regular" });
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
console.log(`look: ${colours.length} colours stay readable`);
