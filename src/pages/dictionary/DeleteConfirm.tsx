import React, { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { ActionGlyph } from "@/components/shell/Glyph";

/** A second press this soon was meant for the button that was there before. */
export const SETTLE = 600;

/**
 * Asks before a word, snippet or detail goes, the way Home does. Its buttons
 * can be where the one that was pressed was, so the second half of a double
 * click is no answer.
 */
export const DeleteConfirm: React.FC<{
  question: string;
  onDelete: () => void;
  onCancel: () => void;
}> = ({ question, onDelete, onCancel }) => {
  const { t } = useTranslation();
  const confirm = useRef<HTMLButtonElement>(null);
  const since = useRef(Infinity);
  useEffect(() => {
    since.current = performance.now();
    confirm.current?.focus();
  }, []);
  const answer = (give: () => void) => () => {
    if (performance.now() - since.current >= SETTLE) give();
  };
  return (
    <div
      role="group"
      aria-label={question}
      className="k-dict-confirm"
      onKeyDown={(e) => {
        if (e.key === "Escape") {
          // Back to the row, not out of it.
          e.stopPropagation();
          onCancel();
        }
      }}
    >
      <span>{question}</span>
      <button
        type="button"
        className="btn danger sm"
        ref={confirm}
        // Nor does holding Return down.
        onKeyDown={(e) => e.repeat && e.key === "Enter" && e.preventDefault()}
        onClick={answer(onDelete)}
      >
        <ActionGlyph name="trash" />
        {t("dictionary.delete")}
      </button>
      <button type="button" className="act" onClick={answer(onCancel)}>
        {t("dictionary.cancel")}
      </button>
    </div>
  );
};
