import { showHUD } from "@raycast/api";
import { startKalima } from "./kalima";

export default async function Command() {
  try {
    await startKalima("--toggle-transcription");
    await showHUD("Toggled Kalima dictation");
  } catch (err) {
    await showHUD(
      `Kalima error: ${err instanceof Error ? err.message : String(err)}`,
    );
  }
}
