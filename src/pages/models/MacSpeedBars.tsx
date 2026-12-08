import React from "react";
import { speedBars } from "@/lib/models/rating";

/** Five bars for speed on the Mac (board `.speed`); faint when not measured. */
export const MacSpeedBars: React.FC<{ seconds: number | null }> = ({
  seconds,
}) => (
  <span className="speed" aria-hidden="true">
    {speedBars(seconds).map((b, i) => (
      <i key={i} style={{ height: b.height, opacity: b.on ? 1 : 0.18 }} />
    ))}
  </span>
);
