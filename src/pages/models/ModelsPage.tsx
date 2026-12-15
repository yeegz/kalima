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
  sectionViews,
  viewOf,
  type CompareSort,
  type ModelView,
} from "./modelView";
import "./models.css";

/**
 * Models: the list in three short groups (on this Mac, recommended for your
 * languages, then everything else behind "Show more") with a detail panel,
 * or every model that covers your languages side by side. `focus` is a model
 * id to open.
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
  const [showMore, setShowMore] = useState(false);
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
  const sections = useMemo(() => sectionViews(views, pickId), [views, pickId]);
  // A model opened from elsewhere (the download card, a notice) is never
  // hidden behind "Show more".
  useEffect(() => {
    if (focus && sections.more.some((v) => v.model.id === focus))
      setShowMore(true);
  }, [focus, sections.more]);
  const moreOpen = showMore;
  const current =
    (selected && byId.get(selected)) ||
    sections.onMac.find((v) => v.state === "use") ||
    pick ||
    views[0];

  const names = (codes: string[]) => languageList(codes, ui);
  const recommendedTitle = t("models.sections.recommended", {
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
            <span className="mname">
              {v.model.name}
              {v.model.id === pickId && (
                <span className="model-tag">{t("models.sections.pick")}</span>
              )}
            </span>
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

  const group = (title: string, list: ModelView[]) =>
    list.length > 0 && (
      <section className="models-group" aria-label={title}>
        <span className="lbl models-group-title">{title}</span>
        <div className="card models-list">{list.map(row)}</div>
      </section>
    );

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
            {group(t("models.facts.onMac"), sections.onMac)}
            {group(recommendedTitle, sections.recommended)}
            {sections.more.length > 0 && (
              <section
                className="models-group"
                aria-label={t("models.sections.more")}
              >
                <button
                  className="act quiet models-more"
                  aria-expanded={moreOpen}
                  onClick={() => setShowMore(!moreOpen)}
                >
                  <ActionGlyph name={moreOpen ? "up" : "down"} />
                  {moreOpen
                    ? t("models.sections.showLess")
                    : t("models.sections.showMore", {
                        count: sections.more.length,
                      })}
                </button>
                {moreOpen && (
                  <div className="card models-list">
                    {sections.more.map(row)}
                  </div>
                )}
              </section>
            )}
            {!views.length && !loading && (
              <p className="models-empty">{t("models.filters.emptyAll")}</p>
            )}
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
