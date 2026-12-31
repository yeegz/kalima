import React, { useEffect, useState } from "react";
import { commands } from "@/bindings";
import { Trans, useTranslation } from "react-i18next";
import { useTalkKeys } from "@/hooks/useInputAccess";
import { useSettings } from "@/hooks/useSettings";
import { keycapLabel, type OSType } from "@/lib/utils/keyboard";
import KalimaMark from "../../icons/KalimaMark";
import { G, Glyph } from "../icons";
import {
  OnboardingShell,
  PrimaryButton,
  ScreenMain,
  ScreenTitle,
} from "../OnboardingShell";
import { useOnboardingStore } from "../onboardingStore";
import { LinuxGuide } from "../LinuxGuide";
import { ScriptPeek } from "../ScriptPeek";
import "./finish.css";

const APPLE = "apple_intelligence";

interface FinishProps {
  progress: { index: number; count: number };
  os: OSType;
  ready: boolean;
  /** The model is on its way: downloading or checking, not paused. */
  pending?: boolean;
  download: React.ReactNode;
  onBack: () => void;
  onDone: () => void;
}

/** The last step: the key to hold, and the two choices worth making now. The
 * rest was picked on the way here, or waits in Settings. */
export const Finish: React.FC<FinishProps> = ({
  progress,
  os,
  ready,
  pending = false,
  download,
  onBack,
  onDone,
}) => {
  const { t } = useTranslation();
  const { atLogin, tidy, preview, set } = useOnboardingStore();
  const settings = useSettings();
  const shortcut = useTalkKeys() || "fn";
  const mac = os === "macos";

  // "Tidy up my words", asked here instead of on a page of its own. Turning
  // it on uses the Mac's own model when it has one: nothing to set up.
  const [appleReady, setAppleReady] = useState<boolean | null>(null);
  useEffect(() => {
    commands
      .checkAppleIntelligenceAvailable()
      .then(setAppleReady)
      .catch(() => setAppleReady(false));
  }, []);
  const tidyOn = tidy ?? settings.getSetting("post_process_enabled") ?? false;
  const providerId = settings.getSetting("post_process_provider_id") ?? "";
  const ownService =
    providerId !== APPLE &&
    !!settings.getSetting("post_process_models")?.[providerId]?.trim();
  const cantTidy = !preview && appleReady === false && !ownService;
  const setTidy = (on: boolean) => {
    if (on && cantTidy) return;
    set({ tidy: on });
    if (preview) return;
    settings.updateSetting("post_process_enabled", on);
    const offered = (settings.getSetting("post_process_providers") ?? []).some(
      (p) => p.id === APPLE,
    );
    if (on && appleReady && offered && providerId !== APPLE) {
      settings.setPostProcessProvider(APPLE).catch(console.error);
    }
  };

  return (
    <OnboardingShell
      progress={progress}
      onBack={onBack}
      left={ready ? null : download}
      hint={
        os === "linux" ? <LinuxGuide i18nKey="onboarding.linux.done" /> : null
      }
      primary={
        <PrimaryButton
          arrow={false}
          // Not without a model: one on disk, or one still arriving (the
          // download carries on in the main window).
          disabled={!ready && !pending}
          onClick={onDone}
        >
          {t("onboarding.finish.startUsing")}
        </PrimaryButton>
      }
    >
      <ScreenMain>
        <div className="finish-step">
          <span className="done-mark" aria-hidden="true">
            <KalimaMark play width={43} height={37} />
          </span>
          <ScreenTitle>{t("onboarding.finish.title")}</ScreenTitle>
          <div className="setup-summary">
            <div className="sum-row">
              <span className="sum-ic">
                <Glyph d={G.keyboard} size={15} />
              </span>
              <span className="sum-k">{t("onboarding.finish.toTalk")}</span>
              <span className="sum-v">
                <Trans
                  i18nKey="onboarding.finish.hold"
                  components={{
                    keys: (
                      <kbd className="sum-key" dir="ltr">
                        {keycapLabel(shortcut, os)}
                      </kbd>
                    ),
                  }}
                />
              </span>
            </div>
            <div
              className="sum-row sum-switch"
              role="switch"
              tabIndex={0}
              aria-checked={tidyOn}
              aria-disabled={(cantTidy && !tidyOn) || undefined}
              onClick={() => setTidy(!tidyOn)}
              onKeyDown={(e) => {
                if (e.key === " " || e.key === "Enter") {
                  e.preventDefault();
                  setTidy(!tidyOn);
                }
              }}
            >
              <span className="sum-ic">
                <Glyph d={G.pencil} size={15} />
              </span>
              <span className="sum-k">
                {t("styles.tidy")}
                <span className="sum-sub">
                  {cantTidy
                    ? t(
                        mac
                          ? "onboarding.tidy.needsApple"
                          : "onboarding.tidy.needsService",
                      )
                    : tidyOn
                      ? t("onboarding.tidy.yesDetail")
                      : t("onboarding.tidy.noDetail")}
                </span>
              </span>
              <span className="sw" aria-hidden="true">
                <span />
              </span>
            </div>
            <div
              className="sum-row sum-switch"
              role="switch"
              tabIndex={0}
              aria-checked={atLogin}
              onClick={() => set({ atLogin: !atLogin })}
              onKeyDown={(e) => {
                if (e.key === " " || e.key === "Enter") {
                  e.preventDefault();
                  set({ atLogin: !atLogin });
                }
              }}
            >
              <span className="sum-ic">
                <Glyph d={G.power} size={15} />
              </span>
              <span className="sum-k">
                {t("kalimaSettings.rows.login.name")}
              </span>
              <span className="sw" aria-hidden="true">
                <span />
              </span>
            </div>
          </div>
          <ScriptPeek />
        </div>
      </ScreenMain>
    </OnboardingShell>
  );
};
