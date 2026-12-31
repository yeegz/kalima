import React, { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands, type ChineseScript } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import {
  STEP_ORDER,
  clearOnboardingProgress,
  useOnboardingStore,
  type OnboardingStep,
} from "./onboardingStore";
import { usePermissions } from "./usePermissions";
import type { ChineseScriptChoice } from "@/lib/utils/languageSuggestions";
import { isChinese } from "@/lib/utils/languageSuggestions";
import { Welcome } from "./screens/Welcome";
import { Permissions } from "./screens/Permissions";
import { Practice } from "./screens/Practice";
import { Finish } from "./screens/Finish";
import { useOsType } from "@/hooks/useOsType";
import { DownloadStatus } from "./DownloadStatus";
import { useOnboardingModels } from "./useOnboardingModels";
import { useModelStore } from "@/stores/modelStore";
import { noteStepChange } from "./stepMotion";
import { downloadPick } from "./downloadPick";

interface OnboardingFlowProps {
  /** Debug preview: inert (no prompts, downloads or setting writes). */
  preview?: boolean;
  /** The screen a preview opens on. */
  previewStep?: OnboardingStep;
  /** Called after the last screen, to show the main window. */
  onComplete: () => void;
}

const SCRIPT_SETTING: Record<ChineseScriptChoice, ChineseScript> = {
  "zh-Hans": "simplified",
  "zh-Hant": "traditional_tw",
  "zh-HK": "traditional_hk",
};

