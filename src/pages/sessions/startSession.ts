import type { TFunction } from "i18next";
import { commands, type SessionKind } from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { useSessionStore } from "./sessionStore";
import { KINDS, troubleText } from "./sessionFormat";
import { wantsVoices } from "./Voices";

const SYSTEM_KEY = "kalima.sessions.systemAudio";

/** Whether a meeting records the call's sound, remembered from the last one. */
export const wantsCallSound = () => localStorage.getItem(SYSTEM_KEY) !== "0";
export const setWantsCallSound = (on: boolean) =>
  localStorage.setItem(SYSTEM_KEY, on ? "1" : "0");

const SOUND_KEY = "kalima.sessions.keepSound";
const KIND_KEY = "kalima.sessions.lastKind";

/** Whether a session's sound is kept: not until it's asked for. */
export const wantsSound = () => localStorage.getItem(SOUND_KEY) === "1";
export const setWantsSound = (on: boolean) =>
  localStorage.setItem(SOUND_KEY, on ? "1" : "0");

/** The kind last recorded, for the shortcut. */
export const lastKind = (): SessionKind =>
  KINDS.find((k) => k === localStorage.getItem(KIND_KEY)) ?? "meeting";

/** Opens the mic for one, with the choices last made. True once it runs. */
export const startNow = async (
  t: TFunction,
  kind: SessionKind,
): Promise<boolean> => {
  const res = await commands.startSession(
    kind,
    wantsCallSound(),
    wantsVoices(),
    wantsSound(),
  );
  if (res.status === "ok") {
    useSessionStore.getState().setLive(res.data);
    localStorage.setItem(KIND_KEY, kind);
    return true;
  }
  notify({
    title: t("sessions.start.failed"),
    detail: troubleText(t, res.error),
    level: "error",
  });
  return false;
};
