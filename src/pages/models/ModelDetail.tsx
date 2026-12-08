import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { ActionGlyph } from "@/components/shell/Glyph";
import { useNavigate } from "@/components/shell/navigation";
import { RatingWord } from "@/components/shared/RatingMeter";
import type { useModelRouting } from "@/hooks/useModelRouting";
import { languageList, languageName } from "@/lib/constants/languages";
import { errorOn } from "@/lib/models/kalimaModels";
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
  const { model, state, paused, pct, usedFor, chosenFor } = view;
  const { languages, assignments, byId } = routing;
  const size = formatSize(model.sizeMib, ui);
  const names = (codes: string[]) => languageList(codes, ui);
  const also = alsoGreatAt(model.catalog, languages);
  const assignedElsewhere = routing.settings?.selected_model === model.id;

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
        <div className="model-detail-icon">
          <svg className="ai" viewBox="0 0 16 16" aria-hidden="true">
            <path d="M3 6v4m3-6v8m4-8v8m3-6v4" />
          </svg>
        </div>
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
        {state === "use" && (
          <span className="model-use-line">
            <ActionGlyph
              name="check"
              style={{ color: "var(--accent)", strokeWidth: 2 }}
            />
            {t("models.detail.useLine", { languages: names(usedFor) })}
          </span>
        )}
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
                <span style={{ width: `${pct}%` }} />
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
        {state === "mac" && !assignedElsewhere && !confirming && (
          <button className="act danger" onClick={() => setConfirming(true)}>
            <ActionGlyph name="trash" />
            {t("models.detail.remove")}
          </button>
        )}
      </div>
      {state === "mac" && !assignedElsewhere && confirming && (
        <div
          className="expand model-remove-confirm"
          role="group"
          aria-label={t("models.detail.remove")}
        >
          <span>
            {t("models.detail.removeAsk", { name: model.name, size })}
          </span>
          <button
            className="btn danger sm"
            onClick={async () => {
              setConfirming(false);
              await routing.remove(model.id);
            }}
          >
            <ActionGlyph name="trash" />
            {t("models.detail.removeConfirm")}
          </button>
          <button className="act quiet" onClick={() => setConfirming(false)}>
            {t("models.detail.cancel")}
          </button>
        </div>
      )}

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
            return (
              <div key={code} className="model-grade-row">
                <span className="model-grade-lang">
                  {languageName(code, ui)}
                </span>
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
              </div>
            );
          })}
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

      {languages.length > 0 && (
        <div className="dsec">
          <span className="lbl">{t("models.detail.useFor")}</span>
          <div className="model-language-buttons">
            {languages.map((code) => {
              const on = assignments[code] === model.id;
              const ok = errorOn(model, code) !== undefined;
              return (
                <button
                  key={code}
                  className="pchip"
                  aria-pressed={on}
                  aria-disabled={!ok}
                  onClick={async () => {
                    if (!ok || on) return;
                    await routing.setLanguageModel(code, model.id);
                    if (state === "none") {
                      routing.download(model.id);
                    }
                  }}
                >
                  {languageName(code, ui)}
                </button>
              );
            })}
          </div>
        </div>
      )}

      {languages.length > 0 && (
        <div className="model-routing">
          <div className="model-routing-header">
            <strong>{t("models.routing.title")}</strong>
            <span className="sub">
              {routing.automatic
                ? t("models.routing.automatic")
                : t("models.routing.manual")}
            </span>
          </div>
          {languages.map((code) => {
            const id = assignments[code] ?? "";
            const compatible = routing.listed
              .filter((m) => errorOn(m, code) !== undefined)
              .sort((a, b) => {
                const aReady = a.info.is_downloaded ? 0 : 1;
                const bReady = b.info.is_downloaded ? 0 : 1;
                if (aReady !== bReady) return aReady - bReady;
                return (errorOn(a, code) ?? 999) - (errorOn(b, code) ?? 999);
              });
            return (
              <div key={code} className="model-route">
                <span>{languageName(code, ui)}</span>
                <select
                  className="select"
                  aria-label={languageName(code, ui)}
                  value={id}
                  onChange={async (e) => {
                    const nextId = e.target.value;
                    if (!nextId) return;
                    await routing.setLanguageModel(code, nextId);
                    const picked = byId.get(nextId);
                    if (picked && !picked.info.is_downloaded) {
                      routing.download(nextId);
                    }
                  }}
                >
                  {!id && (
                    <option value="">{t("models.routing.choose")}</option>
                  )}
                  {compatible.map((m) => (
                    <option key={m.id} value={m.id}>
                      {m.name}
                      {m.info.is_downloaded
                        ? ""
                        : ` (${formatSize(m.sizeMib, ui)})`}
                    </option>
                  ))}
                </select>
              </div>
            );
          })}
          <button
            className="act"
            onClick={() => go({ kind: "settings", group: "languages" })}
          >
            <ActionGlyph name="globe2" />
            {t("models.routing.settings")}
          </button>
        </div>
      )}

      <div className="dsec">
        <span className="lbl">{t("models.facts.onMac")}</span>
        <div className="kv">
          <span>{t("models.facts.speed")}</span>
          <span className="model-speed">
            <MacSpeedBars seconds={model.macSeconds} />
            {model.macSeconds == null
              ? t("models.facts.notMeasured")
              : t("models.facts.speedLine", {
                  s: formatDecimal(model.macSeconds, 2, ui),
                })}
          </span>
        </div>
        {model.macSeconds != null && (
          <span className="model-speed-note">{t("models.facts.measured")}</span>
        )}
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
    </div>
  );
};
