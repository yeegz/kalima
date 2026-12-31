import React, { useRef, useState } from "react";
import { isComposingKeyEvent } from "@/lib/utils/keyboard";

/** A name, edited in place: Return keeps it, Escape doesn't. */
export const RenameField: React.FC<{
  value: string;
  label: string;
  className: string;
  /** The new name, or null when it was left as it was. */
  onDone: (name: string | null) => void;
}> = ({ value, label, className, onDone }) => {
  const [draft, setDraft] = useState(value);
  const cancelled = useRef(false);
  return (
    <input
      className={className}
      aria-label={label}
      dir="auto"
      autoFocus
      value={draft}
      onFocus={(e) => e.target.select()}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={() => {
        const next = draft.trim();
        onDone(cancelled.current || !next || next === value ? null : next);
      }}
      onKeyDown={(e) => {
        if (isComposingKeyEvent(e.nativeEvent)) return;
        if (e.key === "Enter") {
          // The same Return would press whatever takes the focus next.
          e.preventDefault();
          e.currentTarget.blur();
        }
        if (e.key === "Escape") {
          e.stopPropagation();
          cancelled.current = true;
          e.currentTarget.blur();
        }
      }}
    />
  );
};
