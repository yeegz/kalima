import { commands } from "@/bindings";
import { LANGUAGE_DETECTION_MODEL, modelFile } from "@handy-computer/models";
import { BYTES_PER_MB, formatModelSize } from "@/lib/utils/format";
import { useHelperDownload } from "./useHelperDownload";

/** Download id of the language detector (`LANGUAGE_DETECTOR_ID` in Rust). */
export const LANGUAGE_DETECTOR_ID = "language-detector";

/** The size of the detector file the backend fetches. */
export const LANGUAGE_DETECTOR_SIZE = formatModelSize(
  modelFile(LANGUAGE_DETECTION_MODEL).size / BYTES_PER_MB,
);

/** The language detector's download state, shared everywhere it's offered. */
export const useLanguageDetector = () =>
  useHelperDownload(
    LANGUAGE_DETECTOR_ID,
    commands.isLanguageDetectorDownloaded,
    commands.downloadLanguageDetector,
  );
