import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { ActionGlyph } from "@/components/shell/Glyph";
import { Tabs } from "@/components/shell/Tabs";
import type { ActionGlyphName } from "@/components/shell/glyphs";
import { useOsType } from "@/hooks/useOsType";
import { useShortcutCapture } from "@/hooks/useShortcutCapture";
import { keycapLabels } from "@/lib/utils/keyboard";
import { onTop } from "@/lib/utils/look";
import { getLanguageDirection } from "@/lib/utils/rtl";

/**
 * Settings rows (main-window board, `mkRow` in app_script.js): a name, at most
 * one grey line, and the control on the trailing edge. Each control here is
 * one board kind: sw, seg, sel, slider, keys, pics, val, link, btn, del.
 */
export type RowDef = {
  id: string;
  name: string;
  detail?: string;
  /** What to do, once it was asked for. */
  help?: React.ReactNode;
  control: React.ReactNode;
};

export const Row: React.FC<{ row: RowDef; first: boolean }> = ({
  row,
  first,
}) => (
  <div className={`set-row${first ? " first" : ""}`} data-row={row.id}>
    <div className="set-row-text">
      <span className="set-row-name">{row.name}</span>
      {row.detail && <span className="set-row-detail">{row.detail}</span>}
      {row.help}
    </div>
    {row.control}
  </div>
);

const useFlip = () => {
  const { i18n } = useTranslation();
  return getLanguageDirection(i18n.language) === "rtl" ? -1 : 1;
};

