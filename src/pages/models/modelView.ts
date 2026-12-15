/**
 * What the Models page shows for each model: its state on this Mac, the
 * languages it's in use or chosen for, and its error over your languages.
 * Pure; the page builds it from useModelRouting.
 */
import {
  covers,
  meanError,
  type DownloadPhase,
  type KalimaModel,
} from "@/lib/models/kalimaModels";

/** use: on the Mac and in use; mac: on the Mac; dl: downloading or paused. */
export type ModelState = "use" | "mac" | "dl" | "none";

export interface ModelView {
  model: KalimaModel;
  phase: DownloadPhase;
  state: ModelState;
  paused: boolean;
  /** Download percent while downloading or paused. */
  pct: number;
  /** Your languages it's on the Mac for. */
  usedFor: string[];
  /** Your languages it was picked for but isn't on the Mac yet. */
  chosenFor: string[];
  /** Average error over your languages; Infinity when one isn't covered. */
  mean: number;
  /** It hears every one of your languages. */
  coversAll: boolean;
}

export const viewOf = (
  model: KalimaModel,
  phase: DownloadPhase,
  languagesOf: (id: string) => string[],
  languages: string[],
): ModelView => {
  const onMac = model.info.is_downloaded;
  const mine = languagesOf(model.id);
  const going = phase.phase === "downloading" || phase.phase === "paused";
  const mean = meanError(model, languages);
  return {
    model,
    phase,
    state: going ? "dl" : onMac ? (mine.length ? "use" : "mac") : "none",
    paused: phase.phase === "paused",
    pct: going ? phase.pct : 0,
    usedFor: onMac ? mine : [],
    chosenFor: onMac ? [] : mine,
    mean: mean ?? Infinity,
    coversAll: languages.every((l) => covers(model, l)),
  };
};

/** How many models besides Kalima's pick the Recommended group suggests. */
const MORE_SUGGESTIONS = 2;

const byFit = (a: ModelView, b: ModelView) =>
  Number(b.coversAll) - Number(a.coversAll) || a.mean - b.mean;

/**
 * The list's groups. onMac: what's on this Mac or downloading, the ones in
 * use first. recommended: Kalima's pick, then the most accurate models that
 * hear all your languages. more: everything else, best fit first.
 */
export const sectionViews = (
  views: ModelView[],
  pickId: string | undefined,
): { onMac: ModelView[]; recommended: ModelView[]; more: ModelView[] } => {
  const onMac = views
    .filter((v) => v.state !== "none")
    .sort(
      (a, b) =>
        Number(b.state === "use") - Number(a.state === "use") || byFit(a, b),
    );
  const rest = views.filter((v) => v.state === "none").sort(byFit);
  const pick = rest.find((v) => v.model.id === pickId);
  const others = rest
    .filter((v) => v !== pick && v.coversAll && Number.isFinite(v.mean))
    .slice(0, MORE_SUGGESTIONS);
  const recommended = pick ? [pick, ...others] : others;
  const more = rest.filter((v) => !recommended.includes(v));
  return { onMac, recommended, more };
};

export type CompareSort = "acc" | "speed" | "size";

/** Compare: only models that cover all your languages, sorted by one head. */
export const compareViews = (
  views: ModelView[],
  sortBy: CompareSort,
): ModelView[] => {
  const sorts: Record<CompareSort, (a: ModelView, b: ModelView) => number> = {
    acc: (a, b) => a.mean - b.mean,
    speed: (a, b) => (a.model.macSeconds ?? 99) - (b.model.macSeconds ?? 99),
    size: (a, b) => a.model.sizeMib - b.model.sizeMib,
  };
  return views.filter((v) => v.coversAll).sort(sorts[sortBy]);
};

/** A translation-safe key for a catalog id ("whisper-large-v3" has no dots, "nemotron-3.5-…" does). */
export const bestKey = (catalogId: string) => catalogId.replace(/\./g, "_");
