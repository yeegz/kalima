import type { SessionKind } from "@/bindings";
import type { NavGlyphName } from "./glyphs";

/** The pages in the sidebar (main-window board, NAV). */
export const MAIN_PAGES = [
  "home",
  "scripts",
  "meetings",
  "lectures",
  "notes",
  "styles",
  "dictionary",
  "models",
] as const;
export type MainPage = (typeof MAIN_PAGES)[number];

/** The pages that start a new cluster: what you dictated, what you recorded,
    then how Kalima hears and writes it. */
export const PAGE_BREAKS: readonly MainPage[] = ["meetings", "styles"];

/** Where each kind of recording lives. */
export const KIND_PAGE: Record<SessionKind, MainPage> = {
  meeting: "meetings",
  lecture: "lectures",
  note: "notes",
};

/** Settings groups: how you talk, what you see and get, and the app itself. */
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
export const GROUP_BREAKS: readonly string[] = ["bar", "privacy"];
export type SettingsGroupId = (typeof SETTINGS_GROUPS)[number] | "debug";

export type Route =
  | { kind: "page"; page: MainPage; focus?: string; recording?: string }
  | { kind: "settings"; group: SettingsGroupId; focus?: string };

export const PAGE_GLYPH: Record<MainPage, NavGlyphName> = {
  home: "home",
  scripts: "scripts",
  meetings: "meetings",
  lectures: "lectures",
  notes: "notes",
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
