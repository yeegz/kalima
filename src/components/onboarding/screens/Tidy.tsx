import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import type { OSType } from "@/lib/utils/keyboard";
import { EngineCard } from "@/pages/styles/StylesPage";
import terminalIcon from "../assets/terminal.png";
import { G, Glyph } from "../icons";
import { OnboardingShell, PrimaryButton } from "../OnboardingShell";
import { useOnboardingStore } from "../onboardingStore";
import { PillChips, usePrefersReducedMotion } from "./guideParts";
import "./guide.css";

const APPLE = "apple_intelligence";
/** The said text turns into the tidied one this long after the page opens. */
const MORPH_MS = 1100;

interface TidyProps {
  progress: { index: number; count: number };
  os: OSType;
  onBack: () => void;
  onContinue: () => void;
}

/**
 * "Tidy up your words?": one question, two answers. The card above shows the
 * difference on a real sample (a request to a coding agent): first as said,
 * then tidied, and after that whichever answer is picked.
 */
export const Tidy: React.FC<TidyProps> = ({ progress, onBack, onContinue }) => {
  const { t } = useTranslation();
  const { preview, tidy, set } = useOnboardingStore();
  const { settings, updateSetting, setPostProcessProvider } = useSettings();
  const still = usePrefersReducedMotion();
  const [appleReady, setAppleReady] = useState<boolean | null>(null);
  const [intro, setIntro] = useState<"said" | "tidied">(
    still ? "tidied" : "said",
  );

  useEffect(() => {
    commands
      .checkAppleIntelligenceAvailable()
      .then(setAppleReady)
      .catch(() => setAppleReady(false));
  }, []);

  useEffect(() => {
    if (still || tidy !== null) return;
    const id = setTimeout(() => setIntro("tidied"), MORPH_MS);
    return () => clearTimeout(id);
  }, [still, tidy]);

  const providerId = settings?.post_process_provider_id ?? "";
  const onApple = providerId === APPLE;
  const appleOffered = (settings?.post_process_providers ?? []).some(
    (p) => p.id === APPLE,
  );

  const pick = (on: boolean) => {
    set({ tidy: on });
    if (preview) return;
    updateSetting("post_process_enabled", on);
    // The Mac's own model when it has one: nothing to set up, nothing sent.
    if (on && appleReady && appleOffered && !onApple) {
      setPostProcessProvider(APPLE).catch(console.error);
    }
  };

  const shown = tidy === null ? intro : tidy ? "tidied" : "said";
  const appleTidies = appleReady === true && (onApple || appleOffered);

  return (
    <OnboardingShell
      progress={progress}
      onBack={onBack}
      primary={
        <PrimaryButton disabled={tidy === null} onClick={onContinue}>
          {t("onboarding.shell.continue")}
        </PrimaryButton>
      }
    >
      <div className="flow-step tidy-step">
        <div className="flow-heading">
          <h1 className="title">{t("onboarding.tidy.title")}</h1>
        </div>

        <div className="card gd-window tidy-sample" aria-hidden="true">
          <div className="gd-window-bar">
            <img src={terminalIcon} alt="" width={16} height={16} />
            {/* eslint-disable-next-line i18next/no-literal-string -- app name */}
            <span>Terminal</span>
          </div>
          <div className="gd-morph" data-shown={shown}>
            <p className="gd-text gd-said" dir="auto">
              {t("styles.samples.ai_just_my_words")}
            </p>
            <p className="gd-text gd-tidied" dir="auto">
              {t("styles.samples.ai_prompt")}
            </p>
          </div>
          <PillChips
            app="Terminal"
            icon={terminalIcon}
            style={
              shown === "tidied"
                ? t("overlay.style.prompt")
                : t("overlay.style.justMyWords")
            }
          />
        </div>

        <div
          className="tidy-choices"
          role="radiogroup"
          aria-label={t("onboarding.tidy.title")}
        >
          {[true, false].map((on) => (
            <button
              key={String(on)}
              type="button"
              role="radio"
              aria-checked={tidy === on}
              className="card tidy-choice"
              onClick={() => pick(on)}
            >
              <span className="tidy-choice-name">
                {on ? t("onboarding.tidy.yes") : t("onboarding.tidy.no")}
              </span>
              <span className="tidy-choice-detail">
                {on
                  ? t("onboarding.tidy.yesDetail")
                  : t("onboarding.tidy.noDetail")}
              </span>
              <span className="tidy-check" aria-hidden="true">
                <Glyph d={G.check} size={14} />
              </span>
            </button>
          ))}
        </div>

        {tidy === true &&
          (appleTidies ? (
            <p className="tidy-engine-line disclosure">
              <Glyph d={G.lock} size={14} />
              {t("onboarding.tidy.apple")}
            </p>
          ) : (
            appleReady !== null && (
              <div className="kalima-app tidy-engine disclosure">
                <EngineCard />
              </div>
            )
          ))}
      </div>
    </OnboardingShell>
  );
};
