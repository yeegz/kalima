import React from "react";

/** The onboarding board's line icons (16px grid, 1.45 stroke). */
export const Glyph: React.FC<{
  d: string;
  size?: number;
  className?: string;
  strokeWidth?: number;
}> = ({ d, size = 16, className, strokeWidth = 1.45 }) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 16 16"
    aria-hidden="true"
    className={className}
  >
    <path
      d={d}
      fill="none"
      stroke="currentColor"
      strokeWidth={strokeWidth}
      strokeLinecap="round"
      strokeLinejoin="round"
    />
  </svg>
);

/** Paths from onb_markup.html / onb_script.js. */
export const G = {
  back: "M10 3.5 5.5 8l4.5 4.5",
  chevronEnd: "M6 3.5 10.5 8 6 12.5",
  chevronDown: "M4 6l4 4 4-4",
  globe:
    "M8 2.5a5.5 5.5 0 1 1-.01 0zM2.5 8h11M8 2.5c-2.2 2.1-2.2 8.9 0 11M8 2.5c2.2 2.1 2.2 8.9 0 11",
  check: "M3.5 8.2 6.5 11.2 12.8 4.8",
  ok: "M3.5 8.5l3 3 6-7",
  edit: "M3 13l.6-2.8 6.8-6.8a1.5 1.5 0 0 1 2.2 2.2l-6.8 6.8z",
  pencil: "m4 10.7-.5 2 2-.5L12 5.7l-1.5-1.5L4 10.7m5.5-5 1.5 1.5",
  wave: "M3 7v2m3-5v8m4-8v8m3-5v2",
  sliders: "M3 5h10M3 11h10M6 3v4m4 2v4",
  lock: "M4 7V5a4 4 0 0 1 8 0v2M3.5 7h9v6h-9zM8 9.5v1.5",
  keyboard:
    "M3 4h10a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1ZM4.5 6.8v.1m3.5-.1v.1m3.5-.1v.1M5.5 9.5h5",
  keys: "M2.5 4.5h11v7h-11zM5 7h.1M8 7h.1M11 7h.1M5.5 9.5h5",
  window: "M2.5 3.5h11v9h-11zM2.5 6h11",
  bar: "M4 8h8M2.5 8a1.5 1.5 0 0 1 1.5-1.5h8A1.5 1.5 0 0 1 13.5 8 1.5 1.5 0 0 1 12 9.5H4A1.5 1.5 0 0 1 2.5 8z",
  power: "M8 2.5v5M5 4.2a4.5 4.5 0 1 0 6 0",
  download: "M8 2.5v8m-3.5-3.5L8 10.5l3.5-3.5M3 13.5h10",
  arrow: "M3 8h9.5M9 4.5l3.5 3.5L9 11.5",
  search: "M7 2.5a4.5 4.5 0 1 1 0 9 4.5 4.5 0 0 1 0-9zM10.4 10.4 13.5 13.5",
  add: "M8 3v10M3 8h10",
  remove: "M4 4l8 8M12 4l-8 8",
  makeMain: "M8 12.5v-9M4 7l4-4 4 4",
  speak:
    "M2.5 8 H3.5 M5.5 5.2 V10.8 M8 2.8 V13.2 M10.5 5.2 V10.8 M12.5 8 H13.5",
  speed: "M2.5 11a5.5 5.5 0 1 1 11 0M8 11l2.6-3.2",
  pause: "M5.5 3.5v9M10.5 3.5v9",
  resume: "M5 3.2v9.6L12.5 8z",
  retry: "M3 8a5 5 0 1 0 1.6-3.7M3 2.8v2.6h2.6",
  mic: "M8 10.4a2.05 2.05 0 0 0 2.05-2.05V4.7a2.05 2.05 0 0 0-4.1 0v3.65A2.05 2.05 0 0 0 8 10.4ZM4 8.5a4 4 0 0 0 8 0M8 12.5v2",
  /** Plan tiles: Recommended, Fastest, Most accurate. */
  star: "M8 2.2l1.6 3.6 3.9.4-2.9 2.6.8 3.9L8 10.7l-3.4 2 .8-3.9-2.9-2.6 3.9-.4z",
  bolt: "M9 1.8 3.8 9h4l-1 5.2L12.2 7h-4z",
  target: "M8 2.5a5.5 5.5 0 1 1-.01 0zM8 5.5a2.5 2.5 0 1 1-.01 0zM8 7.95h.1",
} as const;

/** Permission plates' glyphs (22px grid, from onb_script PERMS). */
export const PLATE = {
  microphone:
    "M11 3.5 C9.6 3.5 8.5 4.6 8.5 6 V11 C8.5 12.4 9.6 13.5 11 13.5 C12.4 13.5 13.5 12.4 13.5 11 V6 C13.5 4.6 12.4 3.5 11 3.5 Z M5.5 10.5 C5.5 13.5 8 16 11 16 C14 16 16.5 13.5 16.5 10.5 M11 16 V19",
  accessibility:
    "M4 6 H18 V16 H4 Z M7 9 H7.1 M10 9 H10.1 M13 9 H13.1 M7 13 H15",
  computerSound:
    "M4 9 H7 L11 5.5 V16.5 L7 13 H4 Z M13.8 8.4 C15.2 9.8 15.2 12.2 13.8 13.6 M16.2 6 C18.9 8.7 18.9 13.3 16.2 16",
} as const;

export const Plate: React.FC<{ d: string }> = ({ d }) => (
  <span className="iconplate" aria-hidden="true">
    <svg width="20" height="20" viewBox="0 0 22 22">
      <path
        d={d}
        fill="none"
        stroke="#F7F6F2"
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  </span>
);

/** The board's four-bar quality meter; `level` 0..4, `tone` its colour. */
export const Meter: React.FC<{
  level: number;
  tone: string;
  title?: string;
}> = ({ level, tone, title }) => (
  <span
    className={`meter lv${level} t-${tone}`}
    aria-hidden="true"
    title={title}
  >
    <i />
    <i />
    <i />
    <i />
  </span>
);
