import React, { useEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { useTranslation } from "react-i18next";
import { catalog } from "@handy-computer/models";
import { commands } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { RatingWord } from "@/components/shared/RatingMeter";
import { useModelRouting } from "@/hooks/useModelRouting";
import { useSettings } from "@/hooks/useSettings";
import { useSettingsStore } from "@/stores/settingsStore";
import { notify } from "@/stores/noticeStore";
import { useRegistry, type RegistryLanguage } from "@/lib/languages/registry";
import { errorFor } from "@/lib/models/catalog";
import {
  appModelFor,
  assignmentsFor,
  bestDownloadedModelFor,
  covers,
  errorOn,
  pickFor,
  toKalimaModel,
} from "@/lib/models/kalimaModels";
import { ratingFor, type Rating } from "@/lib/models/rating";

const PAGE = 120;

const displayNames = (ui: string) => {
  try {
    return new Intl.DisplayNames([ui, "en"], { type: "language" });
  } catch {
    return null;
  }
};

/**
 * The Languages sheet (main-window board, picker): search all 7,038
 * languages, your keyboards' languages first, and for each its model and how
 * well it hears it. Rises in over a scrim (340 ms); Escape or the scrim
 * closes it.
 */
export const LanguagesSheet: React.FC<{ onClose: () => void }> = ({
  onClose,
}) => {
  const { t, i18n } = useTranslation();
  const ui = i18n.language;
  const registry = useRegistry();
  const { updateSetting } = useSettings();
  const {
    settings,
    languages,
    assignments,
    byId,
    phaseOf,
    models,
    listed,
    automatic,
    download,
    refreshSettings,
  } = useModelRouting();
  const [query, setQuery] = useState("");
  const [limit, setLimit] = useState(PAGE);
  const [keyboards, setKeyboards] = useState<string[]>([]);
  // Chosen when the sheet opened: listed first, and they stay put on toggle.
  const [openedWith] = useState(() => languages);
  const [chosen, setChosen] = useState(openedWith);
  const [saving, setSaving] = useState(false);
  const searchRef = useRef<HTMLInputElement>(null);
  const listRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    let live = true;
    commands.getKeyboardLanguages().then(
      (r) => {
        if (live && r.status === "ok") setKeyboards(r.data);
      },
      () => {},
    );
    searchRef.current?.focus();
    return () => {
      live = false;
    };
  }, []);

  const names = useMemo(() => displayNames(ui), [ui]);
  const { kb, rest } = useMemo(() => {
    if (!registry) return { kb: [], rest: [] };
    const q = query.trim().toLocaleLowerCase();
    const hit = (L: RegistryLanguage) =>
      !q ||
      [L.en, L.native, L.code, names?.of(L.code) ?? ""].some((x) =>
        x.toLocaleLowerCase().includes(q),
      );
    const byCode = new Map(registry.map((L) => [L.code, L]));
    const kbCodes = keyboards.filter((c) => byCode.has(c));
    const kb = kbCodes
      .map((c) => byCode.get(c) as RegistryLanguage)
      .filter(hit);
    const skip = new Set(kbCodes);
    const first = openedWith
      .filter((c) => !skip.has(c) && byCode.has(c))
      .map((c) => byCode.get(c) as RegistryLanguage);
    for (const L of first) skip.add(L.code);
    const rest = [
      ...first.filter(hit),
      ...registry.filter((L) => !skip.has(L.code) && hit(L)),
    ];
    return { kb, rest };
  }, [registry, query, keyboards, openedWith, names]);

  useEffect(() => {
    setLimit(PAGE);
    listRef.current?.scrollTo({ top: 0 });
  }, [query]);

  const toggle = (code: string) => {
    setChosen((current) =>
      current.includes(code)
        ? current.length > 1
          ? current.filter((c) => c !== code)
          : current
        : [...current, code],
    );
  };

  const finish = async () => {
    if (saving) return;
    if (
      chosen.length !== openedWith.length ||
      chosen.some((code, index) => code !== openedWith[index])
    ) {
      setSaving(true);
      await updateSetting("spoken_languages", chosen);
      const saved = useSettingsStore.getState().settings?.spoken_languages;
      if (
        !saved ||
        saved.length !== chosen.length ||
        chosen.some((code, index) => code !== saved[index])
      ) {
        setSaving(false);
        notify({ title: t("languages.errors.saveFailed") });
        return;
      }
    }
    const toDownload = new Set<string>();
    const assignedModels = new Set<string>();
    if (settings && registry) {
      const nextSettings = { ...settings, spoken_languages: chosen };
      const existing = assignmentsFor(nextSettings, models);
      const newlyAdded = chosen.filter((code) => !openedWith.includes(code));

      for (const code of chosen) {
        const currentId = existing[code];
        if (currentId) assignedModels.add(currentId);
      }

      for (const code of newlyAdded) {
        // 1. If an already-downloaded model covers this language (e.g. a
        // multilingual model already active for another spoken language),
        // equip it right away so the language is usable immediately.
        const ready = bestDownloadedModelFor(code, nextSettings, models);
        if (ready) {
          assignedModels.add(ready.id);
          if (settings.language_models?.[code] !== ready.id) {
            const result = await commands.setLanguageModel(code, ready.id);
            if (result.status === "error") {
              console.warn(
                `Failed to assign ${ready.id} to ${code}:`,
                result.error,
              );
            }
          }
          continue;
        }

        // 2. Otherwise pick the best downloadable model for this language,
        // equip it, and start downloading it immediately so the user doesn't
        // have to hunt for a separate download button on another screen.
        const recommendation = registry.find(
          (entry) => entry.code === code,
        )?.model;
        const candidates = [
          recommendation ? appModelFor(models, recommendation) : undefined,
          appModelFor(models, pickFor([code])),
          ...listed
            .filter((m) => covers(m, code))
            .sort(
              (a, b) => (errorOn(a, code) ?? 999) - (errorOn(b, code) ?? 999),
            )
            .map((m) => m.info),
        ];
        const model = candidates.find(
          (m): m is (typeof models)[number] =>
            !!m && covers(toKalimaModel(m), code),
        );
        if (!model) continue;

        assignedModels.add(model.id);
        const result = await commands.setLanguageModel(code, model.id);
        if (result.status === "error") {
          console.warn(
            `Failed to assign ${model.id} to ${code}:`,
            result.error,
          );
          continue;
        }
        if (!model.is_downloaded && phaseOf(model.id).phase !== "downloading") {
          toDownload.add(model.id);
        }
      }

      await refreshSettings();

      // Start downloading any newly required models right away.
      for (const modelId of toDownload) {
        void download(modelId);
      }

      // If Automatic mode now has 2+ languages across multiple models, or on a
      // model that needs Kalima's language detector, download the 43 MB
      // detector automatically so language switching works immediately.
      const needsDetector =
        automatic &&
        chosen.length >= 2 &&
        (assignedModels.size > 1 ||
          [...assignedModels].some((id) => {
            const info = byId.get(id)?.info;
            return info && !info.supports_language_detection;
          }));
      if (needsDetector) {
        commands
          .isLanguageDetectorDownloaded()
          .then((hasDetector) => {
            if (!hasDetector) {
              void commands.downloadLanguageDetector();
            }
          })
          .catch(() => {});
      }
    }
    onClose();
  };

  const onDialogKey = (e: React.KeyboardEvent<HTMLDivElement>) => {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      void finish();
    }
    if (e.key !== "Tab") return;
    const controls = e.currentTarget.querySelectorAll<
      HTMLButtonElement | HTMLInputElement
    >("button:not([disabled]), input:not([disabled])");
    const first = controls[0];
    const last = controls[controls.length - 1];
    if (e.shiftKey && e.target === first) {
      e.preventDefault();
      last?.focus();
    } else if (!e.shiftKey && e.target === last) {
      e.preventDefault();
      first?.focus();
    }
  };

  const statusOf = (L: RegistryLanguage): { line: string; rating?: Rating } => {
    const existingAssigned = byId.get(assignments[L.code] ?? "");
    const readyInstalled = bestDownloadedModelFor(L.code, settings, models);
    const recommended = L.model && appModelFor(models, L.model);
    const assigned =
      existingAssigned && phaseOf(existingAssigned.id).phase === "ready"
        ? existingAssigned
        : readyInstalled
          ? byId.get(readyInstalled.id)
          : (existingAssigned ??
            (recommended ? byId.get(recommended.id) : undefined));
    if (assigned) {
      const phase = phaseOf(assigned.id);
      const rating = ratingFor(errorOn(assigned, L.code));
      const line =
        phase.phase === "ready"
          ? assigned.name
          : phase.phase === "downloading"
            ? t("languages.status.downloading", {
                model: assigned.name,
                pct: phase.pct,
              })
            : phase.phase === "paused"
              ? t("languages.status.paused", {
                  model: assigned.name,
                  pct: phase.pct,
                })
              : t("languages.status.needsDownload", { model: assigned.name });
      return { line, rating };
    }
    if (L.tier === 1 && L.model) {
      const model = catalog.models.find((m) => m.id === L.model);
      if (model) {
        const rating = ratingFor(errorFor(model, L.code));
        return {
          line: model.name,
          rating: rating.level ? rating : undefined,
        };
      }
    }
    if (L.tier === 2) return { line: t("languages.status.omnilingual") };
    if (L.fallback)
      return { line: t("languages.status.closest", { name: L.fallback }) };
    return { line: t("languages.status.noModel") };
  };

  const row = (L: RegistryLanguage) => {
    const on = chosen.includes(L.code);
    const native = L.native || L.en;
    const secondary = L.en;
    const { line, rating } = statusOf(L);
    return (
      <button
        key={L.code}
        className="lrow"
        aria-pressed={on}
        aria-disabled={on && chosen.length === 1}
        disabled={saving}
        onClick={() => toggle(L.code)}
      >
        <span className="cbox" aria-hidden="true">
          <svg viewBox="0 0 16 16">
            <path d="M3.4 8.4 L6.5 11.4 L12.6 4.8" />
          </svg>
        </span>
        <span className="lang-sheet-names">
          <span className="lang-sheet-native">
            <bdi>{native}</bdi>
          </span>
          {secondary !== native && (
            <span className="lang-sheet-en">{secondary}</span>
          )}
        </span>
        <span className="lang-sheet-status">{line}</span>
        {rating && <RatingWord rating={rating} />}
      </button>
    );
  };

  const shownRest = rest.slice(0, Math.max(0, limit - kb.length));
  const searchLabel = registry?.length
    ? t("languages.sheet.search", {
        count: registry.length,
        n: registry.length.toLocaleString(ui),
      })
    : t("languages.sheet.searchAll");
  const root = document.querySelector(".kalima-app") ?? document.body;

  return createPortal(
    <>
      <div className="scrim lang-scrim" onClick={finish} aria-hidden="true" />
      <div
        className="sheet lang-sheet"
        role="dialog"
        aria-modal="true"
        aria-labelledby="lang-sheet-title"
        onKeyDown={onDialogKey}
      >
        <div className="lang-sheet-head">
          <span id="lang-sheet-title" className="lang-sheet-title">
            {t("languages.sheet.title")}
          </span>
          <button
            className="iconbtn"
            onClick={finish}
            disabled={saving}
            aria-label={t("languages.sheet.close")}
          >
            <ActionGlyph name="close" />
          </button>
        </div>
        <label className="sfield lang-sheet-search">
          <ActionGlyph name="search" style={{ color: "var(--ink3)" }} />
          <input
            ref={searchRef}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={searchLabel}
            aria-label={searchLabel}
          />
        </label>
        <div
          ref={listRef}
          className="scroll lang-sheet-list"
          aria-busy={!registry}
          onScroll={(e) => {
            const el = e.currentTarget;
            if (el.scrollTop + el.clientHeight > el.scrollHeight - 600)
              setLimit((l) => (l < kb.length + rest.length ? l + PAGE : l));
          }}
        >
          {kb.length > 0 && (
            <span className="lbl lang-sheet-section">
              {t("languages.sheet.keyboards")}
            </span>
          )}
          {kb.map(row)}
          {rest.length > 0 && (
            <span className="lbl lang-sheet-section">
              {t("languages.sheet.all")}
            </span>
          )}
          {shownRest.map(row)}
          {shownRest.length < rest.length && (
            <button
              className="btn secondary sm lang-sheet-more"
              onClick={() => setLimit((n) => n + PAGE)}
            >
              {t("languages.sheet.more")}
            </button>
          )}
          {registry && !kb.length && !rest.length && (
            <p className="lang-sheet-empty">{t("languages.sheet.noMatch")}</p>
          )}
        </div>
        <div className="lang-sheet-foot">
          <span>{t("languages.sheet.chosen", { count: chosen.length })}</span>
          <button
            className="btn primary sm"
            onClick={finish}
            aria-disabled={saving}
          >
            {t("languages.sheet.done")}
          </button>
        </div>
      </div>
    </>,
    root,
  );
};
