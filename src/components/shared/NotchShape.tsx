import React, { useCallback, useLayoutEffect, useRef, useState } from "react";
import { sideNeeded } from "@/lib/utils/look";
import "./notch.css";

/** Where the bar grows out of the notch: Kalima's own black, continued. */
export type NotchMode =
  /** Behind the notch, or gone where one was only drawn. */
  | "folded"
  /** Kept on screen: a lip under the notch. */
  | "rest"
  | "open";

/** The bars in it: a row this small has room for six. */
export const NOTCH_BARS = 6;
/** The app and the bars keep to the outside, however far the notch reaches. */
const EDGE = 25;
/** The least that holds a line of words under the notch. */
const LEAST = 280;
/** The row beside the notch, where the notch itself is shallower. */
const ROW = 30;
const LIP = 7;
/** Nothing to hang the lip from. */
const LONE_LIP = { w: 110, h: 10 };

/**
 * The dictation bar as the notch, grown. One black shape holds everything: the
 * app and the bars beside the notch, and what there is to say under it. It is
 * as tall as what is in it, so a line, a menu or live words make it grow, and
 * it goes back into the notch when the take is over.
 */
export const NotchShape: React.FC<
  Omit<React.HTMLAttributes<HTMLDivElement>, "children"> & {
    /** The notch's width and height. */
    notch: [number, number];
    /** The screen has no notch: this is the whole of it. */
    drawn: boolean;
    mode: NotchMode;
    /** `--bar-size`: 1 is Kalima's own. */
    size?: number;
    /** How far it reaches past each side of the notch. */
    side?: number;
    /** Room for live words. */
    wide?: boolean;
    lead: React.ReactNode;
    trail: React.ReactNode;
    /** Under the notch. What is leaving is marked `data-out` and takes no room. */
    children?: React.ReactNode;
  }
> = ({
  notch: [w, h],
  drawn,
  mode: goal,
  size = 1,
  side = 48,
  wide = false,
  lead,
  trail,
  children,
  ...rest
}) => {
  const inside = useRef<HTMLDivElement>(null);
  const [below, setBelow] = useState(0);
  // It is put on the page as a take begins. Unless it has been the notch
  // first, there is nothing for it to grow out of, and it would cut in.
  const [born, setBorn] = useState(false);
  useLayoutEffect(() => {
    void inside.current?.offsetWidth;
    setBorn(true);
  }, []);
  const measure = useCallback(() => {
    let height = 0;
    for (const part of inside.current?.children ?? [])
      if (part instanceof HTMLElement && !part.dataset.out)
        height += part.offsetHeight;
    setBelow(height);
  }, []);
  // What is in it comes, goes and is marked as leaving with a render; words
  // wrap onto a new line without one.
  useLayoutEffect(measure);
  useLayoutEffect(() => {
    const seen = new ResizeObserver(measure);
    if (inside.current) seen.observe(inside.current);
    return () => seen.disconnect();
  }, [measure]);

  const mode = born ? goal : "folded";
  const row = Math.max(h, ROW);
  const ear = Math.max(side, sideNeeded(size));
  // Only as wide as it has to be: words under the notch need more than the row.
  const width = Math.max(w + 2 * ear, wide && below ? 330 : below ? LEAST : 0);
  const box =
    mode === "open"
      ? { width, height: row + below }
      : mode === "rest"
        ? drawn
          ? { width: LONE_LIP.w, height: LONE_LIP.h }
          : { width: w, height: h + LIP }
        : drawn
          ? { width: w * 0.7, height: 0 }
          : { width: w, height: h };
  return (
    <div
      {...rest}
      className={`nt ${rest.className ?? ""}`}
      data-mode={mode}
      data-tall={below > 0 || undefined}
      style={
        {
          ...box,
          "--nt-width": `${width}px`,
          "--nt-row": `${row}px`,
          "--nt-gap": `${w}px`,
          "--nt-inner": `${Math.max(0, (width - w) / 2 - 2 * Math.min(EDGE * Math.max(1, size), (width - w) / 4))}px`,
          ...rest.style,
        } as React.CSSProperties
      }
    >
      <div className="nt-clip">
        <div className="nt-in">
          <div className="nt-row">
            <div className="nt-ear nt-app">{lead}</div>
            <span className="nt-gap" />
            <div className="nt-ear nt-bars">{trail}</div>
          </div>
          <div className="nt-below" ref={inside}>
            {children}
          </div>
        </div>
        <span className="nt-lip" aria-hidden="true" />
      </div>
    </div>
  );
};
