import React, { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { ActionGlyph } from "@/components/shell/Glyph";

/** Asks before a word, snippet or detail goes, the way Home does. */
export const DeleteConfirm: React.FC<{
  question: string;
  onDelete: () => void;
  onCancel: () => void;
}> = ({ question, onDelete, onCancel }) => {
  const { t } = useTranslation();
  const confirm = useRef<HTMLButtonElement>(null);
  useEffect(() => confirm.current?.focus(), []);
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
        onClick={onDelete}
      >
        <ActionGlyph name="trash" />
        {t("dictionary.delete")}
      </button>
      <button type="button" className="act" onClick={onCancel}>
        {t("dictionary.cancel")}
      </button>
    </div>
  );
};
