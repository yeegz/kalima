import { useModelStore } from "@/stores/modelStore";
import { useOnboardingStore } from "./onboardingStore";
import type { useOnboardingModels } from "./useOnboardingModels";

type Models = ReturnType<typeof useOnboardingModels>;

/**
 * Cancel the previous pick's download and start this one unless it's on disk.
 * False when the app doesn't offer the model.
 */
export const downloadPick = (
  models: Models,
  id: string,
  downloadId: string | null,
): boolean => {
  const model = models.offered.find((m) => m.id === id);
  const info = model && models.infoFor(model);
  if (!model || !info) return false;
  const previous = models.offered.find((m) => m.id === downloadId);
  const previousInfo = previous && models.infoFor(previous);
  // It may have become the one for a single language.
  const { languages, languageModels } = useOnboardingStore.getState();
  const stillWanted = languages.some((c) => languageModels[c] === downloadId);
  if (
    previousInfo &&
    !stillWanted &&
    previousInfo.id !== info.id &&
    models.downloadState(previous).state === "downloading"
  )
    useModelStore.getState().cancelDownload(previousInfo.id);
  // Whatever stopped it before: a pause, a failure, or Kalima closing.
  const { state } = models.downloadState(model);
  if (!info.is_downloaded && state !== "downloading" && state !== "checking")
    models.startDownload(model);
  return true;
};
