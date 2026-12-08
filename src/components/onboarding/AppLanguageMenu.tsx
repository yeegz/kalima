import React, { useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { SUPPORTED_LANGUAGES } from "@/i18n";
import { cjkSubsetFont } from "@/lib/utils/cjkFont";
import { G, Glyph } from "./icons";

interface AppLanguageMenuProps {
  /** The language the menus are in. */
  value: string;
  onChange: (code: string) => void;
}

/** Interface language menu in onboarding's top right (globe button + popover). */
export const AppLanguageMenu: React.FC<AppLanguageMenuProps> = ({
  value,
  onChange,
}) => {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(0);
  const rootRef = useRef<HTMLDivElement>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const id = useId();

  const current =
    SUPPORTED_LANGUAGES.find((l) => l.code === value) ?? SUPPORTED_LANGUAGES[0];
  const selectedIndex = Math.max(
    0,
    SUPPORTED_LANGUAGES.findIndex((l) => l.code === value),
  );

  const show = () => {
    setActive(selectedIndex);
    setOpen(true);
  };
  const close = (refocus = true) => {
    setOpen(false);
    if (refocus) triggerRef.current?.focus({ preventScroll: true });
  };
  const pick = (code: string) => {
    if (code !== value) onChange(code);
    close();
  };

  useEffect(() => {
    if (!open) return;
    listRef.current?.focus({ preventScroll: true });
    listRef.current
      ?.querySelector('[aria-selected="true"]')
      ?.scrollIntoView({ block: "center" });
  }, [open]);

  useEffect(() => {
    if (!open) return;
    document
      .getElementById(`${id}-${active}`)
      ?.scrollIntoView({ block: "nearest" });
  }, [open, active, id]);

  const onListKeyDown = (e: React.KeyboardEvent) => {
    const last = SUPPORTED_LANGUAGES.length - 1;
    const keys: Record<string, () => void> = {
      ArrowDown: () => setActive((i) => Math.min(last, i + 1)),
      ArrowUp: () => setActive((i) => Math.max(0, i - 1)),
      Home: () => setActive(0),
      End: () => setActive(last),
      Enter: () => pick(SUPPORTED_LANGUAGES[active].code),
      " ": () => pick(SUPPORTED_LANGUAGES[active].code),
      Escape: () => close(),
      Tab: () => close(),
    };
    const handle = keys[e.key];
    if (handle) {
      if (e.key !== "Tab") e.preventDefault();
      handle();
      return;
    }
    if (e.key.length === 1 && !e.metaKey && !e.ctrlKey && !e.altKey) {
      const ch = e.key.toLocaleLowerCase();
      const n = SUPPORTED_LANGUAGES.length;
      for (let step = 1; step <= n; step++) {
        const i = (active + step) % n;
        if (
          SUPPORTED_LANGUAGES[i].nativeName.toLocaleLowerCase().startsWith(ch)
        ) {
          setActive(i);
          break;
        }
      }
    }
  };

  return (
    <div ref={rootRef} className="ui-lang">
      <button
        ref={triggerRef}
        type="button"
        className="ui-lang-btn"
        title={t("onboarding.welcome.appLanguage")}
        aria-label={t("onboarding.welcome.appLanguage")}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={open ? `${id}-list` : undefined}
        onClick={() => (open ? close() : show())}
        onKeyDown={(e) => {
          if (!open && (e.key === "ArrowDown" || e.key === "ArrowUp")) {
            e.preventDefault();
            show();
          }
        }}
      >
        <Glyph d={G.globe} size={14} />
        <span lang={current.code}>{current.nativeName}</span>
        <Glyph d={G.chevronDown} size={12} />
      </button>

      {open && (
        <>
          <div
            className="ui-scrim"
            aria-hidden="true"
            onClick={() => close(false)}
          />
          <div
            ref={listRef}
            id={`${id}-list`}
            role="listbox"
            tabIndex={-1}
            aria-label={t("onboarding.welcome.appLanguage")}
            aria-activedescendant={`${id}-${active}`}
            onKeyDown={onListKeyDown}
            className="ui-menu"
            style={{ maxHeight: 280, overflowY: "auto" }}
          >
            {SUPPORTED_LANGUAGES.map((lang, i) => {
              const selected = lang.code === current.code;
              return (
                <button
                  key={lang.code}
                  id={`${id}-${i}`}
                  type="button"
                  role="option"
                  aria-selected={selected}
                  onMouseEnter={() => setActive(i)}
                  onClick={() => pick(lang.code)}
                  className={`ui-item ${cjkSubsetFont(lang.code) ?? ""}`.trim()}
                >
                  <span lang={lang.code}>{lang.nativeName}</span>
                  {selected && (
                    <span className="ui-check" aria-hidden="true">
                      <Glyph d={G.check} size={13} />
                    </span>
                  )}
                </button>
              );
            })}
          </div>
        </>
      )}
    </div>
  );
};
