import React from "react";

/**
 * Where words are still to come: lines in their place, at their size. They
 * hold still; light passes over them once each time `beat` changes, which is
 * when more of the recording has been read.
 */
export const Bones: React.FC<{
  /** The width of each line, in percent. */
  lines: number[];
  beat?: number;
  className?: string;
}> = ({ lines, beat = 0, className = "" }) => (
  <span className={`k-bones ${className}`} aria-hidden="true">
    {lines.map((width, i) => (
      <span key={i} className="k-bone" style={{ width: `${width}%` }}>
        <span key={beat} style={{ "--i": i } as React.CSSProperties} />
      </span>
    ))}
  </span>
);
