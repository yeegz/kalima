import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { platform } from "@tauri-apps/plugin-os";
import { requestAccessibilityPermission } from "tauri-plugin-macos-permissions-api";
import { notify } from "@/stores/noticeStore";
import { commands, type Access, type InputAccessState } from "@/bindings";
import { useSettingsStore } from "@/stores/settingsStore";
import { useOnboardingStore } from "./onboardingStore";

export type PermissionName = "microphone" | "accessibility" | "computerSound";
/**
 * needed: not asked yet. answering: macOS's own box is up. refused: only the
 * system's settings can change it. settings: they are open, waiting for it.
 */
export type PermissionStatus =
  | "checking"
  | "needed"
  | "answering"
  | "refused"
  | "settings"
  | "granted";
type PermissionPlatform = "macos" | "windows" | "other";

export interface Permissions {
  platform: PermissionPlatform;
  /** In the order they are asked for; computer sound can be skipped. */
  rows: PermissionName[];
  status: Record<PermissionName, PermissionStatus>;
  /** The first check is done. */
  checked: boolean;
  /** Something still needs allowing (decided by the first check). */
  needed: boolean;
  /** What dictation can't do without is allowed. */
  allGranted: boolean;
  /** What macOS lets Kalima do in other apps; null elsewhere, or not known. */
  access: InputAccessState | null;
  /** Dictation can start without control of other apps: the words are copied. */
  canGoWithout: boolean;
  /** Been to the settings for it once, and it still isn't on. */
  stuck: boolean;
  allow: (name: PermissionName) => Promise<void>;
}

const POLL_MS = 700;

const currentPlatform = (): PermissionPlatform => {
  const p = platform();
  return p === "macos" ? "macos" : p === "windows" ? "windows" : "other";
};

const fromAccess = (access: Access): PermissionStatus =>
  access === "allowed"
    ? "granted"
    : access === "refused"
      ? "refused"
      : "needed";

const openSettings = (name: PermissionName) =>
  name === "microphone"
    ? commands.openMicrophonePrivacySettings()
    : name === "accessibility"
      ? commands.openAccessibilityPrivacySettings()
      : commands.openComputerSoundSettings();

const same = (a: InputAccessState, b: InputAccessState) =>
  a.access === b.access && a.can_choose_apps === b.can_choose_apps;

/**
 * Microphone (macOS, Windows), Accessibility and the computer's sound
 * (macOS). One click is one box or one settings page, the row follows the
 * real answer, and no row is ever without a button that does something.
 */