/** First-run onboarding: Welcome, Permissions (when needed), Try it, You're set. */
export const OnboardingFlow: React.FC<OnboardingFlowProps> = ({
  preview = false,
  previewStep,
  onComplete,
}) => {
  const { i18n } = useTranslation();
  const store = useOnboardingStore();
  const { settings, updateSetting } = useSettings();
  const permissions = usePermissions(preview);
  const osType = useOsType();
  const models = useOnboardingModels(store.languages);
  const currentModel = useModelStore((s) => s.currentModel);
  const selectModel = useModelStore((s) => s.selectModel);
  const [welcomeSheet, setWelcomeSheet] = useState<
    "languages" | "model" | null
  >(null);

  const carriedOn = useRef(false);
  // Seed downloadId from an on-disk model, or flag an interrupted download.
  useEffect(() => {
    if (preview || !models.offered.length) return;
    const { downloadId, downloadPaused, welcomeBack } =
      useOnboardingStore.getState();
    if (downloadId) {
      const model = models.offered.find((m) => m.id === downloadId);
      if (
        model &&
        !downloadPaused &&
        models.downloadState(model).state === "none"
      ) {
        // A permission restarted Kalima: it goes on by itself.
        if (!welcomeBack) store.set({ downloadFailed: true });
        else if (!carriedOn.current) {
          carriedOn.current = true;
          models.startDownload(model);
        }
      }
      return;
    }
    // Already on disk: no download to wait for.
    if (models.suggested && models.infoFor(models.suggested)?.is_downloaded)
      store.set({ downloadId: models.suggested.id });
  }, [models.offered.length]);

  // Select the picked model as soon as it's on disk, so Try it can use it.
  const downloaded = models.offered.find((m) => m.id === store.downloadId);
  const downloadedInfo = downloaded && models.infoFor(downloaded);
  useEffect(() => {
    if (preview || !downloadedInfo?.is_downloaded) return;
    if (currentModel !== downloadedInfo.id) selectModel(downloadedInfo.id);
  }, [
    preview,
    downloadedInfo?.id,
    downloadedInfo?.is_downloaded,
    currentModel,
    selectModel,
  ]);

  const scriptShown = useRef(false);
  const activationSet = useRef(false);
  const activation = settings?.shortcut_activation;
  useEffect(() => {
    if (preview || !activation || activationSet.current) return;
    activationSet.current = true;
    // Hold to talk, as the Shortcut screen says; Hands-free has its own key.
    if (activation !== "push_to_talk") {
      updateSetting("shortcut_activation", "push_to_talk");
    }
  }, [preview, activation]);

  useLayoutEffect(() => {
    store.reset(preview);
    if (preview && previewStep) store.set({ step: previewStep });
    return () => {
      if (preview) store.reset(false);
    };
  }, []);

  useEffect(() => {
    if (!preview) return;
    const before = i18n.language;
    return () => {
      if (i18n.language !== before) i18n.changeLanguage(before);
    };
  }, [preview]);

  if (!permissions.checked) return null;

  const steps = STEP_ORDER.filter(
    (s) => s !== "permissions" || permissions.needed || store.welcomeBack,
  );
  const step = steps.includes(store.step) ? store.step : steps[0];
  const progress = { index: steps.indexOf(step), count: steps.length };

  const go = (to: OnboardingStep) => {
    noteStepChange(steps.indexOf(step), steps.indexOf(to));
    store.set({ step: to });
  };
  const next = () => {
    const i = steps.indexOf(step);
    if (i < steps.length - 1) go(steps[i + 1]);
    else finish();
  };
  const back = () => {
    const i = steps.indexOf(step);
    if (i > 0) go(steps[i - 1]);
  };

  /** If a model picked for one language lands first, Kalima works with it
   * meanwhile; the other languages still get the main one once it's here.
   * One that stopped is kept as well, so Home offers that same model. */
  const keepMainModel = async () => {
    const { languages, languageModels } = useOnboardingStore.getState();
    if (!downloadedInfo || downloadedInfo.is_downloaded) return;
    const stopped =
      downloadNow.state === "paused" || downloadNow.state === "failed";
    if (!stopped && !languages.some((code) => languageModels[code])) return;
    for (const code of languages.filter((c) => !languageModels[c]))
      await commands
        .setLanguageModel(code, downloadedInfo.id)
        .catch(console.error);
  };

  const finish = async () => {
    if (!preview) {
      await updateSetting("autostart_enabled", store.atLogin);
      await keepMainModel();
      await commands.completeOnboarding();
    }
    onComplete();
    if (!preview) clearOnboardingProgress();
  };

  const saveWelcomeChoices = () => {
    if (preview) return;
    const { languages, script, speak, detection, languageModels } =
      useOnboardingStore.getState();
    // A model picked for one language: route that language to it and fetch
    // it alongside the main one. Until it lands, the main model covers it.
    for (const [code, id] of Object.entries(languageModels)) {
      if (!languages.includes(code)) continue;
      const model = models.offered.find((m) => m.id === id);
      const info = model && models.infoFor(model);
      if (!model || !info) continue;
      if (!info.is_downloaded && models.downloadState(model).state === "none")
        models.startDownload(model);
      commands.setLanguageModel(code, info.id).catch(console.error);
    }
    // First: the menus may follow the main language, and Chinese has two.
    if (languages.some(isChinese)) {
      updateSetting("chinese_script", SCRIPT_SETTING[script]);
    }
    updateSetting("spoken_languages", languages);
    updateSetting(
      "selected_language",
      detection === "manual" && languages[0] ? languages[0] : "auto",
    );
    for (const [code, sp] of Object.entries(speak)) {
      const empty = !sp.d && !sp.r && !sp.s;
      commands
        .setLanguageVariety(
          code,
          empty
            ? null
            : {
                dialect: sp.d || null,
                region: sp.r || null,
                script: sp.s || null,
              },
        )
        .catch(console.error);
    }
  };

  const startModel = (id: string) => {
    if (!preview) downloadPick(models, id, store.downloadId);
    store.set({
      modelId: id,
      downloadId: id,
      downloadFailed: false,
      downloadPaused: false,
    });
  };

  const downloadNow = preview
    ? ({ state: "ready" } as const)
    : models.downloadState(downloaded);
  const modelReady = downloadNow.state === "ready";
  // The script is shown once: while the model downloads, or at the end.
  if (step === "try" && downloadNow.state === "downloading")
    scriptShown.current = true;

  const footerDownload = (
    <DownloadStatus
      models={models}
      model={downloaded}
      onRetry={() => downloaded && startModel(downloaded.id)}
    />
  );

  switch (step) {
    case "welcome":
      return (
        <Welcome
          progress={progress}
          models={models}
          initialSheet={welcomeSheet}
          onStart={(pickedModelId, chosen) => {
            setWelcomeSheet(null);
            saveWelcomeChoices();
            startModel(pickedModelId);
            // Only a model they chose outlives a change of languages.
            store.set({ modelId: chosen ? pickedModelId : null });
            next();
          }}
        />
      );
    case "permissions":
      return (
        <Permissions
          permissions={permissions}
          progress={progress}
          download={footerDownload}
          onBack={back}
          onContinue={next}
        />
      );
    case "try":
      return (
        <Practice
          progress={progress}
          os={osType}
          models={models}
          model={
            downloaded ?? models.catalogFor(settings?.selected_model ?? "")
          }
          ready={modelReady}
          onChangeModel={() => {
            setWelcomeSheet("model");
            go("welcome");
          }}
          onBack={back}
          onContinue={next}
        />
      );
    case "done":
      return (
        <Finish
          progress={progress}
          os={osType}
          state={downloadNow.state}
          showScript={!scriptShown.current}
          download={footerDownload}
          onBack={back}
          onDone={finish}
        />
      );
  }
};
