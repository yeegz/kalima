import assert from "node:assert/strict";
import type { AppSettings, ModelInfo } from "@/bindings";
import { assignmentsFor } from "./kalimaModels";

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
    size_mb: 100,
  },
  {
    id: "arabic",
    name: "Arabic ASR",
    supported_languages: ["ar"],
    size_mb: 100,
  },
] as ModelInfo[];

assert.deepEqual(assignmentsFor(settings, models), {
  en: "english",
  ar: "arabic",
  zh: null,
});
