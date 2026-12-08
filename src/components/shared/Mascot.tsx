import React from "react";
import HandyMascot from "../icons/HandyMascot";

interface MascotProps {
  /** Height in px. */
  size: number;
  /** Wave once on arrival, or high-five (re-key it to play again). */
  animation?: "wave" | "slap" | null;
}

// The design's 357×400 image box, kept so sizes and the wave's pivot match it.
const BOX_ASPECT = 357 / 400;

/** Kalima's mark standing in for Handy's mascot; plays once when animated. */
export const Mascot: React.FC<MascotProps> = ({ size, animation = null }) => (
  <span
    style={{ width: size * BOX_ASPECT, height: size }}
    className="relative block select-none"
  >
    <HandyMascot
      play={animation !== null}
      className="absolute inset-x-0 top-[20%] h-[60%] w-full"
    />
  </span>
);
