import React from "react";

interface ProgressLineProps {
  /** 0–1 */
  value: number;
  /** Pulse while waiting. */
  busy?: boolean;
  /** Height and placement classes. */
  className?: string;
}

/** A decorative progress line; put the accessible text beside it. */
export const ProgressLine: React.FC<ProgressLineProps> = ({
  value,
  busy = false,
  className = "h-[6px]",
}) => (
  <span
    aria-hidden="true"
    className={`block overflow-hidden rounded-full bg-line ${className}`}
  >
    {/* Full width, slid in from the start edge: compositor-only, round cap. */}
    <i
      className={`block h-full rounded-[inherit] bg-background-ui translate-x-[calc((var(--p)-1)*100%)] rtl:translate-x-[calc((1-var(--p))*100%)] transition-[translate] duration-(--dur-micro) ease-linear ${
        busy ? "animate-pulse motion-reduce:animate-none" : ""
      }`}
      style={
        {
          "--p": Math.min(1, Math.max(0, value)).toFixed(3),
        } as React.CSSProperties
      }
    />
  </span>
);
