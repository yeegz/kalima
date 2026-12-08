import React, { useEffect, useRef } from "react";
import { ActionGlyph } from "@/components/shell/Glyph";

export interface FilterChoice {
  id: string;
  name: string;
  icon?: React.ReactNode;
}

/**
 * A filter as a small pop-up chip (main-window board, `.pchip` + `.menu`):
 * its name until something is picked, then the pick, drawn dark.
 */
export const FilterChip: React.FC<{
  /** Its name in the outside-click check (`data-menu-root`). */
  menu: string;
  label: string;
  value: string;
  choices: FilterChoice[];
  open: boolean;
  onToggle: () => void;
  onPick: (id: string) => void;
}> = ({ menu, label, value, choices, open, onToggle, onPick }) => {
  const active = value !== "all";
  const picked = choices.find((c) => c.id === value);
  const listRef = useRef<HTMLDivElement>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);

  // Opened from the keyboard: start on the checked choice.
  useEffect(() => {
    if (!open) return;
    const list = listRef.current;
    const on = list?.querySelector<HTMLButtonElement>('[aria-checked="true"]');
    (on ?? list?.querySelector<HTMLButtonElement>("button"))?.focus({
      preventScroll: true,
    });
  }, [open]);

  const move = (e: React.KeyboardEvent<HTMLDivElement>) => {
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    e.preventDefault();
    const items = [
      ...(listRef.current?.querySelectorAll<HTMLButtonElement>("button") ?? []),
    ];
    if (!items.length) return;
    const at = items.indexOf(document.activeElement as HTMLButtonElement);
    const next =
      (at + (e.key === "ArrowDown" ? 1 : -1) + items.length) % items.length;
    items[next]?.focus();
  };

  return (
    <div style={{ position: "relative" }} data-menu-root={menu}>
      <button
        type="button"
        className="pchip"
        ref={triggerRef}
        onClick={onToggle}
        aria-label={active && picked ? `${label}, ${picked.name}` : label}
        aria-expanded={open}
        aria-haspopup="menu"
        style={{
          background: active ? "var(--ink)" : "var(--surface)",
          color: active ? "var(--ground)" : "var(--ink)",
          boxShadow: active
            ? "none"
            : "0 0 0 1px var(--line), 0 1px 2px rgba(0,0,0,0.04)",
        }}
      >
        {active && picked ? picked.name : label}
        <ActionGlyph name="down" style={{ width: 12, height: 12 }} />
      </button>
      {open && (
        <div
          className="menu"
          role="menu"
          aria-label={label}
          ref={listRef}
          onKeyDown={move}
        >
          {choices.map((c) => (
            <button
              key={c.id}
              type="button"
              role="menuitemradio"
              aria-checked={c.id === value}
              className="mitem"
              onClick={() => {
                onPick(c.id);
                triggerRef.current?.focus();
              }}
            >
              <ActionGlyph
                name="check"
                style={{ opacity: c.id === value ? 1 : 0 }}
              />
              {c.icon}
              <span>{c.name}</span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
};
