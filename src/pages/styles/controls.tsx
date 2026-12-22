import React, {
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { commands } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { getLanguageDirection } from "@/lib/utils/rtl";

/** 1 in left-to-right languages, -1 in Arabic and Hebrew (the board's `flip`). */
export const useFlip = () => {
  const { i18n } = useTranslation();
  return getLanguageDirection(i18n.language) === "rtl" ? -1 : 1;
};

/** The board's switch (`.sw`): ink track when on, knob slides 16 px. */
export const BoardSwitch: React.FC<{
  on: boolean;
  label: string;
  onChange: (on: boolean) => void;
  disabled?: boolean;
  describedBy?: string;
}> = ({ on, label, onChange, disabled, describedBy }) => {
  const flip = useFlip();
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      aria-label={label}
      aria-describedby={describedBy}
      disabled={disabled}
      className="sw k-sw"
      onClick={() => onChange(!on)}
      style={{ background: on ? "var(--on)" : "var(--k-swoff)" }}
    >
      <span
        style={{
          background: on ? "var(--knob)" : "#FFFFFF",
          transform: `translateX(${on ? 16 * flip : 0}px)`,
        }}
      />
    </button>
  );
};

/** Closes a popup on a click outside `ref` or on Escape. */
export const useDismiss = (
  open: boolean,
  ref: React.RefObject<HTMLElement | null>,
  close: () => void,
) => {
  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) close();
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        close();
      }
    };
    document.addEventListener("mousedown", onDown);
    document.addEventListener("keydown", onKey, true);
    return () => {
      document.removeEventListener("mousedown", onDown);
      document.removeEventListener("keydown", onKey, true);
    };
  }, [open, ref, close]);
};

/** Arrow keys move between a menu's items. */
const onMenuKeys = (e: React.KeyboardEvent<HTMLDivElement>) => {
  if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
  e.preventDefault();
  const items = Array.from(
    e.currentTarget.querySelectorAll<HTMLButtonElement>(
      ".mitem:not([disabled])",
    ),
  );
  const at = items.indexOf(document.activeElement as HTMLButtonElement);
  const next =
    e.key === "ArrowDown"
      ? (at + 1) % items.length
      : (at - 1 + items.length) % items.length;
  items[next]?.focus();
};

export type MenuItem =
  | {
      kind?: "item";
      key: string;
      label: string;
      checked?: boolean;
      icon?: React.ReactNode;
      danger?: boolean;
      /** The name read aloud, where the label needs its heading. */
      spoken?: string;
      onPick: () => void;
    }
  | { kind: "sep"; key: string }
  /** A heading over the items that follow it. */
  | { kind: "group"; key: string; label: string };

/** The board's menu (`.menu` + `.mitem`), opened under its trigger. */
export const BoardMenu: React.FC<{
  items: MenuItem[];
  label: string;
  align?: "start" | "end";
  onClose: () => void;
}> = ({ items, label, align = "start", onClose }) => {
  const ref = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    // Focus goes back to what opened the menu when it closes (a pick or
    // Escape), so the keyboard never ends up on the page itself.
    const opener = document.activeElement as HTMLElement | null;
    const first =
      ref.current?.querySelector<HTMLButtonElement>(
        '.mitem[aria-checked="true"]',
      ) ?? ref.current?.querySelector<HTMLButtonElement>(".mitem");
    first?.focus();
    const menu = ref.current;
    return () => {
      const at = document.activeElement;
      if (!at || at === document.body || menu?.contains(at)) opener?.focus();
    };
  }, []);
  return (
    <div
      ref={ref}
      className={`menu k-menu${align === "end" ? " k-menu-end" : ""}`}
      role="menu"
      aria-label={label}
      onKeyDown={onMenuKeys}
    >
      {items.map((item) =>
        item.kind === "sep" ? (
          <div key={item.key} className="k-menu-sep" role="separator" />
        ) : item.kind === "group" ? (
          <div key={item.key} className="k-menu-group" role="presentation">
            {item.label}
          </div>
        ) : (
          <button
            key={item.key}
            type="button"
            role={item.checked === undefined ? "menuitem" : "menuitemradio"}
            aria-checked={item.checked}
            aria-label={item.spoken}
            className={`mitem${item.danger ? " k-danger" : ""}`}
            onClick={() => {
              item.onPick();
              onClose();
            }}
          >
            {item.checked !== undefined && (
              <ActionGlyph
                name="check"
                style={{ opacity: item.checked ? 1 : 0 }}
              />
            )}
            {item.icon}
            <span className="k-menu-label">{item.label}</span>
          </button>
        ),
      )}
    </div>
  );
};

/** The board's select (`.select`): current value plus a down chevron. */
export const BoardSelect: React.FC<{
  value: string;
  label: string;
  items: MenuItem[];
  align?: "start" | "end";
  height?: number;
  wide?: boolean;
  disabled?: boolean;
}> = ({ value, label, items, align, height, wide, disabled }) => {
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  const close = React.useCallback(() => setOpen(false), []);
  useDismiss(open, ref, close);
  const id = useId();
  return (
    <div ref={ref} className={`k-select-wrap${wide ? " k-wide" : ""}`}>
      <button
        type="button"
        className="select k-select"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={label}
        aria-controls={open ? id : undefined}
        disabled={disabled}
        style={height ? { height } : undefined}
        onClick={() => setOpen((o) => !o)}
      >
        <span className="k-select-value">{value}</span>
        <ActionGlyph name="down" style={{ width: 12, height: 12 }} />
      </button>
      {open && (
        <div id={id}>
          <BoardMenu
            items={items}
            label={label}
            align={align}
            onClose={close}
          />
        </div>
      )}
    </div>
  );
};

/** App icons by bundle id, drawn once per window. */
const iconUrls = new Map<string, Promise<string | null>>();
const loadIcon = (bundleId: string) => {
  let url = iconUrls.get(bundleId);
  if (!url) {
    url = commands
      .getAppIconPng(bundleId)
      .then((png) =>
        png
          ? URL.createObjectURL(
              new Blob([Uint8Array.from(png)], { type: "image/png" }),
            )
          : null,
      )
      .catch(() => null);
    iconUrls.set(bundleId, url);
    // A site's icon is fetched in the background the first time: forget a
    // miss so the next row asks again and shows it once it has arrived.
    void url.then((u) => {
      if (u === null) iconUrls.delete(bundleId);
    });
  }
  return url;
};

/** The app's real icon; a plain tile with its first letter while it loads or when it has none. */
export const AppIcon: React.FC<{
  bundleId: string;
  name: string;
  size: number;
}> = ({ bundleId, name, size }) => {
  const [src, setSrc] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    loadIcon(bundleId).then((url) => live && setSrc(url));
    return () => {
      live = false;
    };
  }, [bundleId]);
  if (src) {
    return (
      <img
        src={src}
        alt=""
        width={size}
        height={size}
        className="appicon"
        draggable={false}
      />
    );
  }
  return (
    <span
      className="appicon k-appicon-tile"
      aria-hidden="true"
      style={{ width: size, height: size, fontSize: size * 0.5 }}
    >
      {Array.from(name.trim())[0]?.toUpperCase() ?? ""}
    </span>
  );
};
