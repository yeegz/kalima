import React, { useEffect, useRef, useState } from "react";

/**
 * A button and the menu it opens (`.menu`). It closes on a pick, on Escape
 * and on a click outside; the arrow keys go through its items. `children`
 * gets `close`.
 */
export const Menu: React.FC<{
  label: string;
  /** The button's classes and what it shows. */
  className: string;
  face: React.ReactNode;
  /** Where the menu opens from: `end`, `up`. */
  place?: string;
  quiet?: boolean;
  disabled?: boolean;
  children: (close: () => void) => React.ReactNode;
}> = ({ label, className, face, place = "", quiet, disabled, children }) => {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);
  const buttonRef = useRef<HTMLButtonElement>(null);
  const listRef = useRef<HTMLDivElement>(null);

  const close = () => {
    setOpen(false);
    buttonRef.current?.focus({ preventScroll: true });
  };

  useEffect(() => {
    if (!open) return;
    listRef.current?.querySelector<HTMLElement>("button, input")?.focus({
      preventScroll: true,
    });
    const outside = (e: PointerEvent) => {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(false);
    };
    window.addEventListener("pointerdown", outside);
    return () => window.removeEventListener("pointerdown", outside);
  }, [open]);

  const onKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Escape") {
      e.stopPropagation();
      close();
    }
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    e.preventDefault();
    const items = [
      ...(listRef.current?.querySelectorAll<HTMLElement>("button, input") ??
        []),
    ];
    const at = items.indexOf(document.activeElement as HTMLElement);
    const step = e.key === "ArrowDown" ? 1 : -1;
    items[(at + step + items.length) % items.length]?.focus();
  };

  return (
    <div className="k-pop" ref={rootRef}>
      <button
        type="button"
        ref={buttonRef}
        className={className}
        data-quiet={quiet || undefined}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={label}
        disabled={disabled}
        onClick={() => setOpen(!open)}
      >
        {face}
      </button>
      {open && (
        <div
          className={`menu ${place}`}
          role="menu"
          aria-label={label}
          ref={listRef}
          onKeyDown={onKeyDown}
        >
          {children(close)}
        </div>
      )}
    </div>
  );
};
