/**
 * The full language registry (7,037 distinct app codes from
 * docs/study/06-language-registry.json, slimmed by
 * scripts/build-kalima-language-data.py) for the Languages sheet's search.
 * Loaded on first use so it stays out of the main bundle.
 */
import { useEffect, useState } from "react";

export interface RegistryLanguage {
  /** The app's code (`en`, `ar`, `yue`, `arz`). */
  code: string;
  /** English name. */
  en: string;
  /** Name in the language itself; empty when the registry has none. */
  native: string;
  /**
   * 1: a catalog model hears it; 2: only Omnilingual (not graded on a Mac
   * yet); 3 and 4: no model yet; 5: unknown.
   */
  tier: number;
  /** Catalog id of the best local model (tier 1), or empty. */
  model: string;
  /** The closest language a model hears, when none hears this one. */
  fallback: string;
}

type Row = [string, string, string, number, string, string];

let loading: Promise<RegistryLanguage[]> | null = null;

export const loadRegistry = (): Promise<RegistryLanguage[]> =>
  (loading ??= import("./registry.json").then((m) =>
    (m.default as Row[]).map(([code, en, native, tier, model, fallback]) => ({
      code,
      en,
      native,
      tier,
      model,
      fallback,
    })),
  ));

/** The registry, or null while it loads. */
export const useRegistry = (): RegistryLanguage[] | null => {
  const [registry, setRegistry] = useState<RegistryLanguage[] | null>(null);
  useEffect(() => {
    let live = true;
    loadRegistry()
      .then((r) => live && setRegistry(r))
      .catch(() => live && setRegistry([]));
    return () => {
      live = false;
    };
  }, []);
  return registry;
};
