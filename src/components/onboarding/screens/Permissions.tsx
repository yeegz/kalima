import React from "react";
import { Trans, useTranslation } from "react-i18next";
import { relaunch } from "@tauri-apps/plugin-process";
import { Spinner } from "../../ui/Spinner";
import { TextLink } from "../../ui/TextLink";
import { G, Glyph, PLATE, Plate } from "../icons";
import { OnboardingShell, PrimaryButton } from "../OnboardingShell";
import { useOnboardingStore } from "../onboardingStore";
import type {
  PermissionName,
  Permissions as PermissionsState,
} from "../usePermissions";

interface PermissionsProps {
  permissions: PermissionsState;
  /** In the flow: its place and Back. Standalone (a returning user): neither. */
  progress?: { index: number; count: number };
  /** Footer download status on the left. */
  download?: React.ReactNode;
  onBack?: () => void;
  onContinue: () => void;
}

/** Its name and what it's for, as words in `onboarding.permissions`. */
const WORDS: Record<PermissionName, { name: string; why: string }> = {
  microphone: { name: "microphone.name", why: "microphone.boardWhy" },
  accessibility: {
    name: "accessibility.boardName",
    why: "accessibility.boardWhy",
  },
  computerSound: { name: "computerSound.name", why: "computerSound.why" },
};

/** Step 2: Permissions: what Kalima needs, and the computer's sound for calls. */
export const Permissions: React.FC<PermissionsProps> = ({
  permissions,
  progress,
  download,
  onBack,
  onContinue,
}) => {
  const { t } = useTranslation();
  const { welcomeBack, preview, set } = useOnboardingStore();
  const { rows, status } = permissions;
  const isMac = permissions.platform === "macos";
  const say = (key: string) => t(`onboarding.permissions.${key}`);
  // The one to do now is the strong button; the others work just as well.
  const next = rows.find((name) => status[name] !== "granted");
  const answering = rows.some((name) => status[name] === "answering");
  const inSettings = rows.find((name) => status[name] === "settings");

  const relaunchKalima = async () => {
    if (preview) return;
    set({ step: "permissions", welcomeBack: true });
    await relaunch();
  };

  const help = answering ? (
    say("clickAllowMac")
  ) : inSettings ? (
    say(isMac ? "turnOnMac" : "turnOnWindows")
  ) : permissions.stuck ? (
    <Trans
      i18nKey="onboarding.permissions.stuckMac"
      components={{
        relaunch: (
          <TextLink
            onClick={relaunchKalima}
            className="font-semibold text-ink-2 underline underline-offset-2"
          />
        ),
      }}
    />
  ) : null;

  return (
    <OnboardingShell
      progress={progress}
      onBack={onBack}
      left={download}
      hint={
        permissions.allGranted
          ? ""
          : say(isMac ? "hintNeeded" : "hintMicrophone")
      }
      primary={
        <PrimaryButton
          disabled={!permissions.allGranted}
          onClick={() => {
            set({ welcomeBack: false, resume: false });
            onContinue();
          }}
        >
          {t("onboarding.shell.continue")}
        </PrimaryButton>
      }
    >
      <div className="flow-step perms-step">
        {welcomeBack && (
          <div className="welcome-back">
            <Glyph d={G.ok} size={15} />
            {say("welcomeBack")}
          </div>
        )}

        <div className="flow-heading">
          <h1 className="title">
            {say(isMac ? "boardTitle" : "titleWindows")}
          </h1>
        </div>

        <div className="permissions-list" aria-label={say("listLabel")}>
          {rows.map((name) => (
            <div key={name} className="permission-card">
              <Plate d={PLATE[name]} />
              <div className="permission-copy">
                <h2>{say(WORDS[name].name)}</h2>
                <p>{say(WORDS[name].why)}</p>
              </div>
              <div className="permission-action">
                {status[name] === "granted" ? (
                  <span className="permission-status">
                    <Glyph d={G.ok} size={14} />
                    {say("allowed")}
                  </span>
                ) : status[name] === "answering" ? (
                  <span className="permission-status sub">
                    <Spinner className="shrink-0" />
                    {say("waiting")}
                  </span>
                ) : (
                  <button
                    type="button"
                    className={name === next ? "btn primary" : "btn"}
                    onClick={() => permissions.allow(name)}
                  >
                    {say(status[name] === "needed" ? "allow" : "openSettings")}
                  </button>
                )}
              </div>
            </div>
          ))}
        </div>

        <div className="permission-help sub" aria-live="polite">
          {help}
        </div>
      </div>
    </OnboardingShell>
  );
};
