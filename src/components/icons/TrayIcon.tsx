/**
 * Kalima's tray icon, drawn like src-tauri/resources/tray_*.png (the mark's
 * 72x60 grid); uses currentColor like a macOS template image.
 * Idle: the mark. Recording: the bars stand tall. Transcribing: the bar's
 * working capsule.
 */
type TrayIconState = "idle" | "recording" | "transcribing";

const BARS = [
  { x: 5, y: 30, h: 22 },
  { x: 22, y: 26, h: 30 },
  { x: 39, y: 26, h: 30 },
  { x: 56, y: 30, h: 22 },
];

const Dots = () => (
  <>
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
  </>
);

const Glyph = ({ state }: { state: TrayIconState }) => {
  if (state === "recording")
    return (
      <>
        {BARS.map((b, i) => {
          const h = i === 1 || i === 2 ? 52 : 36;
          return (
            <rect key={b.x} x={b.x} y={56 - h} width="11" height={h} rx="5.5" />
          );
        })}
      </>
    );
  if (state === "transcribing")
    return (
      <>
        <rect
          x="4.5"
          y="17.5"
          width="63"
          height="31"
          rx="15.5"
          fill="none"
          stroke="currentColor"
          strokeWidth="5"
        />
        {[19, 30, 41, 52].map((x) => (
          <rect key={x} x={x - 3} y="27" width="6" height="12" rx="3" />
        ))}
      </>
    );
  return (
    <>
      <Dots />
      {BARS.map((b) => (
        <rect key={b.x} x={b.x} y={b.y} width="11" height={b.h} rx="5.5" />
      ))}
    </>
  );
};

const TrayIcon = ({
  state,
  size,
}: {
  state: TrayIconState;
  size: number | string;
}) => (
  <svg
    width={size}
    height={size}
    viewBox="-3 -6 78 72"
    className="fill-current"
    aria-hidden="true"
    xmlns="http://www.w3.org/2000/svg"
  >
    <Glyph state={state} />
  </svg>
);

export default TrayIcon;
