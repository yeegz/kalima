import KalimaMark from "./KalimaMark";

/** Kalima's mark in the mascot's place (Handy's glove is Handy's brand). */
const HandyMascot = ({
  className = "",
  play = false,
}: {
  className?: string;
  play?: boolean;
}) => <KalimaMark play={play} className={`text-text ${className}`} />;

export default HandyMascot;
