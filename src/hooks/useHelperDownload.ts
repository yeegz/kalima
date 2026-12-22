import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { useModelStore } from "@/stores/modelStore";

/**
 * The download of a model that helps rather than transcribes, tracked under
 * `id` like any model's. `check` and `fetch` are its backend commands.
 */
export const useHelperDownload = (
  id: string,
  check: () => Promise<boolean>,
  fetch: () => Promise<unknown>,
) => {
  const [downloaded, setDownloaded] = useState<boolean | null>(null);
  const [starting, setStarting] = useState(false);
  const progress = useModelStore((state) => state.downloadProgress[id]);

  const refresh = useCallback(() => check().then(setDownloaded), [check]);

  useEffect(() => {
    refresh();
    // A model download can bring the detector along, so any completion
    // may change it.
    const unlisten = listen("model-download-complete", refresh);
    return () => {
      unlisten.then((stop) => stop());
    };
  }, [refresh]);

  const download = useCallback(async () => {
    setStarting(true);
    try {
      // Failure notices come from the model store's download-failed listener.
      await fetch();
    } finally {
      setStarting(false);
    }
    await refresh();
  }, [fetch, refresh]);

  // Stops at once in the UI; the next download resumes where this one ended.
  const cancel = useCallback(() => {
    setStarting(false);
    return useModelStore.getState().cancelDownload(id);
  }, [id]);

  return {
    downloaded,
    downloading: starting || progress !== undefined,
    percent: Math.round(progress?.percentage ?? 0),
    download,
    cancel,
  };
};
