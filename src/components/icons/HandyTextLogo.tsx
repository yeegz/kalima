/** The product name: a proper noun, the same in every language. */
const BRAND = "Kalima";

/** Kalima's wordmark: the mark (two dots over a short waveform) and the name. */
const HandyTextLogo = ({
  width,
  height,
  className,
}: {
  width?: number;
  height?: number;
  className?: string;
}) => {
  return (
    <svg
      width={width}
      height={height}
      className={className}
      viewBox="0 0 250 64"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      role="img"
      aria-label={BRAND}
    >
      <g className="logo-stroke" fill="currentColor">
        <rect
          x="22"
          y="4"
          width="12"
          height="12"
          rx="2"
          transform="rotate(45 28 10)"
        />
        <rect
          x="38"
          y="4"
          width="12"
          height="12"
          rx="2"
          transform="rotate(45 44 10)"
        />
        <rect x="5" y="32" width="11" height="22" rx="5.5" />
        <rect x="22" y="28" width="11" height="30" rx="5.5" />
        <rect x="39" y="28" width="11" height="30" rx="5.5" />
        <rect x="56" y="32" width="11" height="22" rx="5.5" />
        <text
          x="86"
          y="52"
          fontSize="48"
          fontWeight="600"
          fontFamily="inherit"
          letterSpacing="-0.5"
        >
          {BRAND}
        </text>
      </g>
    </svg>
  );
};

export default HandyTextLogo;
