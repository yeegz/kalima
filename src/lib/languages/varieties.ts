/**
 * How people speak each language: dialects (with Omnilingual's tested
 * character error, or none), accents (regions, Apple's first) and scripts,
 * for 101 languages. Source: docs/design-drafts/onb_varieties.json, copied by
 * scripts/build-kalima-language-data.py. Rust reads the same file
 * (language_routing.rs) to turn a dialect into a prompt hint.
 */
import type { LanguageVariety } from "@/bindings";
import { languageName } from "@/lib/constants/languages";
import data from "./varieties.json";

export interface Dialect {
  code: string;
  en: string;
  native: string;
  cer: number | null;
}

export interface Varieties {
  base: string;
  baseCer: number | null;
  dialects: Dialect[];
  regions: string[];
  apple: string[];
  scripts: string[];
}

const VARIETIES = data as unknown as Record<string, Varieties>;

const NONE: Varieties = {
  base: "",
  baseCer: null,
  dialects: [],
  regions: [],
  apple: [],
  scripts: [],
};

export const varietiesOf = (language: string): Varieties =>
  VARIETIES[language] ?? NONE;

/**
 * Curated regional accents for pluricentric languages (e.g. en, es, fr, de,
 * pt, nl, it, zh). Raw CLDR `regions` lists minority-speaker territories (like
 * KP/CN for Russian), which don't represent real accents — only show Apple's
 * curated multi-region speech locales.
 */
export const curatedRegions = (v: Varieties): string[] =>
  v.apple.length >= 2 ? v.apple : [];

/** Whether there is anything meaningful to choose for this language. */
export const hasVarieties = (v: Varieties) =>
  v.dialects.length > 0 ||
  curatedRegions(v).length >= 2 ||
  v.scripts.length >= 2;

/** Accents shown for this language (curated pluricentric regions only). */
export const firstRegions = (v: Varieties) => curatedRegions(v);

const displayName = (
  type: "region" | "script" | "language",
  code: string,
  uiLanguage: string,
): string => {
  try {
    return new Intl.DisplayNames([uiLanguage, "en"], { type }).of(code) ?? code;
  } catch {
    return code;
  }
};

export const regionName = (region: string, uiLanguage: string) =>
  displayName("region", region, uiLanguage);

export const scriptName = (script: string, uiLanguage: string) =>
  displayName("script", script, uiLanguage);

const escape = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/**
 * A dialect's name in the UI language, without its language's own name
 * ("Egyptian Arabic" inside Arabic reads "Egyptian").
 */
export const dialectName = (
  dialect: Dialect,
  language: string,
  uiLanguage: string,
): string => {
  const intl = displayName("language", dialect.code, uiLanguage);
  const full =
    uiLanguage.startsWith("ar") && dialect.native
      ? dialect.native
      : intl && intl !== dialect.code
        ? intl
        : uiLanguage.startsWith("en") || !dialect.native
          ? dialect.en
          : dialect.native;
  const parent = languageName(language, uiLanguage);
  const short = parent
    ? full.replace(new RegExp(`\\s*${escape(parent)}\\s*`, "i"), " ").trim()
    : full;
  return short || full;
};

/** "Egyptian · Egypt", or null for "Any accent". */
export const varietyLabel = (
  language: string,
  variety: LanguageVariety | null | undefined,
  uiLanguage: string,
): string | null => {
  if (!variety) return null;
  const v = varietiesOf(language);
  const dialect = v.dialects.find((d) => d.code === variety.dialect);
  const bits = [
    dialect ? dialectName(dialect, language, uiLanguage) : "",
    variety.region ? regionName(variety.region, uiLanguage) : "",
    variety.script ? scriptName(variety.script, uiLanguage) : "",
  ].filter(Boolean);
  return bits.length ? bits.join(" · ") : null;
};
