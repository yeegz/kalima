import React, { useState } from "react";
import { Trans, useTranslation } from "react-i18next";
import { relaunch } from "@tauri-apps/plugin-process";
import { Spinner } from "../../ui/Spinner";
import { TextLink } from "../../ui/TextLink";
import { G, Glyph, PLATE, Plate } from "../icons";
import { OnboardingShell, PrimaryButton } from "../OnboardingShell";
import { useOnboardingStore } from "../onboardingStore";
import type { Permissions as PermissionsState } from "../usePermissions";

interface PermissionsProps {
  permissions: PermissionsState;
  /** In the flow: its place and Back. Standalone (a returning user): neither. */
  progress?: { index: number; count: number };
  /** Footer download status on the left. */
  download?: React.ReactNode;
  onBack?: () => void;
  onContinue: () => void;
}

/** Step 2: Permissions — Microphone and Control other apps, granted in order. */
export const Permissions: React.FC<PermissionsProps> = ({
  permissions,
  progress,
  download,
  onBack,
  onContinue,
}) => {
  const { t } = useTranslation();
  const { welcomeBack, preview, set } = useOnboardingStore();
  const isMac = permissions.platform === "macos";
  const rows = isMac
    ? (["microphone", "accessibility"] as const)
    : (["microphone"] as const);
  const next = rows.find((r) => permissions[r] !== "granted");
  const [micInSettings, setMicInSettings] = useState(false);

  const relaunchKalima = async () => {
    if (preview) return;
    set({ step: "permissions", welcomeBack: true });
    await relaunch();
  };

  const helpLine =
    permissions.microphone === "waiting"
      ? micInSettings
        ? t(
            isMac
              ? "onboarding.permissions.turnOnMac"
              : "onboarding.permissions.turnOnWindows",
          )
        : t("onboarding.permissions.clickAllowMac")
      : permissions.accessibility === "waiting"
        ? t("onboarding.permissions.turnOnMac")
        : "";

  return (
    <OnboardingShell
      progress={progress}
      onBack={onBack}
      left={download}
      hint={
        !download && !permissions.allGranted
          ? t(
              isMac
                ? "onboarding.permissions.hintBoth"
                : "onboarding.permissions.hintMicrophone",
            )
          : ""
      }
      primary={
        <PrimaryButton
          disabled={!permissions.allGranted}
          onClick={() => {
            if (welcomeBack) set({ welcomeBack: false });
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
            {t("onboarding.permissions.welcomeBack")}
          </div>
        )}

        <div className="flow-heading">
          <h1 className="title">
            {t(
              isMac
                ? "onboarding.permissions.boardTitle"
                : "onboarding.permissions.titleWindows",
            )}
          </h1>
        </div>

        <div
          className="permissions-list"
          aria-label={t("onboarding.permissions.listLabel")}
        >
          <div className="permission-card">
            <Plate d={PLATE.microphone} />
            <div className="permission-copy">
              <h2>{t("onboarding.permissions.microphone.name")}</h2>
              <p>{t("onboarding.permissions.microphone.boardWhy")}</p>
            </div>
            <div className="permission-action">
              {permissions.microphone === "granted" ? (
                <span className="permission-status">
                  <Glyph d={G.ok} size={14} />
                  {t("onboarding.permissions.allowed")}
                </span>
              ) : permissions.microphone === "waiting" ? (
                <span className="permission-status sub">
                  <Spinner className="shrink-0" />
                  {t("onboarding.permissions.waiting")}
                </span>
              ) : (
                <button
                  type="button"
                  className="btn primary"
                  disabled={next !== "microphone"}
                  onClick={() => {
                    setMicInSettings(!isMac || permissions.microphoneAsked);
                    permissions.requestMicrophone();
                  }}
                >
                  <Glyph d={G.lock} size={14} />
                  {t(
                    permissions.microphoneAsked && isMac
                      ? "onboarding.permissions.openSettings"
                      : "onboarding.permissions.allow",
                  )}
                </button>
              )}
            </div>
          </div>

          {isMac && (
            <div className="permission-card">
              <Plate d={PLATE.accessibility} />
              <div className="permission-copy">
                <h2>{t("onboarding.permissions.accessibility.boardName")}</h2>
                <p>{t("onboarding.permissions.accessibility.boardWhy")}</p>
              </div>
              <div className="permission-action">
                {permissions.accessibility === "granted" ? (
                  <span className="permission-status">
                    <Glyph d={G.ok} size={14} />
                    {t("onboarding.permissions.allowed")}
                  </span>
                ) : permissions.accessibility === "waiting" ? (
                  <span className="permission-status sub">
                    <Spinner className="shrink-0" />
                    {t("onboarding.permissions.waiting")}
                  </span>
                ) : (
                  <button
                    type="button"
                    className="btn primary"
                    disabled={next !== "accessibility"}
                    onClick={permissions.requestAccessibility}
                  >
                    <Glyph d={G.lock} size={14} />
                    {t("onboarding.permissions.allow")}
                  </button>
                )}
              </div>
            </div>
          )}
        </div>

        <div className="permission-help sub" aria-live="polite">
          {helpLine ||
            (isMac && permissions.accessibility === "waiting"
              ? null
              : isMac &&
                !permissions.allGranted &&
                permissions.accessibility !== "granted" &&
                permissions.microphone === "granted" && (
                  <Trans
                    i18nKey="onboarding.permissions.relaunch"
                    components={{
                      relaunch: (
                        <TextLink
                          onClick={relaunchKalima}
                          className="font-semibold text-ink-2 underline underline-offset-2"
                        />
                      ),
                    }}
                  />
                ))}
        </div>
      </div>
    </OnboardingShell>
  );
};
