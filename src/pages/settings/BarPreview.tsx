import React, { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import KalimaMark from "@/components/icons/KalimaMark";
import {
  BAR_DONE_MS,
  KalimaBar,
  voiceLevel,
  type KalimaBarPhase,
} from "@/components/shared/KalimaBar";
import { NOTCH_BARS, NotchShape } from "@/components/shared/NotchShape";
import type { BarLine, BarMotion, BarShows, OverlayPosition } from "@/bindings";
import { blend } from "@/lib/utils/iconTint";
import { motionMs, useReducedMotion } from "@/lib/utils/motion";

const APP_NAME = "Kalima";
/** The picture's own notch: a little smaller than a real one. */
const NOTCH: [number, number] = [150, 28];
/** The picture's app is Kalima, so its bars take Kalima's colours. */
const TINT = blend(["#ff6a1a", "#ffb56b"], NOTCH_BARS);
const TALK_MS = 1500;
const WORK_MS = 900;
const AWAY_MS = 700;
/** The last take's voice dies down before the picture holds still. */
const SETTLE_MS = 1300;

/**
 * The bar itself, as picked: it plays one short take each time a choice below
 * changes (or it is clicked), then holds still. Nothing runs in between.
 */
export const BarPreview: React.FC<{
  shows: BarShows | "none";
  position: OverlayPosition;
  motion: BarMotion;
  size: number;
  side: number;
  line: BarLine;
  /** The bars take the app's colours. */
  tinted: boolean;
  /** The words show as you talk. */
  live: boolean;
  /** Changes with any choice that changes how the bar looks. */
  look: string;
}> = ({ shows, position, motion, size, side, line, tinted, live, look }) => {
  const { t } = useTranslation();
  const systemReduced = useReducedMotion();
  const reduced = systemReduced || motion === "off";
  const inNotch = position === "notch";
  const [phase, setPhase] = useState<KalimaBarPhase>("talk");
  const [mode, setMode] = useState<"still" | "moving" | "held">("still");
  // Back into the notch between the take and the picture that stays.
  const [folded, setFolded] = useState(false);
  // What was above the bar leaves before the new choice comes in.
  const [above, setAbove] = useState(shows);
  const timers = useRef<ReturnType<typeof setTimeout>[]>([]);
  const settling = useRef(false);

  const clear = () => {
    timers.current.forEach(clearTimeout);
    timers.current = [];
  };
  useEffect(() => clear, []);

  const play = useCallback(() => {
    clear();
    settling.current = false;
    if (reduced) {
      setMode("still");
      setPhase("talk");
      setFolded(false);
      return;
    }
    setMode("moving");
    setPhase("talk");
    setFolded(false);
    const at = (ms: number, step: () => void) =>
      timers.current.push(setTimeout(step, ms));
    at(TALK_MS, () => setPhase("work"));
    at(TALK_MS + WORK_MS, () => setPhase("done"));
    // In the notch it is seen going back in and coming out again.
    const away = inNotch ? AWAY_MS : 0;
    if (inNotch)
      at(TALK_MS + WORK_MS + BAR_DONE_MS, () => {
        setPhase("hidden");
        setFolded(true);
      });
    at(TALK_MS + WORK_MS + BAR_DONE_MS + away, () => {
      settling.current = true;
      setPhase("talk");
      setFolded(false);
    });
    at(TALK_MS + WORK_MS + BAR_DONE_MS + away + SETTLE_MS, () =>
      setMode("held"),
    );
  }, [reduced, inNotch]);

  const first = useRef(true);
  useEffect(() => {
    if (first.current) first.current = false;
    else play();
  }, [look, play]);
  useEffect(() => {
    const id = setTimeout(() => setAbove(shows), motionMs("--dur-out", 150));
    return () => clearTimeout(id);
  }, [shows]);

  const app = above === "both" || above === "app";
  const bar = (
    <KalimaBar
      phase={phase}
      tone={phase === "talk" ? "plain" : "ai"}
      still={mode === "still" || reduced}
      held={mode === "held"}
      calm={motion === "calm"}
      count={inNotch ? NOTCH_BARS : undefined}
      colours={inNotch && tinted && app ? TINT : undefined}
      level={(ms) =>
        settling.current ? 0.42 * Math.min(1, ms / 400) : voiceLevel(ms + 200)
      }
    />
  );
  const words = live && (
    <span className="set-bar-words" data-out={phase !== "talk" || undefined}>
      {t("kalimaSettings.rows.live.name")}
    </span>
  );
  if (inNotch)
    return (
      <button
        type="button"
        className="set-bar-stage"
        data-notch
        data-motion={motion}
        aria-label={t("kalimaSettings.bar.play")}
        title={t("kalimaSettings.bar.play")}
        onClick={play}
      >
        <NotchShape
          aria-hidden="true"
          notch={NOTCH}
          drawn={false}
          mode={folded ? "folded" : "open"}
          size={size}
          side={side}
          lead={
            app ? (
              <span className="set-bar-app">
                <KalimaMark width={11} />
              </span>
            ) : (
              <KalimaMark width={16} />
            )
          }
          trail={bar}
        >
          {line === "always" && (above === "both" || above === "style") && (
            <span className="set-bar-line">
              {t("styles.names.work_casual")}
            </span>
          )}
          {words}
        </NotchShape>
        <span className="set-bar-hardware" aria-hidden="true" />
      </button>
    );

  return (
    <button
      type="button"
      data-motion={motion}
      className="set-bar-stage"
      aria-label={t("kalimaSettings.bar.play")}
      title={t("kalimaSettings.bar.play")}
      onClick={play}
    >
      {words}
      <span
        className="set-bar-chips"
        data-on={(phase === "talk" && above === shows) || undefined}
        aria-hidden="true"
      >
        {(above === "both" || above === "app") && (
          <span className="set-bar-chip">
            <KalimaMark width={14} />
            {APP_NAME}
          </span>
        )}
        {(above === "both" || above === "style") && (
          <span className="set-bar-chip">{t("styles.names.work_casual")}</span>
        )}
      </span>
      <span className="set-bar-seat">{bar}</span>
    </button>
  );
};
