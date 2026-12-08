/** Kalima's mark: two dots over a short waveform. Draws in `currentColor`. */
const KalimaMark = ({
  width,
  height,
  className = "",
  play = false,
}: {
  width?: number | string;
  height?: number | string;
  className?: string;
  /** Play the mark once on mount: the dots land, the bars squash and settle. */
  play?: boolean;
}) => (
  <svg
    width={width}
    height={height}
    viewBox="0 0 72 60"
    className={`${play ? "mark-play" : ""} ${className}`}
    fill="currentColor"
    aria-hidden="true"
    xmlns="http://www.w3.org/2000/svg"
  >
    <g className="mark-dots">
      <rect
        x="22"
        y="2"
        width="12"
        height="12"
        rx="2"
        transform="rotate(45 28 8)"
      />
      <rect
        x="38"
        y="2"
        width="12"
        height="12"
        rx="2"
        transform="rotate(45 44 8)"
      />
    </g>
    <g className="mark-bars">
      <rect x="5" y="30" width="11" height="22" rx="5.5" />
      <rect x="22" y="26" width="11" height="30" rx="5.5" />
      <rect x="39" y="26" width="11" height="30" rx="5.5" />
      <rect x="56" y="30" width="11" height="22" rx="5.5" />
    </g>
  </svg>
);

export default KalimaMark;
