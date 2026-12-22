import { Check } from "lucide-react";
import { listen } from "@tauri-apps/api/event";
import React, {
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import "./RecordingOverlay.css";
import { formatKeyCombination } from "@/lib/utils/keyboard";
import { useOsType } from "@/hooks/useOsType";
import { commands, events } from "@/bindings";
import type {
  EnhancementStage,
  EnhancementStateEvent,
  LLMPrompt,
  Notice,
  StreamPhase,
  StreamPhaseEvent,
  StreamTextEvent,
  StreamWorkKind,
} from "@/bindings";
import { NoticeBadgeIcon } from "@/components/icons/NoticeBadgeIcon";
import {
  KalimaBar,
  type KalimaBarPhase,
  type KalimaBarTone,
} from "@/components/shared/KalimaBar";
import i18n, { syncLanguageFromSettings } from "@/i18n";
import { languageName } from "@/lib/constants/languages";
import { noticeDisplay } from "@/lib/notices";
import type { ModelStateEvent } from "@/lib/types/events";
import { getLanguageDirection } from "@/lib/utils/rtl";
import { useReducedMotion } from "@/lib/utils/motion";

/**
 * Kalima's pill, the board's direction D (Pill.dc.html): the bar from
 * KalimaBar, the app the words go to and the writing style above it, and the
 * words as you say them in a card when Live is on.
 */

type OverlayState =
  | "recording"
  | "streaming"
  | "transcribing"
  | "processing"
  | "notice"
  | "live_notice";

const isNoticeState = (state: OverlayState) =>
  state === "notice" || state === "live_notice";

// Only call out a model load once it has run this long. Warm loads finish in
// well under this, so the common case never flashes a loading line mid-speech;
// cold loads can take 40s+.
const SLOW_MODEL_LOAD_MS = 2000;

// Matches the delay in `hide_recording_overlay`, so the pill can fade out.
const OVERLAY_FADE_MS = 300;

// The window sizes `overlay.rs` gives each form; the style menu adds to them.
const COMPACT = { w: 360, h: 104 };
const LIVE = { w: 400, h: 196 };
const MENU_ROW = 30;
// The menu's padding, its gap to the chips, and the switch-keys line.
const MENU_CHROME = 10 + 8 + 27;

/** The pill's built-in styles, named in the app's language. */
/** The app the words go to: `frontmost::Destination` in Rust (an event payload). */
type Destination = { name: string; icon_png: number[] | null };
/** What the rewrite reads on screen: `screen_context::ContextChip` in Rust. */
type ContextChip = {
  title: string | null;
  draft: boolean;
  field?: "body" | "subject" | "recipients" | "search";
};

/** A rewrite that lands holds its check this long before the bar folds. */
const DONE_MS = 520;
/** "Kept for Slack" stays this long after the paste (`OVERLAY_KEPT_MS`). */
const KEPT_MS = 2400;
/** "Taking a little longer" after this much work on one take. */
const SLOW_MS = 6000;
/** "Can't hear you" after this long of silence in a take. */
const QUIET_MS = 3000;
/** A mic level above this counts as sound (the smoothed 0–1 level). */
const QUIET_LEVEL = 0.06;

/** Notices whose text was left on the clipboard: they show the paste keys. */
const COPIED_NOTICES = new Set<string>(["PasteFailed", "PasteBlockedElevated"]);

/** The take's kind of app, from a built-in style's id. */
const kindOf = (id: string | null) =>
  id?.match(/^kalima_(email|personal|work|ai|other)_/)?.[1] ?? null;

type Style = { id: string | null; name: string };

/** A microphone with a line through it: nothing is coming in. */
const QuietGlyph: React.FC = () => (
  <svg
    className="kp-quiet-glyph"
    width="12"
    height="12"
    viewBox="0 0 12 12"
    aria-hidden="true"
  >
    <path
      d="M6 1.4a1.7 1.7 0 0 1 1.7 1.7v2.6a1.7 1.7 0 0 1-3.4 0V3.1A1.7 1.7 0 0 1 6 1.4Z M2.9 5.6a3.1 3.1 0 0 0 6.2 0 M6 8.7v1.9 M1.6 1.6l8.8 8.8"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.2"
      strokeLinecap="round"
    />
  </svg>
);

type Status = {
  /** What it says; a change of words slides over in the same label. */
  key: string;
  label: string;
  tone: "ink" | "muted";
  icon?: "check" | "quiet";
};

/**
 * What the pill is doing, in words. One label for the whole take: it changes
 * width to fit its words, and the old ones leave as the new ones come, so
 * nothing above the pill ever blinks or doubles.
 */
const StatusLabel: React.FC<{ status: Status }> = ({ status }) => {
  const inner = useRef<HTMLSpanElement>(null);
  const [width, setWidth] = useState<number | null>(null);
  const last = useRef(status);
  const [leaving, setLeaving] = useState<Status | null>(null);
  useLayoutEffect(() => {
    if (last.current.key !== status.key) setLeaving(last.current);
    last.current = status;
    if (inner.current) setWidth(Math.ceil(inner.current.offsetWidth));
  }, [status]);
  const words = (s: Status) => (
    <>
      {s.icon === "check" && (
        <Check size={12} strokeWidth={2.6} aria-hidden="true" />
      )}
      {s.icon === "quiet" && <QuietGlyph />}
      {s.label}
    </>
  );
  return (
    <div
      className="kp-chip kp-status"
      role="status"
      style={width ? { width } : undefined}
    >
      {leaving && (
        <span
          key={`out-${leaving.key}`}
          className="kp-status-words kp-status-out"
          data-tone={leaving.tone}
          aria-hidden="true"
          onAnimationEnd={() => setLeaving(null)}
        >
          {words(leaving)}
        </span>
      )}
      <span
        key={status.key}
        ref={inner}
        className="kp-status-words"
        data-tone={status.tone}
        data-in={leaving ? true : undefined}
      >
        {words(status)}
      </span>
    </div>
  );
};

const isTerminalEnhancement = (stage: EnhancementStage) =>
  stage === "enhanced" ||
  stage === "unchanged" ||
  stage === "skipped_fast_path" ||
  stage === "unavailable" ||
  stage === "timed_out" ||
  stage === "rejected" ||
  stage === "failed";

const isActiveEnhancement = (stage: EnhancementStage) =>
  stage === "transcribing" ||
  stage === "refining_prompt" ||
  stage === "polishing" ||
  stage === "editing";

const RecordingOverlay: React.FC = () => {
  const os = useOsType();
  const { t } = useTranslation();
  // Read live: toggling Reduce motion while Kalima runs applies at once.
  const reduceMotion = useReducedMotion();
  const [isVisible, setIsVisible] = useState(false);
  const [state, setState] = useState<OverlayState>("recording");
  // Stay arming until the backend has the first microphone samples.
  const [captureReady, setCaptureReady] = useState(false);
  const [modelLoading, setModelLoading] = useState(false);
  const [modelLoadSlow, setModelLoadSlow] = useState(false);
  const modelLoadTimerRef = useRef<ReturnType<typeof setTimeout>>();
  const [streamText, setStreamText] = useState<StreamTextEvent>({
    committed: "",
    tentative: "",
  });
  const [phase, setPhase] = useState<StreamPhase>("listening");
  const [workKind, setWorkKind] = useState<StreamWorkKind>("transcribing");
  const [position, setPosition] = useState<"top" | "bottom">("bottom");
  const [notice, setNotice] = useState<Notice | null>(null);
  const fadeTimerRef = useRef<ReturnType<typeof setTimeout>>();
  /** Bumped by every show, rest and hide: a show still reading settings
   * when a hide arrives (a quick tap) must not bring the pill back. */
  const visibilitySeqRef = useRef(0);
  // The take landed: the bar folds into its handle, rests and fades.
  const [exiting, setExiting] = useState(false);
  const [pasted, setPasted] = useState(false);
  const [destination, setDestination] = useState<{
    name: string;
    icon: string | null;
  } | null>(null);
  const iconUrlRef = useRef<string | null>(null);
  const [context, setContext] = useState<ContextChip | null>(null);
  const [prompts, setPrompts] = useState<LLMPrompt[]>([]);
  const [styleId, setStyleId] = useState<string | null>(null);
  /** The styles this take offers, in order (`pill_styles` in Rust). */
  const [offered, setOffered] = useState<string[]>([]);
  const [menuOpen, setMenuOpen] = useState(false);
  // The style list and pick, for the ⌘→ / ⌘← keys (listeners outlive renders).
  const styleIdsRef = useRef<(string | null)[]>([]);
  const styleIdRef = useRef<string | null>(null);
  // "Keep the bar on screen": the handle stays docked between takes, and
  // grows on hover; a click starts a hands-free take.
  const [resting, setResting] = useState(false);
  const [keepOnScreen, setKeepOnScreen] = useState(false);
  const [showChips, setShowChips] = useState(true);
  const [peek, setPeek] = useState(false);
  // The take runs on its own (no key held), so a click on the bar ends it.
  const [canStop, setCanStop] = useState(false);
  const [holdKeys, setHoldKeys] = useState("");
  // Backend-driven AI enhancement state (guarded by monotonic session id).
  const [enhancement, setEnhancement] = useState<EnhancementStateEvent | null>(
    null,
  );
  const enhancementSessionRef = useRef<number>(0);
  const enhancementTimerRef = useRef<ReturnType<typeof setTimeout>>();
  const transcribingChipTimerRef = useRef<ReturnType<typeof setTimeout>>();
  // A rewrite just landed: the bar fills and draws its check.
  const [doneFlash, setDoneFlash] = useState(false);
  const doneTimerRef = useRef<ReturnType<typeof setTimeout>>();
  // Nothing has come through the microphone for a while.
  const [quiet, setQuiet] = useState(false);
  const lastSoundRef = useRef(0);
  // Brief pill badge when the user switches dictation language (⌃⌥L / Ctrl+Alt+L).
  const [switchedLang, setSwitchedLang] = useState<string | null>(null);
  // "Kept for Slack": a style picked there again is now that app's style.
  const [keptFor, setKeptFor] = useState<string | null>(null);
  const keptTimerRef = useRef<ReturnType<typeof setTimeout> | undefined>(
    undefined,
  );
  const langToastTimerRef = useRef<ReturnType<typeof setTimeout>>();
  // Hold the last status chip while the status layer fades out so clearing a
  // badge never swaps back to the app/style chips mid-fade.
  const lastStatusRef = useRef<Status | null>(null);
  // The words are taking a while: say so once the pill's motion rests.
  const [slow, setSlow] = useState(false);

  // Mic level, smoothed, for the bar.
  const levelRef = useRef(0);
  const lastLevelAt = useRef(0);
  const level = useCallback(() => {
    // Let the bars settle if a device stops delivering callbacks.
    const stale = Math.max(0, performance.now() - lastLevelAt.current - 120);
    return levelRef.current * Math.exp(-stale / 100);
  }, []);

  const capRef = useRef<HTMLDivElement>(null);
  const pinnedRef = useRef(true);
  const direction = getLanguageDirection(i18n.language);

  useEffect(() => {
    let disposed = false;
    const offs: (() => void)[] = [];
    const add = (off: () => void) => (disposed ? off() : offs.push(off));

    (async () => {
      add(
        await listen<Notice>("overlay-notice", (event) => {
          setExiting(false);
          clearTimeout(fadeTimerRef.current);
          setNotice(event.payload);
        }),
      );

      add(
        await events.enhancementStateEvent.listen((event) => {
          const payload = event.payload;
          // Drop stale events from earlier recordings so rapid consecutive takes
          // never flash an outdated status badge.
          if (payload.session < enhancementSessionRef.current) return;
          enhancementSessionRef.current = payload.session;
          clearTimeout(enhancementTimerRef.current);
          clearTimeout(transcribingChipTimerRef.current);

          if (
            payload.stage === "idle" ||
            payload.stage === "disabled" ||
            payload.stage === "cancelled"
          ) {
            setEnhancement(null);
            return;
          }

          // Delay the "Transcribing" badge so quick local takes never flash a
          // status chip in place of the app/style chips while the bar already
          // animates its working crest.
          if (payload.stage === "transcribing") {
            transcribingChipTimerRef.current = setTimeout(() => {
              if (enhancementSessionRef.current === payload.session) {
                setEnhancement(payload);
              }
            }, 450);
            return;
          }

          setEnhancement(payload);
          if (payload.stage === "enhanced") {
            clearTimeout(doneTimerRef.current);
            setDoneFlash(true);
            doneTimerRef.current = setTimeout(
              () => setDoneFlash(false),
              DONE_MS,
            );
          }
          if (isTerminalEnhancement(payload.stage)) {
            const holdMs =
              payload.stage === "enhanced"
                ? DONE_MS + 140
                : payload.stage === "unchanged" ||
                    payload.stage === "skipped_fast_path"
                  ? 650
                  : 1100;
            enhancementTimerRef.current = setTimeout(() => {
              setEnhancement((curr) =>
                curr && curr.session === payload.session ? null : curr,
              );
            }, holdMs);
          }
        }),
      );

      add(
        await listen<Destination | null>("overlay-destination", (event) => {
          const d = event.payload;
          if (iconUrlRef.current) URL.revokeObjectURL(iconUrlRef.current);
          iconUrlRef.current = d?.icon_png
            ? URL.createObjectURL(
                new Blob([Uint8Array.from(d.icon_png)], { type: "image/png" }),
              )
            : null;
          setDestination(d ? { name: d.name, icon: iconUrlRef.current } : null);
        }),
      );

      // The window and draft the rewrite reads (on-device tidy-up only).
      add(
        await listen<ContextChip | null>("overlay-context", (event) =>
          setContext(event.payload ?? null),
        ),
      );

      add(
        await listen<string[]>("overlay-styles", (event) =>
          setOffered(event.payload ?? []),
        ),
      );

      // The initial style for the destination app, and any in-take shortcut pick.
      add(
        await listen<string | null>("overlay-style", (event) => {
          setStyleId(event.payload ?? null);
          setMenuOpen(false);
        }),
      );

      // The field the cursor is in, read a moment after the take began,
      // changed the style (an email's Subject, a search box). The menu, if
      // open, stays open.
      add(
        await listen<string | null>("overlay-style-refit", (event) => {
          setStyleId(event.payload ?? null);
        }),
      );

      add(
        await listen<string>("overlay-kept", (event) => {
          if (!event.payload) return;
          // Read after the paste, however long the tidy-up takes.
          clearTimeout(keptTimerRef.current);
          setKeptFor(event.payload);
        }),
      );

      // Brief feedback chip when cycling dictation language via ⌃⌥L / Ctrl+Alt+L.
      add(
        await listen<string>("overlay-language", (event) => {
          const code = event.payload;
          if (!code) return;
          setExiting(false);
          clearTimeout(langToastTimerRef.current);
          setSwitchedLang(code);
          langToastTimerRef.current = setTimeout(() => {
            setSwitchedLang(null);
          }, 1600);
        }),
      );

      // ⌘→ / ⌘←: the next or previous style; the menu stays as it is, so
      // its check can be watched moving.
      add(
        await listen<number>("overlay-style-step", (event) => {
          const ids = styleIdsRef.current;
          if (!ids.length) return;
          const at = Math.max(0, ids.indexOf(styleIdRef.current));
          const next = ids[(at + event.payload + ids.length) % ids.length];
          styleIdRef.current = next;
          setStyleId(next);
          commands.setWritingStyle(next);
        }),
      );

      // ⌘/: open or close the style menu.
      add(await listen("overlay-style-menu", () => setMenuOpen((o) => !o)));

      add(
        await listen("show-overlay", async (event) => {
          const seq = ++visibilitySeqRef.current;
          const overlayState = event.payload as OverlayState;
          setExiting(false);
          clearTimeout(fadeTimerRef.current);
          if (!isNoticeState(overlayState)) setNotice(null);
          // Reset before the settings read: a fast microphone can send
          // recording-ready while it's in flight.
          if (overlayState === "recording" || overlayState === "streaming") {
            setCaptureReady(false);
            setPasted(false);
            setMenuOpen(false);
            clearTimeout(enhancementTimerRef.current);
            clearTimeout(transcribingChipTimerRef.current);
            setEnhancement(null);
            clearTimeout(doneTimerRef.current);
            setDoneFlash(false);
            setQuiet(false);
            setKeptFor(null);
            lastStatusRef.current = null;
            lastSoundRef.current = performance.now();
            levelRef.current = 0;
            lastLevelAt.current = 0;
            setStreamText({ committed: "", tentative: "" });
            pinnedRef.current = true;
          } else if (
            overlayState === "transcribing" ||
            overlayState === "processing"
          ) {
            // Switch immediately within an active take: settings were loaded
            // when recording started, so awaiting IPC here would lag the bar
            // behind enhancement events.
            setState(overlayState);
            setPeek(false);
            setMenuOpen(false);
            setQuiet(false);
            setIsVisible(true);
            return;
          }

          await syncLanguageFromSettings();
          try {
            const settings = await commands.getAppSettings();
            if (settings.status === "ok") {
              const s = settings.data;
              // Near the text: the window sits under the caret, pill on top.
              setPosition(s.overlay_position === "bottom" ? "bottom" : "top");
              setKeepOnScreen(s.overlay_keep_on_screen ?? false);
              setShowChips(s.overlay_show_chips ?? true);
              setHoldKeys(s.bindings?.transcribe?.current_binding ?? "");
              setPrompts(s.post_process_prompts ?? []);
            }
          } catch {
            // Keep the last placement and styles.
          }
          if (seq !== visibilitySeqRef.current) return;
          setState(overlayState);
          setPeek(false);
          // A new take starts listening, live or not: a "working" phase
          // left from the last take must not carry over.
          if (overlayState === "streaming" || overlayState === "recording") {
            setPhase("listening");
            setWorkKind("transcribing");
          }
          setIsVisible(true);
        }),
      );

      add(
        await listen("overlay-pasted", () => {
          setExiting(false);
          clearTimeout(fadeTimerRef.current);
          clearTimeout(transcribingChipTimerRef.current);
          setEnhancement((curr) =>
            curr && curr.stage === "transcribing" ? null : curr,
          );
          setPasted(true);
          clearTimeout(keptTimerRef.current);
          keptTimerRef.current = setTimeout(() => setKeptFor(null), KEPT_MS);
          setMenuOpen(false);
          setCaptureReady(false);
        }),
      );

      add(
        await events.recordingStateEvent.listen(({ payload }) => {
          setCanStop(payload.phase === "locked");
        }),
      );

      // Docked as the handle (kept on screen): nothing else showing.
      add(
        await listen("overlay-rest", async () => {
          setExiting(false);
          const seq = ++visibilitySeqRef.current;
          clearTimeout(fadeTimerRef.current);
          try {
            const settings = await commands.getAppSettings();
            if (settings.status === "ok") {
              const s = settings.data;
              setPosition(s.overlay_position === "bottom" ? "bottom" : "top");
              setKeepOnScreen(true);
              setShowChips(s.overlay_show_chips ?? true);
              setHoldKeys(s.bindings?.transcribe?.current_binding ?? "");
            }
          } catch {
            // Keep the last placement.
          }
          if (seq !== visibilitySeqRef.current) return;
          clearTimeout(transcribingChipTimerRef.current);
          clearTimeout(enhancementTimerRef.current);
          clearTimeout(doneTimerRef.current);
          setEnhancement(null);
          setDoneFlash(false);
          setQuiet(false);
          lastStatusRef.current = null;
          setNotice(null);
          setIsVisible(false);
          setPasted(false);
          setMenuOpen(false);
          setPeek(false);
          setResting(true);
        }),
      );

      add(
        await listen("hide-overlay", () => {
          visibilitySeqRef.current++;
          setExiting(true);
          setPasted(false);
          setResting(false);
          setIsVisible(false);
          setCaptureReady(false);
          setMenuOpen(false);
          setPeek(false);
          setQuiet(false);
          clearTimeout(transcribingChipTimerRef.current);
          clearTimeout(enhancementTimerRef.current);
          clearTimeout(doneTimerRef.current);
          setEnhancement(null);
          setDoneFlash(false);
          // A notice keeps rendering while it fades; drop the transcript so a
          // later notice never shows an old session's text.
          clearTimeout(fadeTimerRef.current);
          fadeTimerRef.current = setTimeout(() => {
            setExiting(false);
            setNotice(null);
            setStreamText({ committed: "", tentative: "" });
          }, OVERLAY_FADE_MS);
        }),
      );

      add(
        await listen("recording-ready", () => {
          lastSoundRef.current = performance.now();
          setCaptureReady(true);
        }),
      );

      add(
        await listen<number[]>("mic-level", (event) => {
          // 16 buckets; the voice sits in the low ones.
          const buckets = event.payload.slice(0, 10);
          // RMS preserves speech concentrated in a few frequency bands.
          const energy = buckets.reduce(
            (sum, v) => (Number.isFinite(v) && v > 0 ? sum + v * v : sum),
            0,
          );
          const rms = Math.sqrt(energy / Math.max(1, buckets.length));
          const target = Math.min(1, Math.pow(rms, 0.7) * 1.6);
          const current = level();
          lastLevelAt.current = performance.now();
          levelRef.current =
            current + (target - current) * (target > current ? 0.65 : 0.35);
          if (levelRef.current > QUIET_LEVEL)
            lastSoundRef.current = performance.now();
        }),
      );

      add(
        await events.streamTextEvent.listen((event) =>
          setStreamText(event.payload),
        ),
      );

      add(
        await events.streamPhaseEvent.listen((event) => {
          const payload: StreamPhaseEvent = event.payload;
          setPhase(payload.phase);
          if (payload.kind) setWorkKind(payload.kind);
        }),
      );

      // Every `loading_started` ends with exactly one completed or failed.
      add(
        await listen<ModelStateEvent>("model-state-changed", (event) => {
          const type = event.payload.event_type;
          if (type === "loading_started") {
            clearTimeout(modelLoadTimerRef.current);
            setModelLoading(true);
            setModelLoadSlow(false);
            modelLoadTimerRef.current = setTimeout(
              () => setModelLoadSlow(true),
              SLOW_MODEL_LOAD_MS,
            );
          } else if (
            type === "loading_completed" ||
            type === "loading_failed"
          ) {
            clearTimeout(modelLoadTimerRef.current);
            setModelLoading(false);
            setModelLoadSlow(false);
          }
        }),
      );
    })();

    return () => {
      disposed = true;
      offs.forEach((off) => off());
      clearTimeout(modelLoadTimerRef.current);
      clearTimeout(fadeTimerRef.current);
      clearTimeout(doneTimerRef.current);
      clearTimeout(enhancementTimerRef.current);
      clearTimeout(transcribingChipTimerRef.current);
      clearTimeout(langToastTimerRef.current);
      clearTimeout(keptTimerRef.current);
      if (iconUrlRef.current) URL.revokeObjectURL(iconUrlRef.current);
    };
  }, []);

  // Live words stick to the newest line unless the user scrolled up.
  useLayoutEffect(() => {
    const el = capRef.current;
    if (el && pinnedRef.current) el.scrollTop = el.scrollHeight;
  }, [streamText]);

  const live = state === "streaming" || state === "live_notice";
  // The names on the Styles page, in its order; a prompt of the user's own by
  // the name they gave it.
  const nameOf = (id: string | null) =>
    id === null
      ? t("overlay.style.justMyWords")
      : id.endsWith("_just_my_words")
        ? t("overlay.style.justMyWords")
        : kindOf(id)
          ? t(`styles.names.${id.slice("kalima_".length)}`)
          : (prompts.find((p) => p.id === id)?.name ??
            t("overlay.style.justMyWords"));
  const styles: Style[] = [null, ...offered].map((id) => ({
    id,
    name: nameOf(id),
  }));
  const rowId = styleId?.endsWith("_just_my_words") ? null : styleId;
  const styleIndex = styles.findIndex((style) => style.id === rowId);
  styleIdsRef.current = styles.map((style) => style.id);
  styleIdRef.current = rowId;
  const styleName = nameOf(styleId);

  // The window grows for the menu and back, on the pill's edge.
  useEffect(() => {
    if (!isVisible) return;
    const base = live ? LIVE : COMPACT;
    const extra = menuOpen ? MENU_CHROME + styles.length * MENU_ROW : 0;
    commands.resizeRecordingOverlay(base.w, base.h + extra);
  }, [menuOpen, live, isVisible, styles.length]);

  const shownNotice = notice && isNoticeState(state) ? notice : null;
  // Stop can arrive as only a "working" stream phase, even in the compact
  // pill (the live decision at stop may differ from the one at start), so
  // the phase counts whatever the state.
  const working =
    state === "transcribing" ||
    state === "processing" ||
    ((state === "streaming" || state === "recording") && phase === "working");
  const talking =
    !pasted && !working && (state === "recording" || state === "streaming");
  const hasEnhancementChip =
    !exiting &&
    !!enhancement &&
    !talking &&
    !menuOpen &&
    !shownNotice &&
    // "Tidied up" leaves with the bar that drew the check.
    !(pasted && enhancement.stage === "enhanced") &&
    (isActiveEnhancement(enhancement.stage) ||
      isTerminalEnhancement(enhancement.stage));
  const docked = (resting || (pasted && keepOnScreen)) && !isVisible;

  // "Can't hear you": the take is live but nothing loud enough has come in
  // for a while. Checked only while talking, so it never runs between takes.
  const listening = talking && isVisible && captureReady;
  useEffect(() => {
    if (!listening) {
      setQuiet(false);
      return;
    }
    const id = setInterval(() => {
      setQuiet(performance.now() - lastSoundRef.current > QUIET_MS);
    }, 250);
    return () => clearInterval(id);
  }, [listening]);

  const atWork = working && isVisible && !pasted;
  useEffect(() => {
    if (!atWork) {
      setSlow(false);
      return;
    }
    const id = setTimeout(() => setSlow(true), SLOW_MS);
    return () => clearTimeout(id);
  }, [atWork]);

  if (
    !exiting &&
    !isVisible &&
    !shownNotice &&
    !pasted &&
    !docked &&
    !hasEnhancementChip &&
    !switchedLang
  )
    return null;

  const pickStyle = (id: string | null) => {
    setStyleId(id);
    setMenuOpen(false);
    commands.setWritingStyle(id);
  };

  const barPhase: KalimaBarPhase = doneFlash
    ? "done"
    : pasted || !isVisible
      ? docked && peek
        ? "peek"
        : "hidden"
      : working
        ? "work"
        : "talk";
  // "ai" while the words are rewritten, and as a finished rewrite folds.
  const barTone: KalimaBarTone =
    enhancement &&
    (isActiveEnhancement(enhancement.stage) ||
      enhancement.stage === "enhanced") &&
    enhancement.stage !== "transcribing"
      ? "ai"
      : "plain";
  // The chips come in as you start talking and leave as the work starts.
  const chipsOn = showChips && talking && isVisible;
  const subjectField = context?.field === "subject";

  const hasText =
    streamText.committed.length > 0 || streamText.tentative.length > 0;
  const noticeText =
    shownNotice && live && !hasText
      ? (noticeDisplay(shownNotice.code).explanation?.(t) ?? shownNotice.detail)
      : null;
  const loadingModel = modelLoadSlow || (working && modelLoading);
  // The card only fits the live window; the compact pill says this in its
  // status chip instead (a card there was clipped into a stray bar).
  const statusLine =
    live && loadingModel
      ? t("overlay.loadingModel")
      : working && live && !hasText
        ? workKind === "polishing"
          ? t("overlay.processing")
          : t("overlay.transcribing")
        : null;
  const showCard =
    isVisible && !pasted && ((live && hasText) || !!noticeText || !!statusLine);

  const noticeTitle = shownNotice
    ? t(noticeDisplay(shownNotice.code).title)
    : "";

  // What the rewrite is writing, from the field and the take's style.
  const writing = (() => {
    const label = enhancement?.style_label ?? "";
    if (label === "Voice Edit") return "edit";
    if (subjectField || label === "Subject line") return "subject";
    if (
      styleId === "kalima_ai_prompt" ||
      label.toLowerCase().includes("prompt")
    )
      return "prompt";
    if (styleId === "kalima_other_list") return "notes";
    const kind = kindOf(styleId);
    if (kind === "email") return "email";
    if (kind === "personal" || kind === "work") return "message";
    return "tidy";
  })();

  const enhancementStatus = ((): Status | null => {
    if (!hasEnhancementChip || !enhancement) return null;
    switch (enhancement.stage) {
      case "transcribing":
        return {
          key: "transcribing",
          tone: "muted",
          label: t("overlay.enhance.transcribing"),
        };
      case "refining_prompt":
      case "polishing":
      case "editing":
        return {
          key: `write-${writing}`,
          tone: "ink",
          label: t(
            {
              edit: "overlay.enhance.editing",
              subject: "overlay.enhance.subject",
              email: "overlay.enhance.email",
              prompt: "overlay.enhance.refiningPrompt",
              message: "overlay.enhance.message",
              notes: "overlay.enhance.notes",
              tidy: "overlay.enhance.polishing",
            }[writing],
          ),
        };
      // The bar draws the check; the words only name what landed.
      case "enhanced":
        return {
          key: `done-${writing}`,
          tone: "ink",
          label: t(
            {
              edit: "overlay.enhance.edited",
              subject: "overlay.enhance.subjectReady",
              email: "overlay.enhance.emailReady",
              prompt: "overlay.enhance.promptRefined",
              message: "overlay.enhance.completed",
              notes: "overlay.enhance.completed",
              tidy: "overlay.enhance.completed",
            }[writing],
          ),
        };
      case "unchanged":
      case "skipped_fast_path":
        return {
          key: "kept-words",
          tone: "muted",
          label: t("overlay.enhance.originalKept"),
        };
      case "unavailable":
      case "timed_out":
      case "rejected":
      case "failed":
        // Nothing was pasted: a failed edit has a notice of its own.
        if (writing === "edit") return null;
        return {
          key: "as-said",
          tone: "muted",
          label: t("overlay.enhance.originalUsed"),
        };
      default:
        return null;
    }
  })();

  // One thing at a time above the pill, the most useful first.
  const activeStatus: Status | null =
    shownNotice || menuOpen
      ? null
      : !live && loadingModel
        ? { key: "loading", tone: "ink", label: t("overlay.loadingModel") }
        : switchedLang && !enhancementStatus
          ? {
              key: `lang-${switchedLang}`,
              tone: "ink",
              label:
                switchedLang === "auto"
                  ? t("languages.detection.automatic")
                  : languageName(switchedLang, i18n.language),
            }
          : slow && !doneFlash && atWork
            ? { key: "slow", tone: "ink", label: t("overlay.slow") }
            : keptFor && (pasted || !enhancementStatus) && !atWork
              ? {
                  key: `kept-${keptFor}`,
                  tone: "ink",
                  icon: "check",
                  label: t("overlay.kept", { place: keptFor }),
                }
              : enhancementStatus
                ? enhancementStatus
                : quiet && talking
                  ? {
                      key: "quiet",
                      tone: "ink",
                      icon: "quiet",
                      label: t("overlay.quiet"),
                    }
                  : docked && peek && holdKeys
                    ? {
                        key: "hint",
                        tone: "ink",
                        label: t("overlay.rest.label", {
                          keys: formatKeyCombination(holdKeys, os),
                        }),
                      }
                    : canStop && talking && peek
                      ? {
                          key: "stop",
                          tone: "ink",
                          label: t("overlay.rest.stop"),
                        }
                      : null;
  if (activeStatus) lastStatusRef.current = activeStatus;
  const shownStatus = activeStatus ?? lastStatusRef.current;
  const contextChipsOn = (chipsOn || menuOpen) && !activeStatus;

  return (
    <div
      dir={direction}
      className={`kp-stage ${position} ${!exiting && (isVisible || pasted || docked || hasEnhancementChip || !!switchedLang || !!keptFor) ? "show" : ""}`}
    >
      {menuOpen && (
        <div
          className="kp-menu"
          role="menu"
          aria-label={t("overlay.style.label")}
        >
          {styles.map((s, i) => (
            <button
              key={s.id ?? "none"}
              type="button"
              role="menuitemradio"
              aria-checked={i === styleIndex}
              className="kp-menu-item"
              onClick={() => pickStyle(s.id)}
            >
              <span className="kp-key" dir="ltr">
                {os === "macos" && i < 5 ? "⌘" + i : ""}
              </span>
              <span className="kp-menu-name">{s.name}</span>
              <Check className="kp-check" size={13} aria-hidden="true" />
            </button>
          ))}
          <div className="kp-menu-foot" aria-hidden="true">
            <span className="kp-key" dir="ltr">
              {os === "macos" ? "⌘← ⌘→" : "Alt+← Alt+→"}
            </span>
            {t("overlay.style.switch")}
          </div>
        </div>
      )}

      {showCard && (
        <div className="kp-card">
          <div
            className="kp-card-text"
            dir={hasText ? "auto" : undefined}
            ref={capRef}
            onScroll={() => {
              const el = capRef.current;
              if (!el) return;
              pinnedRef.current =
                el.scrollHeight - el.scrollTop - el.clientHeight <= 16;
            }}
          >
            {statusLine && !hasText && (
              <span className="kp-muted">{statusLine}</span>
            )}
            {noticeText && <span className="kp-muted">{noticeText}</span>}
            {hasText && (
              <>
                <span>
                  {streamText.committed}
                  {streamText.committed && streamText.tentative ? " " : ""}
                </span>
                <span className="kp-muted">{streamText.tentative}</span>
              </>
            )}
          </div>
        </div>
      )}

      {shownNotice ? (
        <button
          type="button"
          className={`kp-notice level-${shownNotice.level}`}
          onClick={() => commands.dismissOverlayNotice()}
        >
          <NoticeBadgeIcon className="kp-notice-glyph" />
          <span>{noticeTitle}</span>
          {COPIED_NOTICES.has(shownNotice.code) && (
            <kbd className="kp-notice-key" aria-hidden="true">
              {os === "macos" ? "⌘V" : "Ctrl+V"}
            </kbd>
          )}
        </button>
      ) : (
        <>
          <div className="kp-chips-slot">
            <div className="kp-chips" data-on={contextChipsOn || undefined}>
              {destination && (
                <div
                  className="kp-chip kp-dest"
                  aria-label={t("overlay.destination", {
                    app: destination.name,
                  })}
                >
                  {destination.icon ? (
                    <img src={destination.icon} alt="" width={16} height={16} />
                  ) : (
                    <span className="kp-dest-plate" aria-hidden="true" />
                  )}
                  <span className="kp-dest-name">{destination.name}</span>
                </div>
              )}
              <button
                type="button"
                className="kp-chip kp-style"
                aria-expanded={menuOpen}
                aria-label={t("overlay.style.label")}
                title={`${t("overlay.style.label")} (${os === "macos" ? "⌘/" : "Alt+/"})`}
                onClick={() => setMenuOpen((o) => !o)}
              >
                {os === "macos" &&
                  rowId === styleId &&
                  styleIndex >= 0 &&
                  styleIndex < 5 && (
                    <span className="kp-key" dir="ltr">
                      {"⌘" + styleIndex}
                    </span>
                  )}
                <span>{styleName}</span>
                <svg
                  width="10"
                  height="10"
                  viewBox="0 0 10 10"
                  aria-hidden="true"
                >
                  <path
                    d="M2 3.5 L5 6.5 L8 3.5"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.4"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  />
                </svg>
              </button>
              {context &&
                styleId !== null &&
                (subjectField ? (
                  <div className="kp-chip kp-context">
                    <svg
                      width="12"
                      height="12"
                      viewBox="0 0 12 12"
                      aria-hidden="true"
                    >
                      <path
                        d="M2.5 4h7M2.5 7.5h5"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="1.5"
                        strokeLinecap="round"
                      />
                    </svg>
                    <span className="kp-context-text">
                      {t("overlay.context.subject")}
                    </span>
                  </div>
                ) : (
                  <div
                    className="kp-chip kp-context"
                    title={t("overlay.context.label")}
                    aria-label={`${t("overlay.context.label")}: ${
                      context.title ?? t("overlay.context.draft")
                    }`}
                  >
                    <svg
                      width="12"
                      height="12"
                      viewBox="0 0 12 12"
                      aria-hidden="true"
                    >
                      <path
                        d="M2.5 3.5h7M2.5 6h7M2.5 8.5h4"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="1.3"
                        strokeLinecap="round"
                      />
                    </svg>
                    <span className="kp-context-text" dir="auto">
                      {context.title ?? t("overlay.context.draft")}
                    </span>
                  </div>
                ))}
            </div>
            <div
              className="kp-status-layer"
              data-on={!!activeStatus || undefined}
              aria-live="polite"
            >
              {shownStatus && <StatusLabel status={shownStatus} />}
            </div>
          </div>
          {docked ? (
            <button
              key="rest"
              type="button"
              className="kp-bar kp-handle"
              aria-label={t("overlay.rest.label", {
                keys: holdKeys ? formatKeyCombination(holdKeys, os) : "",
              })}
              onMouseEnter={() => setPeek(true)}
              onMouseLeave={() => setPeek(false)}
              onFocus={() => setPeek(true)}
              onBlur={() => setPeek(false)}
              onClick={() => {
                setPeek(false);
                commands.toggleDictationFromBar();
              }}
            >
              <KalimaBar
                phase={barPhase}
                tone={barTone}
                level={level}
                reduced={reduceMotion}
                stay
              />
            </button>
          ) : (
            // While a key is held it's only a picture: letting go ends it.
            <button
              key="take"
              type="button"
              className="kp-bar kp-take"
              tabIndex={canStop ? 0 : -1}
              aria-hidden={!canStop || undefined}
              aria-label={t("overlay.rest.stop")}
              onMouseEnter={() => setPeek(true)}
              onMouseLeave={() => setPeek(false)}
              onClick={() => {
                if (canStop) commands.toggleDictationFromBar();
              }}
            >
              <KalimaBar
                ready={captureReady}
                quiet={quiet}
                phase={barPhase}
                tone={barTone}
                level={level}
                reduced={reduceMotion}
                stay={keepOnScreen}
              />
            </button>
          )}
        </>
      )}
    </div>
  );
};

export default RecordingOverlay;
