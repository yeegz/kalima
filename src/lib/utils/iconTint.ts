import { clearOf, fromLch, shade, toLch } from "./look";

/** Two colours from an app's icon, for the bars beside it in the notch. */
export type Tint = [string, string];

const BLACK = "#000000";
/** Clear enough of black for lines two points wide. */
const LEAST = 5.5;
const BINS = 24;
const TURN = 2 * Math.PI;
/** Between two hues, the short way round. */
const between = (a: number, b: number) =>
  ((b - a + Math.PI * 3) % TURN) - Math.PI;

/**
 * The colour there is most of, and a second one near enough to blend into
 * without passing through grey. An icon with next to no colour has none.
 */
export const tintOf = (rgba: ArrayLike<number>): Tint | null => {
  const bins = Array.from({ length: BINS }, () => ({ w: 0, L: 0, C: 0 }));
  let seen = 0;
  let coloured = 0;
  for (let i = 0; i + 3 < rgba.length; i += 4) {
    if (rgba[i + 3] < 128) continue;
    seen++;
    const [L, C, h] = toLch(
      `#${[0, 1, 2].map((k) => rgba[i + k].toString(16).padStart(2, "0")).join("")}`,
    );
    if (C < 0.05 || L < 0.2) continue;
    coloured++;
    const bin = bins[Math.floor((((h + TURN) % TURN) / TURN) * BINS) % BINS];
    bin.w += C;
    bin.L += L * C;
    bin.C += C * C;
  }
  if (!seen || coloured / seen < 0.05) return null;
  const hue = (i: number) => ((i + 0.5) / BINS) * TURN;
  // With its neighbours, so a colour on the edge of two bins isn't halved.
  const weight = bins.map(
    (b, i) =>
      b.w + (bins[(i + 1) % BINS].w + bins[(i + BINS - 1) % BINS].w) / 2,
  );
  const first = weight.indexOf(Math.max(...weight));
  const colour = (i: number) => {
    const { w, L, C } = bins[i];
    return clearOf(fromLch([L / w, C / w, hue(i)]), BLACK, LEAST);
  };
  let second = -1;
  for (let i = 0; i < BINS; i++) {
    const far = Math.abs(between(hue(first), hue(i)));
    if (!bins[i].w || far < 0.7 || far > 2) continue;
    if (weight[i] < weight[first] * 0.18) continue;
    if (second < 0 || weight[i] > weight[second]) second = i;
  }
  const a = colour(bins[first].w ? first : bins.findIndex((b) => b.w));
  return [a, second < 0 ? shade(a, 0.1) : colour(second)];
};

/** `count` colours from the one to the other. */
export const blend = ([from, to]: Tint, count: number): string[] => {
  const a = toLch(from);
  const b = toLch(to);
  return Array.from({ length: count }, (_, i) => {
    const p = count > 1 ? i / (count - 1) : 0;
    const at = (k: 0 | 1) => a[k] + (b[k] - a[k]) * p;
    return clearOf(
      fromLch([at(0), at(1), a[2] + between(a[2], b[2]) * p]),
      BLACK,
      4.5,
    );
  });
};

/** The same, from the icon's own bytes. */
export const readTint = async (png: Blob): Promise<Tint | null> => {
  const side = 28;
  const image = await createImageBitmap(png);
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = side;
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  ctx?.drawImage(image, 0, 0, side, side);
  image.close();
  return ctx ? tintOf(ctx.getImageData(0, 0, side, side).data) : null;
};