export const usePermissions = (preview: boolean): Permissions => {
  const { t } = useTranslation();
  const refreshAudioDevices = useSettingsStore((s) => s.refreshAudioDevices);
  const refreshOutputDevices = useSettingsStore((s) => s.refreshOutputDevices);
  const [os] = useState(currentPlatform);
  const isMac = os === "macos";
  const [rows, setRows] = useState<PermissionName[]>(
    isMac ? ["microphone", "accessibility"] : ["microphone"],
  );
  const [status, setStatus] = useState<
    Record<PermissionName, PermissionStatus>
  >({
    microphone: "checking",
    accessibility: isMac ? "checking" : "granted",
    computerSound: isMac ? "checking" : "granted",
  });
  const [needed, setNeeded] = useState(false);
  const [access, setAccess] = useState<InputAccessState | null>(null);
  // Accessibility has no "refused": been to its settings once stands for it.
  const visited = useRef(false);
  const statusRef = useRef(status);
  statusRef.current = status;
  const inputReady = useRef(false);
  const accessRef = useRef<InputAccessState | null>(null);

  const allGranted =
    status.microphone === "granted" && status.accessibility === "granted";

  /** What the system says now. */
  const read = useCallback(async (): Promise<
    Record<PermissionName, PermissionStatus>
  > => {
    if (os === "other")
      return {
        microphone: "granted",
        accessibility: "granted",
        computerSound: "granted",
      };
    if (os === "windows") {
      const mic = await commands.getWindowsMicrophonePermissionStatus();
      const off = mic.supported && mic.overall_access === "denied";
      return {
        microphone: off ? "refused" : "granted",
        accessibility: "granted",
        computerSound: "granted",
      };
    }
    const [mic, apps, sound] = await Promise.all([
      commands.microphoneAccess(),
      commands.getInputAccess(),
      commands.computerSoundAccess(),
    ]);
    accessRef.current = apps;
    setAccess((was) => (was && same(was, apps) ? was : apps));
    return {
      microphone: fromAccess(mic),
      // Only some apps: a place in the settings to change it, not a yes.
      accessibility:
        apps.access === "full"
          ? "granted"
          : apps.access === "chosen"
            ? "refused"
            : "needed",
      // This Mac can't say (or is too old): nothing to ask here.
      computerSound: sound === "unknown" ? "granted" : fromAccess(sound),
    };
  }, [os]);

  /** Takes over what the system says; a row being answered keeps waiting. */
  const take = useCallback(
    (now: Record<PermissionName, PermissionStatus>, back = false) => {
      const before = statusRef.current;
      const next = { ...before };
      for (const name of Object.keys(now) as PermissionName[]) {
        const waits =
          before[name] === "answering" ||
          (before[name] === "settings" && !back);
        const said =
          name === "accessibility" && visited.current && now[name] === "needed"
            ? "refused"
            : now[name];
        if (said === "granted" || !waits) next[name] = said;
      }
      statusRef.current = next;
      setStatus(next);
      // The shortcut and typing start the moment they may, whichever way the
      // answer came.
      if (next.accessibility === "granted" && !inputReady.current) {
        inputReady.current = true;
        Promise.all([
          commands.initializeEnigo(),
          commands.initializeShortcuts(),
        ]).catch((e) => {
          console.warn("Failed to initialize after permission grant:", e);
        });
      }
      if (next.microphone === "granted" && before.microphone !== "granted") {
        void refreshAudioDevices();
        void refreshOutputDevices();
      }
      const cameBack = rows.some(
        (name) => before[name] === "settings" && next[name] === "granted",
      );
      // Allowed in the system's settings: back to Kalima by itself.
      if (cameBack) commands.showMainWindowCommand().catch(() => {});
      return next;
    },
    [refreshAudioDevices, refreshOutputDevices, rows],
  );

  // The first check: decides whether the Permissions screen is part of the flow.
  useEffect(() => {
    if (preview) {
      setRows(
        isMac
          ? ["microphone", "accessibility", "computerSound"]
          : ["microphone"],
      );
      setStatus({
        microphone: os === "other" ? "granted" : "needed",
        accessibility: isMac ? "needed" : "granted",
        computerSound: isMac ? "needed" : "granted",
      });
      setNeeded(os !== "other");
      return;
    }
    const check = async () => {
      try {
        const now = await read();
        if (isMac && now.computerSound !== "granted")
          setRows(["microphone", "accessibility", "computerSound"]);
        // The computer's sound alone isn't worth a page of its own.
        setNeeded(
          now.microphone !== "granted" || now.accessibility !== "granted",
        );
        take(now);
      } catch (error) {
        console.error("Failed to check permissions:", error);
        // Windows without an answer: the microphone may well work.
        const ask: PermissionStatus = isMac ? "needed" : "granted";
        setStatus({
          microphone: ask,
          accessibility: ask,
          computerSound: "granted",
        });
        setNeeded(isMac);
        if (isMac)
          notify({ title: t("onboarding.permissions.errors.checkFailed") });
      }
    };
    void check();
    // The first check runs once.
  }, []);

  // While something is missing, follow what the system says: settings changed
  // by hand count as much as a click here.
  const checking = Object.values(status).includes("checking");
  const missing = Object.values(status).some((s) => s !== "granted");
  useEffect(() => {
    if (preview || checking || !missing) return;
    let reading = false;
    const look = async (event?: Event) => {
      if (reading) return;
      reading = true;
      try {
        // Back from the settings without it: the button is there again.
        take(await read(), !!event);
      } catch (error) {
        console.warn("Failed to read permissions:", error);
      } finally {
        reading = false;
      }
    };
    const timer = setInterval(() => void look(), POLL_MS);
    window.addEventListener("focus", look);
    return () => {
      clearInterval(timer);
      window.removeEventListener("focus", look);
    };
  }, [preview, checking, missing, read, take]);

  const put = (name: PermissionName, to: PermissionStatus) => {
    statusRef.current = { ...statusRef.current, [name]: to };
    setStatus(statusRef.current);
  };

  const allow = async (name: PermissionName) => {
    if (preview) return;
    const before = statusRef.current[name];
    if (before === "granted" || before === "answering") return;
    try {
      const asks = isMac && name !== "accessibility" && before === "needed";
      if (asks) {
        put(name, "answering");
        const answer = await (name === "microphone"
          ? commands.askMicrophoneAccess()
          : commands.askComputerSoundAccess());
        put(name, fromAccess(answer));
        take(await read());
        return;
      }
      // macOS may restart Kalima when it is changed there: come back here.
      useOnboardingStore.getState().set({ resume: true });
      put(name, "settings");
      // The first time, macOS's box both adds Kalima to the list and leads
      // there; after that, straight to the page. macOS 27.3 has no box: opening
      // the page puts Kalima on the list.
      const first = name === "accessibility" && !visited.current;
      if (name === "accessibility") visited.current = true;
      if (first && !accessRef.current?.can_choose_apps)
        await requestAccessibilityPermission();
      else await openSettings(name);
    } catch (error) {
      console.error(`Failed to ask for ${name}:`, error);
      put(name, before);
      notify({ title: t("onboarding.permissions.errors.requestFailed") });
    }
  };

  return {
    platform: os,
    rows,
    status,
    checked: !checking,
    needed,
    allGranted,
    access,
    canGoWithout: !!access?.can_choose_apps && status.microphone === "granted",
    stuck: status.accessibility === "refused" && !access?.can_choose_apps,
    allow,
  };
};
