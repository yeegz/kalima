import React, { useEffect, useRef, useState } from "react";
import { Trans, useTranslation } from "react-i18next";
import type { OSType } from "@/lib/utils/keyboard";
import mailIcon from "../assets/mail.png";
import messagesIcon from "../assets/messages.png";
import notionIcon from "../assets/notion.png";
import terminalIcon from "../assets/terminal.png";
import { G, Glyph } from "../icons";
import { OnboardingShell, PrimaryButton } from "../OnboardingShell";
import { PillChips, usePrefersReducedMotion } from "./guideParts";
import "./guide.css";

interface GuideProps {
  progress: { index: number; count: number };
  os: OSType;
  onBack: () => void;
  onContinue: () => void;
}

const SCENES = ["where", "switch", "keep"] as const;
type Scene = (typeof SCENES)[number];

/** The pill's rows, in key order (⌘0–⌘4). */
const ROWS = ["justMyWords", "email", "message", "notes", "prompt"] as const;

/** Places a take can land, each with the style Kalima writes there. */
const PLACES = [
  {
    id: "messages",
    app: "Messages",
    icon: messagesIcon,
    row: "message",
    sample: "personal_casual",
  },
  {
    id: "gmail",
    app: "Gmail",
    site: "mail.google.com",
    row: "email",
    sample: "email_formal",
  },
  {
    id: "terminal",
    app: "Terminal",
    icon: terminalIcon,
    row: "prompt",
    sample: "ai_prompt",
  },
] as const;

const PLACE_MS = 2000;

/**
 * Styles, in three short scenes: Kalima writes for the app or website you're
 * in; you switch the style with keys while you talk (tried for real here);
 * and a pick sticks to that app. Each scene plays once and then holds still;
 * Skip leaves at any point.
 */
export const Guide: React.FC<GuideProps> = ({
  progress,
  os,
  onBack,
  onContinue,
}) => {
  const { t } = useTranslation();
  const [scene, setScene] = useState(0);
  const still = usePrefersReducedMotion();
  const at: Scene = SCENES[scene];
  const last = scene === SCENES.length - 1;

  const back = () => (scene > 0 ? setScene(scene - 1) : onBack());
  const next = () => (last ? onContinue() : setScene(scene + 1));

  return (
    <OnboardingShell
      progress={progress}
      onBack={back}
      pill={
        <button type="button" className="text-action" onClick={onContinue}>
          {t("onboarding.try.skip")}
        </button>
      }
      hint={t("onboarding.guide.counter", {
        step: scene + 1,
        count: SCENES.length,
      })}
      primary={
        <PrimaryButton onClick={next}>
          {last ? t("onboarding.shell.continue") : t("onboarding.guide.next")}
        </PrimaryButton>
      }
    >
      <div className="flow-step guide-step">
        <div className="flow-heading">
          <h1 key={at} className="title gd-title">
            {t(`onboarding.guide.${at}Title`)}
          </h1>
        </div>
        <div key={at} className="gd-scene">
          {at === "where" && <WhereScene still={still} />}
          {at === "switch" && <SwitchScene os={os} />}
          {at === "keep" && <KeepScene still={still} />}
        </div>
      </div>
    </OnboardingShell>
  );
};

/* ---------- 1. Kalima writes for where you are ---------- */

