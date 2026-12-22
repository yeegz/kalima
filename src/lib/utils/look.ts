import { commands, type AppSettings } from "@/bindings";

/**
 * The colours and the bar's size the user picked (Settings › App and › Bar).
 *
 * One colour is chosen; what it takes to use it is worked out here: a button
 * fill that shows on both backgrounds, a text shade that can be read on each,
 * and black or white on top. They land as CSS variables on the root, which
 * theme.css, kalima-tokens.css and kalimaBar.css read; with the defaults
 * nothing is set, and the stylesheets' own values stand.
 */
export const DEFAULT_ACCENT = "#ff6a1a";
export const DEFAULT_BAR = "black";

/** The colours offered, before "your own". */
export const ACCENTS = [
  { id: "orange", hex: DEFAULT_ACCENT },
  { id: "gold", hex: "#f7b500" },
  { id: "green", hex: "#17a65b" },
  { id: "teal", hex: "#0fa3a3" },
  { id: "blue", hex: "#2f6bff" },
  { id: "pink", hex: "#f0417f" },
  { id: "ink", hex: "#151413" },
] as const;

export type Look = {
  accent: string;
  /** "black", "white", "app" (the app's colour) or a hex colour. */
  bar: string;
  size: "small" | "regular" | "large";
};

const SIZES: Record<Look["size"], number> = {
  small: 0.85,
  regular: 1,
  large: 1.2,
};

const LIGHT = "#efeeed";
const DARK = "#232121";
const INK = "#151413";
const PAPER = "#f4f3f2";

export const isHex = (value: unknown): value is string =>
  typeof value === "string" && /^#[0-9a-f]{6}$/i.test(value);

type Rgb = [number, number, number];
const toRgb = (hex: string): Rgb => [
  parseInt(hex.slice(1, 3), 16) / 255,
  parseInt(hex.slice(3, 5), 16) / 255,
  parseInt(hex.slice(5, 7), 16) / 255,
];
const linear = (c: number) =>
  c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
const curved = (c: number) =>
  c <= 0.0031308 ? c * 12.92 : 1.055 * Math.pow(c, 1 / 2.4) - 0.055;
const luminance = (hex: string) => {
  const [r, g, b] = toRgb(hex).map(linear);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
/** WCAG contrast between two colours, 1 to 21. */
export const contrast = (a: string, b: string) => {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
};

/** Lightness, chroma and hue as the eye sees them (OKLCH). */
type Lch = [number, number, number];
const toLch = (hex: string): Lch => {
  const [r, g, b] = toRgb(hex).map(linear);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const B = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    Math.hypot(A, B),
    Math.atan2(B, A),
  ];
};
const fromLch = ([L, C, h]: Lch): string => {
  // Less colour until the screen can show it, so a hue never shifts.
  for (let c = C; ; c = c < 0.004 ? 0 : c * 0.94) {
    const A = c * Math.cos(h);
    const B = c * Math.sin(h);
    const l = Math.pow(L + 0.3963377774 * A + 0.2158037573 * B, 3);
    const m = Math.pow(L - 0.1055613458 * A - 0.0638541728 * B, 3);
    const s = Math.pow(L - 0.0894841775 * A - 1.291485548 * B, 3);
    const rgb = [
      4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
      -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
      -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
    ];
    if (c === 0 || rgb.every((v) => v > -0.001 && v < 1.001))
      return `#${rgb
        .map((v) =>
          Math.round(255 * Math.min(1, Math.max(0, curved(Math.max(0, v)))))
            .toString(16)
            .padStart(2, "0"),
        )
        .join("")}`;
  }
};
/** How different two colours look, by hue as well as by light: 0 to 1. */
export const apart = (a: string, b: string) => {
  const [L1, C1, h1] = toLch(a);
  const [L2, C2, h2] = toLch(b);
  return Math.hypot(
    L1 - L2,
    C1 * Math.cos(h1) - C2 * Math.cos(h2),
    C1 * Math.sin(h1) - C2 * Math.sin(h2),
  );
};
const shade = (hex: string, by: number) => {
  const [L, C, h] = toLch(hex);
  return fromLch([Math.min(1, Math.max(0, L + by)), C, h]);
};
/** The nearest shade of `hex` that stands `least` clear of `ground`. */
const clearOf = (hex: string, ground: string, least: number) => {
  const step = luminance(ground) > 0.18 ? -0.01 : 0.01;
  let out = hex;
  for (let i = 1; contrast(out, ground) < least && i <= 100; i++)
    out = shade(hex, step * i);
  return out;
};
const rgba = (hex: string, alpha: number) =>
  `rgba(${toRgb(hex)
    .map((c) => Math.round(c * 255))
    .join(", ")}, ${alpha})`;

