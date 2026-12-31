import React, { useEffect, useMemo, useRef, useState } from "react";
import { Trans, useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { commands, events } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { getLanguage, languageName } from "@/lib/constants/languages";
import { keycapLabel, type OSType } from "@/lib/utils/keyboard";
import { cjkSubsetFont } from "@/lib/utils/cjkFont";
import { getLanguageDirection } from "@/lib/utils/rtl";
import { useReducedMotion } from "@/lib/utils/motion";
import type { CatalogModel } from "@/lib/models/catalog";
import i18n from "@/i18n";
import mailIcon from "../assets/mail.png";
import { TextLink } from "../../ui/TextLink";
import {
  BAR_DONE_MS,
  KalimaBar,
  type KalimaBarPhase,
} from "../../shared/KalimaBar";
import { G, Glyph } from "../icons";
import {
  OnboardingShell,
  PrimaryButton,
  ScreenHeader,
  ScreenMain,
} from "../OnboardingShell";
import { useDownloadWords } from "../DownloadStatus";
import { useOnboardingStore } from "../onboardingStore";
import { useTryEngine } from "../useTryEngine";
import { LinuxGuide } from "../LinuxGuide";
import { ScriptPeek } from "../ScriptPeek";
import { hasPracticeSample, practiceLine } from "../data/samples";
import type { useOnboardingModels } from "../useOnboardingModels";
import "./practice.css";

const HELP =
  "M14 8A6 6 0 1 1 2 8a6 6 0 0 1 12 0ZM6.4 6.4a1.65 1.65 0 0 1 3.28.24c0 1.1-1.65 1.4-1.65 2.5M8 11.1v.1";
const WROTE = "M4 2.5h6l2 2v9H4zM6 7h4M6 9.5h4";
const SAID = "M3 6v4m3-6v8m4-8v8m3-6v4";

const reveal = (el: HTMLElement | null) =>
  el?.scrollIntoView({ block: "nearest" });

const LATE_PASTE_MS = 450;
const SHORT_HOLD_MS = 250;
const OPEN_QUOTE = "“";
const CLOSE_QUOTE = "”";

const useMicLevel = (active: boolean) => {
  const level = useRef(0);
  useEffect(() => {
    if (!active) return;
    commands.watchMicLevels(true).catch(console.error);
    const off = listen<number[]>("mic-level", ({ payload }) => {
      const head = payload.slice(0, 8);
      const avg = head.reduce((a, b) => a + b, 0) / (head.length || 1);
      level.current = Math.min(1, Math.pow(avg, 0.7) * 1.6);
    });
    return () => {
      commands.watchMicLevels(false).catch(console.error);
      off.then((f) => f());
    };
  }, [active]);
  return level;
};

interface PracticeProps {
  progress: { index: number; count: number };
  os: OSType;
  models: ReturnType<typeof useOnboardingModels>;
  model: CatalogModel | undefined;
  ready: boolean;
  onChangeModel: () => void;
  onBack: () => void;
  onContinue: () => void;
}

/** Step 4: Try it — waiting card until the model is ready, then a real spoken take into Mail preview. */
export const Practice: React.FC<PracticeProps> = ({
  progress,
  os,
  models,
  model,
  ready,
  onChangeModel,
  onBack,
  onContinue,
}) => {
  const { t } = useTranslation();
  const reducedMotion = useReducedMotion();
  const words = useDownloadWords();
  const e = useTryEngine({ os, ready });
  const { languages, script, detection, preview } = useOnboardingStore();
  const settings = useSettings();
  const { getSetting, audioDevices, refreshAudioDevices } = settings;
  const level = useMicLevel(ready);

  const sampleLangs = useMemo(
    () => languages.filter(hasPracticeSample),
    [languages],
  );
  const [practiceLang, setPracticeLang] = useState<string | undefined>(
    () => sampleLangs[0],
  );
  const activeLang =
    practiceLang && sampleLangs.includes(practiceLang)
      ? practiceLang
      : sampleLangs[0];
  const line = practiceLine(languages, script, activeLang);
  const done = e.lessons.hold || e.lessons.tap;

  /* ---------- waiting state when model isn't on disk yet ---------- */
  const dlState = preview
    ? ({ state: "ready" } as const)
    : models.downloadState(model);

  /* ---------- microphone ---------- */
  useEffect(() => {
    refreshAudioDevices();
  }, [refreshAudioDevices]);
  const chosen = getSetting("selected_microphone");
  const usesDefault = !chosen || chosen.toLowerCase() === "default";
  // "Default" is an entry of its own; the device behind it is flagged too.
  const systemMic = t("kalimaSettings.mic.system");
  const micName = usesDefault
    ? (audioDevices.find((d) => d.is_default && d.index !== "default")?.name ??
      systemMic)
    : chosen;
  const isAirPods = /airpods/i.test(micName);
  const pickMic = (name: string) =>
    settings.updateSetting("selected_microphone", name);
  const [micsOpen, setMicsOpen] = useState(false);
  const [micHelp, setMicHelp] = useState(false);
  const silent = e.result.kind === "silent";
  useEffect(() => {
    if (!silent) return;
    setMicHelp(true);
    setMicsOpen(true);
  }, [silent]);

  /* ---------- what you said, what Kalima wrote ---------- */
  const [take, setTake] = useState<{
    said: string;
    wrote: string;
    language: string | null;
  } | null>(null);
  const [showSaid, setShowSaid] = useState(false);
  const [tooShort, setTooShort] = useState(false);
  const field = e.field;
  useEffect(() => {
    let late: ReturnType<typeof setTimeout> | undefined;
    const off = events.historyUpdatePayload.listen(({ payload }) => {
      if (payload.action !== "added") return;
      const said = payload.entry.transcription_text;
      const wrote = payload.entry.post_processed_text ?? said;
      setTake({ said, wrote, language: payload.entry.language ?? null });
      setShowSaid(false);
      setTooShort(false);
      clearTimeout(late);
      late = setTimeout(() => {
        const el = field.current;
        const text = wrote.trim();
        if (!el || !text || document.activeElement !== el) return;
        if (el.value.includes(text)) return;
        el.setRangeText(text, el.selectionStart, el.selectionEnd, "end");
        el.dispatchEvent(new Event("input", { bubbles: true }));
      }, LATE_PASTE_MS);
    });
    return () => {
      clearTimeout(late);
      off.then((f) => f());
    };
  }, [field]);

  // The bar draws its check as the words land, as it does everywhere else.
  const [landed, setLanded] = useState(false);
  useEffect(() => {
    if (!take) return;
    setLanded(true);
    const id = setTimeout(() => setLanded(false), BAR_DONE_MS);
    return () => clearTimeout(id);
  }, [take]);

  const differs = !!take && take.said.trim() !== take.wrote.trim();
  const showVersion = (said: boolean) => {
    setShowSaid(said);
    const el = e.field.current;
    if (el && take) el.value = said ? take.said : take.wrote;
  };

  // The next try starts clean, whether by the button or the keys.
  useEffect(() => {
    if (e.phase === "listening") setTooShort(false);
  }, [e.phase]);

  /* ---------- the hold button ---------- */
  const held = useRef(false);
  const heldAt = useRef(0);
  const press = (ev: React.PointerEvent<HTMLButtonElement>) => {
    if (!ev.isPrimary || ev.button !== 0 || !ready) return;
    ev.preventDefault();
    ev.currentTarget.setPointerCapture(ev.pointerId);
    e.field.current?.focus({ preventScroll: true });
    held.current = true;
    heldAt.current = performance.now();
    setTooShort(false);
    commands.practiceHold(true).catch(console.error);
  };
  const release = () => {
    if (!held.current) return;
    held.current = false;
    if (performance.now() - heldAt.current < SHORT_HOLD_MS) {
      setTooShort(true);
    }
    commands.practiceHold(false).catch(console.error);
  };

  if (!ready) {
    // Nothing to wait here for: the download goes on by itself.
    const coming =
      dlState.state === "downloading" || dlState.state === "checking";
    let title = t("onboarding.waiting.gettingReady");
    let detail = "";
    let pct = 0;
    let showTrack = false;
    let cardAction: React.ReactNode = null;

    if (!model || dlState.state === "none") {
      title = t("onboarding.waiting.gettingReady");
      cardAction = (
        <button type="button" className="btn primary" onClick={onChangeModel}>
          {t("onboarding.waiting.chooseModel")}
        </button>
      );
    } else if (dlState.state === "downloading") {
      pct = words.percent(dlState);
      const time = words.time(dlState.etaSeconds);
      detail = time
        ? t("onboarding.download.footerEta", {
            name: model.name,
            percent: pct,
            time,
          })
        : t("onboarding.download.footerPct", {
            name: model.name,
            percent: pct,
          });
      showTrack = true;
      cardAction = (
        <button
          type="button"
          className="text-action"
          onClick={() => models.pauseDownload(model)}
        >
          <Glyph d={G.pause} size={14} />
          {t("onboarding.download.pause")}
        </button>
      );
    } else if (dlState.state === "paused") {
      title = t("onboarding.waiting.paused");
      pct = Math.min(99, Math.round(dlState.progress * 100));
      detail = t("onboarding.download.pausedAt", {
        name: model.name,
        percent: pct,
      });
      showTrack = true;
      cardAction = (
        <button
          type="button"
          className="btn primary"
          onClick={() => models.startDownload(model)}
        >
          <Glyph d={G.resume} size={14} />
          {t("onboarding.download.resume")}
        </button>
      );
    } else if (dlState.state === "checking") {
      title = t("onboarding.waiting.installing");
      pct = 100;
      detail = t("onboarding.download.installing", { name: model.name });
      showTrack = true;
    } else if (dlState.state === "failed") {
      title = t("onboarding.waiting.interrupted");
      detail = t("onboarding.download.stopped", { name: model.name });
      cardAction = (
        <button
          type="button"
          className="btn primary"
          onClick={() => models.startDownload(model)}
        >
          <Glyph d={G.retry} size={14} />
          {t("onboarding.download.retry")}
        </button>
      );
    }

    return (
      <OnboardingShell
        progress={progress}
        onBack={onBack}
        pill={
          coming ? undefined : (
            <button type="button" className="text-action" onClick={onContinue}>
              {t("onboarding.try.skip")}
            </button>
          )
        }
        primary={
          <PrimaryButton disabled={!coming} onClick={onContinue}>
            {t("onboarding.shell.continue")}
          </PrimaryButton>
        }
      >
        <div className="flow-step waiting-step">
          <div className="flow-heading">
            <h1 className="title">{title}</h1>
          </div>
          <div className="card download-card">
            <div className="download-card-top">
              <span className="sum-ic" aria-hidden="true">
                <Glyph d={G.wave} size={15} />
              </span>
              <div>
                {/* The line says the model's name itself. */}
                <strong>
                  {detail ||
                    (model?.name ?? t("onboarding.sheets.model.title"))}
                </strong>
              </div>
              {cardAction}
            </div>
            {showTrack && (
              <span className="track" aria-hidden="true">
                <span style={{ "--p": pct / 100 } as React.CSSProperties} />
              </span>
            )}
          </div>
          {coming && <ScriptPeek />}
        </div>
      </OnboardingShell>
    );
  }

  const phase: KalimaBarPhase =
    e.phase === "listening"
      ? "talk"
      : landed
        ? "done"
        : e.phase === "typing"
          ? "work"
          : "hidden";
  const label =
    e.phase === "listening"
      ? t("onboarding.practice.release")
      : done
        ? t("onboarding.practice.holdAgain")
        : t("onboarding.practice.holdToTalk");

  const seconds = (s: number) =>
    t("onboarding.try.seconds", {
      value: new Intl.NumberFormat(i18n.language, {
        minimumFractionDigits: s < 10 ? 1 : 0,
        maximumFractionDigits: s < 10 ? 1 : 0,
      }).format(s),
    });
  const r = e.result.kind;
  let feedback: React.ReactNode = null;
  let feedbackSub: React.ReactNode = null;
  if (e.phase === "listening") {
    feedback = t("onboarding.practice.listening");
  } else if (e.waiting) {
    feedback = t("onboarding.practice.writing");
  } else if (tooShort) {
    feedback = t("onboarding.practice.tooShort");
  } else if (r === "silent") {
    feedback = t("onboarding.try.silent");
  } else if (r === "noWords") {
    feedback = t("onboarding.try.noWords");
    feedbackSub = t("onboarding.try.noWordsSub");
  } else if (r === "nothingTyped") {
    feedback = t("onboarding.try.nothingTyped");
    feedbackSub = t("onboarding.try.nothingTypedSub");
  } else if (take && done && e.phase === "idle") {
    feedback = t("onboarding.practice.inserted");
    const langDisplay = take.language
      ? languageName(take.language, i18n.language)
      : languageName(line.language, i18n.language);
    if (e.slowWait != null) {
      feedbackSub = (
        <Trans
          i18nKey="onboarding.try.slowLine"
          values={{ name: model?.name ?? "", wait: seconds(e.slowWait) }}
          components={{ faster: <TextLink onClick={onChangeModel} /> }}
        />
      );
    } else if (model) {
      feedbackSub = `${langDisplay} · ${model.name}`;
    }
  }

  const messageClass = ["practice-message", cjkSubsetFont(line.text) ?? ""]
    .join(" ")
    .trim();

  return (
    <OnboardingShell
      progress={progress}
      onBack={onBack}
      pill={
        !done ? (
          <button type="button" className="text-action" onClick={onContinue}>
            {t("onboarding.try.skip")}
          </button>
        ) : undefined
      }
      hint={
        os === "linux" && !done ? (
          <LinuxGuide i18nKey="onboarding.linux.tryIt" />
        ) : null
      }
      primary={
        <PrimaryButton disabled={!done} onClick={onContinue}>
          {t("onboarding.shell.continue")}
        </PrimaryButton>
      }
    >
      <ScreenMain
        layout="top"
        header={
          <ScreenHeader
            title={t("onboarding.practice.title")}
            sub={
              <span
                className="practice-how"
                data-capturing-shortcut={e.capture.capturing || undefined}
              >
                {e.capture.capturing ? (
                  <>
                    {e.capture.partial ? (
                      <kbd className="sum-key" dir="ltr">
                        {keycapLabel(e.capture.partial, os)}
                      </kbd>
                    ) : (
                      <span role="status">
                        {t("onboarding.shortcut.captureHint")}
                      </span>
                    )}
                    <button
                      type="button"
                      className="text-action"
                      onClick={e.capture.cancel}
                    >
                      {t("onboarding.shortcut.cancel")}
                    </button>
                  </>
                ) : (
                  <>
                    <span>
                      <Trans
                        i18nKey="onboarding.try.hold"
                        components={{
                          keys: (
                            <kbd
                              className="sum-key"
                              dir="ltr"
                              data-down={
                                e.phase === "listening" ||
                                e.keysDown ||
                                undefined
                              }
                            >
                              {keycapLabel(e.shortcut, os)}
                            </kbd>
                          ),
                        }}
                      />
                    </span>
                    <button
                      type="button"
                      className="text-action"
                      disabled={e.phase !== "idle"}
                      onClick={() => void e.capture.start()}
                    >
                      {t("onboarding.shortcut.change")}
                    </button>
                  </>
                )}
              </span>
            }
          />
        }
      >
        <div className="practice-step">
          <div className="practice-scene">
            <div className="practice-input">
              <span className="row-icon">
                <Glyph d={G.mic} size={15} />
              </span>
              <div>
                <span className="practice-sub">
                  {t("settings.sound.microphone.title")}
                </span>
                <strong>{micName}</strong>
              </div>
              <button
                type="button"
                className="text-action"
                aria-expanded={micsOpen}
                onMouseDown={(ev) => ev.preventDefault()}
                onClick={() => {
                  // One plugged in since shows up, as it does in Settings.
                  if (!micsOpen) refreshAudioDevices();
                  setMicsOpen((o) => !o);
                }}
              >
                <Glyph d={G.sliders} size={15} />
                {micsOpen
                  ? t("onboarding.practice.micDone")
                  : t("onboarding.practice.changeMic")}
              </button>
            </div>
            {micsOpen && (
              <div
                ref={reveal}
                className="mic-choices disclosure"
                role="radiogroup"
                aria-label={t("settings.sound.microphone.title")}
              >
                {audioDevices.map((d) => (
                  <button
                    key={d.index}
                    type="button"
                    role="radio"
                    aria-checked={
                      d.index === "default"
                        ? usesDefault
                        : !usesDefault && d.name === chosen
                    }
                    className="list-choice"
                    onMouseDown={(ev) => ev.preventDefault()}
                    onClick={() =>
                      pickMic(d.index === "default" ? "default" : d.name)
                    }
                  >
                    <span>{d.index === "default" ? systemMic : d.name}</span>
                    <span className="practice-check">
                      <Glyph d={G.check} size={15} />
                    </span>
                  </button>
                ))}
              </div>
            )}

            {detection === "manual" && sampleLangs.length > 1 && (
              <div
                className="sheet-seg"
                role="group"
                aria-label={t("onboarding.practice.practiceLanguage")}
                style={{ alignSelf: "center" }}
              >
                {sampleLangs.map((code) => (
                  <button
                    key={code}
                    type="button"
                    aria-pressed={activeLang === code}
                    onClick={() => setPracticeLang(code)}
                  >
                    <bdi lang={code}>{getLanguage(code).native}</bdi>
                  </button>
                ))}
              </div>
            )}

            <label className="practice-letter">
              <span className="practice-app">
                <img
                  src={mailIcon}
                  alt=""
                  aria-hidden="true"
                  width={18}
                  height={18}
                />
                {t("onboarding.practice.mailPreview")}
              </span>
              <textarea
                ref={e.field}
                rows={3}
                dir={getLanguageDirection(line.language)}
                lang={line.language}
                spellCheck={false}
                placeholder={OPEN_QUOTE + line.text + CLOSE_QUOTE}
                className={messageClass}
              />
            </label>
            <div className="practice-dock" aria-hidden="true">
              <KalimaBar
                phase={phase}
                level={() => level.current}
                reduced={reducedMotion}
              />
            </div>
            <div className="practice-feedback" role="status">
              {feedback}
              {feedbackSub && <span>{feedbackSub}</span>}
            </div>
          </div>
          <div className="practice-actions">
            <button
              type="button"
              className="practice-hold"
              data-done={done || undefined}
              disabled={e.capture.capturing}
              data-held={e.phase === "listening" || e.keysDown || undefined}
              onPointerDown={press}
              onPointerUp={release}
              onPointerCancel={release}
              onLostPointerCapture={release}
            >
              <Glyph d={G.mic} size={15} />
              {label}
              <kbd className="hold-key" dir="ltr" aria-hidden="true">
                {keycapLabel(e.shortcut, os)}
              </kbd>
            </button>
            <button
              type="button"
              className="text-action"
              aria-expanded={micHelp}
              onMouseDown={(ev) => ev.preventDefault()}
              onClick={() => setMicHelp((o) => !o)}
            >
              <Glyph d={HELP} size={15} />
              {t("onboarding.practice.micHelp")}
            </button>
            {micHelp && (
              <p ref={reveal} className="practice-help disclosure">
                {isAirPods
                  ? t("onboarding.practice.micHintAirPods")
                  : os === "macos"
                    ? t("onboarding.practice.micHintMac")
                    : t("onboarding.practice.micHintOther")}
                {os === "macos" && e.shortcut === "fn" && (
                  <span>{t("onboarding.shortcut.fnNote")}</span>
                )}
              </p>
            )}
          </div>
          {differs && (
            <div
              ref={reveal}
              className="practice-compare disclosure"
              role="group"
              aria-label={t("onboarding.practice.compare")}
            >
              <button
                type="button"
                className="text-action"
                aria-pressed={!showSaid}
                onMouseDown={(ev) => ev.preventDefault()}
                onClick={() => showVersion(false)}
              >
                <Glyph d={WROTE} size={15} />
                {t("onboarding.practice.wrote")}
              </button>
              <button
                type="button"
                className="text-action"
                aria-pressed={showSaid}
                onMouseDown={(ev) => ev.preventDefault()}
                onClick={() => showVersion(true)}
              >
                <Glyph d={SAID} size={15} />
                {t("onboarding.practice.said")}
              </button>
            </div>
          )}
        </div>
      </ScreenMain>
    </OnboardingShell>
  );
};
