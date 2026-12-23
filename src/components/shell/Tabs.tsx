import React from "react";
import { useTranslation } from "react-i18next";
import { Tooltip } from "@/components/ui/Tooltip";
import { getLanguageDirection } from "@/lib/utils/rtl";

export interface TabItem<T extends string> {
  id: T;
  label: string;
  icon?: React.ReactNode;
  /** What picking it does, on hover and on focus. */
  tip?: string;
}

/**
 * The app's one tab bar: equal choices with a thumb that slides to the picked
 * one. `tabs` swaps what's below it; `radio` sets a value. Arrow keys move
 * between the choices, following the reading direction.
 */
export const Tabs = <T extends string>({
  items,
  value,
  onChange,
  label,
  kind = "tabs",
  className = "",
}: {
  items: TabItem<T>[];
  value: T;
  onChange: (id: T) => void;
  label?: string;
  kind?: "tabs" | "radio";
  className?: string;
}) => {
  const { i18n } = useTranslation();
  const flip = getLanguageDirection(i18n.language) === "rtl" ? -1 : 1;
  const at = items.findIndex((item) => item.id === value);
  const radio = kind === "radio";

  const onKeyDown = (e: React.KeyboardEvent<HTMLDivElement>) => {
    const step =
      e.key === "ArrowRight" ? flip : e.key === "ArrowLeft" ? -flip : 0;
    const next = items[Math.max(at, 0) + step];
    if (!step || !next) return;
    e.preventDefault();
    onChange(next.id);
    e.currentTarget
      .querySelectorAll<HTMLButtonElement>("button")
      [Math.max(at, 0) + step]?.focus();
  };

  return (
    <div
      role={radio ? "radiogroup" : "tablist"}
      aria-label={label}
      className={`seg2 k-tabs ${className}`}
      style={{ "--tabs": items.length } as React.CSSProperties}
      onKeyDown={onKeyDown}
    >
      {at >= 0 && (
        <span
          className="segthumb"
          style={{ transform: `translateX(${at * 100 * flip}%)` }}
        />
      )}
      {items.map((item, i) => {
        const on = item.id === value;
        const button = (
          <button
            key={item.id}
            type="button"
            role={radio ? "radio" : "tab"}
            {...(radio ? { "aria-checked": on } : { "aria-selected": on })}
            tabIndex={on || (at < 0 && i === 0) ? 0 : -1}
            className="segbtn"
            onClick={() => onChange(item.id)}
          >
            {item.icon}
            {item.label}
          </button>
        );
        return item.tip ? (
          <Tooltip key={item.id} text={item.tip} className="k-tab-tip">
            {button}
          </Tooltip>
        ) : (
          button
        );
      })}
    </div>
  );
};
