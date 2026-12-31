import React, { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { menusFor } from "@/i18n";
import { useSettings } from "@/hooks/useSettings";
import { getLanguage, languageName } from "@/lib/constants/languages";
import { errorFor, speaksAll } from "@/lib/models/catalog";
import { formatSize } from "@/lib/models/rating";
import { motionMs, useReducedMotion } from "@/lib/utils/motion";
import {
  BAR_DONE_MS,
  KalimaBar,
  voiceLevel,
  type KalimaBarPhase,
} from "../../shared/KalimaBar";
import { AppLanguageMenu } from "../AppLanguageMenu";
import { G, Glyph } from "../icons";
import { OnboardingShell, PrimaryButton } from "../OnboardingShell";
import { useOnboardingStore } from "../onboardingStore";
import { welcomeExamples } from "../data/samples";
import { LanguagesSheet } from "../sheets/LanguagesSheet";
import { ModelSheet } from "../sheets/ModelSheet";
import type { useOnboardingModels } from "../useOnboardingModels";

const SHOWN_LANGUAGES = 4;

// Example timing from onb_script.js: press 380ms, talk until 2150ms, paste at 2700ms,
// words land over 545ms, then 2300ms rest before the next sample.
const PRESS_MS = 380;
const RELEASE_MS = 2150;
const PASTE_MS = 2700;
const LAND_MS = 545;
const PERIOD_MS = PASTE_MS + LAND_MS + 2300;

const CJK_RE = /^[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}]/u;

/** Split text into reveal chunks: 1-3 chars for CJK, words for spaced scripts. */
const chunksOf = (text: string): string[] => {
  if (CJK_RE.test(text)) {
    const out: string[] = [];
    let i = 0;
    while (i < text.length) {
      const step = i % 3 === 0 ? 2 : i % 2 === 0 ? 3 : 1;
      out.push(text.slice(i, i + step));
      i += step;
    }
    return out;
  }
  return text.split(/(\s+)/).filter(Boolean);
};

interface WelcomeProps {
  progress: { index: number; count: number };
  models: ReturnType<typeof useOnboardingModels>;
  initialSheet?: "languages" | "model" | null;
  onStart: (modelId: string, chosen: boolean) => void;
}

