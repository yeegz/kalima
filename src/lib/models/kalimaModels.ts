/**
 * Kalima's model data for the Models page, Settings › Languages and Home's
 * model notice: each app model joined to its catalog entry, its error per
 * language, its speed on the benchmark Mac, its download state, and which
 * model each spoken language uses.
 */
import {
  catalog,
  languageIdentity,
  modelMatchesLanguage,
  type CatalogModel,
} from "@handy-computer/models";
import type { AppSettings, ModelInfo } from "@/bindings";
import type { DownloadProgress } from "@/stores/modelStore";
import { repoIdOf } from "./retired";
import { CURATED_ASR, errorFor, picksFor } from "./catalog";
import macSpeed from "./macSpeed.json";

const MIB = 1024 * 1024;

const CATALOG_BY_REPO = new Map(
  catalog.models
    .filter((m) => m.role === "asr")
    .map((m) => [m.repository, m] as const),
);

/** The catalog entry of an app model, when it has one. */
export const catalogOf = (info: ModelInfo): CatalogModel | undefined => {
  const repo = repoIdOf(info);
  return info.is_custom || !repo ? undefined : CATALOG_BY_REPO.get(repo);
};

/** Who made each model family (the catalog doesn't say). */
const MAKERS: Record<string, string> = {
  whisper: "OpenAI",
  parakeet: "NVIDIA",
  canary: "NVIDIA",
  canary_qwen: "NVIDIA",
  cohere_asr: "Cohere",
  qwen3_asr: "Alibaba Qwen",
  funasr_nano: "Alibaba FunAudioLLM",
  sensevoice: "Alibaba FunAudioLLM",
  granite5_ctc: "IBM",
  granite_speech: "IBM",
  gigaam: "Salute Devices",
  voxtral: "Mistral AI",
  voxtral_realtime: "Mistral AI",
  moonshine: "Useful Sensors",
  medasr: "Google",
};

/** Licences the catalog writes as "other" but the board names. */
const LICENCE_NAMES: Record<string, string> = {
  "nemotron-3.5-asr-streaming-0.6b": "OpenMDW-1.1",
};

const SPDX_CASE: Record<string, string> = {
  "apache-2.0": "Apache-2.0",
  mit: "MIT",
  "cc-by-4.0": "CC-BY-4.0",
  "cc-by-sa-4.0": "CC-BY-SA-4.0",
  "cc-by-nc-4.0": "CC-BY-NC-4.0",
  "cc-by-nc-sa-4.0": "CC-BY-NC-SA-4.0",
};

/** Speed on the benchmark Mac: seconds for 10 s of speech. */
const MAC_SECONDS = macSpeed as Record<string, number>;

/** One model as Kalima shows it. */
export interface KalimaModel {
  id: string;
  info: ModelInfo;
  catalog?: CatalogModel;
  name: string;
  maker: string | null;
  /** SPDX-style name, or null for the model's own licence. */
  licence: string | null;
  sizeMib: number;
  languageCount: number;
  /** Seconds for 10 s of speech on the benchmark Mac; null when not measured. */
  macSeconds: number | null;
}

export const toKalimaModel = (info: ModelInfo): KalimaModel => {
  const model = catalogOf(info);
  const licence = model
    ? (LICENCE_NAMES[model.id] ??
      (model.license === "other"
        ? null
        : (SPDX_CASE[model.license] ?? model.license.toUpperCase())))
    : null;
  return {
    id: info.id,
    info,
    catalog: model,
    name: model?.name ?? info.name,
    maker: model ? (MAKERS[model.family] ?? null) : null,
    licence,
    sizeMib: Number(info.size_mb),
    languageCount: new Set(
      (model?.languages ?? info.supported_languages).map(languageIdentity),
    ).size,
    macSeconds: model ? (MAC_SECONDS[model.id] ?? null) : null,
  };
};

/**
 * Error in percent on `language`: `undefined` when the model doesn't know
 * it, `null` when it does but wasn't measured.
 */
export const errorOn = (
  m: KalimaModel,
  language: string,
): number | null | undefined => {
  if (m.catalog) {
    if (!modelMatchesLanguage(m.catalog, language)) return undefined;
    return errorFor(m.catalog, language) ?? null;
  }
  const langs = m.info.supported_languages;
  if (!langs.length) return null;
  const id = languageIdentity(language);
  return langs.some((l) => languageIdentity(l) === id) ? null : undefined;
};

export const covers = (m: KalimaModel, language: string) =>
  errorOn(m, language) !== undefined;

/** Average error over `languages`, or null when one is missing. */
export const meanError = (m: KalimaModel, languages: string[]) => {
  if (!languages.length) return null;
  const errors = languages.map((l) => errorOn(m, l));
  if (errors.some((e) => e == null)) return null;
  return (errors as number[]).reduce((a, b) => a + b, 0) / errors.length;
};

/**
 * The models the page lists: the curated speech models the app offers, and
 * anything already on this Mac.
 */