const WhereScene: React.FC<{ still: boolean }> = ({ still }) => {
  const { t } = useTranslation();
  const [index, setIndex] = useState(still ? PLACES.length - 1 : 0);
  const [auto, setAuto] = useState(!still);

  // Once through the places, then it stays.
  useEffect(() => {
    if (!auto || index >= PLACES.length - 1) return;
    const id = setTimeout(() => setIndex((i) => i + 1), PLACE_MS);
    return () => clearTimeout(id);
  }, [auto, index]);

  const place = PLACES[index];
  return (
    <>
      <div
        className="sheet-seg gd-places"
        role="tablist"
        aria-label={t("onboarding.guide.whereTitle")}
      >
        {PLACES.map((p, i) => (
          <button
            key={p.id}
            type="button"
            role="tab"
            aria-selected={i === index}
            aria-pressed={i === index}
            onClick={() => {
              setAuto(false);
              setIndex(i);
            }}
          >
            {"icon" in p ? (
              <img src={p.icon} alt="" width={16} height={16} />
            ) : (
              <Glyph d={G.globe} size={14} />
            )}
            {p.app}
          </button>
        ))}
      </div>
      <div className="card gd-window" role="tabpanel">
        <div className="gd-window-bar">
          {"site" in place ? (
            <span className="gd-address">
              <Glyph d={G.lock} size={11} />
              {place.site}
            </span>
          ) : (
            <>
              <img src={place.icon} alt="" width={16} height={16} />
              <span>{place.app}</span>
            </>
          )}
        </div>
        <p key={place.id} className="gd-text gd-appear" dir="auto">
          {t(`styles.samples.${place.sample}`)}
        </p>
        <PillChips
          app={place.app}
          icon={"icon" in place ? place.icon : undefined}
          plate={<Glyph d={G.globe} size={11} />}
          style={t(`overlay.style.${place.row}`)}
        />
      </div>
    </>
  );
};

/* ---------- 2. Switch styles while you talk (hands-on) ---------- */

type Goal = "next" | "menu" | "pick";

const SwitchScene: React.FC<{ os: OSType }> = ({ os }) => {
  const { t } = useTranslation();
  const mac = os === "macos";
  const mod = mac ? "⌘" : "Alt";
  const [row, setRow] = useState(1);
  const [menu, setMenu] = useState(false);
  const [done, setDone] = useState<Goal[]>([]);
  const [flash, setFlash] = useState(0);
  const goal: Goal | null =
    (["next", "menu", "pick"] as Goal[]).find((g) => !done.includes(g)) ?? null;

  const finish = (g: Goal) => setDone((d) => (d.includes(g) ? d : [...d, g]));
  const step = (by: number) => {
    setRow((r) => (r + by + ROWS.length) % ROWS.length);
    setFlash((f) => f + 1);
    finish(by > 0 ? "next" : "pick");
  };
  const pickRow = (r: number) => {
    setRow(r);
    setMenu(false);
    setFlash((f) => f + 1);
    finish("pick");
  };
  const toggleMenu = () => {
    setMenu((m) => !m);
    finish("menu");
  };

  // The real keys work here, as they do in a take.
  const handlers = useRef({ step, pickRow, toggleMenu });
  handlers.current = { step, pickRow, toggleMenu };
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const held = mac ? e.metaKey : e.altKey;
      if (!held || e.repeat) return;
      const h = handlers.current;
      if (e.key === "ArrowRight") h.step(1);
      else if (e.key === "ArrowLeft") h.step(-1);
      else if (e.code === "Slash") h.toggleMenu();
      else if (mac && /^Digit[0-4]$/.test(e.code))
        h.pickRow(Number(e.code.slice(5)));
      else return;
      e.preventDefault();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [mac]);

  const caps = (keys: string[]) => (
    <span className="gd-caps">
      {keys.map((k) => (
        <kbd key={k} className="gd-cap">
          {k}
        </kbd>
      ))}
    </span>
  );
  const goalLine: Record<
    Goal,
    { key: string; keys: string[]; act: () => void }
  > = {
    next: { key: "pressNext", keys: [mod, "→"], act: () => step(1) },
    menu: { key: "pressMenu", keys: [mod, "/"], act: toggleMenu },
    pick: mac
      ? { key: "pressPick", keys: [mod, "4"], act: () => pickRow(4) }
      : { key: "pressBack", keys: [mod, "←"], act: () => step(-1) },
  };

  return (
    <div className="gd-switch">
      <div className="gd-stage">
        {menu && (
          <div
            className="gd-menu"
            role="menu"
            aria-label={t("overlay.style.label")}
          >
            {ROWS.map((r, i) => (
              <button
                key={r}
                type="button"
                role="menuitemradio"
                aria-checked={i === row}
                className="gd-menu-item"
                onClick={() => pickRow(i)}
              >
                <span className="gd-key">{mac ? `⌘${i}` : ""}</span>
                <span>{t(`overlay.style.${r}`)}</span>
                <span className="gd-menu-check" aria-hidden="true">
                  <Glyph d={G.check} size={13} />
                </span>
              </button>
            ))}
          </div>
        )}
        <PillChips
          key={flash}
          className={flash ? "gd-popped" : ""}
          app="Mail"
          icon={mailIcon}
          style={t(`overlay.style.${ROWS[row]}`)}
          keyHint={mac ? `⌘${row}` : undefined}
        />
      </div>
      <div className="gd-task" aria-live="polite">
        {goal ? (
          <button
            type="button"
            className="gd-task-line"
            onClick={goalLine[goal].act}
          >
            <Trans
              i18nKey={`onboarding.guide.${goalLine[goal].key}`}
              components={{ keys: caps(goalLine[goal].keys) }}
            />
          </button>
        ) : (
          <p className="gd-task-done">
            <Glyph d={G.check} size={15} />
            {t("onboarding.guide.gotIt")}
          </p>
        )}
        <div className="gd-legend" aria-hidden="true">
          <span>
            {caps([mod, "←"])}
            {caps([mod, "→"])}
          </span>
          {mac && <span>{caps(["⌘", "0–4"])}</span>}
          <span>{caps([mod, "/"])}</span>
        </div>
      </div>
    </div>
  );
};

