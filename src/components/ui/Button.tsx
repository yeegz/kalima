import React from "react";

interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variant?:
    | "primary"
    | "primary-soft"
    | "secondary"
    | "outline"
    | "warning"
    | "danger"
    | "danger-ghost"
    | "ghost";
  size?: "sm" | "md" | "lg";
}

export const Button: React.FC<ButtonProps> = ({
  children,
  className = "",
  variant = "primary",
  size = "md",
  ...props
}) => {
  // The board's buttons: 9 px corners, an 80 ms press to 0.97 (160 back), and the one
  // focus ring (3 px, accent).
  const baseClasses =
    "font-medium rounded-[9px] border focus:outline-none focus-visible:ring-[3px] focus-visible:ring-logo-primary/45 transition-[color,background-color,border-color,filter,transform,scale] duration-(--dur-release) ease-out-soft active:scale-[0.97] active:duration-(--dur-press) motion-reduce:active:scale-100 disabled:opacity-50 disabled:cursor-not-allowed disabled:active:scale-100 cursor-pointer";

  const variantClasses = {
    // Ink fill with a lip, brightening on hover.
    primary:
      "text-on-ui bg-background-ui border-transparent shadow-[var(--btn-edge)] hover:brightness-[1.12]",
    "primary-soft":
      "text-text bg-logo-primary/20 border-transparent hover:bg-logo-primary/20 focus:ring-1 focus:ring-logo-primary",
    secondary:
      "text-text bg-[var(--sunk)] border-transparent hover:brightness-95",
    // For screens where secondary's grey fill reads as disabled (onboarding)
    outline:
      "text-text bg-background border-line-strong hover:border-plum focus-visible:ring-1 focus-visible:ring-logo-primary",
    // Secondary's neutral resting look, but hover/focus use the semantic
    // --color-warning token (theme.css) instead of the ink fill — for
    // buttons sitting on warning surfaces like SecureInputWarning
    warning:
      "text-text bg-wash border-line hover:bg-warning-wash hover:border-warning focus:ring-1 focus:ring-warning",
    danger:
      "text-background bg-error border-error hover:bg-error/80 hover:border-error/80 focus:ring-1 focus:ring-error",
    "danger-ghost":
      "text-error border-transparent hover:bg-error-wash focus:bg-error-wash",
    ghost:
      "text-current border-transparent hover:bg-wash hover:border-logo-primary focus:bg-line",
  };

  const sizeClasses = {
    sm: "px-2 py-1 text-xs",
    md: "px-4 py-[5px] text-sm",
    lg: "px-4 py-2 text-base",
  };

  return (
    <button
      className={`${baseClasses} ${variantClasses[variant]} ${sizeClasses[size]} ${className}`}
      {...props}
    >
      {children}
    </button>
  );
};
