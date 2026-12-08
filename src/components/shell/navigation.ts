import { createContext, useContext } from "react";
import type { Route } from "./routes";

/**
 * Lets any page move the main window to another page or settings group, e.g.
 * Home's download notice opens Models on a model, "Fix a word" opens
 * Dictionary with the add form filled. `focus` is the page's own string.
 */
export const NavigationContext = createContext<(route: Route) => void>(
  () => {},
);

export const useNavigate = () => useContext(NavigationContext);