/* ---------- 3. Kalima remembers your pick ---------- */

const KEEP_STEPS_MS = [900, 1700, 2900];

const KeepScene: React.FC<{ still: boolean }> = ({ still }) => {
  const { t } = useTranslation();
  const [stage, setStage] = useState(still ? 3 : 0);
  const [run, setRun] = useState(0);

  useEffect(() => {
    if (still) return;
    setStage(0);
    const ids = KEEP_STEPS_MS.map((ms, i) =>
      setTimeout(() => setStage(i + 1), ms),
    );
    return () => ids.forEach(clearTimeout);
  }, [still, run]);

  const notes = t("overlay.style.notes");
  return (
    <div className="gd-keep">
      <div className="card gd-window gd-keep-take">
        <div className="gd-window-bar">
          <img src={notionIcon} alt="" width={16} height={16} />
          {/* eslint-disable-next-line i18next/no-literal-string -- app name */}
          <span>Notion</span>
        </div>
        <PillChips
          key={stage >= 1 ? "picked" : "first"}
          className={stage >= 1 && !still ? "gd-popped" : ""}
          app="Notion"
          icon={notionIcon}
          style={stage >= 1 ? notes : t("overlay.style.justMyWords")}
          keyHint={stage >= 1 ? "⌘3" : undefined}
        />
        <p className="gd-kept" data-on={stage >= 2 || undefined}>
          <Glyph d={G.check} size={14} />
          {t("onboarding.guide.kept", { app: "Notion", style: notes })}
        </p>
      </div>
      <div
        className="card gd-window gd-keep-next"
        data-on={stage >= 3 || undefined}
        aria-hidden={stage < 3}
      >
        <div className="gd-window-bar">
          <img src={notionIcon} alt="" width={16} height={16} />
          <span>{t("onboarding.guide.nextTime", { app: "Notion" })}</span>
        </div>
        <PillChips app="Notion" icon={notionIcon} style={notes} keyHint="⌘3" />
      </div>
      {!still && (
        <button
          type="button"
          className="text-action gd-replay"
          disabled={stage < 3}
          onClick={() => setRun((r) => r + 1)}
        >
          <Glyph d={G.retry} size={14} />
          {t("onboarding.guide.replay")}
        </button>
      )}
    </div>
  );
};
