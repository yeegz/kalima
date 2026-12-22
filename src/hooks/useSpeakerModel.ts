import { commands } from "@/bindings";
import { ALL_MODELS, modelFile } from "@handy-computer/models";
import { BYTES_PER_MB, formatModelSize } from "@/lib/utils/format";
import { useHelperDownload } from "./useHelperDownload";

/** Download id of the model that tells voices apart (`SPEAKER_MODEL_ID` in Rust). */
export const SPEAKER_MODEL_ID = "speaker-model";

// The catalog's one model for this, which the backend looks up the same way.
const model = ALL_MODELS.find((m) => m.role === "diarize");

/** The size of the file the backend fetches. */
export const SPEAKER_MODEL_SIZE = model
  ? formatModelSize(modelFile(model).size / BYTES_PER_MB)
  : "";

/** The download of the model that tells voices apart. */
export const useSpeakerModel = () =>
  useHelperDownload(
    SPEAKER_MODEL_ID,
    commands.isSpeakerModelDownloaded,
    commands.downloadSpeakerModel,
  );
