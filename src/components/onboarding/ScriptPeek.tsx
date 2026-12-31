import React, { useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import "./scriptPeek.css";

/** The words of a script, as bars: their widths in px, a line each. */
const LINES = [
  [11, 7, 15, 9],
  [8, 14, 6, 12],
  [13, 9, 10],
];
/** The word it comes to rest on, counted through the lines. */
const REST = 5;
const FIRST_MS = 1400;
const WORD_MS = 230;

/**
 * What else Kalima does, on setup's last page: a script drops out of the notch
 * and its words light up as they're said. It plays once and rests, and again
 * when pointed at.
 */
export const ScriptPeek: React.FC = () => {
  const { t } = useTranslation();
  const [take, setTake] = useState(0);
  const playing = useRef(true);
  let word = -1;
  return (
    <div
      className="script-peek"
      onPointerEnter={() => {
        if (playing.current) return;
        playing.current = true;
        setTake((n) => n + 1);
      }}
    >
      <span key={take} className="peek-screen" aria-hidden="true">
        <span className="peek-card">
          <span className="peek-page">
            {LINES.map((line, row) => (
              <span key={row} className="peek-line">
                {line.map((width, i) => {
                  word += 1;
                  const at =
                    word < REST ? "said" : word === REST ? "now" : "next";
                  return (
                    <i
                      key={i}
                      data-at={at}
                      style={{
                        width,
                        animationDelay: `${FIRST_MS + word * WORD_MS}ms`,
                      }}
                      onAnimationEnd={
                        at === "now"
                          ? () => {
                              playing.current = false;
                            }
                          : undefined
                      }
                    />
                  );
                })}
              </span>
            ))}
          </span>
        </span>
      </span>
      <span className="sum-k">
        {t("reader.page.empty")}
        <span className="sum-sub">{t("reader.page.emptyLine")}</span>
      </span>
    </div>
  );
};