/** Step 1: Welcome — title, live preview card, Languages & Speech model summary rows + sheets. */
export const Welcome: React.FC<WelcomeProps> = ({
  progress,
  models,
  initialSheet = null,
  onStart,
}) => {
  const { t, i18n } = useTranslation();
  const { updateSetting } = useSettings();
  // Notes and Messages read in the interface language, as macOS names them.
  const appLabel = (app: string) =>
    app === "Notes"
      ? t("onboarding.demo.apps.notes")
      : app === "Messages"
        ? t("onboarding.demo.apps.messages")
        : app;
  const {
    languages,
    script,
    modelId,
    languageModels,
    downloadId,
    speak,
    detection,
    preview,
    set,
  } = useOnboardingStore();
  const [sheet, setSheet] = useState<"languages" | "model" | null>(
    initialSheet,
  );
  // A closing sheet stays mounted for its exit, then goes.
  const [closing, setClosing] = useState(false);
  const closeTimer = useRef<number | undefined>(undefined);
  useEffect(() => () => window.clearTimeout(closeTimer.current), []);
  const openSheet = (next: "languages" | "model") => {
    window.clearTimeout(closeTimer.current);
    setClosing(false);
    setSheet(next);
  };
  const closeSheet = () => {
    if (closing) return;
    setClosing(true);
    closeTimer.current = window.setTimeout(
      () => {
        setSheet(null);
        setClosing(false);
      },
      motionMs("--dur-out", 150),
    );
  };

  // Sync Kalima's UI language when the user picks a new interface language from the globe menu,
  // AND make it their main (first) spoken language.
  const changeUiLanguage = (code: string) => {
    const base = code.split("-")[0];
    i18n.changeLanguage(code);
    const nextLangs = [base, ...languages.filter((l) => l !== base)];
    set({
      languages: nextLangs,
      // Their menus say how they write Chinese. Hong Kong's is Traditional too.
      ...(code === "zh" && { script: "zh-Hans" as const }),
      ...(code === "zh-TW" &&
        script === "zh-Hans" && { script: "zh-Hant" as const }),
    });
    if (!preview) updateSetting("app_language", code);
  };

  // When main spoken language changes in the sheet, follow it if Kalima has that locale.
  const updateLanguages = (next: string[]) => {
    set({ languages: next });
    const main = next[0];
    if (main) {
      const match = menusFor(main, {
        menus: i18n.language,
        script: script === "zh-Hans" ? "simplified" : "traditional_tw",
      });
      if (match && match !== i18n.language) {
        i18n.changeLanguage(match);
        if (!preview) updateSetting("app_language", match);
      }
    }
  };

  // A pick from before the languages changed counts only if it still speaks them.
  const selectedModel =
    models.offered.find(
      (m) => m.id === modelId && speaksAll(m, models.heard),
    ) ?? models.suggested;
  const selectedInfo = selectedModel && models.infoFor(selectedModel);
  const dlState = selectedModel
    ? models.downloadState(selectedModel)
    : ({ state: "none" } as const);
  const alreadyStarted =
    Boolean(selectedModel && downloadId === selectedModel.id) &&
    dlState.state !== "none" &&
    dlState.state !== "failed";
  const alreadyOnDisk = Boolean(selectedInfo?.is_downloaded);

  // Languages no model can hear, which leave the choice to the others.
  const weakNames = languages
    .filter((c) => !models.heard.includes(c))
    .map((c) => languageName(c, i18n.language));

  // Untested languages warning for the selected model.
  const untestedNames = useMemo(() => {
    if (!selectedModel || !languages.length) return [];
    return languages
      .filter(
        (c) => models.heard.includes(c) && errorFor(selectedModel, c) == null,
      )
      .map((c) => languageName(c, i18n.language));
  }, [selectedModel, languages, models.heard.join(), i18n.language]);

  // Preview card cycle: plays once through the user's languages, then rests.
  const { examples, restAt } = useMemo(
    () => welcomeExamples(languages, script),
    [languages, script],
  );
  const reducedMotion = useReducedMotion();
  const [elapsed, setElapsed] = useState(0);
  const startRef = useRef<number>(performance.now());

  useEffect(() => {
    startRef.current = performance.now();
    setElapsed(0);
    if (reducedMotion) return;
    const totalMs = PERIOD_MS * examples.length;
    let raf = 0;
    const tick = () => {
      const now = performance.now() - startRef.current;
      if (now >= totalMs) {
        setElapsed(totalMs);
        return;
      }
      setElapsed(now);
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [examples, reducedMotion]);

  const totalRound = PERIOD_MS * examples.length;
  const finished = reducedMotion || elapsed >= totalRound;
  const idx = finished
    ? restAt
    : Math.min(examples.length - 1, Math.floor(elapsed / PERIOD_MS));
  const localT = finished ? PASTE_MS + LAND_MS : elapsed % PERIOD_MS;
  const sample = examples[idx] ?? examples[0];

  const barPhase: KalimaBarPhase = finished
    ? "hidden"
    : localT < PRESS_MS
      ? "hidden"
      : localT < RELEASE_MS
        ? "talk"
        : localT < PASTE_MS
          ? "work"
          : localT < PASTE_MS + BAR_DONE_MS
            ? "done"
            : "hidden";

  const visibleText = useMemo(() => {
    if (finished || localT >= PASTE_MS + LAND_MS) return sample.text;
    if (localT < PASTE_MS) return "";
    const chunks = chunksOf(sample.text);
    const p = Math.min(1, (localT - PASTE_MS) / LAND_MS);
    return chunks.slice(0, Math.max(1, Math.ceil(chunks.length * p))).join("");
  }, [finished, localT, sample.text]);

  const noteLift =
    !finished && localT >= PASTE_MS && localT < PASTE_MS + LAND_MS;
  const shownLangs = languages.slice(0, SHOWN_LANGUAGES);
  const extraLangs = Math.max(0, languages.length - shownLangs.length);
  const sizeLabel = selectedInfo?.size_mb
    ? formatSize(selectedInfo.size_mb, i18n.language)
    : "";

  // Models picked for one language, besides the main one.
  const extraModelNames = [
    ...new Set(
      Object.entries(languageModels)
        .filter(
          ([code, id]) => languages.includes(code) && id !== selectedModel?.id,
        )
        .map(([, id]) => models.offered.find((m) => m.id === id)?.name)
        .filter((n): n is string => Boolean(n)),
    ),
  ];

  const canContinue = languages.length > 0 && Boolean(selectedModel);

  return (
    <OnboardingShell
      progress={progress}
      pill={
        <AppLanguageMenu value={i18n.language} onChange={changeUiLanguage} />
      }
      hint={
        !languages.length
          ? t("onboarding.welcome.pickOneHint")
          : alreadyOnDisk
            ? ""
            : t("onboarding.welcome.downloadHint")
      }
      primary={
        <PrimaryButton
          disabled={!canContinue}
          icon={
            !alreadyStarted && !alreadyOnDisk ? (
              <Glyph d={G.download} size={15} />
            ) : undefined
          }
          arrow={alreadyStarted || alreadyOnDisk}
          onClick={() =>
            selectedModel &&
            onStart(selectedModel.id, selectedModel.id === modelId)
          }
        >
          {alreadyStarted || alreadyOnDisk
            ? t("onboarding.shell.continue")
            : sizeLabel
              ? t("onboarding.welcome.downloadSize", { size: sizeLabel })
              : t("onboarding.shell.continue")}
        </PrimaryButton>
      }
      overlay={
        sheet ? (
          <div
            className="contents"
            data-sheet-closing={closing ? "" : undefined}
          >
            {sheet === "languages" ? (
              <LanguagesSheet
                languages={languages}
                speak={speak}
                onChangeLanguages={updateLanguages}
                onChangeSpeak={(code, next) =>
                  set({ speak: { ...speak, [code]: next } })
                }
                onClose={closeSheet}
              />
            ) : (
              <ModelSheet
                languages={models.heard}
                models={models}
                selectedId={selectedModel?.id ?? null}
                languageModels={languageModels}
                detection={detection}
                onSelectModel={(id) => set({ modelId: id })}
                onSelectLanguageModel={(code, id) => {
                  const rest = { ...languageModels };
                  delete rest[code];
                  // The main language's pick is the main model; the others only
                  // differ where they need to.
                  if (code === (languages[0] ?? "en")) {
                    set({ modelId: id, languageModels: rest });
                  } else if (id === selectedModel?.id) {
                    set({ languageModels: rest });
                  } else {
                    set({ languageModels: { ...rest, [code]: id } });
                  }
                }}
                onChangeDetection={(mode) => set({ detection: mode })}
                onClose={closeSheet}
              />
            )}
          </div>
        ) : null
      }
    >
      <div className="welcome">
        <div className="welcome-heading">
          <h1 className="display">{t("onboarding.welcome.boardTitle")}</h1>
        </div>

        <div
          className="welcome-preview"
          aria-label={t("onboarding.welcome.previewLabel")}
        >
          <div
            className="folded-note"
            style={{
              transform: noteLift ? "translateY(-4px)" : "translateY(0)",
              transition: "transform var(--dur-pop) var(--ease-move)",
            }}
          >
            <div className="preview-app">
              <img src={sample.icon} alt="" aria-hidden="true" />
              <span>{appLabel(sample.app)}</span>
            </div>
            <div
              className="preview-text"
              dir={sample.rtl ? "rtl" : "ltr"}
              lang={sample.lang}
            >
              {visibleText}
              <span className="caret" aria-hidden="true" />
            </div>
          </div>
          <div className="preview-dock" aria-hidden="true">
            <KalimaBar
              phase={barPhase}
              stay
              still={reducedMotion}
              level={(ms) => voiceLevel(ms)}
            />
          </div>
        </div>

        <div
          className="setup-summary"
          aria-label={t("onboarding.welcome.summaryLabel")}
        >
          <div className="sum-row">
            <span className="sum-ic" aria-hidden="true">
              <Glyph d={G.globe} size={15} />
            </span>
            <span className="sum-k">
              {t("onboarding.sheets.languages.title")}
              {languages.length > 0 && (
                <span className="sub">
                  {t("onboarding.welcome.mainLang", {
                    name: getLanguage(languages[0]).native,
                  })}
                </span>
              )}
            </span>
            <span className="sum-v">
              {shownLangs.length === 0 ? (
                <span className="sum-more">
                  {t("onboarding.welcome.noneYet")}
                </span>
              ) : (
                <>
                  {shownLangs.map((code) => (
                    <span key={code} className="sum-li">
                      <bdi lang={code}>{getLanguage(code).native}</bdi>
                    </span>
                  ))}
                  {extraLangs > 0 && (
                    <span className="sum-more">
                      {t("onboarding.welcome.moreCount", { count: extraLangs })}
                    </span>
                  )}
                </>
              )}
            </span>
            <button
              type="button"
              className="text-action row-action"
              onClick={() => openSheet("languages")}
            >
              {t("onboarding.welcome.edit")}
            </button>
          </div>

          <div className="sum-row">
            <span className="sum-ic" aria-hidden="true">
              <Glyph d={G.wave} size={15} />
            </span>
            <span className="sum-k">
              {t("onboarding.sheets.model.title")}
              <span className="sub">
                {selectedModel
                  ? extraModelNames.length
                    ? [selectedModel.name, ...extraModelNames].join(" + ")
                    : [selectedModel.name, sizeLabel]
                        .filter(Boolean)
                        .join(" · ")
                  : ""}
              </span>
            </span>
            <button
              type="button"
              className="text-action row-action"
              onClick={() => openSheet("model")}
            >
              {t("onboarding.welcome.change")}
            </button>
          </div>

          {weakNames.length > 0 && (
            <div className="sum-note sub">
              {t("onboarding.welcome.hint.weak", {
                languages: weakNames.join(", "),
                count: weakNames.length,
              })}
            </div>
          )}
          {untestedNames.length > 0 && (
            <div className="sum-note sub">
              {t("onboarding.welcome.untestedNote", {
                langs: untestedNames.join(", "),
              })}
            </div>
          )}
        </div>
      </div>
    </OnboardingShell>
  );
};
