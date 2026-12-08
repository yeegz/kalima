import React from "react";
import { useTranslation } from "react-i18next";
import { useSettings } from "@/hooks/useSettings";
import { useShortcutCapture } from "@/hooks/useShortcutCapture";
import type { OSType } from "@/lib/utils/keyboard";
import { Keycaps } from "../../shared/Keycaps";
import { G, Glyph } from "../icons";
import { OnboardingShell, PrimaryButton } from "../OnboardingShell";
import { useOnboardingStore } from "../onboardingStore";

interface ShortcutProps {
  progress: { index: number; count: number };
  os: OSType;
  download?: React.ReactNode;
  onBack: () => void;
  onContinue: () => void;
}

const MAC_PRESETS = [
  { binding: "fn", labelKey: "onboarding.shortcut.presetFn" },
  { binding: "command_right", labelKey: "onboarding.shortcut.presetRightCmd" },
  { binding: "ctrl+option", labelKey: "onboarding.shortcut.presetCtrlOpt" },
] as const;

const isSpotlightClash = (binding: string) => {
  const parts = binding
    .toLowerCase()
    .split("+")
    .map((p) => p.trim())
    .filter(Boolean);
  return (
    parts.length === 2 &&
    parts.includes("space") &&
    (parts.includes("command") ||
      parts.includes("super") ||
      parts.includes("meta") ||
      parts.includes("cmd"))
  );
};

const usesFn = (binding: string) =>
  binding
    .toLowerCase()
    .split("+")
    .some((p) => p.trim() === "fn" || p.trim() === "globe");

/** Step 3: Your shortcuts — Hold to talk, Hands-free, presets, and fn / Spotlight guidance. */
export const Shortcut: React.FC<ShortcutProps> = ({
  progress,
  os,
  download,
  onBack,
  onContinue,
}) => {
  const { t } = useTranslation();
  const preview = useOnboardingStore((s) => s.preview);
  const { getSetting, updateBinding } = useSettings();
  const bindings = getSetting("bindings");
  const holdBinding = bindings?.transcribe?.current_binding ?? "fn";
  const freeBinding = bindings?.hands_free?.current_binding ?? "fn+space";

  const holdCapture = useShortcutCapture("transcribe", os, {
    inert: preview,
    escapeCancels: true,
  });
  const freeCapture = useShortcutCapture("hands_free", os, {
    inert: preview,
    escapeCancels: true,
  });

  const capturingAny = holdCapture.capturing || freeCapture.capturing;
  const isMac = os === "macos";
  const spotlightClash =
    isMac && (isSpotlightClash(holdBinding) || isSpotlightClash(freeBinding));
  const showFnNote = isMac && (usesFn(holdBinding) || usesFn(freeBinding));

  const applyPreset = (binding: string) => {
    if (capturingAny || preview) return;
    updateBinding("transcribe", binding).catch(console.error);
  };

  return (
    <OnboardingShell
      progress={progress}
      onBack={onBack}
      left={download}
      primary={
        <PrimaryButton disabled={capturingAny} onClick={onContinue}>
          {t("onboarding.shell.continue")}
        </PrimaryButton>
      }
    >
      <div className="flow-step keys-step">
        <div className="flow-heading">
          <h1 className="title">{t("onboarding.shortcut.title")}</h1>
        </div>

        <div className="shortcut-cards">
          <div
            className="card shortcut-card"
            data-capturing={holdCapture.capturing ? "" : undefined}
          >
            <Glyph d={G.mic} size={18} />
            <div className="shortcut-copy">
              <strong>{t("onboarding.shortcut.holdTitle")}</strong>
              <p>{t("onboarding.shortcut.holdDesc")}</p>
            </div>
            <div className="shortcut-keys">
              {holdCapture.capturing ? (
                <kbd className="key big">{holdCapture.partial || "…"}</kbd>
              ) : (
                <Keycaps binding={holdBinding} osType={os} />
              )}
            </div>
            <button
              type="button"
              className="btn shortcut-action"
              onClick={() => {
                if (freeCapture.capturing) freeCapture.cancel();
                if (holdCapture.capturing) holdCapture.cancel();
                else holdCapture.start();
              }}
            >
              {holdCapture.capturing
                ? t("onboarding.shortcut.cancel")
                : t("onboarding.shortcut.change")}
            </button>
          </div>

          <div
            className="card shortcut-card"
            data-capturing={freeCapture.capturing ? "" : undefined}
          >
            <Glyph d={G.keyboard} size={18} />
            <div className="shortcut-copy">
              <strong>{t("onboarding.shortcut.freeTitle")}</strong>
              <p>{t("onboarding.shortcut.freeDesc")}</p>
            </div>
            <div className="shortcut-keys">
              {freeCapture.capturing ? (
                <kbd className="key big">{freeCapture.partial || "…"}</kbd>
              ) : (
                <Keycaps binding={freeBinding} osType={os} />
              )}
            </div>
            <button
              type="button"
              className="btn shortcut-action"
              onClick={() => {
                if (holdCapture.capturing) holdCapture.cancel();
                if (freeCapture.capturing) freeCapture.cancel();
                else freeCapture.start();
              }}
            >
              {freeCapture.capturing
                ? t("onboarding.shortcut.cancel")
                : t("onboarding.shortcut.change")}
            </button>
          </div>
        </div>

        <div className="shortcut-hint sub" aria-live="polite">
          {capturingAny
            ? t("onboarding.shortcut.captureHint")
            : spotlightClash
              ? t("onboarding.shortcut.spotlightWarning")
              : ""}
        </div>

        {isMac && (
          <div className="shortcut-presets">
            <span className="sub">{t("onboarding.shortcut.presetsLabel")}</span>
            <div>
              {MAC_PRESETS.map((preset) => (
                <button
                  key={preset.binding}
                  type="button"
                  className="text-action"
                  aria-pressed={holdBinding.toLowerCase() === preset.binding}
                  onClick={() => applyPreset(preset.binding)}
                >
                  {t(preset.labelKey)}
                </button>
              ))}
            </div>
          </div>
        )}

        {showFnNote && (
          <div className="fn-note">
            <Glyph d={G.globe} size={15} />
            <p>{t("onboarding.shortcut.fnNote")}</p>
          </div>
        )}
      </div>
    </OnboardingShell>
  );
};
