import assert from "node:assert/strict";
import type { AppSettings, ModelInfo } from "@/bindings";
import { assignmentsFor, bestDownloadedModelFor } from "./kalimaModels";

const settings = {
  spoken_languages: ["en", "ar", "zh"],
  selected_model: "english",
  language_models: { ar: "arabic" },
} as AppSettings;
const models = [
  {
    id: "english",
    name: "English ASR",
    supported_languages: ["en"],
    is_downloaded: true,
    size_mb: 100,
  },
  {
    id: "arabic",
    name: "Arabic ASR",
    supported_languages: ["ar"],
    is_downloaded: true,
    size_mb: 100,
  },
] as ModelInfo[];

assert.deepEqual(assignmentsFor(settings, models), {
  en: "english",
  ar: "arabic",
  zh: null,
});

// When a downloaded multilingual model is already active for other languages,
// adding a newly covered language (e.g. Russian) equips it immediately instead
// of falling back to an incompatible selected_model or requiring a new download.
const multiSettings = {
  spoken_languages: ["en", "ar", "ru"],
  selected_model: "arabic",
  language_models: { en: "multi", ar: "multi" },
} as AppSettings;
const multiModels = [
  ...models,
  {
    id: "multi",
    name: "Multilingual ASR",
    supported_languages: ["en", "ar", "ru", "fr"],
    is_downloaded: true,
    size_mb: 2000,
  },
  {
    id: "russian-only",
    name: "Russian Only ASR",
    supported_languages: ["ru"],
    is_downloaded: false,
    size_mb: 500,
  },
] as ModelInfo[];

assert.equal(
  bestDownloadedModelFor("ru", multiSettings, multiModels)?.id,
  "multi",
);
assert.equal(
  bestDownloadedModelFor("fr", multiSettings, multiModels)?.id,
  "multi",
);
assert.equal(
  bestDownloadedModelFor("ja", multiSettings, multiModels),
  undefined,
);
assert.deepEqual(assignmentsFor(multiSettings, multiModels), {
  en: "multi",
  ar: "multi",
  ru: "multi",
});
