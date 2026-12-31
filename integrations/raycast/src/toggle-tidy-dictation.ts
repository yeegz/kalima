import { showHUD } from "@raycast/api";
import { startKalima } from "./kalima";

export default async function Command() {
  try {
    await startKalima("--toggle-post-process");
    await showHUD("Toggled Kalima dictation (Tidy Up)");
  } catch (err) {
    await showHUD(
      `Kalima error: ${err instanceof Error ? err.message : String(err)}`,
    );
  }
}
