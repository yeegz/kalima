import type { NavGlyphName } from "./glyphs";

/** The pages in the sidebar (main-window board, NAV). */
export const MAIN_PAGES = [
  "home",
  "sessions",
  "styles",
  "dictionary",
  "models",
] as const;
export type MainPage = (typeof MAIN_PAGES)[number];

/** Settings groups, in the board's order (app_script.js G). */
export const SETTINGS_GROUPS = [
  "shortcuts",
  "languages",
  "microphone",
  "bar",
  "sound",
  "pasting",
  "privacy",
  "app",
  "advanced",
  "about",
] as const;
export type SettingsGroupId = (typeof SETTINGS_GROUPS)[number] | "debug";

export type Route =
  | { kind: "page"; page: MainPage; focus?: string }
  | { kind: "settings"; group: SettingsGroupId; focus?: string };

export const PAGE_GLYPH: Record<MainPage, NavGlyphName> = {
  home: "home",
  sessions: "sessions",
  styles: "styles",
  dictionary: "dict",
  models: "models",
};

export const GROUP_GLYPH: Record<SettingsGroupId, NavGlyphName> = {
  shortcuts: "keys",
  languages: "globe",
  microphone: "mic",
  bar: "bar",
  sound: "sound",
  pasting: "paste",
  privacy: "lock",
  app: "app",
  advanced: "sliders",
  about: "info",
  debug: "sliders",
};

export const routeKey = (r: Route) =>
  r.kind === "page" ? `page:${r.page}` : `settings:${r.group}`;
