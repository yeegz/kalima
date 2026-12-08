import React, { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { getLanguage, languageName } from "@/lib/constants/languages";
import {
  alsoGreatAt,
  errorFor,
  speaksAll,
  type CatalogModel,
} from "@/lib/models/catalog";
import { formatSize, ratingFor } from "@/lib/models/rating";
import { G, Glyph, Meter } from "../icons";
import type { Detection } from "../onboardingStore";
import type { useOnboardingModels } from "../useOnboardingModels";

interface ModelSheetProps {
  languages: string[];
  models: ReturnType<typeof useOnboardingModels>;
  selectedId: string | null;
  /** Models picked for one language only (code → catalog id). */
  languageModels: Record<string, string>;
  detection: Detection;
  onSelectModel: (id: string) => void;
  /** A model for this language alone; the others keep theirs. */
  onSelectLanguageModel: (code: string, id: string) => void;
  onChangeDetection: (mode: Detection) => void;
  onClose: () => void;
}

type PlanKind = "recommended" | "fastest" | "accurate";

const PLAN_STYLE: Record<
  PlanKind,
  { icon: string; tone: string; labelKey: string }
> = {
  recommended: {
    icon: G.star,
    tone: "t-ink",
    labelKey: "onboarding.sheets.model.recommended",
  },
  fastest: {
    icon: G.bolt,
    tone: "t-amber",
    labelKey: "onboarding.sheets.model.fastest",
  },
  accurate: {
    icon: G.target,
    tone: "t-blue",
    labelKey: "onboarding.sheets.model.mostAccurate",
  },
};

const speedWordKey = (speedScore: number | undefined): string => {
  if (speedScore == null) return "onboarding.sheets.model.speedModerate";
  if (speedScore >= 0.8) return "onboarding.sheets.model.speedVeryFast";
  if (speedScore >= 0.6) return "onboarding.sheets.model.speedFast";
  if (speedScore >= 0.4) return "onboarding.sheets.model.speedModerate";
  if (speedScore >= 0.2) return "onboarding.sheets.model.speedSlow";
  return "onboarding.sheets.model.speedVerySlow";
};

const LEGEND = [
  { level: 4, tone: "ex", key: "models.rating.excellent" },
  { level: 3, tone: "vg", key: "models.rating.veryGood" },
  { level: 2, tone: "gd", key: "models.rating.good" },
  { level: 1, tone: "fr", key: "models.rating.fair" },
  { level: 0, tone: "nt", key: "models.rating.notTested" },
] as const;

/**
 * Speech model sheet over Welcome: Recommended / Fastest / Most accurate
 * with four-bar quality meters, legend, and "More options" (per-language
 * model browser and Automatic vs Manual language detection).
 */
export const ModelSheet: React.FC<ModelSheetProps> = ({
  languages,
  models,
  selectedId,
  languageModels,
  detection,
  onSelectModel,
  onSelectLanguageModel,
  onChangeDetection,
  onClose,
}) => {
  const { t, i18n } = useTranslation();
  const ui = i18n.language;
  const [moreOpen, setMoreOpen] = useState(false);
  const [drillLang, setDrillLang] = useState<string | null>(null);
  const [search, setSearch] = useState("");
  const [showUntested, setShowUntested] = useState(false);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        if (drillLang) setDrillLang(null);
        else onClose();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [drillLang, onClose]);

  const effectiveLangs = languages.length ? languages : ["en"];

  // Map catalog picks into Recommended / Fastest / Most accurate (deduplicated).
  const plans = useMemo(() => {
    const out: { kind: PlanKind; model: CatalogModel }[] = [];
    const seen = new Set<string>();
    const add = (kind: PlanKind, model: CatalogModel | undefined) => {
      if (!model || seen.has(model.id)) return;
      seen.add(model.id);
      out.push({ kind, model });
    };
    const rec = models.picks[0]?.model ?? models.offered[0];
    add("recommended", rec);
    const fast =
      models.picks.find((p) => p.role === "faster")?.model ??
      [...models.offered].sort(
        (a, b) =>
          (models.infoFor(b)?.speed_score ?? 0) -
          (models.infoFor(a)?.speed_score ?? 0),
      )[0];
    add("fastest", fast);
    const acc =
      models.picks.find((p) => p.role === "accurate")?.model ??
      [...models.offered].sort(
        (a, b) =>
          (models.infoFor(b)?.accuracy_score ?? 0) -
          (models.infoFor(a)?.accuracy_score ?? 0),
      )[0];
    add("accurate", acc);
    return out;
  }, [models.picks, models.offered, models.infoFor]);

  // Models already downloaded that know every language, besides the above.
  const onDevice = models.offered.filter(
    (m) =>
      models.infoFor(m)?.is_downloaded &&
      speaksAll(m, effectiveLangs) &&
      !plans.some((p) => p.model.id === m.id),
  );

  const activeId = selectedId ?? plans[0]?.model.id ?? null;
  const recommendedId = plans[0]?.model.id ?? null;

  const modelSize = (m: CatalogModel) => {
    const mb = models.infoFor(m)?.size_mb;
    return mb ? formatSize(mb, ui) : "";
  };

  const modelMeta = (m: CatalogModel) => {
    const info = models.infoFor(m);
    const parts = [
      info?.is_downloaded
        ? t("onboarding.sheets.model.onDevice")
        : modelSize(m),
      t(speedWordKey(info?.speed_score)),
    ].filter(Boolean);
    return parts.join(" · ");
  };

  // Up to four more languages the model is very good at, then "+N".
  const alsoFor = (m: CatalogModel) => {
    const codes = alsoGreatAt(m, effectiveLangs);
    if (!codes.length) return "";
    const names = new Intl.ListFormat(ui, {
      type: "unit",
      style: "short",
    }).format(codes.slice(0, 4).map((code) => languageName(code, ui)));
    const rest = codes.length - 4;
    return t("onboarding.sheets.model.alsoGreat", {
      languages: rest > 0 ? `${names} +${rest.toLocaleString(ui)}` : names,
    });
  };

  const summaryFor = (m: CatalogModel) => {
    if (effectiveLangs.length === 1) {
      const code = effectiveLangs[0];
      const r = ratingFor(errorFor(m, code));
      return t("onboarding.sheets.model.singleSummary", {
        quality: t(`models.rating.${r.word}`),
        language: languageName(code, ui),
      });
    }
    const great = effectiveLangs.filter(
      (c) => ratingFor(errorFor(m, c)).level >= 3,
    ).length;
    if (great === effectiveLangs.length) {
      return t("onboarding.sheets.model.greatAll", {
        count: effectiveLangs.length,
      });
    }
    return t("onboarding.sheets.model.greatSome", {
      great,
      total: effectiveLangs.length,
    });
  };

  const drillModels = useMemo(() => {
    if (!drillLang) return [];
    const q = search.trim().toLocaleLowerCase();
    return [...models.offered]
      .filter((m) => {
        if (q && !m.name.toLocaleLowerCase().includes(q)) return false;
        if (!showUntested && errorFor(m, drillLang) == null) return false;
        return true;
      })
      .sort((a, b) => {
        // Kalima's pick first, then the fewest wrong words.
        if (a.id === recommendedId) return -1;
        if (b.id === recommendedId) return 1;
        const ea = errorFor(a, drillLang) ?? 999;
        const eb = errorFor(b, drillLang) ?? 999;
        return ea - eb;
      });
  }, [drillLang, models.offered, search, showUntested, recommendedId]);

  return (
    <>
      <div className="sheet-scrim" aria-hidden="true" onClick={onClose} />
      <div
        className="sheet"
        role="dialog"
        aria-modal="true"
        aria-labelledby="onb-model-title"
        tabIndex={-1}
      >
        <div className="sheet-head">
          {drillLang && (
            <button
              type="button"
              className="sheet-back"
              aria-label={t("onboarding.sheets.model.backToModel")}
              onClick={() => {
                setDrillLang(null);
                setSearch("");
              }}
            >
              <Glyph d={G.back} size={16} className="flip-rtl" />
            </button>
          )}
          <h2 id="onb-model-title" className="sheet-title">
            {drillLang
              ? languageName(drillLang, ui)
              : t("onboarding.sheets.model.title")}
          </h2>
          <button
            type="button"
            className="btn primary sheet-done"
            onClick={onClose}
          >
            {t("onboarding.sheets.done")}
          </button>
        </div>

        {drillLang ? (
          <>
            <label className="sheet-search">
              <Glyph d={G.search} size={15} />
              <input
                type="search"
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                placeholder={t("onboarding.sheets.model.searchPlaceholder")}
                aria-label={t("onboarding.sheets.model.searchPlaceholder")}
              />
            </label>
            <div className="sheet-body">
              <div className="sheet-list" role="radiogroup">
                {drillModels.length === 0 ? (
                  <div className="sheet-empty sub">
                    {t("onboarding.sheets.model.noMatch")}
                  </div>
                ) : (
                  drillModels.map((m) => {
                    const r = ratingFor(errorFor(m, drillLang));
                    const checked =
                      m.id === (languageModels[drillLang] ?? activeId);
                    return (
                      <button
                        key={m.id}
                        type="button"
                        role="radio"
                        aria-checked={checked}
                        className="sheet-row"
                        onClick={() => {
                          onSelectLanguageModel(drillLang, m.id);
                          setDrillLang(null);
                        }}
                      >
                        <span className="sheet-main">
                          <strong>{m.name}</strong>
                          <span className="sub">{modelMeta(m)}</span>
                        </span>
                        <span className="rate">
                          <Meter level={r.level} tone={r.tone} />
                          <span className="q-word">
                            {t(`models.rating.${r.word}`)}
                          </span>
                        </span>
                        {checked && (
                          <span className="language-check" aria-hidden="true">
                            <Glyph d={G.check} size={14} />
                          </span>
                        )}
                      </button>
                    );
                  })
                )}
              </div>
              <button
                type="button"
                className="text-action sheet-more"
                onClick={() => setShowUntested((s) => !s)}
              >
                {showUntested
                  ? t("onboarding.sheets.model.hideUntested")
                  : t("onboarding.sheets.model.showUntested")}
              </button>
            </div>
          </>
        ) : (
          <div className="sheet-body">
            <div className="plan-list" role="radiogroup">
              {plans.map(({ kind, model }) => {
                const style = PLAN_STYLE[kind];
                const checked = model.id === activeId;
                return (
                  <button
                    key={kind}
                    type="button"
                    role="radio"
                    aria-checked={checked}
                    className="plan"
                    onClick={() => onSelectModel(model.id)}
                  >
                    <span
                      className={`plan-ic ${style.tone}`}
                      aria-hidden="true"
                    >
                      <Glyph d={style.icon} size={16} />
                    </span>
                    <span className="plan-body">
                      <span className="plan-top">
                        <strong>{t(style.labelKey)}</strong>
                        {kind === "recommended" && (
                          <span className="plan-tag">
                            {t("onboarding.sheets.model.kalimaPick")}
                          </span>
                        )}
                      </span>
                      <span className="plan-meta">
                        {model.name} · {modelMeta(model)}
                      </span>
                      {checked ? (
                        <span className="plan-langs">
                          {effectiveLangs.map((code) => {
                            const r = ratingFor(errorFor(model, code));
                            return (
                              <span key={code} className="lq">
                                <bdi lang={code}>
                                  {getLanguage(code).native}
                                </bdi>
                                <Meter level={r.level} tone={r.tone} />
                                <span>{t(`models.rating.${r.word}`)}</span>
                              </span>
                            );
                          })}
                        </span>
                      ) : (
                        <span className="plan-sum">{summaryFor(model)}</span>
                      )}
                      {alsoFor(model) && (
                        <span className="plan-also">{alsoFor(model)}</span>
                      )}
                    </span>
                    <span className="plan-radio" aria-hidden="true">
                      <Glyph d={G.check} size={12} strokeWidth={2.2} />
                    </span>
                  </button>
                );
              })}
            </div>

            {onDevice.length > 0 && (
              <>
                <div className="sheet-label">
                  {t("onboarding.sheets.model.onDevice")}
                </div>
                <div className="sheet-list" role="radiogroup">
                  {onDevice.map((m) => {
                    const checked = m.id === activeId;
                    return (
                      <button
                        key={m.id}
                        type="button"
                        role="radio"
                        aria-checked={checked}
                        className="sheet-row"
                        onClick={() => onSelectModel(m.id)}
                      >
                        <span className="sheet-main">
                          <strong>{m.name}</strong>
                          <span className="sub">{summaryFor(m)}</span>
                        </span>
                        {checked && (
                          <span className="language-check" aria-hidden="true">
                            <Glyph d={G.check} size={14} />
                          </span>
                        )}
                      </button>
                    );
                  })}
                </div>
              </>
            )}

            <div className="legend" aria-hidden="true">
              {LEGEND.map((item) => (
                <span key={item.key}>
                  <Meter level={item.level} tone={item.tone} />
                  {t(item.key)}
                </span>
              ))}
            </div>

            <button
              type="button"
              className="adv-toggle"
              aria-expanded={moreOpen}
              onClick={() => setMoreOpen((o) => !o)}
            >
              <Glyph d={G.chevronEnd} size={13} className="adv-chev" />
              {t("onboarding.sheets.model.moreOptions")}
            </button>

            {moreOpen && (
              <div className="adv">
                <div className="sheet-label">
                  {t("onboarding.sheets.model.byLanguage")}
                </div>
                <div className="sheet-list">
                  {effectiveLangs.map((code) => {
                    const activeModel =
                      models.offered.find(
                        (m) => m.id === (languageModels[code] ?? activeId),
                      ) ?? plans[0]?.model;
                    const r = activeModel
                      ? ratingFor(errorFor(activeModel, code))
                      : ratingFor(null);
                    return (
                      <button
                        key={code}
                        type="button"
                        className="sheet-row"
                        onClick={() => setDrillLang(code)}
                      >
                        <span className="sheet-main">
                          <bdi lang={code}>{getLanguage(code).native}</bdi>
                          <span className="sub">{activeModel?.name ?? ""}</span>
                        </span>
                        <span className="rate">
                          <Meter level={r.level} tone={r.tone} />
                          <span className="q-word">
                            {t(`models.rating.${r.word}`)}
                          </span>
                        </span>
                        <Glyph
                          d={G.chevronEnd}
                          size={14}
                          className="sheet-chev"
                        />
                      </button>
                    );
                  })}
                </div>

                <div className="sheet-foot">
                  <div className="sheet-main">
                    <strong>{t("onboarding.sheets.model.detection")}</strong>
                    <span className="sub">
                      {detection === "auto"
                        ? t("onboarding.sheets.model.detectionAutoHint")
                        : t("onboarding.sheets.model.detectionManualHint")}
                    </span>
                  </div>
                  <div
                    className="sheet-seg"
                    role="group"
                    aria-label={t("onboarding.sheets.model.detection")}
                  >
                    <button
                      type="button"
                      aria-pressed={detection === "auto"}
                      onClick={() => onChangeDetection("auto")}
                    >
                      {t("onboarding.sheets.model.automatic")}
                    </button>
                    <button
                      type="button"
                      aria-pressed={detection === "manual"}
                      onClick={() => onChangeDetection("manual")}
                    >
                      {t("onboarding.sheets.model.manual")}
                    </button>
                  </div>
                </div>
              </div>
            )}
          </div>
        )}
      </div>
    </>
  );
};
