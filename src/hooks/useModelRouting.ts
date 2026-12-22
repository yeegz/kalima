import { useCallback, useMemo } from "react";
import { commands } from "@/bindings";
import i18n from "@/i18n";
import { notify } from "@/stores/noticeStore";
import { useSettings } from "@/hooks/useSettings";
import { useModelStore } from "@/stores/modelStore";
import { languageList } from "@/lib/constants/languages";
import {
  appModelFor,
  assignmentsFor,
  downloadPhase,
  isAutomatic,
  listedModels,
  pickFor,
  toKalimaModel,
  type DownloadPhase,
  type KalimaModel,
} from "@/lib/models/kalimaModels";

const failed = (key = "models.errors.assignFailed") =>
  notify({ title: i18n.t(key) });

/**
 * Which model each of your languages uses, every model's download state,
 * and the actions that change them. Shared by the Models page, Settings ›
 * Languages and Home's model notice, so all three always agree.
 */
export const useModelRouting = () => {
  const { settings, refreshSettings } = useSettings();
  const models = useModelStore((s) => s.models);
  const downloadingModels = useModelStore((s) => s.downloadingModels);
  const downloadProgress = useModelStore((s) => s.downloadProgress);
  const storeDownload = useModelStore((s) => s.downloadModel);
  const cancelDownload = useModelStore((s) => s.cancelDownload);
  const deleteModel = useModelStore((s) => s.deleteModel);

  const languages = useMemo(
    () => settings?.spoken_languages ?? [],
    [settings?.spoken_languages],
  );
  const assignments = useMemo(
    () => assignmentsFor(settings, models),
    [settings, models],
  );
  const listed = useMemo(
    () => listedModels(models, assignments),
    [models, assignments],
  );
  const byId = useMemo(() => {
    const map = new Map<string, KalimaModel>(listed.map((m) => [m.id, m]));
    for (const info of models)
      if (!map.has(info.id)) map.set(info.id, toKalimaModel(info));
    return map;
  }, [listed, models]);

  const targets = useMemo(
    () =>
      Object.fromEntries(
        languages.map((code) => [
          code,
          assignments[code] ?? appModelFor(models, pickFor([code]))?.id ?? null,
        ]),
      ),
    [assignments, languages, models],
  );

  const phaseOf = useCallback(
    (id: string): DownloadPhase =>
      downloadPhase(byId.get(id)?.info, {
        downloadingModels,
        downloadProgress,
      }),
    [byId, downloadingModels, downloadProgress],
  );

  /** Your languages that use this model. */
  const languagesOf = useCallback(
    (id: string) => languages.filter((l) => assignments[l] === id),
    [languages, assignments],
  );

  const setLanguageModel = useCallback(
    async (language: string, modelId: string | null) => {
      try {
        const result = await commands.setLanguageModel(language, modelId);
        if (result.status === "error") failed();
        await refreshSettings();
      } catch {
        failed();
      }
    },
    [refreshSettings],
  );

  const assignToAll = useCallback(
    async (modelId: string) => {
      try {
        const result = await commands.setModelForAllLanguages(modelId);
        if (result.status === "error") failed();
        else if (result.data.length)
          notify({
            title: i18n.t("models.notice.skipped", {
              model: byId.get(modelId)?.name ?? modelId,
              languages: languageList(result.data, i18n.language),
            }),
          });
        await refreshSettings();
      } catch {
        failed();
      }
    },
    [byId, refreshSettings],
  );

  const download = useCallback(
    async (modelId: string) => {
      const pending = languages.filter(
        (code) => assignments[code] == null && targets[code] === modelId,
      );
      try {
        for (const code of pending) {
          const result = await commands.setLanguageModel(code, modelId);
          if (result.status === "error") failed();
        }
        if (pending.length) await refreshSettings();
      } catch {
        failed();
      }
      return storeDownload(modelId);
    },
    [assignments, languages, targets, refreshSettings, storeDownload],
  );

  const pause = useCallback(
    async (modelId: string) => {
      if (!(await cancelDownload(modelId))) failed("models.errors.pauseFailed");
    },
    [cancelDownload],
  );

  const remove = useCallback(
    async (modelId: string) => {
      if (!(await deleteModel(modelId))) {
        failed("models.errors.removeFailed");
      } else {
        await refreshSettings();
      }
    },
    [deleteModel, refreshSettings],
  );

  return {
    settings,
    models,
    listed,
    byId,
    languages,
    assignments,
    targets,
    automatic: isAutomatic(settings),
    phaseOf,
    languagesOf,
    setLanguageModel,
    assignToAll,
    download,
    pause,
    resume: storeDownload,
    remove,
    refreshSettings,
  };
};
