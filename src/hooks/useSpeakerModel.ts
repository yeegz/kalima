import { commands } from "@/bindings";
import { BYTES_PER_MB, formatModelSize } from "@/lib/utils/format";
import { useHelperDownload } from "./useHelperDownload";

/** Download id of the model that tells voices apart (`SPEAKER_MODEL_ID` in Rust). */
export const SPEAKER_MODEL_ID = "speaker-model";

/** Its size, as in `SPEAKER_MODEL` in Rust. */
export const SPEAKER_MODEL_SIZE = formatModelSize(108_664_384 / BYTES_PER_MB);

/**
 * The model that tells voices apart. It comes with Kalima; only a build made
 * without it downloads it.
 */
export const useSpeakerModel = () =>
  useHelperDownload(
    SPEAKER_MODEL_ID,
    commands.isSpeakerModelDownloaded,
    commands.downloadSpeakerModel,
  );
