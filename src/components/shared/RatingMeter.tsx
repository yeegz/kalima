import React from "react";
import { useTranslation } from "react-i18next";
import { languageName } from "@/lib/constants/languages";
import type { Rating } from "@/lib/models/rating";

/** The four-step meter (board `.meter lvN t-tone`). Decorative: pair it with the word. */
export const Meter: React.FC<{ rating: Rating }> = ({ rating }) => (
  <span
    className={`meter lv${rating.level} t-${rating.tone}`}
    aria-hidden="true"
  >
    <i />
    <i />
    <i />
    <i />
  </span>
);

/** Meter and word side by side (board `.rate` + `.q-word`). */
export const RatingWord: React.FC<{ rating: Rating }> = ({ rating }) => {
  const { t } = useTranslation();
  return (
    <span className="rate">
      <Meter rating={rating} />
      <span className="q-word">{t(`models.rating.${rating.word}`)}</span>
    </span>
  );
};

/** A short language label with its rating (board `.grade`). */
export const LanguageGrade: React.FC<{ code: string; rating: Rating }> = ({
  code,
  rating,
}) => {
  const { t, i18n } = useTranslation();
  const word = t(`models.rating.${rating.word}`);
  return (
    <span className="grade" title={word}>
      <span>{languageName(code, i18n.language)}</span>
      <Meter rating={rating} />
      <span>{word}</span>
    </span>
  );
};