export const listedModels = (
  models: ModelInfo[],
  assignments: Record<string, string | null> = {},
): KalimaModel[] => {
  const assigned = new Set(Object.values(assignments));
  const curated = new Set(CURATED_ASR.map((m) => m.repository));
  return models
    .filter((info) => {
      if (info.is_downloaded || assigned.has(info.id)) return true;
      const repo = repoIdOf(info);
      return !!repo && curated.has(repo) && !!catalogOf(info);
    })
    .map(toKalimaModel);
};

/* ---------------- downloads ---------------- */

export type DownloadPhase =
  | { phase: "downloading"; pct: number }
  | { phase: "paused"; pct: number }
  | { phase: "ready" }
  | { phase: "none" };

interface DownloadSources {
  downloadingModels: Record<string, true>;
  downloadProgress: Record<string, DownloadProgress>;
}

/**
 * Where a model's download is. Paused is a stopped transfer whose partial
 * file was kept (Pause = cancel_download), read from `partial_size`.
 */
export const downloadPhase = (
  info: ModelInfo | undefined,
  store: DownloadSources,
): DownloadPhase => {
  if (!info) return { phase: "none" };
  if (store.downloadingModels[info.id]) {
    const p = store.downloadProgress[info.id];
    return {
      phase: "downloading",
      pct: Math.min(99, Math.max(0, Math.round(p?.percentage ?? 0))),
    };
  }
  if (info.is_downloaded) return { phase: "ready" };
  if (info.partial_size > 0) {
    const total = Number(info.size_mb) * MIB;
    const pct = total > 0 ? Math.round((info.partial_size / total) * 100) : 0;
    return { phase: "paused", pct: Math.min(99, Math.max(0, pct)) };
  }
  return { phase: "none" };
};

/* ---------------- which model each language uses ---------------- */

const pickCache = new Map<string, string | null>();

/** Kalima's pick (catalog id) for these languages together. */
export const pickFor = (languages: string[]): string | null => {
  const key = languages.join(",");
  if (!pickCache.has(key)) {
    const pick = picksFor(languages, () => true).find((p) => p.role === "pick");
    pickCache.set(key, pick?.model.id ?? null);
  }
  return pickCache.get(key) ?? null;
};

/** The app model for a catalog id, by repo. */
export const appModelFor = (
  models: ModelInfo[],
  catalogId: string | null,
): ModelInfo | undefined => {
  if (!catalogId) return undefined;
  const repo = catalog.models.find((m) => m.id === catalogId)?.repository;
  return repo ? models.find((m) => repoIdOf(m) === repo) : undefined;
};

/**
 * Best already-downloaded model that supports `language`, preferring a model
 * already assigned to one of the user's spoken languages (zero switch/download),
 * then `selected_model`, then lowest error on `language`.
 */
export const bestDownloadedModelFor = (
  language: string,
  settings: AppSettings | null,
  models: ModelInfo[],
): ModelInfo | undefined => {
  const compatible = models
    .filter((m) => m.is_downloaded)
    .map((info) => ({ info, model: toKalimaModel(info) }))
    .filter(({ model }) => covers(model, language));
  if (!compatible.length) return undefined;

  const activeIds = new Set<string>(
    Object.values(settings?.language_models ?? {}).filter(
      (id): id is string => typeof id === "string" && id.length > 0,
    ),
  );
  const selectedId = settings?.selected_model ?? "";

  compatible.sort((a, b) => {
    const aActive = activeIds.has(a.info.id) ? 0 : 1;
    const bActive = activeIds.has(b.info.id) ? 0 : 1;
    if (aActive !== bActive) return aActive - bActive;
    const aSel = a.info.id === selectedId ? 0 : 1;
    const bSel = b.info.id === selectedId ? 0 : 1;
    if (aSel !== bSel) return aSel - bSel;
    return (
      (errorOn(a.model, language) ?? 999) - (errorOn(b.model, language) ?? 999)
    );
  });
  return compatible[0]?.info;
};

/** The requested model for each language, when there is a compatible assignment. */
export const assignmentsFor = (
  settings: AppSettings | null,
  models: ModelInfo[],
): Record<string, string | null> => {
  const byId = new Map(models.map((m) => [m.id, m]));
  const selected = byId.get(settings?.selected_model ?? "");
  const defaultModel = selected ? toKalimaModel(selected) : null;

  return Object.fromEntries(
    (settings?.spoken_languages ?? []).map((language) => {
      const id = settings?.language_models?.[languageIdentity(language)];
      const own = id ? byId.get(id) : undefined;
      if (own && covers(toKalimaModel(own), language)) {
        return [language, own.id];
      }
      if (defaultModel && covers(defaultModel, language)) {
        return [language, defaultModel.id];
      }
      const ready = bestDownloadedModelFor(language, settings, models);
      return [language, ready ? ready.id : null];
    }),
  );
};

/** Automatic detection (`selected_language` "auto") or a fixed language. */
export const isAutomatic = (settings: AppSettings | null) =>
  (settings?.selected_language ?? "auto") === "auto";
