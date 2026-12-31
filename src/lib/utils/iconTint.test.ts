// The bars take an app's colours, and are always seen on black.
// Run: bun src/lib/utils/iconTint.test.ts
import assert from "node:assert/strict";
import { blend, tintOf } from "./iconTint";
import { contrast } from "./look";

type Colour = [number, number, number, number?];
const icon = (...parts: Colour[]) =>
  parts.flatMap(([r, g, b, a = 255]) =>
    Array.from({ length: 100 }, () => [r, g, b, a]).flat(),
  );
const rgb = (hex: string) =>
  [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));

// None in black, white, grey, nothing, or what can't be seen.
assert.equal(tintOf([]), null);
assert.equal(tintOf(icon([0, 0, 0], [255, 255, 255], [128, 128, 128])), null);
assert.equal(tintOf(icon([255, 255, 255], [255, 0, 0, 0])), null);

const colours: Colour[] = [
  [0, 0, 160],
  [60, 0, 90],
  [200, 20, 20],
  [255, 106, 26],
  [250, 220, 40],
];
for (const c of colours) {
  const tint = tintOf(icon(c, [255, 255, 255]));
  assert.ok(tint);
  for (const line of blend(tint, 6))
    assert.ok(contrast(line, "#000000") >= 4.4);
}

// What there is most of comes first, and a near one follows.
const red: Colour = [230, 60, 40];
const both = tintOf(icon(red, red, [250, 200, 30]));
assert.ok(both);
const [first, second] = both.map(rgb);
assert.ok(first[0] > first[1] + 60);
assert.ok(second[1] > first[1] + 40);
assert.equal(blend(both, 6).length, 6);

console.log("iconTint: every colour shows on black");
