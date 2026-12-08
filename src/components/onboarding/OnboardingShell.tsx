import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { recentStepChange } from "./stepMotion";
import { G, Glyph } from "./icons";
import "./onboarding.css";

interface OnboardingShellProps {
  /** Where this screen is in the flow; no dashes on a standalone screen. */
  progress?: { index: number; count: number };
  /** Top right: the interface language menu. */
  pill?: React.ReactNode;
  children: React.ReactNode;
  /** The footer's left slot; replaces the hint while it shows anything. */
  left?: React.ReactNode;
  /** Back, as an icon button at the top left; none on the first step. */
  onBack?: () => void;
  hint?: React.ReactNode;
  /** Warnings read as warnings, not hints. */
  hintTone?: "quiet" | "warning";
  primary?: React.ReactNode;
  /** Sheets over the window (Languages, Speech model). */
  overlay?: React.ReactNode;
}

/**
 * The board's fixed 720 × 620 window, the same on every step: progress dashes
 * centred in the top bar with Back at the left, the screen, then the footer
 * with its status on the left and the main button on the right.
 */
export const OnboardingShell: React.FC<OnboardingShellProps> = ({
  progress,
  pill,
  children,
  left,
  onBack,
  hint,
  hintTone = "quiet",
  primary,
  overlay,
}) => {
  const { t } = useTranslation();
  const index = progress?.index ?? null;
  // Decided once, at mount: a step change plays the entrance.
  const [move] = useState(() => (index === null ? null : recentStepChange()));
  const rtl = document.documentElement.dir === "rtl";
  const enter = move ? (move.forward !== rtl ? "10px" : "-10px") : null;
  // The dashes start where the last step left them, then fill over.
  const [dashIndex, setDashIndex] = useState(() => move?.from ?? index);
  useEffect(() => {
    if (index === null) return;
    const id = requestAnimationFrame(() => setDashIndex(index));
    return () => cancelAnimationFrame(id);
  }, [index]);
  const stepLabel = progress
    ? t("onboarding.shell.progress", {
        step: progress.index + 1,
        count: progress.count,
      })
    : "";
  return (
    <div
      data-onboarding=""
      data-step-enter={enter ? "" : undefined}
      style={
        enter ? ({ "--step-dx": enter } as React.CSSProperties) : undefined
      }
      className="h-screen w-full flex overflow-hidden bg-background select-none cursor-default"
    >
      {/* Model.tsx and ModelMigration still use Tailwind's disabled look. */}
      <div className="onboarding-window font-ui text-body leading-[1.6] antialiased [&_button:disabled]:border-line [&_button:disabled]:bg-wash [&_button:disabled]:text-ink-3 [&_button:disabled]:opacity-100">
        <div className="onboarding-chrome">
          <span className="back-slot">
            {onBack && (
              <button
                type="button"
                className="icon-action"
                aria-label={t("onboarding.shell.back")}
                title={t("onboarding.shell.back")}
                onClick={onBack}
              >
                <Glyph d={G.back} size={18} className="flip-rtl" />
              </button>
            )}
          </span>
          {progress ? (
            <div
              className="onboarding-progress"
              role="progressbar"
              aria-label={t("onboarding.shell.progressLabel")}
              aria-valuemin={1}
              aria-valuemax={progress.count}
              aria-valuenow={progress.index + 1}
              aria-valuetext={stepLabel}
            >
              {Array.from({ length: progress.count }, (_, i) => (
                <span
                  key={i}
                  style={{ opacity: i <= (dashIndex ?? 0) ? 1 : 0.22 }}
                />
              ))}
            </div>
          ) : (
            <span />
          )}
          <span className="chrome-end">{pill}</span>
        </div>
        <main data-step-part="content" className="onboarding-content">
          {children}
        </main>
        <footer className="onboarding-footer">
          <div
            className={`footer-status text-small ${hintTone === "warning" ? "text-warning" : "text-ink-3"}`}
          >
            {left ? <span className="footer-left contents">{left}</span> : null}
            {hint ? <span className="footer-hint">{hint}</span> : null}
          </div>
          {primary}
        </footer>
        {overlay}
      </div>
    </div>
  );
};

/** The board's main button: bottom right, disabled until the step is done. */
export const PrimaryButton: React.FC<
  React.ButtonHTMLAttributes<HTMLButtonElement> & {
    /** A leading icon (Welcome's download). */
    icon?: React.ReactNode;
    /** The trailing arrow; off for Welcome's Download and the last step. */
    arrow?: boolean;
  }
> = ({ icon, arrow = true, children, className = "", ...rest }) => (
  <button
    type="button"
    {...rest}
    className={`btn primary large next-action ${className}`}
  >
    {icon}
    {children}
    {arrow && <Glyph d={G.arrow} className="flip-rtl" />}
  </button>
);

/** Horizontal alignment; text is always centred. */
const ALIGN = {
  center: "items-center",
  stretch: "items-stretch",
} as const;

/** Gap between header and content, per layout. */
const GAP = {
  center: "min-h-lead max-h-lead-max flex-[1_1_0]",
  top: "h-lead flex-none",
} as const;

/** A screen's main block: header, gap, content. */
export const ScreenMain = React.forwardRef<
  HTMLDivElement,
  React.HTMLAttributes<HTMLDivElement> & {
    align?: keyof typeof ALIGN;
    /** Usually a ScreenHeader. */
    header?: React.ReactNode;
    /** "center" centres everything; "top" pins the header and content fills. */
    layout?: keyof typeof GAP;
  }
>(
  (
    {
      children,
      align = "center",
      header,
      layout = "center",
      className = "",
      ...rest
    },
    ref,
  ) => (
    <div
      ref={ref}
      {...rest}
      className={`flex h-full min-h-0 min-w-0 flex-col ${layout === "center" ? "justify-center-safe" : ""} text-center px-gutter ${className}`}
    >
      {header}
      {header && <div aria-hidden="true" className={GAP[layout]} />}
      <div
        className={`flex min-h-0 w-full flex-col ${layout === "top" ? "flex-1" : ""} ${ALIGN[align]}`}
      >
        {children}
      </div>
    </div>
  ),
);
ScreenMain.displayName = "ScreenMain";

/** A screen's title and subtitle; pass as ScreenMain's header. */
export const ScreenHeader: React.FC<{
  title: React.ReactNode;
  sub?: React.ReactNode;
  subClassName?: string;
  /** Note above the title, out of flow so it doesn't push the title down. */
  above?: React.ReactNode;
}> = ({ title, sub, subClassName, above }) => (
  <div className="relative w-full flex-none">
    {above && (
      <div className="absolute inset-x-0 bottom-full mb-[12px]">{above}</div>
    )}
    <ScreenTitle>{title}</ScreenTitle>
    {sub && <ScreenSub className={subClassName}>{sub}</ScreenSub>}
  </div>
);

export const ScreenTitle: React.FC<{
  children: React.ReactNode;
  className?: string;
}> = ({ children, className = "" }) => (
  <h1
    className={`m-0 font-display leading-[1.15] tracking-[-0.015em] text-balance text-title font-[650] ${className}`}
  >
    {children}
  </h1>
);

export const ScreenSub: React.FC<{
  children: React.ReactNode;
  className?: string;
}> = ({ children, className = "" }) => (
  <p className={`mt-[4px] mb-0 text-ink-2 text-pretty ${className}`}>
    {children}
  </p>
);
