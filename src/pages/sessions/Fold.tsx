import React, { useId, useState } from "react";
import { ActionGlyph } from "@/components/shell/Glyph";

/** What was folded, by session, for as long as the app is open. */
const folded = new Set<string>();

/**
 * A heading that folds what's under it away. `keep` remembers the fold while
 * the app runs; `shut` starts it closed.
 */
export const Fold: React.FC<{
  head: React.ReactNode;
  /** Beside the heading, outside its button. */
  aside?: React.ReactNode;
  keep?: string;
  shut?: boolean;
  level?: "h2" | "h3";
  className?: string;
  children: React.ReactNode;
}> = ({
  head,
  aside,
  keep,
  shut = false,
  level: Heading = "h2",
  className = "",
  children,
}) => {
  const id = useId();
  const [open, setOpen] = useState(keep ? !folded.has(keep) : !shut);
  const toggle = () => {
    if (keep) {
      if (open) folded.add(keep);
      else folded.delete(keep);
    }
    setOpen(!open);
  };
  return (
    <div className={`k-fold ${className}`} data-open={open || undefined}>
      <div className="k-fold-top">
        <Heading className="k-fold-head">
          <button
            type="button"
            className="k-fold-btn"
            aria-expanded={open}
            aria-controls={id}
            onClick={toggle}
          >
            <ActionGlyph name="down" className="ai k-fold-mark" />
            <span dir="auto">{head}</span>
          </button>
        </Heading>
        {aside}
      </div>
      <div className="k-fold-body" id={id}>
        <div className="k-fold-in">{children}</div>
      </div>
    </div>
  );
};
