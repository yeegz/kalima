import React, { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import KalimaMark from "@/components/icons/KalimaMark";
import {
  BAR_DONE_MS,
  KalimaBar,
  voiceLevel,
  type KalimaBarPhase,
} from "@/components/shared/KalimaBar";
import type { BarShows } from "@/bindings";
import { motionMs, useReducedMotion } from "@/lib/utils/motion";

const APP_NAME = "Kalima";
const TALK_MS = 1500;
const WORK_MS = 900;
/** The last take's voice dies down before the picture holds still. */
const SETTLE_MS = 1300;

/**
 * The bar itself, as picked: it plays one short take each time a choice below
 * changes (or it is clicked), then holds still. Nothing runs in between.
 */
export const BarPreview: React.FC<{
  shows: BarShows | "none";
  /** Changes with any choice that changes how the bar looks. */
  look: string;
}> = ({ shows, look }) => {
  const { t } = useTranslation();
  const reduced = useReducedMotion();
  const [phase, setPhase] = useState<KalimaBarPhase>("talk");
  const [mode, setMode] = useState<"still" | "moving" | "held">("still");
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
    if (reduced) return;
    settling.current = false;
    setMode("moving");
    setPhase("talk");
    const at = (ms: number, step: () => void) =>
      timers.current.push(setTimeout(step, ms));
    at(TALK_MS, () => setPhase("work"));
    at(TALK_MS + WORK_MS, () => setPhase("done"));
    at(TALK_MS + WORK_MS + BAR_DONE_MS, () => {
      settling.current = true;
      setPhase("talk");
    });
    at(TALK_MS + WORK_MS + BAR_DONE_MS + SETTLE_MS, () => setMode("held"));
  }, [reduced]);

  const first = useRef(true);
  useEffect(() => {
    if (first.current) first.current = false;
    else play();
  }, [look, play]);
  useEffect(() => {
    const id = setTimeout(() => setAbove(shows), motionMs("--dur-out", 150));
    return () => clearTimeout(id);
  }, [shows]);

  return (
    <button
      type="button"
      className="set-bar-stage"
      aria-label={t("kalimaSettings.bar.play")}
      title={t("kalimaSettings.bar.play")}
      onClick={play}
    >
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
      <span className="set-bar-seat">
        <KalimaBar
          phase={phase}
          tone={phase === "talk" ? "plain" : "ai"}
          still={mode === "still" || reduced}
          held={mode === "held"}
          level={(ms) =>
            settling.current
              ? 0.42 * Math.min(1, ms / 400)
              : voiceLevel(ms + 200)
          }
        />
      </span>
    </button>
  );
};
