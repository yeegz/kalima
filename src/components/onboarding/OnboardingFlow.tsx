import { speaksAll } from "@/lib/models/catalog";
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
import { Shortcut } from "./screens/Shortcut";
import { Practice } from "./screens/Practice";
import { Tidy } from "./screens/Tidy";
import { Guide } from "./screens/Guide";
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

/** First-run onboarding: Welcome, Permissions, Shortcut, Try it, Tidy up, Styles guide, You're set. */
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

  // Seed downloadId from an on-disk model, or flag an interrupted download.
  useEffect(() => {
    if (preview || !models.offered.length) return;
    const { downloadId, downloadPaused } = useOnboardingStore.getState();
    if (downloadId) {
      const model = models.offered.find((m) => m.id === downloadId);
      if (
        model &&
        !downloadPaused &&
        models.downloadState(model).state === "none"
      ) {
        store.set({ downloadFailed: true });
      }
      return;
    }
    // A model already on disk, if it speaks every language picked.
    const picked = useOnboardingStore.getState().languages;
    const langs = picked.length ? picked : ["en"];
    const onDisk = models.offered.filter(
      (m) => models.infoFor(m)?.is_downloaded && speaksAll(m, langs),
    );
    if (!onDisk.length) return;
    const selected = models.catalogFor(settings?.selected_model ?? "");
    const chosen =
      onDisk.find((m) => m.id === selected?.id) ??
      onDisk.find((m) => models.picks.some((p) => p.model.id === m.id)) ??
      onDisk[0];
    store.set({ downloadId: chosen.id, modelId: chosen.id });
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
    store.set(
      to === store.returnTo ? { step: to, returnTo: null } : { step: to },
    );
  };
  const onward = () => (store.returnTo ? go(store.returnTo) : next());
  const next = () => {
    const i = steps.indexOf(step);
    if (i < steps.length - 1) go(steps[i + 1]);
    else finish();
  };
  const back = () => {
    const i = steps.indexOf(step);
    if (i > 0) go(steps[i - 1]);
  };

  const finish = async () => {
    if (!preview) {
      await updateSetting("autostart_enabled", store.atLogin);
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
    updateSetting("spoken_languages", languages);
    updateSetting(
      "selected_language",
      detection === "manual" && languages[0] ? languages[0] : "auto",
    );
    if (languages.some(isChinese)) {
      updateSetting("chinese_script", SCRIPT_SETTING[script]);
    }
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
  const modelPending =
    downloadNow.state === "downloading" ||
    downloadNow.state === "checking" ||
    downloadNow.state === "paused";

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
          onStart={(pickedModelId) => {
            setWelcomeSheet(null);
            saveWelcomeChoices();
            startModel(pickedModelId);
            onward();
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
    case "shortcut":
      return (
        <Shortcut
          progress={progress}
          os={osType}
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
    case "tidy":
      return (
        <Tidy progress={progress} os={osType} onBack={back} onContinue={next} />
      );
    case "guide":
      return (
        <Guide
          progress={progress}
          os={osType}
          onBack={back}
          onContinue={next}
        />
      );
    case "done":
      return (
        <Finish
          progress={progress}
          os={osType}
          model={
            downloaded ?? models.catalogFor(settings?.selected_model ?? "")
          }
          ready={modelReady}
          pending={modelPending}
          extraModels={[
            ...new Set(
              Object.entries(store.languageModels)
                .filter(
                  ([code, id]) =>
                    store.languages.includes(code) && id !== downloaded?.id,
                )
                .map(([, id]) => models.offered.find((m) => m.id === id)?.name)
                .filter((n): n is string => Boolean(n)),
            ),
          ]}
          download={footerDownload}
          onEdit={(sheet) => {
            setWelcomeSheet(sheet);
            noteStepChange(steps.indexOf(step), steps.indexOf("welcome"));
            store.set({ step: "welcome", returnTo: "done" });
          }}
          onBack={back}
          onDone={finish}
        />
      );
  }
};
