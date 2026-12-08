import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { commands, type LanguageVariety } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { Meter } from "@/components/shared/RatingMeter";
import { languageName } from "@/lib/constants/languages";
import {
  dialectName,
  firstRegions,
  hasVarieties,
  regionName,
  scriptName,
  varietiesOf,
  varietyLabel,
} from "@/lib/languages/varieties";
import { dialectRatingFor } from "@/lib/models/rating";

/**
 * "How you speak <language>" (main-window board, G[1]; the same choice as
 * onboarding's speak panel): dialect with its tested rating, accent (Apple's
 * regions first, then "N more") and script. Kalima sends the dialect to the
 * model as a hint.
 */
export const HowYouSpeak: React.FC<{
  language: string;
  variety: LanguageVariety | null;
  onSaved: () => Promise<void>;
  onFailed: () => void;
}> = ({ language, variety, onSaved, onFailed }) => {
  const { t, i18n } = useTranslation();
  const ui = i18n.language;
  const [open, setOpen] = useState(false);
  const [more, setMore] = useState(false);
  const [saving, setSaving] = useState(false);
  const v = varietiesOf(language);
  const can = hasVarieties(v);
  const label = varietyLabel(language, variety, ui) ?? t("languages.speak.any");
  const name = languageName(language, ui);
  const panelId = `speak-${language}`;

  const save = async (patch: Partial<LanguageVariety>) => {
    const next = { ...(variety ?? {}), ...patch };
    const empty = !next.dialect && !next.region && !next.script;
    setSaving(true);
    try {
      const result = await commands.setLanguageVariety(
        language,
        empty ? null : next,
      );
      if (result.status === "error") onFailed();
      await onSaved();
    } catch {
      onFailed();
    } finally {
      setSaving(false);
    }
  };

  const first = firstRegions(v);
  const regions = more
    ? [...first, ...v.regions.filter((r) => !first.includes(r))]
    : first;
  const hidden = v.regions.length - first.length;

  const chip = (
    key: string,
    on: boolean,
    pick: () => void,
    children: React.ReactNode,
  ) => (
    <button
      key={key}
      className="speak-chip"
      aria-pressed={on}
      disabled={saving}
      onClick={() => !on && pick()}
    >
      {children}
    </button>
  );

  return (
    <div className="lang-speak">
      <div className="lang-set-row">
        <div className="lang-set-text">
          <span className="lang-set-name">
            {t("languages.speak.howYouSpeak", { language: name })}
          </span>
          {v.dialects.length > 0 && (
            <span className="lang-set-detail">
              {t("languages.speak.howDetail")}
            </span>
          )}
        </div>
        <button
          className="select lang-select"
          aria-expanded={open}
          aria-controls={panelId}
          disabled={!can}
          onClick={() => {
            setOpen((o) => !o);
            setMore(false);
          }}
        >
          <bdi>{label}</bdi>
          {can && <ActionGlyph name="down" className="ai lang-chev" />}
        </button>
      </div>

      {open && can && (
        <div
          id={panelId}
          className="speak-panel expand"
          role="group"
          aria-label={t("languages.speak.howYouSpeak", { language: name })}
        >
          {v.dialects.length > 0 && (
            <>
              <p className="speak-label">{t("languages.speak.dialect")}</p>
              <div
                className="speak-chips"
                role="group"
                aria-label={t("languages.speak.dialect")}
              >
                {chip(
                  "",
                  !variety?.dialect,
                  () => save({ dialect: null }),
                  <>
                    <span>
                      {language === "ar"
                        ? t("languages.speak.modernStandard")
                        : t("languages.speak.standard")}
                    </span>
                    <Meter rating={dialectRatingFor(v.baseCer)} />
                    <span>
                      {t(`models.rating.${dialectRatingFor(v.baseCer).word}`)}
                    </span>
                  </>,
                )}
                {v.dialects.map((d) => {
                  const rating = dialectRatingFor(d.cer);
                  return chip(
                    d.code,
                    variety?.dialect === d.code,
                    () => save({ dialect: d.code }),
                    <>
                      <span>{dialectName(d, language, ui)}</span>
                      <Meter rating={rating} />
                      <span>{t(`models.rating.${rating.word}`)}</span>
                    </>,
                  );
                })}
              </div>
            </>
          )}

          {v.regions.length > 1 && (
            <>
              <p className="speak-label">{t("languages.speak.accent")}</p>
              <div
                className="speak-chips"
                role="group"
                aria-label={t("languages.speak.accent")}
              >
                {chip(
                  "",
                  !variety?.region,
                  () => save({ region: null }),
                  t("languages.speak.anyRegion"),
                )}
                {regions.map((r) =>
                  chip(
                    r,
                    variety?.region === r,
                    () => save({ region: r }),
                    regionName(r, ui),
                  ),
                )}
                {!more && hidden > 0 && (
                  <button
                    className="speak-chip more"
                    onClick={() => setMore(true)}
                  >
                    {t("languages.speak.more", { count: hidden })}
                  </button>
                )}
              </div>
            </>
          )}

          {v.scripts.length > 0 && (
            <>
              <p className="speak-label">{t("languages.speak.writeIn")}</p>
              <div
                className="speak-chips"
                role="group"
                aria-label={t("languages.speak.writeIn")}
              >
                {chip(
                  "",
                  !variety?.script,
                  () => save({ script: null }),
                  t("languages.speak.usualScript"),
                )}
                {v.scripts.map((s) =>
                  chip(
                    s,
                    variety?.script === s,
                    () => save({ script: s }),
                    scriptName(s, ui),
                  ),
                )}
              </div>
            </>
          )}
        </div>
      )}
    </div>
  );
};
