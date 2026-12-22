import React from "react";

interface SwitchProps {
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
  /** Names the switch for assistive tech when no visible label points at it. */
  ariaLabel?: string;
  /** The id of a visible label that names the switch. */
  ariaLabelledBy?: string;
}

/** The on/off switch on its own; ToggleSwitch puts it in a settings row. */
export const Switch: React.FC<SwitchProps> = ({
  checked,
  onChange,
  disabled = false,
  ariaLabel,
  ariaLabelledBy,
}) => {
  return (
    <label
      className={`flex items-center ${disabled ? "cursor-not-allowed" : "cursor-pointer"}`}
    >
      <input
        type="checkbox"
        aria-label={ariaLabel}
        aria-labelledby={ariaLabelledBy}
        value=""
        className="sr-only peer"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
      />
      {/* The board's switch: 38 × 22 track, ink when on, and an 18 px knob
          that springs over on the pop spring with a small overshoot. */}
      <div className="relative h-[22px] w-[38px] shrink-0 rounded-full bg-[var(--swOff)] transition-colors duration-(--dur-micro) ease-out-soft peer-checked:bg-[var(--on,var(--color-background-ui))] peer-focus-visible:ring-[3px] peer-focus-visible:ring-logo-primary/45 peer-disabled:opacity-50 after:absolute after:start-[2px] after:top-[2px] after:h-[18px] after:w-[18px] after:rounded-full after:bg-white peer-checked:after:bg-[var(--color-on-ui)] after:shadow-[0_1px_3px_rgba(0,0,0,0.25)] after:transition-transform after:duration-(--dur-spring-pop) after:ease-(--spring-pop) after:content-[''] peer-checked:after:translate-x-4 rtl:peer-checked:after:-translate-x-4 motion-reduce:after:transition-none"></div>
    </label>
  );
};
