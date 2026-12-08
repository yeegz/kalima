import React, { useEffect, useState } from "react";
import { KalimaBar } from "../../shared/KalimaBar";

/** Whether the system asks for less motion; follows changes live. */
export const usePrefersReducedMotion = () => {
  const query = "(prefers-reduced-motion: reduce)";
  const [reduce, setReduce] = useState(
    () => typeof matchMedia === "function" && matchMedia(query).matches,
  );
  useEffect(() => {
    if (typeof matchMedia !== "function") return;
    const list = matchMedia(query);
    const on = () => setReduce(list.matches);
    list.addEventListener("change", on);
    return () => list.removeEventListener("change", on);
  }, []);
  return reduce;
};

/**
 * The pill as it looks in a take, drawn still: where the words go, the
 * writing style (with its key, when it has one), and the bar. `flash` replays
 * the style chip's pop when it changes.
 */
export const PillChips: React.FC<{
  app: string;
  icon?: string;
  style: string;
  keyHint?: string;
  /** The page's icon stands in a plate when there's no app icon. */
  plate?: React.ReactNode;
  className?: string;
}> = ({ app, icon, style, keyHint, plate, className = "" }) => (
  <div className={`gd-pill ${className}`}>
    <div className="gd-chips">
      <span className="gd-chip gd-dest">
        {icon ? (
          <img src={icon} alt="" width={16} height={16} />
        ) : (
          <span className="gd-plate">{plate}</span>
        )}
        <span className="gd-dest-name">{app}</span>
      </span>
      <span className="gd-chip gd-style">
        {keyHint && <span className="gd-key">{keyHint}</span>}
        <span key={style} className="gd-style-name">
          {style}
        </span>
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
          <path
            d="M2 3.5 L5 6.5 L8 3.5"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.4"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        </svg>
      </span>
    </div>
    <div className="gd-bar">
      <KalimaBar phase="talk" still level={() => 0} />
    </div>
  </div>
);
