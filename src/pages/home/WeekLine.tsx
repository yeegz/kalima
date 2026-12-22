import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { WeekStats } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import type { ActionGlyphName } from "@/components/shell/glyphs";
import {
  ROTATION_FIRST_MS,
  ROTATION_STEP_MS,
  barHeight,
  rotationOrder,
} from "./homeModel";
import { useHomeFormat } from "./useHomeFormat";
import { prefersReducedMotion } from "@/lib/utils/motion";

/**
 * The week line beside Home's title (main-window board, `.week`): a 7-day
 * strip and one fact at a time. It goes words → against last week → time
 * saved → pace → words once, 3.2 s apart, then rests; hover, focus or the
 * open popover hold it. A quiet week still shows, so Home never changes
 * shape: "Nothing yet this week".
 * It starts over each time Home opens (Home remounts per visit). Clicking
 * opens "This week".
 */
export const WeekLine: React.FC<{
  week: WeekStats;
  open: boolean;
  onToggle: () => void;
}> = ({ week, open, onToggle }) => {
  const { t } = useTranslation();
  const f = useHomeFormat();
  const [step, setStep] = useState(0);
  const [hovered, setHovered] = useState(false);
  const [focused, setFocused] = useState(false);
  const [reducedMotion, setReducedMotion] = useState(prefersReducedMotion);

  const talkMinutes = week.talk_seconds / 60;
  const words = f.num(week.words);
  const talk =
    week.talk_seconds < 60
      ? t("home.week.talkUnderMinute")
      : week.talk_seconds >= 3600
        ? t("home.week.talkTime", { time: f.minutes(talkMinutes) })
        : t("home.week.talk", {
            count: Math.round(talkMinutes),
            n: f.num(Math.round(talkMinutes)),
          });
  const saved = f.minutes(week.saved_minutes);
  const quiet = week.words === 0;
  const lastWeek = t("home.week.lastWeekValue", {
    count: week.last_week_words,
    n: f.num(week.last_week_words),
  });
  // Only against your own last week: never a rank, never a minus sign.
  const change = week.words - week.last_week_words;
  const pace = week.pace_wpm != null ? f.num(week.pace_wpm) : null;

  const facts: ({
    icon: ActionGlyphName;
    big: string;
    small: string;
  } | null)[] = [
    quiet
      ? {
          icon: "wave",
          big: t("home.week.quiet"),
          small:
            week.last_week_words > 0
              ? t("home.week.lastWeekLine", { value: lastWeek })
              : t("home.week.quietSub"),
        }
      : {
          icon: "wave",
          big: t("home.week.words", { count: week.words, n: words }),
          small: talk,
        },
    !quiet && week.last_week_words > 0 && change !== 0
      ? {
          icon: change > 0 ? "up" : "lines",
          big:
            change > 0
              ? t("home.week.more", { count: change, n: f.num(change) })
              : t("home.week.quieter"),
          small: t("home.week.lastWeekLine", { value: lastWeek }),
        }
      : null,
    !quiet && week.saved_minutes > 0
      ? {
          icon: "clock",
          big: t("home.week.saved", { time: saved }),
          small: t("home.week.savedSub"),
        }
      : null,
    !quiet && pace != null
      ? {
          icon: "bolt",
          big: t("home.week.pace", { n: pace }),
          small: t("home.week.paceSub"),
        }
      : null,
  ];
  const [order] = useState(() => [0, ...rotationOrder(facts.map(Boolean))]);
  const current = reducedMotion || !facts[order[step]] ? 0 : order[step];
  const previous = !reducedMotion && step > 0 ? order[step - 1] : null;

  useEffect(() => {
    const preference = window.matchMedia("(prefers-reduced-motion: reduce)");
    const update = () => setReducedMotion(preference.matches);
    preference.addEventListener("change", update);
    return () => preference.removeEventListener("change", update);
  }, []);

  // One round per visit. Reduced motion stays on words.
  useEffect(() => {
    if (reducedMotion || open || hovered || focused || step >= order.length - 1)
      return;
    const timer = setTimeout(
      () => setStep((currentStep) => currentStep + 1),
      step === 0 ? ROTATION_FIRST_MS : ROTATION_STEP_MS,
    );
    return () => clearTimeout(timer);
  }, [reducedMotion, open, hovered, focused, step, order]);

  const max = Math.max(0, ...week.days.map((d) => d.words));
  const rows: { icon: ActionGlyphName; name: string; value: string }[] = [
    {
      icon: "lines",
      name: t("home.week.lastWeek"),
      value: lastWeek,
    },
    {
      icon: "wave",
      name: t("home.week.talking"),
      value: f.minutes(talkMinutes),
    },
    {
      icon: "bolt",
      name: t("home.week.yourPace"),
      value:
        pace != null
          ? t("home.week.pace", { n: pace })
          : t("home.week.paceUnknown"),
    },
    {
      icon: "clock",
      name: t("home.week.timeSaved"),
      value: t("home.week.timeSavedValue", { time: saved }),
    },
  ];

  return (
    <div className="week-wrap" data-menu-root="week">
      <button
        type="button"
        className="week"
        onClick={onToggle}
        onPointerEnter={() => setHovered(true)}
        onPointerLeave={() => setHovered(false)}
        onFocus={() => setFocused(true)}
        onBlur={() => setFocused(false)}
        aria-expanded={open}
        aria-haspopup="dialog"
        aria-label={t("home.week.aria", {
          words,
          count: week.words,
          time: f.minutes(talkMinutes),
        })}
      >
        <span className="week-days" aria-hidden="true">
          {week.days.map((d, k) => (
            <span
              key={d.date}
              className={`week-day${k === week.days.length - 1 ? " today" : ""}${d.words ? "" : " none"}${quiet ? " quiet" : ""}`}
            >
              <i style={{ height: barHeight(d.words, max) }} />
              <em>{f.letter(d.date)}</em>
            </span>
          ))}
        </span>
        <span className="week-facts" aria-hidden="true">
          {facts.map((fact, k) =>
            fact ? (
              <span
                key={k}
                className={`week-text${k === current ? " on" : k === previous ? " out" : ""}`}
              >
                <span className="week-fact-icon">
                  <ActionGlyph name={fact.icon} />
                </span>
                <span className="week-fact-copy">
                  <b>{fact.big}</b>
                  <span>{fact.small}</span>
                </span>
              </span>
            ) : null,
          )}
        </span>
      </button>
      {open && (
        <div
          className="pop week-pop"
          role="dialog"
          aria-label={t("home.week.title")}
        >
          <p className="week-pop-title">{t("home.week.title")}</p>
          {rows.map((r) => (
            <div key={r.icon} className="week-row">
              <ActionGlyph name={r.icon} />
              <span>{r.name}</span>
              <b>{r.value}</b>
            </div>
          ))}
        </div>
      )}
    </div>
  );
};
