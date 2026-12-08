import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { commands } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { useNavigate } from "@/components/shell/navigation";
import { Switch } from "@/components/ui/Switch";
import { ModelNotice } from "@/pages/home/ModelNotice";
import {
  useLanguageDetector,
  LANGUAGE_DETECTOR_SIZE,
} from "@/hooks/useLanguageDetector";
import { useModelRouting } from "@/hooks/useModelRouting";
import { useSettings } from "@/hooks/useSettings";
import { languageName } from "@/lib/constants/languages";
import { notify } from "@/stores/noticeStore";
import { HowYouSpeak } from "./HowYouSpeak";
import { LanguagesSheet } from "./LanguagesSheet";
import "./languages.css";

/** A row of the group (main-window board, settings row): name, detail, control. */
const Row: React.FC<{
  name: string;
  detail?: string;
  children?: React.ReactNode;
}> = ({ name, detail, children }) => (
  <div className="lang-set-row">
    <div className="lang-set-text">
      <span className="lang-set-name">{name}</span>
      {detail && <span className="lang-set-detail">{detail}</span>}
    </div>
    {children}
  </div>
);

const Segmented: React.FC<{
  label: string;
  options: { id: string; name: string }[];
  value: string;
  onPick: (id: string) => void;
}> = ({ label, options, value, onPick }) => (
  <div role="group" aria-label={label} className="lang-seg">
    {options.map((o) => (
      <button
        key={o.id}
        aria-pressed={o.id === value}
        className="segbtn"
        onClick={() => o.id !== value && onPick(o.id)}
      >
        {o.name}
      </button>
    ))}
  </div>
);

/**
 * Settings › Languages (main-window board, G[1]): the languages you speak
 * and the sheet to change them, how you speak each one, learning from your
 * fixes, Automatic or Manual language detection, and translation to English.
 */
export const LanguagesGroup: React.FC = () => {
  const { t, i18n } = useTranslation();
  const ui = i18n.language;
  const go = useNavigate();
  const { settings, updateSetting, refreshSettings } = useSettings();
  const { languages, automatic, assignments, phaseOf } = useModelRouting();
  const detector = useLanguageDetector();
  const [missingDetector, setMissingDetector] = useState(false);
  const defaultModel = settings?.selected_model;
  const routes = new Set(
    languages.map((code) => {
      const model = assignments[code];
      return model && phaseOf(model).phase === "ready" ? model : defaultModel;
    }),
  );
  const split = routes.size > 1;
  const singleModel = !split && [...routes][0];

  useEffect(() => {
    let active = true;
    setMissingDetector(false);
    if (automatic && singleModel && detector.downloaded === false) {
      commands.getLanguageStatus(singleModel).then(
        (status) => {
          if (active) setMissingDetector(status?.kind === "detector_missing");
        },
        () => {},
      );
    }
    return () => {
      active = false;
    };
  }, [automatic, singleModel, detector.downloaded, languages]);
  const [sheet, setSheet] = useState(false);
  const changeRef = useRef<HTMLButtonElement>(null);

  const selected = settings?.selected_language ?? "auto";
  const failed = () => notify({ title: t("languages.errors.saveFailed") });

  const setLearn = async (on: boolean) => {
    try {
      const result = await commands.changeLearnFromFixesSetting(on);
      if (result.status === "error") failed();
      await refreshSettings();
    } catch {
      failed();
    }
  };

  const setDetection = (id: string) => {
    if (id === "auto") return updateSetting("selected_language", "auto");
    const manual = languages.includes(selected) ? selected : languages[0];
    if (manual) updateSetting("selected_language", manual);
  };

  const native = (code: string) => languageName(code, code);
  const spokenList = languages.map(native).join(t("languages.separator"));

  return (
    <>
      <ModelNotice
        onOpenModel={(id) => go({ kind: "page", page: "models", focus: id })}
      />
      <div className="card lang-set-card">
        <Row
          name={t("languages.speak.title")}
          detail={t("languages.speak.detail")}
        >
          {spokenList && (
            <span className="lang-set-value">
              <bdi>{spokenList}</bdi>
            </span>
          )}
          <button
            ref={changeRef}
            className="btn secondary sm"
            onClick={() => setSheet(true)}
            aria-haspopup="dialog"
          >
            <ActionGlyph name="globe2" />
            {t("languages.speak.change")}
          </button>
        </Row>

        {languages.map((code) => (
          <HowYouSpeak
            key={code}
            language={code}
            variety={settings?.language_varieties?.[code] ?? null}
            onSaved={refreshSettings}
            onFailed={failed}
          />
        ))}

        <Row
          name={t("languages.learn.title")}
          detail={t("languages.learn.detail")}
        >
          <Switch
            ariaLabel={t("languages.learn.title")}
            checked={settings?.learn_from_fixes ?? true}
            onChange={setLearn}
          />
        </Row>

        <Row
          name={t("languages.detection.title")}
          detail={
            automatic
              ? t("languages.detection.automaticDetail")
              : t("languages.detection.manualDetail")
          }
        >
          <Segmented
            label={t("languages.detection.title")}
            value={automatic ? "auto" : "manual"}
            onPick={setDetection}
            options={[
              { id: "auto", name: t("languages.detection.automatic") },
              { id: "manual", name: t("languages.detection.manual") },
            ]}
          />
        </Row>

        {automatic &&
          detector.downloaded === false &&
          (split || missingDetector) && (
            <Row
              name={t("languages.detection.detectorTitle")}
              detail={t("languages.detection.detectorDetail")}
            >
              {detector.downloading ? (
                <>
                  <progress
                    aria-label={t("languages.detection.detectorTitle")}
                    value={detector.percent}
                    max={100}
                  />
                  <button
                    className="btn secondary sm"
                    onClick={detector.cancel}
                  >
                    {t("models.detail.pause")}
                  </button>
                </>
              ) : (
                <button
                  className="btn secondary sm"
                  onClick={detector.download}
                >
                  <ActionGlyph name="download" />
                  {t("models.detail.download", {
                    size: LANGUAGE_DETECTOR_SIZE,
                  })}
                </button>
              )}
            </Row>
          )}

        {!automatic && languages.length > 0 && (
          <Row name={t("languages.dictation.title")}>
            <Segmented
              label={t("languages.dictation.title")}
              value={selected}
              onPick={(code) => updateSetting("selected_language", code)}
              options={languages.map((code) => ({
                id: code,
                name: languageName(code, ui),
              }))}
            />
          </Row>
        )}

        <Row
          name={t("languages.translate.title")}
          detail={t("languages.translate.detail")}
        >
          <Switch
            ariaLabel={t("languages.translate.title")}
            checked={settings?.translate_to_english ?? false}
            onChange={(on) => updateSetting("translate_to_english", on)}
          />
        </Row>
      </div>

      {sheet && (
        <LanguagesSheet
          onClose={() => {
            setSheet(false);
            changeRef.current?.focus();
          }}
        />
      )}
    </>
  );
};
