/**
 * Ratings as a word plus a four-step meter (main-window board, app_script.js
 * RATE / gradeOf; app_css.txt .meter). Shared by the Models page, the
 * Languages sheet and Home's model notice.
 */

/** The meter's colour, as a board class suffix (`t-ex`…). */
export type RatingTone = "ex" | "vg" | "gd" | "fr" | "pr" | "nt";

/** Translation key under `models.rating`. */
export type RatingWord =
  | "excellent"
  | "veryGood"
  | "good"
  | "fair"
  | "poor"
  | "notCovered"
  | "notTested";

export interface Rating {
  word: RatingWord;
  /** Filled steps, 0 to 4. */
  level: 0 | 1 | 2 | 3 | 4;
  tone: RatingTone;
}

/**
 * Upper bounds of wrong words in 100 (FLEURS word error rate, or character
 * error rate for Chinese, Japanese, Korean and Thai) for each word. 30 or
 * more is Poor. Same as the package's grade ceilings (A, B, C, D).
 */
export const RATING_CEILINGS = [
  [5, "excellent", 4, "ex"],
  [10, "veryGood", 3, "vg"],
  [20, "good", 2, "gd"],
  [30, "fair", 1, "fr"],
] as const;

const POOR: Rating = { word: "poor", level: 1, tone: "pr" };
export const NOT_COVERED: Rating = { word: "notCovered", level: 0, tone: "nt" };
export const NOT_TESTED: Rating = { word: "notTested", level: 0, tone: "nt" };

/**
 * The rating for an error in percent. `undefined`: the model doesn't know
 * the language; `null`: it does, but it wasn't measured.
 */
export const ratingFor = (error: number | null | undefined): Rating => {
  if (error === undefined) return NOT_COVERED;
  if (error === null || !Number.isFinite(error)) return NOT_TESTED;
  const step = RATING_CEILINGS.find(([ceiling]) => error < ceiling);
  return step ? { word: step[1], level: step[2], tone: step[3] } : POOR;
};

/**
 * Dialect ratings from Omnilingual's character error rate (the onboarding
 * board's cerRate): stricter steps, since characters err less than words.
 */
export const dialectRatingFor = (cer: number | null | undefined): Rating => {
  if (cer == null) return NOT_TESTED;
  if (cer < 3) return { word: "excellent", level: 4, tone: "ex" };
  if (cer < 6) return { word: "veryGood", level: 3, tone: "vg" };
  if (cer < 10) return { word: "good", level: 2, tone: "gd" };
  if (cer < 20) return { word: "fair", level: 1, tone: "fr" };
  return POOR;
};

/** Languages scored by character, not word. */
const BY_CHARACTER = new Set(["zh", "yue", "ja", "ko", "th"]);
export const scoredByCharacter = (language: string) =>
  BY_CHARACTER.has(language);

/* ---------------- sizes and speed ---------------- */

const MIB = 1024 * 1024;

/** A download size from the app's MiB, as decimal MB or GB ("528 MB", "2.4 GB"). */
export const formatSize = (sizeMib: number, locale: string): string => {
  const mb = (sizeMib * MIB) / 1_000_000;
  const gb = mb >= 1000;
  const value = gb ? mb / 1000 : Math.round(mb);
  try {
    return value.toLocaleString(locale, {
      style: "unit",
      unit: gb ? "gigabyte" : "megabyte",
      unitDisplay: "short",
      maximumFractionDigits: gb ? 1 : 0,
      minimumFractionDigits: gb ? 1 : 0,
    });
  } catch {
    return gb ? `${value.toFixed(1)} GB` : `${value} MB`;
  }
};

/** A number with fixed decimals, in the UI's digits ("0.48"). */
export const formatDecimal = (
  value: number,
  decimals: number,
  locale: string,
): string => {
  try {
    return value.toLocaleString(locale, {
      minimumFractionDigits: decimals,
      maximumFractionDigits: decimals,
    });
  } catch {
    return value.toFixed(decimals);
  }
};

/** Five speed bars, filled by seconds per 10 s of speech (the board's `bars`). */
export const speedBars = (seconds: number | null | undefined) => {
  const filled =
    seconds == null
      ? 0
      : seconds <= 0.2
        ? 5
        : seconds <= 0.35
          ? 4
          : seconds <= 0.6
            ? 3
            : seconds <= 1
              ? 2
              : 1;
  return [4, 6, 8, 10, 12].map((height, i) => ({
    height,
    on: i < filled,
  }));
};
