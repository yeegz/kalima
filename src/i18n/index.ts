import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import { locale } from "@tauri-apps/plugin-os";
import { LANGUAGE_METADATA } from "./languages";
import { fillPlurals } from "./plurals";
import { commands, type ChineseScript } from "@/bindings";
import {
  getLanguageDirection,
  updateDocumentDirection,
  updateDocumentLanguage,
} from "@/lib/utils/rtl";

// Auto-discover translation files using Vite's glob import. Each locale has
// translation.json plus one file per Kalima feature (home.json, models.json…),
// all merged into the one "translation" namespace.
const localeModules = import.meta.glob<{ default: Record<string, unknown> }>(
  "./locales/*/*.json",
  { eager: true },
);

type Strings = Record<string, unknown>;
const isObject = (v: unknown): v is Strings =>
  !!v && typeof v === "object" && !Array.isArray(v);
const deepMerge = (dst: Strings, src: Strings): Strings => {
  for (const [k, v] of Object.entries(src)) {
    const cur = dst[k];
    if (isObject(v) && isObject(cur)) deepMerge(cur, v);
    else dst[k] = v;
  }
  return dst;
};

// Build resources from discovered locale files (translation.json first).
const resources: Record<string, { translation: Strings }> = {};
const ordered = Object.entries(localeModules).sort(([a], [b]) =>
  a.endsWith("/translation.json") === b.endsWith("/translation.json")
    ? a.localeCompare(b)
    : a.endsWith("/translation.json")
      ? -1
      : 1,
);
for (const [path, module] of ordered) {
  const langCode = path.match(/\.\/locales\/([^/]+)\/[^/]+\.json/)?.[1];
  if (!langCode) continue;
  resources[langCode] ??= { translation: {} };
  deepMerge(resources[langCode].translation, structuredClone(module.default));
}
for (const [lang, { translation }] of Object.entries(resources))
  fillPlurals(translation, lang);

// Build supported languages list from discovered locales + metadata
export const SUPPORTED_LANGUAGES = Object.keys(resources)
  .map((code) => {
    const meta = LANGUAGE_METADATA[code];
    if (!meta) {
      console.warn(`Missing metadata for locale "${code}" in languages.ts`);
      return { code, name: code, nativeName: code, priority: undefined };
    }
    return {
      code,
      name: meta.name,
      nativeName: meta.nativeName,
      priority: meta.priority,
    };
  })
  .sort((a, b) => {
    // Sort by priority first (lower = higher), then alphabetically
    if (a.priority !== undefined && b.priority !== undefined) {
      return a.priority - b.priority;
    }
    if (a.priority !== undefined) return -1;
    if (b.priority !== undefined) return 1;
    return a.name.localeCompare(b.name);
  });

export type SupportedLanguageCode = string;

// Check if a language code is supported
export const getSupportedLanguage = (
  langCode: string | null | undefined,
): SupportedLanguageCode | null => {
  if (!langCode) return null;

  const normalized = langCode.toLowerCase().replace(/_/g, "-");
  const subtags = normalized.split("-");
  const language = subtags[0];
  const isHant = subtags.includes("hant");
  const isHans = subtags.includes("hans");
  const isTraditionalRegion = ["tw", "hk", "mo"].some((region) =>
    subtags.includes(region),
  );

  // Try exact match first
  let supported = SUPPORTED_LANGUAGES.find(
    (lang) => lang.code.toLowerCase() === normalized,
  );
  if (!supported) {
    let fallback = language;
    if (language === "zh" && (isHant || (!isHans && isTraditionalRegion))) {
      fallback = "zh-tw";
    } else if (language === "yue") {
      // Cantonese uses Traditional Chinese unless explicitly tagged as Hans.
      fallback = isHans ? "zh" : "zh-tw";
    }
    supported = SUPPORTED_LANGUAGES.find(
      (lang) => lang.code.toLowerCase() === fallback,
    );
  }
  return supported ? supported.code : null;
};

/**
 * The menus that go with a main language, null when Kalima has none in it.
 * "zh" alone doesn't say which way Chinese is written: whoever has Traditional
 * menus, or writes Traditional, gets those.
 */
export const menusFor = (
  main: string,
  now: { menus?: string; script?: ChineseScript | null },
): SupportedLanguageCode | null =>
  main === "zh" &&
  (now.menus === "zh-TW" || now.script?.startsWith("traditional"))
    ? "zh-TW"
    : getSupportedLanguage(main);

// Initialize i18n with English as default
// Language will be synced from settings after init
i18n.use(initReactI18next).init({
  resources,
  lng: "en",
  fallbackLng: "en",
  interpolation: {
    escapeValue: false, // React already escapes values
  },
  react: {
    useSuspense: false, // Disable suspense for SSR compatibility
  },
});

// Sync language from app settings
export const syncLanguageFromSettings = async () => {
  try {
    const result = await commands.getAppSettings();
    if (result.status === "ok" && result.data.app_language) {
      const supported = getSupportedLanguage(result.data.app_language);
      if (supported && supported !== i18n.language) {
        await i18n.changeLanguage(supported);
      }
    } else {
      // Fall back to system locale detection if no saved preference
      const systemLocale = await locale();
      const supported = getSupportedLanguage(systemLocale);
      if (supported && supported !== i18n.language) {
        await i18n.changeLanguage(supported);
      }
    }
  } catch (e) {
    console.warn("Failed to sync language from settings:", e);
  }
};

// Run language sync on init
syncLanguageFromSettings();

// Listen for language changes to update HTML dir and lang attributes
i18n.on("languageChanged", (lng) => {
  const dir = getLanguageDirection(lng);
  updateDocumentDirection(dir);
  updateDocumentLanguage(lng);
});

// Re-export RTL utilities for convenience
export { getLanguageDirection, isRTLLanguage } from "@/lib/utils/rtl";

export default i18n;
