import type { ReaderState } from "@/bindings";

/** The id of the script being read out, if one is. */
export const runningId = ({
  open,
  closing,
  id,
}: Pick<ReaderState, "open" | "closing" | "id">): string | null =>
  open && !closing ? id : null;
