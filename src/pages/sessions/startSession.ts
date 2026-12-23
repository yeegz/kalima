import type { TFunction } from "i18next";
import { commands, type Place, type SessionKind } from "@/bindings";
import { notify } from "@/stores/noticeStore";
import { useSessionStore } from "./sessionStore";
import { KINDS, troubleText } from "./sessionFormat";
import { wantsVoices } from "./Voices";

export const PLACES: Place[] = ["online", "room", "hybrid"];
const placeKey = (kind: SessionKind) => `kalima.sessions.place.${kind}`;

/**
 * Where a meeting or a lecture is, remembered from the last one of its kind.
 * Before there was a choice, a switch said whether a call was recorded.
 */
export const placeOf = (kind: SessionKind): Place => {
  if (kind === "note") return "room";
  const kept = localStorage.getItem(placeKey(kind));
  const callOff = localStorage.getItem("kalima.sessions.systemAudio") === "0";
  return (
    PLACES.find((p) => p === kept) ??
    (kind === "lecture" || callOff ? "room" : "online")
  );
};
export const setPlaceOf = (kind: SessionKind, place: Place) =>
  localStorage.setItem(placeKey(kind), place);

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
    placeOf(kind),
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
