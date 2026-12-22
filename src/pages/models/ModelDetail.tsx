import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { ActionGlyph } from "@/components/shell/Glyph";
import { useNavigate } from "@/components/shell/navigation";
import { RatingWord } from "@/components/shared/RatingMeter";
import type { useModelRouting } from "@/hooks/useModelRouting";
import { languageList, languageName } from "@/lib/constants/languages";
import { covers, errorOn } from "@/lib/models/kalimaModels";
import { alsoGreatAt } from "@/lib/models/catalog";
import {
  formatDecimal,
  formatSize,
  ratingFor,
  scoredByCharacter,
} from "@/lib/models/rating";
import { getTranslatedModelDescription } from "@/lib/utils/modelTranslation";
import { MacSpeedBars } from "./MacSpeedBars";
import { bestKey, type ModelView } from "./modelView";

type Routing = ReturnType<typeof useModelRouting>;

/**
 * The model detail panel (main-window board, model-detail): what the model
 * is, whether it's in use, its download, what it's best for, how it does in
 * your languages, which languages use it, and its facts. Keyed by model, so
 * it fades in (160 ms) whenever the selection changes.
 */
export const ModelDetail: React.FC<{ view: ModelView; routing: Routing }> = ({
  view,
  routing,
}) => {
  const { t, i18n } = useTranslation();
  const ui = i18n.language;
  const go = useNavigate();
  const [confirming, setConfirming] = useState(false);
  const removeRef = useRef<HTMLButtonElement>(null);
  const confirmRef = useRef<HTMLButtonElement>(null);
  // The question replaces the Remove button: keyboard focus moves to it.
  useEffect(() => {
    if (confirming) confirmRef.current?.focus();
  }, [confirming]);
  const { model, state, paused, pct, usedFor, chosenFor } = view;
  const { languages, assignments } = routing;
  const size = formatSize(model.sizeMib, ui);
  const names = (codes: string[]) => languageList(codes, ui);
  const also = alsoGreatAt(model.catalog, languages);
  // A paused download can be thrown away too.
  const canRemove =
    (model.info.is_downloaded || model.info.partial_size > 0) && state !== "dl";

  // What removing it changes: only for one that's in use now.
  const others = routing.listed.filter(
    (m) => m.info.is_downloaded && m.id !== model.id,
  );
  const lost = usedFor.filter((code) => !others.some((m) => covers(m, code)));
  const moved = usedFor.filter((code) => !lost.includes(code));
  const removeLines = [
    t("models.detail.removeAsk", { name: model.name, size }),
    ...(model.info.is_downloaded && !others.length
      ? [t("models.detail.removeOnly")]
      : [
          moved.length &&
            t("models.detail.removeMoved", { languages: names(moved) }),
          lost.length &&
            t("models.detail.removeLost", { languages: names(lost) }),
        ]),
    model.info.is_custom
      ? t("models.detail.removeCustom")
      : t("models.detail.removeAgain"),
  ].filter(Boolean);

  const best = model.catalog
    ? t(`models.best.${bestKey(model.catalog.id)}`, {
        defaultValue: getTranslatedModelDescription(model.info, t),
      })
    : getTranslatedModelDescription(model.info, t);

  const canUse =
    (state === "mac" || state === "use") &&
    languages.some(
      (code) =>
        assignments[code] !== model.id && errorOn(model, code) !== undefined,
    );

  return (
    <div className="card scroll detail model-detail" data-step={model.id}>
      <header className="model-detail-heading">
        <div>
          <h2>{model.name}</h2>
          <span className="sub">
            {[model.maker, model.licence ?? t("models.facts.ownLicence")]
              .filter(Boolean)
              .join(" · ")}
          </span>
        </div>
      </header>

      <div className="model-detail-actions">
        {chosenFor.length > 0 && (
          <span className="chosen-line">
            {state === "dl"
              ? t("models.detail.chosenReady", {
                  languages: names(chosenFor),
                })
              : t("models.detail.chosenDownload", {
                  languages: names(chosenFor),
                })}
          </span>
        )}
        {state === "dl" && (
          <>
            <span
              className={`model-detail-progress${paused ? " paused" : ""}`}
              role="progressbar"
              aria-label={model.name}
              aria-valuenow={pct}
              aria-valuemin={0}
              aria-valuemax={100}
            >
              <span>
                {paused
                  ? t("models.detail.pausedText", { pct, size })
                  : t("models.detail.pctText", { pct, size })}
              </span>
              <span className="track">
                <span style={{ "--p": pct / 100 } as React.CSSProperties} />
              </span>
            </span>
            <button
              className="btn secondary sm"
              onClick={() =>
                paused ? routing.resume(model.id) : routing.pause(model.id)
              }
            >
              <ActionGlyph name={paused ? "download" : "pause"} />
              {paused ? t("models.detail.resume") : t("models.detail.pause")}
            </button>
          </>
        )}
        {state === "none" && (
          <button
            className="btn primary"
            onClick={() => routing.download(model.id)}
          >
            <ActionGlyph name="download" />
            {t("models.detail.download", { size })}
          </button>
        )}
        {canUse && (
          <button
            className="btn secondary"
            onClick={() => routing.assignToAll(model.id)}
          >
            {t("models.detail.useAll")}
          </button>
        )}
      </div>
      {best && (
        <div className="dsec model-purpose">
          <span>{best}</span>
        </div>
      )}

      {languages.length > 0 && (
        <div className="dsec">
          <span className="lbl">{t("models.detail.yourLanguages")}</span>
          {languages.map((code) => {
            const error = errorOn(model, code);
            const n = error == null ? "" : formatDecimal(error, 1, ui);
            const mine = assignments[code] === model.id;
            const name = languageName(code, ui);
            return (
              <div key={code} className="model-grade-row">
                <span className="model-grade-lang">{name}</span>
                <span className="model-grade-score">
                  <RatingWord rating={ratingFor(error)} />
                  <span className="model-grade-line">
                    {error === undefined
                      ? t("models.detail.doesNotKnow")
                      : error === null
                        ? t("models.detail.notMeasuredLanguage")
                        : scoredByCharacter(code)
                          ? t("models.detail.wrongCharacters", { n })
                          : t("models.detail.wrongWords", { n })}
                  </span>
                </span>
                {mine ? (
                  <span className="model-grade-use">
                    <ActionGlyph name="check" />
                    {model.info.is_downloaded
                      ? t("models.state.inUse")
                      : t("models.detail.chosen")}
                  </span>
                ) : error !== undefined ? (
                  <button
                    className="btn secondary sm"
                    aria-label={t("models.detail.useForLanguage", {
                      language: name,
                    })}
                    onClick={async () => {
                      await routing.setLanguageModel(code, model.id);
                      if (state === "none") routing.download(model.id);
                    }}
                  >
                    {t("models.detail.use")}
                  </button>
                ) : (
                  <span />
                )}
              </div>
            );
          })}
          <button
            className="act quiet model-language-settings"
            onClick={() => go({ kind: "settings", group: "languages" })}
          >
            <ActionGlyph name="globe2" />
            {t("models.routing.settings")}
          </button>
        </div>
      )}

      {also.length > 0 && (
        <div className="dsec">
          <span className="lbl">
            {languages.length > 0
              ? t("models.detail.alsoGreat")
              : t("models.detail.greatIn")}
          </span>
          <span className="model-also">
            {new Intl.ListFormat(ui, { type: "unit", style: "short" }).format(
              also.slice(0, 16).map((code) => languageName(code, ui)),
            )}
            {also.length > 16
              ? ` +${(also.length - 16).toLocaleString(ui)}`
              : ""}
          </span>
        </div>
      )}

      <div className="dsec">
        <span className="lbl">{t("models.facts.about")}</span>
        <div className="kv">
          <span>{t("models.facts.speed")}</span>
          <span className="model-speed">
            <MacSpeedBars seconds={model.macSeconds} />
            {model.macSeconds == null
              ? t("models.facts.notMeasured")
              : t("models.facts.speedLine", {
                  s: formatDecimal(model.macSeconds, 2, ui),
                })}
            {model.macSeconds != null && (
              <span className="model-speed-note">
                {t("models.facts.measured")}
              </span>
            )}
          </span>
        </div>
        <div className="kv">
          <span>{t("models.facts.size")}</span>
          <span>{size}</span>
        </div>
        <div className="kv">
          <span>{t("models.facts.languages")}</span>
          <span>
            {t("models.facts.languageCount", { count: model.languageCount })}
          </span>
        </div>
        <div className="kv">
          <span>{t("models.facts.licence")}</span>
          <span>{model.licence ?? t("models.facts.ownLicence")}</span>
        </div>
      </div>

      {canRemove && !confirming && (
        <div className="model-remove">
          <button
            ref={removeRef}
            className="act danger"
            onClick={() => setConfirming(true)}
          >
            <ActionGlyph name="trash" />
            {t("models.detail.remove")}
          </button>
        </div>
      )}
      {canRemove && confirming && (
        <div
          className="expand model-remove-confirm"
          role="group"
          aria-label={t("models.detail.remove")}
        >
          <span>{removeLines.join(" ")}</span>
          <button
            ref={confirmRef}
            className="btn danger sm"
            onClick={async () => {
              setConfirming(false);
              await routing.remove(model.id);
            }}
          >
            <ActionGlyph name="trash" />
            {t("models.detail.removeConfirm")}
          </button>
          <button
            className="act quiet"
            onClick={() => {
              setConfirming(false);
              requestAnimationFrame(() => removeRef.current?.focus());
            }}
          >
            {t("models.detail.cancel")}
          </button>
        </div>
      )}
    </div>
  );
};
