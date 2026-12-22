import React, { useEffect, useState } from "react";
import { commands } from "@/bindings";
import { Trans, useTranslation } from "react-i18next";
import { useSettings } from "@/hooks/useSettings";
import { keycapLabel, type OSType } from "@/lib/utils/keyboard";
import { getLanguage } from "@/lib/constants/languages";
import type { CatalogModel } from "@/lib/models/catalog";
import finderIcon from "../assets/finder.png";
import mailIcon from "../assets/mail.png";
import notesIcon from "../assets/notes.png";
import terminalIcon from "../assets/terminal.png";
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
import "./finish.css";

const APPLE = "apple_intelligence";

/** Languages shown by name before "+N more". */
const SHOWN = 4;

interface FinishProps {
  progress: { index: number; count: number };
  os: OSType;
  model: CatalogModel | undefined;
  ready: boolean;
  /** Models picked for one language only, by name. */
  extraModels?: string[];
  /** The model is on its way: downloading or checking, not paused. */
  pending?: boolean;
  download: React.ReactNode;
  onEdit: (sheet: "languages" | "model") => void;
  onBack: () => void;
  onDone: () => void;
}

/** Step 5: You're set — what's set up, Menu bar or Dock, Keep the bar on screen, Start at login. */
export const Finish: React.FC<FinishProps> = ({
  progress,
  os,
  model,
  ready,
  pending = false,
  extraModels = [],
  download,
  onEdit,
  onBack,
  onDone,
}) => {
  const { t, i18n } = useTranslation();
  const { languages, atLogin, tidy, preview, set } = useOnboardingStore();
  const settings = useSettings();
  const shortcut =
    settings.getSetting("bindings")?.transcribe?.current_binding ?? "fn";
  const inMenuBar = settings.getSetting("show_tray_icon") ?? true;
  const setMenuBar = (on: boolean) =>
    settings.updateSetting("show_tray_icon", on);
  const keepBar = settings.getSetting("overlay_keep_on_screen") ?? false;
  const setKeepBar = (on: boolean) =>
    settings.updateSetting("overlay_keep_on_screen", on);
  // The bar starts off on Linux: nothing to keep on screen.
  const hasBar = settings.getSetting("overlay_style") !== "none";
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

  const shown = languages.slice(0, SHOWN);
  const extra = languages.length - shown.length;
  const more =
    extra > 0
      ? t("onboarding.welcome.moreCount", {
          count: extra,
        })
      : null;

  return (
    <OnboardingShell
      progress={progress}
      onBack={onBack}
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
          <div
            className="ready-art"
            data-place={mac && !inMenuBar ? "dock" : "menu"}
            aria-hidden="true"
          >
            <div className="ready-dock">
              <img
                src={finderIcon}
                alt=""
                className="ready-dock-app"
                style={{ background: "none", objectFit: "contain" }}
              />
              <img
                src={notesIcon}
                alt=""
                className="ready-dock-app"
                style={{ background: "none", objectFit: "contain" }}
              />
              <span className="ready-dock-gap" />
              <img
                src={mailIcon}
                alt=""
                className="ready-dock-app"
                style={{ background: "none", objectFit: "contain" }}
              />
              <img
                src={terminalIcon}
                alt=""
                className="ready-dock-app"
                style={{ background: "none", objectFit: "contain" }}
              />
            </div>
            <span className="done-mark">
              <KalimaMark play width={43} height={37} />
            </span>
          </div>
          <ScreenTitle>{t("onboarding.finish.title")}</ScreenTitle>
          <div className="setup-summary">
            <button
              type="button"
              className="sum-row sum-link"
              onClick={() => onEdit("languages")}
            >
              <span className="sum-ic">
                <Glyph d={G.globe} size={15} />
              </span>
              <span className="sum-k">
                {t("onboarding.done.panel.languages")}
              </span>
              <span className="sum-v">
                {shown.map((code) => (
                  <bdi key={code} lang={code} className="sum-li">
                    {getLanguage(code).native}
                  </bdi>
                ))}
                {more && <b className="sum-more">{more}</b>}
                <span className="sum-go">
                  <Glyph d={G.chevronEnd} size={13} className="flip-rtl" />
                </span>
              </span>
            </button>
            {/* The button lies under the row's words, so Pause, Resume and
                Retry stay buttons of their own. */}
            <div className="sum-row sum-link">
              <button
                type="button"
                className="sum-cover"
                aria-label={t("onboarding.done.panel.changeModel", {
                  model: model?.name ?? "",
                })}
                onClick={() => onEdit("model")}
              />
              <span className="sum-ic">
                <Glyph d={G.wave} size={15} />
              </span>
              <span className="sum-k">{t("onboarding.done.panel.model")}</span>
              <span className="sum-v">
                {ready ? (
                  <>
                    {[model?.name, ...extraModels].filter(Boolean).join(" + ")}
                    <span
                      className="sum-ok"
                      role="img"
                      aria-label={t("onboarding.done.panel.ready")}
                    >
                      <Glyph d={G.ok} size={14} />
                    </span>
                  </>
                ) : (
                  download
                )}
                <span className="sum-go">
                  <Glyph d={G.chevronEnd} size={13} className="flip-rtl" />
                </span>
              </span>
            </div>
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
                      <kbd className="sum-key">{keycapLabel(shortcut, os)}</kbd>
                    ),
                  }}
                />
              </span>
            </div>
            {mac ? (
              <div className="sum-row">
                <span className="sum-ic">
                  <Glyph d={G.window} size={15} />
                </span>
                <span className="sum-k">
                  {t("onboarding.finish.openFrom")}
                  <span className="sum-sub">
                    {inMenuBar
                      ? t("onboarding.finish.menuHint")
                      : t("onboarding.finish.dockHint")}
                  </span>
                </span>
                <span
                  className="sum-seg"
                  role="group"
                  aria-label={t("onboarding.finish.openFrom")}
                  data-place={inMenuBar ? "menu" : "dock"}
                >
                  <span className="sum-seg-thumb" aria-hidden="true" />
                  <button
                    type="button"
                    className="text-action"
                    aria-pressed={inMenuBar}
                    onClick={() => setMenuBar(true)}
                  >
                    {t("onboarding.finish.menuBar")}
                  </button>
                  <button
                    type="button"
                    className="text-action"
                    aria-pressed={!inMenuBar}
                    onClick={() => setMenuBar(false)}
                  >
                    {t("onboarding.finish.dock")}
                  </button>
                </span>
              </div>
            ) : null}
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
            {hasBar && (
              <div
                className="sum-row sum-switch"
                role="switch"
                tabIndex={0}
                aria-checked={keepBar}
                onClick={() => setKeepBar(!keepBar)}
                onKeyDown={(e) => {
                  if (e.key === " " || e.key === "Enter") {
                    e.preventDefault();
                    setKeepBar(!keepBar);
                  }
                }}
              >
                <span className="sum-ic">
                  <Glyph d={G.bar} size={15} />
                </span>
                <span className="sum-k">
                  {t("onboarding.finish.keepBar")}
                  <span className="sum-sub">
                    {keepBar
                      ? t("onboarding.finish.keepBarOn")
                      : t("onboarding.finish.keepBarOff")}
                  </span>
                </span>
                <span className="sw" aria-hidden="true">
                  <span />
                </span>
              </div>
            )}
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
          {/* Keep i18n reference used for future formatting */}
          <span className="sr-only">{i18n.language}</span>
        </div>
      </ScreenMain>
    </OnboardingShell>
  );
};
