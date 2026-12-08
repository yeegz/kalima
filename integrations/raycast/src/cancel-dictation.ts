import { showHUD } from "@raycast/api";
import { runKalima } from "./kalima";

export default async function Command() {
  try {
    await runKalima(["--cancel"]);
    await showHUD("Cancelled Kalima dictation");
  } catch (err) {
    await showHUD(
      `Kalima error: ${err instanceof Error ? err.message : String(err)}`,
    );
  }
}
