import KalimaMark from "./KalimaMark";

/** The app's nav and drop-zone icon: Kalima's mark (was Handy's hand). */
const HandyHand = ({
  width,
  height,
}: {
  width?: number | string;
  height?: number | string;
  // The sidebar passes a className for its icons; the mark ignores it.
  className?: string;
}) => (
  <KalimaMark
    width={width || 72}
    height={height || 60}
    className="text-(--brand)"
  />
);

export default HandyHand;
