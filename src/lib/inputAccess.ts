import type { InputAccessState } from "@/bindings";

/** They chose to go on without control of other apps (macOS 27.3 and later),
 * so neither the next start nor Home asks again. */
const KEY = "kalima.withoutInputAccess";

export const goWithoutAccess = (without: boolean) => {
  try {
    if (without) localStorage.setItem(KEY, "1");
    else localStorage.removeItem(KEY);
  } catch {
    // Then they are asked again.
  }
};

const goesWithout = () => {
  try {
    return localStorage.getItem(KEY) === "1";
  } catch {
    return false;
  }
};

/** Whether to ask for control of other apps. Having chosen some is an answer. */
export const asksForAccess = (state: InputAccessState): boolean => {
  if (state.access === "full") goWithoutAccess(false);
  return state.access === "none" && !(state.can_choose_apps && goesWithout());
};
