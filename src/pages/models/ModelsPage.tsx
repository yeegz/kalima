import React, { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { ActionGlyph } from "@/components/shell/Glyph";
import { LanguageGrade } from "@/components/shared/RatingMeter";
import { useModelRouting } from "@/hooks/useModelRouting";
import { languageList } from "@/lib/constants/languages";
import { appModelFor, errorOn, pickFor } from "@/lib/models/kalimaModels";
import { formatDecimal, formatSize, ratingFor } from "@/lib/models/rating";
import { useModelStore } from "@/stores/modelStore";
import { MacSpeedBars } from "./MacSpeedBars";
import { ModelDetail } from "./ModelDetail";
import {
  compareViews,
  filterViews,
  viewOf,
  type CompareSort,
  type ModelFilter,
  type ModelView,
} from "./modelView";
import "./models.css";

/** The filter chips' glyphs, from the board (app_script.js filterIcons). */
const FILTER_GLYPHS: Record<ModelFilter, string> = {
  all: "M3 4h10M3 8h10m-10 4h10",
  mac: "M3 3.5h10v7H3zM2 12.5h12",
  fast: "M8.8 2.2 4.5 8.6h3.1l-.5 5.2 4.4-6.4H8.4z",
  acc: "M14 8a6 6 0 1 1-12 0 6 6 0 0 1 12 0zM5.3 8l1.8 1.8 3.2-3.4",
};
const FILTERS: ModelFilter[] = ["all", "mac", "fast", "acc"];

/**
 * Models (main-window board, isModels): Kalima's pick for your languages,
 * the list with a detail panel, or every model that covers your languages
 * side by side. `focus` is a model id to open.
 */
export const ModelsPage: React.FC<{
  focus?: string;
  onChangeLanguages?: () => void;
}> = ({ focus }) => {
  const { t, i18n } = useTranslation();
  const ui = i18n.language;
  const routing = useModelRouting();
  const loading = useModelStore((s) => s.loading);
  const { languages, listed, phaseOf, languagesOf } = routing;

  const [compare, setCompare] = useState(false);
  const [grading, setGrading] = useState(false);
  const gradingTrigger = useRef<HTMLButtonElement>(null);
  const gradingClose = useRef<HTMLButtonElement>(null);
  const [filter, setFilter] = useState<ModelFilter>("all");
  const [sortBy, setSortBy] = useState<CompareSort>("acc");
  const [selected, setSelected] = useState<string | undefined>(focus);
  useEffect(() => {
    if (focus) {
      setSelected(focus);
      setCompare(false);
    }
  }, [focus]);

  const views = useMemo(
    () => listed.map((m) => viewOf(m, phaseOf(m.id), languagesOf, languages)),
    [listed, phaseOf, languagesOf, languages],
  );
  const byId = useMemo(
    () => new Map(views.map((v) => [v.model.id, v])),
    [views],
  );

  const pickId = useMemo(() => {
    const id = appModelFor(
      routing.models,
      pickFor(languages.length ? languages : ["en"]),
    )?.id;
    return id && byId.has(id) ? id : undefined;
  }, [routing.models, languages, byId]);
  const pick = pickId ? byId.get(pickId) : undefined;
  const shown = filterViews(
    views.filter((v) => v.model.id !== pickId),
    filter,
  );
  const current =
    (selected && byId.get(selected)) || pick || shown[0] || views[0];

  const names = (codes: string[]) => languageList(codes, ui);
  const pickTitle = t("models.pickFor", {
    languages:
      languages.length && languages.length <= 2
        ? names(languages)
        : t("models.yourLanguages"),
  });

  const size = (v: ModelView) => formatSize(v.model.sizeMib, ui);
  const stateText = (v: ModelView) => {
    switch (v.state) {
      case "use":
        return t("models.state.inUse");
      case "mac":
        return t("models.state.onMac");
      case "dl":
        return v.paused
          ? t("models.state.paused", { pct: v.pct })
          : t("models.state.downloading", { pct: v.pct });
      case "none":
        return v.chosenFor.length
          ? t("models.state.needsDownload", { size: size(v) })
          : size(v);
    }
  };
  const grades = (v: ModelView) =>
    languages.map((code) => (
      <LanguageGrade
        key={code}
        code={code}
        rating={ratingFor(errorOn(v.model, code))}
      />
    ));

  const row = (v: ModelView) => {
    const on = current?.model.id === v.model.id;
    return (
      <div key={v.model.id} className="models-row" data-selected={on}>
        <button
          className="mrow2"
          aria-pressed={on}
          onClick={() => {
            setSelected(v.model.id);
            setGrading(false);
          }}
        >
          <span className="model-row-text">
            <span className="mname">{v.model.name}</span>
            <span className="msub">{stateText(v)}</span>
          </span>
          <span className="model-row-grades">{grades(v)}</span>
        </button>
        {v.state === "dl" && (
          <button
            className="iconbtn model-row-action"
            aria-label={t(
              v.paused ? "models.detail.resume" : "models.detail.pause",
            )}
            title={t(v.paused ? "models.detail.resume" : "models.detail.pause")}
            onClick={() =>
              v.paused ? routing.resume(v.model.id) : routing.pause(v.model.id)
            }
          >
            <ActionGlyph name={v.paused ? "download" : "pause"} />
          </button>
        )}
      </div>
    );
  };

  const closeGrading = () => {
    setGrading(false);
    gradingTrigger.current?.focus();
  };

  useEffect(() => {
    if (grading) gradingClose.current?.focus();
  }, [grading]);

  const emptyLine =
    filter === "mac"
      ? t("models.filters.emptyMac")
      : filter === "fast"
        ? t("models.filters.emptyFast")
        : filter === "acc"
          ? t("models.filters.emptyAcc")
          : t("models.filters.emptyAll");

  return (
    <div className="page models-page" data-step="models">
      <div className="models-head">
        <h1 className="pagetitle">{t("shell.pages.models")}</h1>
        <div className="models-head-actions">
          <button
            ref={gradingTrigger}
            className="act quiet"
            onClick={() => setGrading((g) => !g)}
            aria-expanded={grading}
          >
            <ActionGlyph name="info" />
            {t("models.howGraded")}
          </button>
          <button
            className="btn secondary"
            onClick={() => setCompare((c) => !c)}
          >
            <ActionGlyph name={compare ? "listI" : "table"} />
            {compare ? t("models.list") : t("models.compare")}
          </button>
        </div>
      </div>

      {grading && (
        <div
          className="pop models-grading"
          role="dialog"
          aria-label={t("models.howGraded")}
          onKeyDown={(event) => {
            if (event.key === "Escape") closeGrading();
          }}
        >
          <span>{t("models.gradeNote")}</span>
          <button
            ref={gradingClose}
            className="iconbtn"
            onClick={closeGrading}
            aria-label={t("models.close")}
          >
            <ActionGlyph name="close" />
          </button>
        </div>
      )}

      {!compare && (
        <div className="model-layout">
          <div className="scroll models-column">
            {pick && (
              <>
                <span className="lbl" style={{ padding: "0 4px" }}>
                  {pickTitle}
                </span>
                <div className="card" style={{ padding: 4 }}>
                  {row(pick)}
                </div>
              </>
            )}
            <div className="model-filters" role="group">
              {FILTERS.map((f) => (
                <button
                  key={f}
                  className="pchip"
                  aria-pressed={filter === f}
                  onClick={() => setFilter(f)}
                >
                  <svg className="ai" viewBox="0 0 16 16" aria-hidden="true">
                    <path d={FILTER_GLYPHS[f]} />
                  </svg>
                  {t(`models.filters.${f}`)}
                </button>
              ))}
            </div>
            <div className="card models-list">
              {shown.map(row)}
              {!shown.length && !loading && (
                <p className="models-empty">{emptyLine}</p>
              )}
            </div>
          </div>
          {current ? (
            <ModelDetail
              key={current.model.id}
              view={current}
              routing={routing}
            />
          ) : (
            <div className="card model-detail" aria-busy={loading} />
          )}
        </div>
      )}

      {compare && (
        <CompareTable
          views={compareViews(views, sortBy)}
          sortBy={sortBy}
          onSort={setSortBy}
          languages={languages}
          stateText={stateText}
          onOpen={(id) => {
            setSelected(id);
            setCompare(false);
          }}
          onDownload={(id) => routing.download(id)}
        />
      )}
    </div>
  );
};

const CompareTable: React.FC<{
  views: ModelView[];
  sortBy: CompareSort;
  onSort: (s: CompareSort) => void;
  languages: string[];
  stateText: (v: ModelView) => string;
  onOpen: (id: string) => void;
  onDownload: (id: string) => void;
}> = ({ views, sortBy, onSort, languages, stateText, onOpen, onDownload }) => {
  const { t, i18n } = useTranslation();
  const ui = i18n.language;
  const head = (id: CompareSort, label: string) => (
    <button
      className="sorth"
      onClick={() => onSort(id)}
      aria-pressed={sortBy === id}
      style={{ color: sortBy === id ? "var(--ink)" : "var(--ink3)" }}
    >
      {sortBy === id ? t("models.compareTable.sorted", { label }) : label}
    </button>
  );
  return (
    <div className="card scroll models-compare">
      <div
        role="table"
        aria-label={t("models.compare")}
        className="models-compare-table"
      >
        <div className="cmprow cmphead" role="row">
          <span role="columnheader">{t("models.compareTable.model")}</span>
          <span
            role="columnheader"
            aria-sort={sortBy === "acc" ? "ascending" : undefined}
          >
            {head("acc", t("models.compareTable.accuracy"))}
          </span>
          <span
            role="columnheader"
            aria-sort={sortBy === "speed" ? "ascending" : undefined}
          >
            {head("speed", t("models.compareTable.speed"))}
          </span>
          <span
            role="columnheader"
            aria-sort={sortBy === "size" ? "ascending" : undefined}
          >
            {head("size", t("models.compareTable.size"))}
          </span>
          <span role="columnheader">{t("models.compareTable.status")}</span>
        </div>
        {views.map((v, i) => (
          <div
            key={v.model.id}
            className="cmprow cmpbtn"
            role="row"
            style={{
              boxShadow: `inset 0 1px 0 ${i === 0 ? "transparent" : "var(--line)"}`,
            }}
          >
            <span role="cell">
              <button
                className="mname cmpname"
                onClick={() => onOpen(v.model.id)}
              >
                {v.model.name}
              </button>
            </span>
            <span className="model-row-grades" role="cell">
              {languages.map((code) => (
                <LanguageGrade
                  key={code}
                  code={code}
                  rating={ratingFor(errorOn(v.model, code))}
                />
              ))}
            </span>
            <span className="cmpspeed" role="cell">
              <MacSpeedBars seconds={v.model.macSeconds} />
              {v.model.macSeconds == null
                ? t("models.compareTable.noValue")
                : t("models.compareTable.seconds", {
                    s: formatDecimal(v.model.macSeconds, 2, ui),
                  })}
            </span>
            <span className="cmpsize" role="cell">
              {formatSize(v.model.sizeMib, ui)}
            </span>
            <span role="cell">
              {v.state === "none" ? (
                <button
                  className="act cmpdownload"
                  onClick={() => onDownload(v.model.id)}
                  aria-label={t("models.compareTable.downloadName", {
                    name: v.model.name,
                  })}
                >
                  <ActionGlyph name="download" />
                  {t("models.compareTable.download")}
                </button>
              ) : (
                <span className="cmpstatus">{stateText(v)}</span>
              )}
            </span>
          </div>
        ))}
      </div>
      {!views.length && (
        <p className="models-empty">{t("models.filters.emptyAcc")}</p>
      )}
    </div>
  );
};