export const Switch: React.FC<{
  on: boolean;
  label: string;
  onChange: (on: boolean) => void;
  disabled?: boolean;
}> = ({ on, label, onChange, disabled }) => {
  const flip = useFlip();
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      aria-label={label}
      disabled={disabled}
      className="sw"
      style={{ background: on ? "var(--on)" : "var(--swOff)" }}
      onClick={() => onChange(!on)}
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

export type Option<V> = { value: V; label: string };

export function Segmented<V extends string | number>({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: V;
  options: Option<V>[];
  onChange: (value: V) => void;
}) {
  return (
    <Tabs
      kind="radio"
      className="set-tabs"
      label={label}
      items={options.map((o) => ({ id: String(o.value), label: o.label }))}
      value={String(value)}
      onChange={(id) => {
        const picked = options.find((o) => String(o.value) === id);
        if (picked) onChange(picked.value);
      }}
    />
  );
}

/** The board's select (value plus a chevron), opening the Mac's own menu. */
export function Select<V extends string>({
  label,
  value,
  options,
  onChange,
  disabled,
}: {
  label: string;
  value: V;
  options: Option<V>[];
  onChange: (value: V) => void;
  disabled?: boolean;
}) {
  const current = options.find((o) => o.value === value);
  return (
    <span className={`select set-select${disabled ? " off" : ""}`}>
      <span className="set-select-value">{current?.label ?? value}</span>
      <ActionGlyph name="down" style={{ width: 12, height: 12 }} />
      <select
        aria-label={label}
        value={value}
        disabled={disabled}
        onChange={(e) => onChange(e.target.value as V)}
      >
        {/* A microphone that isn't plugged in stays the one chosen. */}
        {!current && <option value={value}>{value}</option>}
        {options.map((o) => (
          <option key={o.value} value={o.value}>
            {o.label}
          </option>
        ))}
      </select>
    </span>
  );
}

export const Slider: React.FC<{
  label: string;
  value: number;
  min: number;
  max: number;
  step: number;
  format: (value: number) => string;
  onChange: (value: number) => void;
  disabled?: boolean;
}> = ({ label, value, min, max, step, format, onChange, disabled }) => {
  const [draft, setDraft] = useState<number | null>(null);
  const shown = draft ?? value;
  const pct = ((shown - min) / (max - min)) * 100;
  // Saved when the drag or key press ends. VoiceOver moves a slider with
  // neither, so a change also saves once it has rested a moment.
  const idle = useRef<ReturnType<typeof setTimeout>>();
  useEffect(() => () => clearTimeout(idle.current), []);
  const commit = (next: number | null) => {
    clearTimeout(idle.current);
    if (next !== null && next !== value) onChange(next);
    setDraft(null);
  };
  return (
    <span className={`set-slider${disabled ? " off" : ""}`}>
      <span className="track" style={{ width: 140, height: 4 }}>
        <span className="set-fill" style={{ width: `${pct}%` }} />
        <span
          className="set-knob"
          style={{ insetInlineStart: `${pct}%` }}
          aria-hidden="true"
        />
        <input
          type="range"
          aria-label={label}
          aria-valuetext={format(shown)}
          min={min}
          max={max}
          step={step}
          value={shown}
          disabled={disabled}
          onChange={(e) => {
            const next = Number(e.target.value);
            setDraft(next);
            clearTimeout(idle.current);
            idle.current = setTimeout(() => commit(next), 700);
          }}
          onPointerUp={() => commit(draft)}
          onKeyUp={() => commit(draft)}
          onBlur={() => commit(draft)}
        />
      </span>
      <span className="set-slider-value">{format(shown)}</span>
    </span>
  );
};

/** Small window pictures with the pill drawn in place (bar position, appearance). */
export type PicDef = {
  bg: string;
  side: string;
  pillTop?: number;
  /** The pill hangs from the top edge, as the notch does. */
  notch?: boolean;
};
export function Pictures<V extends string>({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: V;
  options: (Option<V> & { pic: PicDef })[];
  onChange: (value: V) => void;
}) {
  return (
    <div role="radiogroup" aria-label={label} className="set-pics">
      {options.map((o) => {
        const on = o.value === value;
        return (
          <button
            key={o.value}
            type="button"
            role="radio"
            aria-checked={on}
            className="pic"
            onClick={() => onChange(o.value)}
          >
            <span
              className="picbox"
              style={{
                background: o.pic.bg,
                boxShadow: on
                  ? "0 0 0 2px var(--ink)"
                  : "0 0 0 1px var(--line)",
              }}
            >
              <span className="picside" style={{ background: o.pic.side }} />
              {o.pic.pillTop !== undefined && (
                <span
                  className="picpill"
                  data-notch={o.pic.notch}
                  style={{ top: o.pic.pillTop }}
                />
              )}
            </span>
            <span
              className="set-pic-name"
              style={{ color: on ? "var(--ink)" : "var(--ink2)" }}
            >
              {o.label}
            </span>
          </button>
        );
      })}
    </div>
  );
}

/**
 * A row of colours, each cut as Kalima's diamond, with the picked one's name.
 * The last opens the system's own colour picker.
 */
export function Swatches({
  label,
  value,
  options,
  own,
  onChange,
}: {
  label: string;
  value: string;
  options: (Option<string> & { fill: string; ink: string })[];
  /** "Your own": its name, and the colour the picker opens on. */
  own: { label: string; start: string };
  onChange: (value: string) => void;
}) {
  const picked = options.find((o) => o.value === value);
  const [draft, setDraft] = useState<string | null>(null);
  const ownColour = draft ?? (picked ? null : value);
  // The picker reports every colour passed on the way: save the ones it
  // rests on.
  const rest = useRef<ReturnType<typeof setTimeout>>();
  useEffect(() => () => clearTimeout(rest.current), []);
  useEffect(() => setDraft(null), [value]);
  return (
    <span className="set-swatches">
      <span className="set-value">{ownColour ? own.label : picked?.label}</span>
      <span role="radiogroup" aria-label={label} className="set-swatch-row">
        {options.map((o) => (
          <button
            key={o.value}
            type="button"
            role="radio"
            aria-checked={!ownColour && o.value === value}
            aria-label={o.label}
            title={o.label}
            className="set-swatch"
            onClick={() => {
              clearTimeout(rest.current);
              setDraft(null);
              onChange(o.value);
            }}
          >
            <Diamond fill={o.fill} ink={o.ink} />
          </button>
        ))}
        <span
          className="set-swatch own"
          title={own.label}
          data-on={!!ownColour || undefined}
        >
          <Diamond
            fill={ownColour ?? "none"}
            ink={ownColour ? onTop(ownColour) : "var(--ink2)"}
          />
          <input
            type="color"
            aria-label={own.label}
            value={ownColour ?? own.start}
            onChange={(e) => {
              const next = e.target.value;
              setDraft(next);
              clearTimeout(rest.current);
              rest.current = setTimeout(() => onChange(next), 160);
            }}
          />
        </span>
      </span>
    </span>
  );
}

/** A swatch of colours that come from somewhere else. */
export const TINTED = "url(#swatch-tinted)";

/** The nuqta, with a check when picked, or a plus while it has no colour. */
const Diamond: React.FC<{ fill: string; ink: string }> = ({ fill, ink }) => (
  <svg width="28" height="28" viewBox="0 0 28 28" aria-hidden="true">
    {fill === TINTED && (
      <linearGradient id="swatch-tinted">
        <stop offset="0.1" stopColor="#f08a5d" />
        <stop offset="0.9" stopColor="#8f86d8" />
      </linearGradient>
    )}
    <rect
      x="5.5"
      y="5.5"
      width="17"
      height="17"
      rx="4"
      transform="rotate(45 14 14)"
      fill={fill}
      className="set-swatch-shape"
    />
    {fill === "none" ? (
      <path
        d="M14 9.75v8.5M9.75 14h8.5"
        fill="none"
        stroke={ink}
        strokeWidth="1.6"
        strokeLinecap="round"
      />
    ) : (
      <path
        d="M10 14.4 L12.8 17 L18.2 11.4"
        pathLength={1}
        fill="none"
        stroke={ink}
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
        className="set-swatch-check"
      />
    )}
  </svg>
);

export const Value: React.FC<{ children: React.ReactNode }> = ({
  children,
}) => <span className="set-value">{children}</span>;

export const LinkAction: React.FC<{
  icon: ActionGlyphName;
  label: string;
  onClick: () => void;
}> = ({ icon, label, onClick }) => (
  <button type="button" className="act" onClick={onClick}>
    <ActionGlyph name={icon} />
    {label}
  </button>
);

export const ButtonAction: React.FC<{
  icon: ActionGlyphName;
  label: string;
  onClick: () => void;
  disabled?: boolean;
}> = ({ icon, label, onClick, disabled }) => (
  <button
    type="button"
    className="btn secondary sm"
    onClick={onClick}
    disabled={disabled}
  >
    <ActionGlyph name={icon} />
    {label}
  </button>
);

/** Red text link that asks once before it deletes. */
export const DeleteAction: React.FC<{
  label: string;
  confirmLine: string;
  confirmLabel: string;
  onConfirm: () => Promise<void> | void;
}> = ({ label, confirmLine, confirmLabel, onConfirm }) => {
  const { t } = useTranslation();
  const [asking, setAsking] = useState(false);
  const [busy, setBusy] = useState(false);
  if (!asking)
    return (
      <button
        type="button"
        className="act danger"
        onClick={() => setAsking(true)}
      >
        <ActionGlyph name="trash" />
        {label}
      </button>
    );
  return (
    <span className="expand set-confirm">
      <span className="set-confirm-line">{confirmLine}</span>
      <button
        type="button"
        className="btn danger sm"
        disabled={busy}
        onClick={async () => {
          setBusy(true);
          try {
            await onConfirm();
          } finally {
            setBusy(false);
            setAsking(false);
          }
        }}
      >
        <ActionGlyph name="trash" />
        {confirmLabel}
      </button>
      <button
        type="button"
        className="act quiet"
        onClick={() => setAsking(false)}
      >
        {t("kalimaSettings.cancel")}
      </button>
    </span>
  );
};

/** The shortcuts Kalima can't do without (`can_be_empty` in Rust). */
const NEEDED_SHORTCUTS = ["transcribe", "cancel"];

/**
 * A shortcut: one keycap per key and "Change", or "+ Add shortcut" when it has
 * none. While recording: "Press the new keys" (keys appear as they are
 * pressed), Remove for an optional one that has keys, and Cancel; Esc cancels,
 * except on Cancel's own row.
 */
export const ShortcutKeys: React.FC<{
  bindingId: string;
  binding: string;
}> = ({ bindingId, binding }) => {
  const { t } = useTranslation();
  const osType = useOsType();
  const { capturing, partial, start, cancel, clear } = useShortcutCapture(
    bindingId,
    osType,
    { escapeCancels: bindingId !== "cancel" },
  );
  if (capturing) {
    const keys = partial ? keycapLabels(partial, osType) : [];
    return (
      <span className="set-keys" data-capturing-shortcut>
        <span className="recbox" role="status" aria-live="polite">
          {keys.length ? (
            <span className="set-keys-caps" dir="ltr">
              {keys.map((k, i) => (
                <span className="key" key={i}>
                  {k}
                </span>
              ))}
            </span>
          ) : (
            t("kalimaSettings.pressKeys")
          )}
        </span>
        {binding.trim() && !NEEDED_SHORTCUTS.includes(bindingId) && (
          <button type="button" className="act quiet" onClick={clear}>
            <ActionGlyph name="trash" />
            {t("kalimaSettings.removeShortcut")}
          </button>
        )}
        <button type="button" className="act quiet" onClick={cancel}>
          <ActionGlyph name="close" />
          {t("kalimaSettings.cancel")}
        </button>
      </span>
    );
  }
  if (!binding.trim())
    return (
      <button type="button" className="btn secondary sm" onClick={start}>
        <ActionGlyph name="plus" />
        {t("kalimaSettings.addShortcut")}
      </button>
    );
  return (
    <span className="set-keys">
      <span className="set-keys-caps" dir="ltr">
        {keycapLabels(binding, osType)
          .map((k) => (k === "Escape" ? "esc" : k))
          .map((k, i) => (
            <span
              className="key"
              key={i}
              style={{ animationDelay: `${i * 50}ms` }}
            >
              {k}
            </span>
          ))}
      </span>
      <button type="button" className="act" onClick={start}>
        <ActionGlyph name="keys" />
        {t("kalimaSettings.change")}
      </button>
    </span>
  );
};
