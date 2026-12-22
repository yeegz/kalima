import React from "react";
import {
  ACTION_GLYPHS,
  NAV_GLYPHS,
  type ActionGlyphName,
  type NavGlyphName,
} from "./glyphs";

/**
 * A sidebar glyph from the board: outlined, or filled with the inner mark cut
 * out in the sidebar tint when its item is selected.
 */
export const NavGlyph: React.FC<{
  name: NavGlyphName;
  on?: boolean;
  className?: string;
}> = ({ name, on = false, className = "gi" }) => {
  const g: { b: string; i?: string; o?: string } = NAV_GLYPHS[name];
  return (
    <svg className={className} viewBox="0 0 16 16" aria-hidden="true">
      <path d={g.b} fill={on ? "currentColor" : "none"} />
      {g.i && <path d={g.i} stroke={on ? "var(--navCut)" : "currentColor"} />}
      {g.o && <path d={g.o} />}
    </svg>
  );
};

/** A 14 px single-stroke action glyph from the board (copy, search, play…). */
export const ActionGlyph: React.FC<{
  name: ActionGlyphName;
  className?: string;
  style?: React.CSSProperties;
}> = ({ name, className = "ai", style }) => (
  <svg
    className={className}
    viewBox="0 0 16 16"
    aria-hidden="true"
    style={style}
  >
    <path d={ACTION_GLYPHS[name]} />
  </svg>
);
