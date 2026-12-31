import React from "react";
import { useTranslation } from "react-i18next";
import { DebugSettings } from "@/components/settings";
import type { SettingsGroupId } from "@/components/shell/routes";
import type { OnboardingStep } from "@/components/onboarding/onboardingStore";
import { useSettingsGroups } from "./groups";
import { Row } from "./rows";
import { LanguagesGroup } from "./languages/LanguagesGroup";
import "./settings.css";

/**
 * Settings (main-window board): one group at a time, picked in the sidebar,
 * under its name as the page title. With a search, every group's matching
 * rows (name or grey line), listed under their group names.
 */
export const SettingsPage: React.FC<{
  group: SettingsGroupId;
  query: string;
  onPreviewOnboarding: (step: OnboardingStep) => void;
  onRunOnboarding: () => void;
  onRunModelMigration: () => void;
}> = ({
  group,
  query,
  onPreviewOnboarding,
  onRunOnboarding,
  onRunModelMigration,
}) => {
  const { t } = useTranslation();
  const groups = useSettingsGroups({
    languages: <LanguagesGroup />,
    debug: (
      <DebugSettings
        onPreviewOnboarding={onPreviewOnboarding}
        onRunOnboarding={onRunOnboarding}
        onRunModelMigration={onRunModelMigration}
      />
    ),
  });

  const q = query.trim().toLowerCase();
  const card = (rows: (typeof groups)[number]["rows"]) => (
    <div className="card set-card">
      {rows.map((row, i) => (
        <Row key={row.id} row={row} first={i === 0} />
      ))}
    </div>
  );

  if (q) {
    const languageRows = [
      t("languages.speak.title"),
      t("languages.speak.howYouSpeak", { language: "" }),
      t("languages.detection.title"),
      t("languages.dictation.title"),
      t("languages.translate.title"),
    ];
    const hits = groups
      .map((g) => ({
        ...g,
        custom:
          g.id === "languages" &&
          [t("shell.groups.languages"), ...languageRows].some((text) =>
            text.toLowerCase().includes(q),
          )
            ? g.custom
            : null,
        // A search for the group's own name shows the whole group.
        rows: t(`shell.groups.${g.id}`).toLowerCase().includes(q)
          ? [...g.rows, ...(g.more?.rows ?? [])]
          : [...g.rows, ...(g.more?.rows ?? [])].filter((r) =>
              `${r.name} ${r.detail ?? ""}`.toLowerCase().includes(q),
            ),
      }))
      .filter((g) => g.rows.length || g.custom);
    return (
      <div className="page">
        <div className="page-inner">
          <div className="set-page">
            {hits.map((g) => (
              <section key={g.id} className="set-group">
                <h2 className="set-group-name">{t(`shell.groups.${g.id}`)}</h2>
                {g.custom ?? card(g.rows)}
              </section>
            ))}
            {!hits.length && (
              <div className="set-empty" role="status">
                {t("kalimaSettings.noResults")}
              </div>
            )}
          </div>
        </div>
      </div>
    );
  }

  const current = groups.find((g) => g.id === group) ?? groups[0];
  return (
    <div className="page">
      <div className="page-inner">
        <div className="set-page">
          <h1 className="pagetitle">{t(`shell.groups.${current.id}`)}</h1>
          {current.lead}
          {current.custom ?? card(current.rows)}
          {current.more && (
            <section className="set-group">
              <div className="set-group-head">
                <h2 className="set-group-name">{current.more.name}</h2>
                {current.more.action}
              </div>
              {card(current.more.rows)}
            </section>
          )}
          {current.note && <p className="set-note">{current.note}</p>}
        </div>
      </div>
    </div>
  );
};
