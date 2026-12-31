import { useModelStore } from "@/stores/modelStore";
import { useModelCatalog } from "@/hooks/useModelCatalog";
import {
  CURATED_ASR,
  speaksAll,
  type CatalogModel,
} from "@/lib/models/catalog";
import {
  downloadStateOf,
  type DownloadState as StoreDownloadState,
} from "@/lib/models/downloadState";
import { useOnboardingStore } from "./onboardingStore";

/** The store's states, plus a download paused on purpose (its part stays on disk). */
export type DownloadState =
  | StoreDownloadState
  | { state: "paused"; progress: number };

/** The shared model catalog, plus onboarding's downloads (which can fail or pause). */
export const useOnboardingModels = (languages: string[]) => {
  // A language no model hears must not take the choice away from the others.
  const known = languages.filter((code) =>
    CURATED_ASR.some((m) => speaksAll(m, [code])),
  );
  // Grades need a language; Welcome never continues without one.
  const heard = known.length ? known : ["en"];
  const models = useModelCatalog(heard);
  const sources = {
    models: useModelStore((s) => s.models),
    downloadingModels: useModelStore((s) => s.downloadingModels),
    verifyingModels: useModelStore((s) => s.verifyingModels),
    downloadProgress: useModelStore((s) => s.downloadProgress),
  };
  const download = useModelStore((s) => s.downloadModel);
  const cancel = useModelStore((s) => s.cancelDownload);
  const failedId = useOnboardingStore((s) =>
    s.downloadFailed ? s.downloadId : null,
  );
  const pausedId = useOnboardingStore((s) =>
    s.downloadPaused ? s.downloadId : null,
  );

  const downloadState = (model: CatalogModel | undefined): DownloadState => {
    const info = model && models.infoFor(model);
    if (!info) return { state: "none" };
    const s = downloadStateOf(sources, info.id);
    if (s.state !== "none") return s;
    if (model.id === pausedId) {
      const total = info.size_mb * 1024 * 1024;
      return {
        state: "paused",
        progress: total > 0 ? Math.min(0.99, info.partial_size / total) : 0,
      };
    }
    return model.id === failedId ? { state: "failed" } : s;
  };

  /** Download a model; if it stops while it's still the pick, say so. */
  const startDownload = (model: CatalogModel) => {
    const info = models.infoFor(model);
    if (!info) return;
    useOnboardingStore
      .getState()
      .set({ downloadFailed: false, downloadPaused: false });
    download(info.id).then((ok) => {
      const onboarding = useOnboardingStore.getState();
      const done = useModelStore
        .getState()
        .models.some((m) => m.id === info.id && m.is_downloaded);
      if (
        !ok &&
        !done &&
        !onboarding.downloadPaused &&
        onboarding.downloadId === model.id
      )
        onboarding.set({ downloadFailed: true });
    });
  };

  /** Stop the download, keeping what's on disk so Resume picks up there. */
  const pauseDownload = (model: CatalogModel) => {
    const info = models.infoFor(model);
    if (!info) return;
    useOnboardingStore.getState().set({ downloadPaused: true });
    cancel(info.id);
  };

  // Always one of the picks for these languages: one that's here already, or
  // the recommended one. Never whatever happens to be on disk.
  const suggested =
    models.picks.find((p) => models.infoFor(p.model)?.is_downloaded)?.model ??
    models.picks[0]?.model ??
    models.offered[0];

  return {
    ...models,
    /** The languages to choose a model for: those one can hear. */
    heard,
    suggested,
    downloadState,
    startDownload,
    pauseDownload,
  };
};
