import { showHUD } from "@raycast/api";
import { runKalima } from "./kalima";

export default async function Command() {
  try {
    await runKalima(["--toggle-transcription"]);
    await showHUD("Toggled Kalima dictation");
  } catch (err) {
    await showHUD(
      `Kalima error: ${err instanceof Error ? err.message : String(err)}`,
    );
  }
}
