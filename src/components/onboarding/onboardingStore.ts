import { create } from "zustand";
import {
  CHINESE_SCRIPTS,
  suggestedLanguages,
  suggestedScript,
  type ChineseScriptChoice,
} from "@/lib/utils/languageSuggestions";

/** The flow's steps; the model and the languages are sheets over Welcome. */
export type OnboardingStep =
  | "welcome"
  | "permissions"
  | "shortcut"
  | "try"
  | "tidy"
  | "guide"
  | "done";

export const STEP_ORDER: OnboardingStep[] = [
  "welcome",
  "permissions",
  "shortcut",
  "try",
  "tidy",
  "guide",
  "done",
];

/** Steps from before the five-step flow, mapped to where they now live. */
const OLD_STEPS: Record<string, OnboardingStep> = {
  model: "welcome",
  demo: "shortcut",
};

/** How someone speaks a language: dialect, accent (region) and script codes; "" is the default. */
export interface Speak {
  d?: string;
  r?: string;
  s?: string;
}

/** Automatic: Kalima hears the language. Manual: the main language until you switch. */
export type Detection = "auto" | "manual";

/** What the flow remembers between screens, and across a relaunch. */
interface Persisted {
  step: OnboardingStep;
  /** Spoken languages (codes), in the order they were picked. */
  languages: string[];
  script: ChineseScriptChoice;
  /** The selected model (catalog id); null means the recommendation. */
  modelId: string | null;
  /** A model picked from the full list: it stays on Model as a fourth row. */
  extraModelId: string | null;
  /** A model for one language only (code → catalog id); the rest use modelId. */
  languageModels: Record<string, string>;
  /** The model being downloaded, or already on disk (catalog id). */
  downloadId: string | null;
  /** Back after the Accessibility relaunch: Permissions says so. */
  welcomeBack: boolean;
  /** Which ways of using the shortcut they've done for real (Try it). */
  lessons: { hold: boolean; tap: boolean };
  /** Set when All set's panel jumps back to a screen; continuing returns here. */
  returnTo: OnboardingStep | null;
  /** Start Handy at login: set on All set, saved when they finish. */
  atLogin: boolean;
  /** How you speak, per language code (Languages sheet). */
  speak: Record<string, Speak>;
  detection: Detection;
  /** The download was paused on purpose (its partial file stays). */
  downloadPaused: boolean;
  /** "Tidy up my words": their answer, or null before they give one. */
  tidy: boolean | null;
}

interface OnboardingState extends Persisted {
  /** Debug preview: no permission prompts, downloads or setting writes. */
  preview: boolean;
  /** The download of `downloadId` stopped (failed, or cut off by a quit). */
  downloadFailed: boolean;

  set: (patch: Partial<Persisted & { downloadFailed: boolean }>) => void;
  setLessons: (patch: Partial<{ hold: boolean; tap: boolean }>) => void;
  /** Start over (a new person, or a preview). */
  reset: (preview: boolean) => void;
}

const STORAGE_KEY = "kalima.onboarding";

const fresh = (): Persisted => ({
  step: "welcome",
  languages: suggestedLanguages(),
  script: suggestedScript(),
  modelId: null,
  extraModelId: null,
  languageModels: {},
  downloadId: null,
  welcomeBack: false,
  lessons: { hold: false, tap: false },
  returnTo: null,
  atLogin: true,
  speak: {},
  detection: "auto",
  downloadPaused: false,
  tidy: null,
});

const isStringList = (v: unknown): v is string[] =>
  Array.isArray(v) && v.every((x) => typeof x === "string");

/** Saved progress, field by field: anything malformed starts fresh. */
const load = (): Persisted => {
  const base = fresh();
  try {
    const saved: unknown = JSON.parse(
      localStorage.getItem(STORAGE_KEY) ?? "null",
    );
    if (!saved || typeof saved !== "object") return base;
    const fields = saved as Record<string, unknown>;
    const pick = <K extends keyof Persisted>(
      key: K,
      ok: (v: unknown) => boolean,
    ): Persisted[K] =>
      ok(fields[key]) ? (fields[key] as Persisted[K]) : base[key];
    const isId = (v: unknown) => v === null || typeof v === "string";
    const isBool = (v: unknown) => typeof v === "boolean";
    const welcomeBack = pick("welcomeBack", isBool);
    // Only resume mid-flow when returning from macOS Accessibility relaunch;
    // otherwise always start on Welcome so the user picks languages first.
    const step: OnboardingStep = welcomeBack ? "permissions" : "welcome";
    return {
      step,
      languages: pick("languages", isStringList),
      script: pick("script", (v) => CHINESE_SCRIPTS.some((c) => c.id === v)),
      modelId: pick("modelId", isId),
      extraModelId: pick("extraModelId", isId),
      languageModels: pick(
        "languageModels",
        (v) =>
          !!v &&
          typeof v === "object" &&
          !Array.isArray(v) &&
          Object.values(v).every((x) => typeof x === "string"),
      ),
      downloadId: pick("downloadId", isId),
      welcomeBack,
      returnTo: pick(
        "returnTo",
        (v) => v === null || STEP_ORDER.includes(v as OnboardingStep),
      ),
      atLogin: pick("atLogin", isBool),
      speak: pick(
        "speak",
        (v) =>
          !!v &&
          typeof v === "object" &&
          !Array.isArray(v) &&
          Object.values(v).every((x) => !!x && typeof x === "object"),
      ),
      detection: pick("detection", (v) => v === "auto" || v === "manual"),
      downloadPaused: pick("downloadPaused", isBool),
      tidy: pick("tidy", (v) => v === null || isBool(v)),
      lessons: pick(
        "lessons",
        (v) =>
          !!v &&
          typeof v === "object" &&
          isBool((v as Persisted["lessons"]).hold) &&
          isBool((v as Persisted["lessons"]).tap),
      ),
    };
  } catch {
    return base;
  }
};

const save = (state: OnboardingState) => {
  if (state.preview) return;
  const persisted: Persisted = {
    step: state.step,
    languages: state.languages,
    script: state.script,
    modelId: state.modelId,
    extraModelId: state.extraModelId,
    languageModels: state.languageModels,
    downloadId: state.downloadId,
    welcomeBack: state.welcomeBack,
    lessons: state.lessons,
    returnTo: state.returnTo,
    atLogin: state.atLogin,
    speak: state.speak,
    detection: state.detection,
    downloadPaused: state.downloadPaused,
    tidy: state.tidy,
  };
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(persisted));
  } catch {
    // localStorage unavailable: a relaunch starts over, nothing worse
  }
};

/** Forget the flow (it's done, or starting over), saved and in memory. */
export const clearOnboardingProgress = () => {
  try {
    localStorage.removeItem(STORAGE_KEY);
  } catch {
    // ignore
  }
  useOnboardingStore.getState().reset(false);
};

export const useOnboardingStore = create<OnboardingState>()((set, get) => ({
  ...load(),
  preview: false,
  downloadFailed: false,

  set: (patch) => {
    set(patch);
    save(get());
  },
  setLessons: (patch) => {
    set({ lessons: { ...get().lessons, ...patch } });
    save(get());
  },
  reset: (preview) => {
    set({ ...(preview ? fresh() : load()), preview, downloadFailed: false });
  },
}));
