import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { commands, type InputAccessState } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";

/**
 * What macOS lets Kalima do in other apps, followed while the page is up; null
 * until it's known. Only macOS 27.3 and later can say "only some apps".
 */
export const useInputAccess = () => {
  const { getSetting } = useSettings();
  const [state, setState] = useState<InputAccessState | null>(null);
  const bindings = getSetting("bindings");
  const check = useCallback(
    () => commands.getInputAccess().then(setState).catch(console.warn),
    [],
  );
  // The keys that stand in depend on the saved ones.
  useEffect(() => {
    void check();
  }, [check, bindings]);
  useEffect(() => {
    const off = listen<InputAccessState>("input-access-changed", (event) =>
      setState(event.payload),
    );
    window.addEventListener("focus", check);
    return () => {
      void off.then((stop) => stop()).catch(console.warn);
      window.removeEventListener("focus", check);
    };
  }, [check]);
  return state;
};

/** The keys that start a dictation now: other ones while the saved can't. */
export const useTalkKeys = () => {
  const { getSetting } = useSettings();
  const access = useInputAccess();
  return (
    access?.stand_ins.transcribe ??
    getSetting("bindings")?.transcribe?.current_binding ??
    ""
  );
};