/** What is written on `fill`: near-black in its own hue, or white. */
export const onTop = (fill: string) => {
  const [, C, h] = toLch(fill);
  const dark = fromLch([0.17, Math.min(C, 0.035), h]);
  return contrast(dark, fill) >= contrast("#ffffff", fill) ? dark : "#ffffff";
};
/** A mid tone nudged until the words on it are easy to read. */
const legible = (fill: string) => {
  const step = onTop(fill) === "#ffffff" ? -0.01 : 0.01;
  let out = fill;
  for (let i = 1; contrast(onTop(out), out) < 4.5 && i <= 20; i++)
    out = shade(fill, step * i);
  return out;
};
/** Black, white and the greys between: they turn over with the theme. */
const isNeutral = (hex: string) => toLch(hex)[1] < 0.02;

/** Every variable an app colour sets, or none for Kalima's own orange. */
export const accentVars = (accent: string): Record<string, string> => {
  const hex = accent.toLowerCase();
  if (!isHex(hex) || hex === DEFAULT_ACCENT) return {};
  const vars: Record<string, string> = {};
  for (const [side, ground, own, ring] of [
    ["light", LIGHT, INK, 0.3],
    ["dark", DARK, PAPER, 0.4],
  ] as const) {
    const fill = isNeutral(hex) ? own : legible(clearOf(hex, ground, 1.5));
    const text = clearOf(isNeutral(hex) ? own : hex, ground, 4.6);
    vars[`--${side}-color-background-ui`] = fill;
    vars[`--${side}-color-on-ui`] = onTop(fill);
    vars[`--${side}-color-logo-primary`] = text;
    vars[`--${side}-accent-ring`] = rgba(text, ring);
  }
  return vars;
};

/** Every variable the bar's colour and size set. */
export const barVars = ({
  accent,
  bar,
  size,
}: Look): Record<string, string> => {
  const vars: Record<string, string> = {};
  if (size !== "regular") vars["--bar-size"] = String(SIZES[size] ?? 1);
  const app = isHex(accent) ? accent.toLowerCase() : DEFAULT_ACCENT;
  const base =
    bar === "white"
      ? "#fbfaf9"
      : bar === "app" && !isNeutral(app)
        ? app
        : isHex(bar)
          ? bar.toLowerCase()
          : null;
  const body = base ?? "#171615";
  let mark = "#ffffff";
  if (base) {
    mark = onTop(base);
    vars["--bar-top"] = shade(base, 0.025);
    vars["--bar-bottom"] = shade(base, -0.03);
    vars["--bar-mark"] = mark;
    vars["--bar-rest"] = rgba(base, 0.85);
    if (luminance(base) > 0.6) {
      // A light bar needs an edge on a white page, and no black lip.
      vars["--bar-ring"] = "rgba(0, 0, 0, 0.12)";
      vars["--bar-lip"] = "rgba(0, 0, 0, 0.06)";
    }
  }
  // A finished rewrite fills the bar with the app's colour. On a bar of that
  // colour already, it turns over instead, so the change still shows.
  const same = apart(app, body) < 0.15;
  const fill = same ? mark : app;
  if (fill !== DEFAULT_ACCENT) {
    vars["--bar-fill"] = fill;
    vars["--bar-fill-ink"] = same ? clearOf(body, fill, 3) : onTop(fill);
  }
  return vars;
};

const NAMES = [
  ...["light", "dark"].flatMap((side) => [
    `--${side}-color-background-ui`,
    `--${side}-color-on-ui`,
    `--${side}-color-logo-primary`,
    `--${side}-accent-ring`,
  ]),
  "--bar-size",
  "--bar-top",
  "--bar-bottom",
  "--bar-mark",
  "--bar-rest",
  "--bar-ring",
  "--bar-lip",
  "--bar-fill",
  "--bar-fill-ink",
];

const KEY = "kalima.look";

export const lookOf = (s: Partial<AppSettings> | null | undefined): Look => ({
  accent: s?.accent_color ?? DEFAULT_ACCENT,
  bar: s?.bar_color ?? DEFAULT_BAR,
  size: s?.bar_size ?? "regular",
});

/** Put a look on the page and remember it for the next launch. */
export const applyLook = (look: Look): void => {
  const vars = { ...accentVars(look.accent), ...barVars(look) };
  const { style } = document.documentElement;
  for (const name of NAMES) {
    if (vars[name]) style.setProperty(name, vars[name]);
    else style.removeProperty(name);
  }
  try {
    localStorage.setItem(KEY, JSON.stringify(look));
  } catch {
    // Only the first frame of the next launch depends on it.
  }
};

/** The last look, before the settings have loaded. */
export const applyStoredLook = (): void => {
  try {
    const kept = JSON.parse(localStorage.getItem(KEY) ?? "null");
    if (kept) applyLook({ ...lookOf(null), ...kept });
  } catch {
    // The settings follow in a moment.
  }
};

export const syncLookFromSettings = async (): Promise<void> => {
  const result = await commands.getAppSettings().catch(() => null);
  if (result?.status === "ok") applyLook(lookOf(result.data));
};
