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

export type ModelFilter = "all" | "mac" | "fast" | "acc";

/** The board's filters: All (covering first, then accuracy), On Mac, Fastest (measured under 0.5 s), Most accurate. */
export const filterViews = (
  views: ModelView[],
  filter: ModelFilter,
): ModelView[] => {
  switch (filter) {
    case "mac":
      return views.filter((v) => v.state === "use" || v.state === "mac");
    case "fast":
      return views
        .filter((v) => v.model.macSeconds != null && v.model.macSeconds <= 0.5)
        .sort((a, b) => a.model.macSeconds! - b.model.macSeconds!);
    case "acc":
      return views
        .filter((v) => Number.isFinite(v.mean))
        .sort((a, b) => a.mean - b.mean);
    case "all":
      return views
        .slice()
        .sort(
          (a, b) =>
            Number(b.coversAll) - Number(a.coversAll) || a.mean - b.mean,
        );
  }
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
