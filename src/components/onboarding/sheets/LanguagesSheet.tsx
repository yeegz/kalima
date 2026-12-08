import React, { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { getLanguage, languageName } from "@/lib/constants/languages";
import { useRegistry, type RegistryLanguage } from "@/lib/languages/registry";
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
import { G, Glyph, Meter } from "../icons";
import type { Speak } from "../onboardingStore";

interface LanguagesSheetProps {
  languages: string[];
  speak: Record<string, Speak>;
  onChangeLanguages: (next: string[]) => void;
  onChangeSpeak: (code: string, next: Speak) => void;
  onClose: () => void;
}

const MAX_RESULTS = 40;

/**
 * Languages sheet over Welcome: search all languages (prefix matches first,
 * up to 40), add/remove/make-main, and expand "How you speak" per language
 * (dialect with 4-bar meter, accent with Apple regions first, and script).
 */
export const LanguagesSheet: React.FC<LanguagesSheetProps> = ({
  languages,
  speak,
  onChangeLanguages,
  onChangeSpeak,
  onClose,
}) => {
  const { t, i18n } = useTranslation();
  const ui = i18n.language;
  const registry = useRegistry();
  const [query, setQuery] = useState("");
  const [expanded, setExpanded] = useState<string | null>(null);
  const [showAllRegions, setShowAllRegions] = useState<Record<string, boolean>>(
    {},
  );
  const searchRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    searchRef.current?.focus();
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const matches = useMemo<RegistryLanguage[]>(() => {
    const q = query.trim().toLocaleLowerCase();
    if (!q || !registry) return [];
    const picked = new Set(languages);
    const prefix: RegistryLanguage[] = [];
    const contains: RegistryLanguage[] = [];
    for (const lang of registry) {
      if (picked.has(lang.code)) continue;
      const fields = [lang.en, lang.native, lang.code].map((s) =>
        s.toLocaleLowerCase(),
      );
      if (fields.some((f) => f.startsWith(q))) {
        prefix.push(lang);
      } else if (fields.some((f) => f.includes(q))) {
        contains.push(lang);
      }
      if (prefix.length >= MAX_RESULTS) break;
    }
    return [...prefix, ...contains].slice(0, MAX_RESULTS);
  }, [query, registry, languages]);

  const addLanguage = (code: string) => {
    if (languages.includes(code)) return;
    onChangeLanguages([...languages, code]);
    setQuery("");
    searchRef.current?.focus();
  };

  const removeLanguage = (code: string) => {
    onChangeLanguages(languages.filter((c) => c !== code));
    if (expanded === code) setExpanded(null);
  };

  const makeMain = (code: string) => {
    onChangeLanguages([code, ...languages.filter((c) => c !== code)]);
  };

  const speakToVariety = (s: Speak | undefined) =>
    s
      ? { dialect: s.d || null, region: s.r || null, script: s.s || null }
      : null;

  return (
    <>
      <div className="sheet-scrim" aria-hidden="true" onClick={onClose} />
      <div
        className="sheet"
        role="dialog"
        aria-modal="true"
        aria-labelledby="onb-languages-title"
        tabIndex={-1}
      >
        <div className="sheet-head">
          <h2 id="onb-languages-title" className="sheet-title">
            {t("onboarding.sheets.languages.title")}
          </h2>
          <button
            type="button"
            className="btn primary sheet-done"
            onClick={onClose}
          >
            {t("onboarding.sheets.done")}
          </button>
        </div>

        <label className="sheet-search">
          <Glyph d={G.search} size={15} />
          <input
            ref={searchRef}
            type="search"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && matches.length > 0) {
                e.preventDefault();
                addLanguage(matches[0].code);
              }
            }}
            placeholder={t("onboarding.sheets.languages.searchPlaceholder")}
            aria-label={t("onboarding.sheets.languages.searchPlaceholder")}
          />
        </label>

        <div className="sheet-body">
          {query.trim() ? (
            <>
              <div className="sheet-label">
                {t("onboarding.sheets.languages.matching")}
              </div>
              <div className="sheet-list">
                {matches.length === 0 ? (
                  <div className="sheet-empty sub">
                    {t("onboarding.sheets.languages.noMatch")}
                  </div>
                ) : (
                  matches.map((lang) => (
                    <button
                      key={lang.code}
                      type="button"
                      className="sheet-row"
                      onClick={() => addLanguage(lang.code)}
                    >
                      <span className="lang-tile" aria-hidden="true">
                        {lang.code.toUpperCase().slice(0, 3)}
                      </span>
                      <span className="sheet-main">
                        <bdi lang={lang.code}>{lang.native || lang.en}</bdi>
                        {lang.native && lang.native !== lang.en && (
                          <span className="sub">{lang.en}</span>
                        )}
                      </span>
                      <span className="sheet-add">
                        <Glyph d={G.add} size={13} />
                        {t("onboarding.sheets.languages.add")}
                      </span>
                    </button>
                  ))
                )}
              </div>
            </>
          ) : (
            <>
              <div className="sheet-label">
                {t("onboarding.sheets.languages.yours")}
              </div>
              <div className="sheet-list">
                {languages.length === 0 ? (
                  <div className="sheet-empty sub">
                    {t("onboarding.sheets.languages.empty")}
                  </div>
                ) : (
                  languages.map((code, idx) => {
                    const info = getLanguage(code);
                    const enName = languageName(code, ui);
                    const v = varietiesOf(code);
                    const canSpeak = hasVarieties(v);
                    const cur = speak[code] ?? {};
                    const isOpen = expanded === code;
                    const label =
                      varietyLabel(code, speakToVariety(cur), ui) ??
                      t("languages.speak.any");
                    const first = firstRegions(v);
                    const showMore = showAllRegions[code] ?? false;
                    const regions = showMore
                      ? [
                          ...first,
                          ...v.regions.filter((r) => !first.includes(r)),
                        ]
                      : first;
                    const hiddenCount = v.regions.length - first.length;

                    return (
                      <React.Fragment key={code}>
                        <div className="sheet-row">
                          <span className="lang-tile" aria-hidden="true">
                            {code.toUpperCase().slice(0, 3)}
                          </span>
                          <span className="sheet-main">
                            <bdi lang={code}>{info.native}</bdi>
                            {info.native !== enName && (
                              <span className="sub">{enName}</span>
                            )}
                            {canSpeak && (
                              <button
                                type="button"
                                className="speak-btn"
                                aria-expanded={isOpen}
                                onClick={() =>
                                  setExpanded(isOpen ? null : code)
                                }
                              >
                                <Glyph d={G.speak} size={13} />
                                <span>
                                  {t("onboarding.sheets.languages.howYouSpeak")}
                                  : {label}
                                </span>
                                <Glyph
                                  d={G.chevronDown}
                                  size={12}
                                  className="speak-chev"
                                />
                              </button>
                            )}
                          </span>
                          {idx === 0 ? (
                            <span className="plan-tag">
                              {t("onboarding.sheets.languages.main")}
                            </span>
                          ) : (
                            <button
                              type="button"
                              className="make-main"
                              aria-label={t(
                                "onboarding.sheets.languages.makeMainAria",
                                { name: info.native },
                              )}
                              onClick={() => makeMain(code)}
                            >
                              <Glyph d={G.makeMain} size={12} />
                              {t("onboarding.sheets.languages.makeMain")}
                            </button>
                          )}
                          <button
                            type="button"
                            className="sheet-remove"
                            aria-label={t(
                              "onboarding.sheets.languages.removeAria",
                              { name: info.native },
                            )}
                            onClick={() => removeLanguage(code)}
                          >
                            <Glyph d={G.remove} size={13} />
                          </button>
                        </div>

                        {canSpeak && isOpen && (
                          <div className="speak-panel">
                            {v.dialects.length > 0 && (
                              <div>
                                <div className="speak-label">
                                  {t("languages.speak.dialect")}
                                </div>
                                <div className="speak-chips">
                                  <button
                                    type="button"
                                    className="speak-chip"
                                    aria-pressed={!cur.d}
                                    onClick={() =>
                                      onChangeSpeak(code, { ...cur, d: "" })
                                    }
                                  >
                                    <span>
                                      {v.base === "Modern Standard"
                                        ? t("languages.speak.modernStandard")
                                        : t("languages.speak.standard")}
                                    </span>
                                    {v.baseCer != null && (
                                      <Meter
                                        level={
                                          dialectRatingFor(v.baseCer).level
                                        }
                                        tone={dialectRatingFor(v.baseCer).tone}
                                      />
                                    )}
                                  </button>
                                  {v.dialects.map((d) => {
                                    const r = dialectRatingFor(d.cer);
                                    return (
                                      <button
                                        key={d.code}
                                        type="button"
                                        className="speak-chip"
                                        aria-pressed={cur.d === d.code}
                                        onClick={() =>
                                          onChangeSpeak(code, {
                                            ...cur,
                                            d: d.code,
                                          })
                                        }
                                      >
                                        <span>{dialectName(d, code, ui)}</span>
                                        <Meter level={r.level} tone={r.tone} />
                                      </button>
                                    );
                                  })}
                                </div>
                              </div>
                            )}

                            {v.regions.length > 1 && (
                              <div>
                                <div className="speak-label">
                                  {t("languages.speak.accent")}
                                </div>
                                <div className="speak-chips">
                                  <button
                                    type="button"
                                    className="speak-chip"
                                    aria-pressed={!cur.r}
                                    onClick={() =>
                                      onChangeSpeak(code, { ...cur, r: "" })
                                    }
                                  >
                                    {t("languages.speak.anyRegion")}
                                  </button>
                                  {regions.map((reg) => (
                                    <button
                                      key={reg}
                                      type="button"
                                      className="speak-chip"
                                      aria-pressed={cur.r === reg}
                                      onClick={() =>
                                        onChangeSpeak(code, { ...cur, r: reg })
                                      }
                                    >
                                      {regionName(reg, ui)}
                                    </button>
                                  ))}
                                  {!showMore && hiddenCount > 0 && (
                                    <button
                                      type="button"
                                      className="speak-chip more"
                                      onClick={() =>
                                        setShowAllRegions((prev) => ({
                                          ...prev,
                                          [code]: true,
                                        }))
                                      }
                                    >
                                      {t("languages.speak.more", {
                                        count: hiddenCount,
                                      })}
                                    </button>
                                  )}
                                </div>
                              </div>
                            )}

                            {v.scripts.length > 0 && (
                              <div>
                                <div className="speak-label">
                                  {t("languages.speak.writeIn")}
                                </div>
                                <div className="speak-chips">
                                  <button
                                    type="button"
                                    className="speak-chip"
                                    aria-pressed={!cur.s}
                                    onClick={() =>
                                      onChangeSpeak(code, { ...cur, s: "" })
                                    }
                                  >
                                    {t("languages.speak.usualScript")}
                                  </button>
                                  {v.scripts.map((sc) => (
                                    <button
                                      key={sc}
                                      type="button"
                                      className="speak-chip"
                                      aria-pressed={cur.s === sc}
                                      onClick={() =>
                                        onChangeSpeak(code, { ...cur, s: sc })
                                      }
                                    >
                                      {scriptName(sc, ui)}
                                    </button>
                                  ))}
                                </div>
                              </div>
                            )}
                          </div>
                        )}
                      </React.Fragment>
                    );
                  })
                )}
              </div>
            </>
          )}
        </div>
      </div>
    </>
  );
};
