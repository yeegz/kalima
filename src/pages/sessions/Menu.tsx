import React, { useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";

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
  /** Over the page and not in it, where what is around it would cut it off. */
  floating?: boolean;
  /** Told when it opens and closes. */
  onOpen?: (open: boolean) => void;
  children: (close: () => void) => React.ReactNode;
}> = ({
  label,
  className,
  face,
  place = "",
  quiet,
  disabled,
  floating,
  onOpen,
  children,
}) => {
  const [open, setOpenNow] = useState(false);
  const [at, setAt] = useState<React.CSSProperties>();
  const setOpen = (next: boolean) => {
    setOpenNow(next);
    if (next !== open) onOpen?.(next);
  };
  const rootRef = useRef<HTMLDivElement>(null);
  const buttonRef = useRef<HTMLButtonElement>(null);
  const listRef = useRef<HTMLDivElement>(null);

  const close = () => {
    setOpen(false);
    buttonRef.current?.focus({ preventScroll: true });
  };

  // Beside its button, on the side with room.
  useLayoutEffect(() => {
    const button = buttonRef.current?.getBoundingClientRect();
    const list = listRef.current;
    if (!open || !floating || !button || !list) return;
    const { offsetWidth: width, offsetHeight: height } = list;
    const below = button.bottom + 6;
    const fits = below + height + 8 <= window.innerHeight;
    const rtl = getComputedStyle(list).direction === "rtl";
    const left = rtl ? button.left : button.right - width;
    setAt({
      position: "fixed",
      inset: "auto",
      // Held by its lower edge above the button: what it shows can change.
      top: fits ? below : "auto",
      bottom: fits ? "auto" : window.innerHeight - button.top + 6,
      left: Math.max(8, Math.min(left, window.innerWidth - width - 8)),
    });
  }, [open, floating]);

  useEffect(() => {
    if (!open) return;
    listRef.current?.querySelector<HTMLElement>("button, input")?.focus({
      preventScroll: true,
    });
    const outside = (e: PointerEvent) => {
      const target = e.target as Node;
      if (
        !rootRef.current?.contains(target) &&
        !listRef.current?.contains(target)
      )
        setOpen(false);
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

  const list = open && (
    <div
      className={`menu ${place}`}
      style={floating ? (at ?? { position: "fixed", opacity: 0 }) : undefined}
      role="menu"
      aria-label={label}
      ref={listRef}
      onKeyDown={onKeyDown}
    >
      {children(close)}
    </div>
  );
  const app = rootRef.current?.closest(".kalima-app");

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
      {floating && app && list
        ? createPortal(<div className="k-pop k-pop-over">{list}</div>, app)
        : list}
    </div>
  );
};
