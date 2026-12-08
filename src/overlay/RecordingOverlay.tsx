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
import { KalimaBar, type KalimaBarPhase } from "@/components/shared/KalimaBar";
import i18n, { syncLanguageFromSettings } from "@/i18n";
import { languageName } from "@/lib/constants/languages";
import { noticeDisplay } from "@/lib/notices";
import type { ModelStateEvent } from "@/lib/types/events";
import { getLanguageDirection } from "@/lib/utils/rtl";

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
const COMPACT = { w: 360, h: 96 };
const LIVE = { w: 400, h: 188 };
const MENU_ROW = 30;
// The menu's padding, its gap to the chips, and the switch-keys line.
const MENU_CHROME = 10 + 8 + 27;

/** The pill's built-in styles, named in the app's language. */
/** The app the words go to: `frontmost::Destination` in Rust (an event payload). */
type Destination = { name: string; icon_png: number[] | null };
/** What the rewrite reads on screen: `screen_context::ContextChip` in Rust. */
type ContextChip = { title: string | null; draft: boolean };

/** Notices whose text was left on the clipboard: they show the paste keys. */
const COPIED_NOTICES = new Set<string>(["PasteFailed", "PasteBlockedElevated"]);

const KALIMA_STYLE_IDS = [
  "kalima_style_email",
  "kalima_style_message",
  "kalima_style_notes",
  "kalima_style_prompt",
];

const STYLE_NAMES: Record<string, string> = {
  default_improve_transcriptions: "overlay.style.tidy",
  kalima_style_email: "overlay.style.email",
  kalima_style_message: "overlay.style.message",
  kalima_style_notes: "overlay.style.notes",
  kalima_style_prompt: "overlay.style.prompt",
};

/**
 * The pill row a built-in style belongs to, so the menu checks it (and ⌘→
 * steps from it) when the app's own style opens the take.
 */
const pillRowFor = (id: string | null): string | null => {
  if (!id?.startsWith("kalima_") || id.startsWith("kalima_style_")) return id;
  if (id.endsWith("_just_my_words")) return null;
  if (id === "kalima_ai_prompt") return "kalima_style_prompt";
  if (id === "kalima_other_list") return "kalima_style_notes";
  if (id.startsWith("kalima_email_")) return "kalima_style_email";
  if (id.startsWith("kalima_personal_") || id.startsWith("kalima_work_"))
    return "kalima_style_message";
  return "default_improve_transcriptions";
};

type Style = { id: string | null; name: string };

const reduceMotion =
  typeof window !== "undefined" &&
  window.matchMedia("(prefers-reduced-motion: reduce)").matches;

/** Custom crisp 4-point sparkle icon for active/completed AI enhancement. */
const SparkleGlyph: React.FC<{ className?: string }> = ({ className = "" }) => (
  <svg
    className={`kp-sparkle ${className}`}
    width="12"
    height="12"
    viewBox="0 0 16 16"
    fill="currentColor"
    aria-hidden="true"
  >
    <path d="M8 1.2L9.65 6.35L14.8 8L9.65 9.65L8 14.8L6.35 9.65L1.2 8L6.35 6.35Z" />
  </svg>
);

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
  // The take landed: the bar folds into its handle, rests and fades.
  const [pasted, setPasted] = useState(false);
  const [destination, setDestination] = useState<{
    name: string;
    icon: string | null;
  } | null>(null);
  const iconUrlRef = useRef<string | null>(null);
  const [context, setContext] = useState<ContextChip | null>(null);
  const [prompts, setPrompts] = useState<LLMPrompt[]>([]);
  const [styleId, setStyleId] = useState<string | null>(null);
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
  const [holdKeys, setHoldKeys] = useState("");
  // Backend-driven AI enhancement state (guarded by monotonic session id).
  const [enhancement, setEnhancement] = useState<EnhancementStateEvent | null>(
    null,
  );
  const enhancementSessionRef = useRef<number>(0);
  const enhancementTimerRef = useRef<ReturnType<typeof setTimeout>>();
  // Brief pill badge when the user switches dictation language (⌃⌥L / Ctrl+Alt+L).
  const [switchedLang, setSwitchedLang] = useState<string | null>(null);
  const langToastTimerRef = useRef<ReturnType<typeof setTimeout>>();

  // Mic level, smoothed, for the bar.
  const levelRef = useRef(0);
  const level = useCallback(() => levelRef.current, []);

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

          if (
            payload.stage === "idle" ||
            payload.stage === "disabled" ||
            payload.stage === "cancelled"
          ) {
            setEnhancement(null);
            return;
          }

          setEnhancement(payload);
          if (isTerminalEnhancement(payload.stage)) {
            enhancementTimerRef.current = setTimeout(() => {
              setEnhancement((curr) =>
                curr && curr.session === payload.session ? null : curr,
              );
            }, 1350);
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

      // The initial style for the destination app, and any in-take shortcut pick.
      add(
        await listen<string | null>("overlay-style", (event) => {
          setStyleId(event.payload ?? null);
          setMenuOpen(false);
        }),
      );

      // Brief feedback chip when cycling dictation language via ⌃⌥L / Ctrl+Alt+L.
      add(
        await listen<string>("overlay-language", (event) => {
          const code = event.payload;
          if (!code) return;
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
          const overlayState = event.payload as OverlayState;
          clearTimeout(fadeTimerRef.current);
          if (!isNoticeState(overlayState)) setNotice(null);
          // Reset before the settings read: a fast microphone can send
          // recording-ready while it's in flight.
          if (overlayState === "recording" || overlayState === "streaming") {
            setCaptureReady(false);
            setPasted(false);
            setMenuOpen(false);
            clearTimeout(enhancementTimerRef.current);
            setEnhancement(null);
            levelRef.current = 0;
            setStreamText({ committed: "", tentative: "" });
            pinnedRef.current = true;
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
          setState(overlayState);
          setPeek(false);
          if (overlayState === "streaming") {
            setPhase("listening");
            setWorkKind("transcribing");
          }
          setIsVisible(true);
        }),
      );

      add(
        await listen("overlay-pasted", () => {
          setPasted(true);
          setMenuOpen(false);
          setCaptureReady(false);
        }),
      );

      // Docked as the handle (kept on screen): nothing else showing.
      add(
        await listen("overlay-rest", async () => {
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
          setResting(false);
          setIsVisible(false);
          setCaptureReady(false);
          setMenuOpen(false);
          // A notice keeps rendering while it fades; drop the transcript so a
          // later notice never shows an old session's text.
          clearTimeout(fadeTimerRef.current);
          fadeTimerRef.current = setTimeout(() => {
            setNotice(null);
            setStreamText({ committed: "", tentative: "" });
          }, OVERLAY_FADE_MS);
        }),
      );

      add(await listen("recording-ready", () => setCaptureReady(true)));

      add(
        await listen<number[]>("mic-level", (event) => {
          // 16 buckets; the voice sits in the low ones.
          const buckets = event.payload.slice(0, 10);
          const avg =
            buckets.reduce((sum, v) => sum + (v || 0), 0) /
            Math.max(1, buckets.length);
          const target = Math.min(1, Math.pow(avg, 0.7) * 1.6);
          levelRef.current = levelRef.current * 0.6 + target * 0.4;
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
      if (iconUrlRef.current) URL.revokeObjectURL(iconUrlRef.current);
    };
  }, []);

  // Live words stick to the newest line unless the user scrolled up.
  useLayoutEffect(() => {
    const el = capRef.current;
    if (el && pinnedRef.current) el.scrollTop = el.scrollHeight;
  }, [streamText]);

  const live = state === "streaming" || state === "live_notice";
  // The board's order: Just my words, Email, Message, Notes (⌘0–⌘3), then any
  // other prompts. Matches `writing_style_order` in settings.rs.
  const ordered = [
    ...KALIMA_STYLE_IDS.flatMap((id) => prompts.filter((p) => p.id === id)),
    ...prompts.filter((p) => !KALIMA_STYLE_IDS.includes(p.id)),
  ];
  const styles: Style[] = [
    { id: null, name: t("overlay.style.justMyWords") },
    ...ordered.map((p) => ({
      id: p.id,
      name: STYLE_NAMES[p.id] ? t(STYLE_NAMES[p.id]) : p.name,
    })),
  ];
  const rowId = pillRowFor(styleId);
  const styleIndex = styles.findIndex((style) => style.id === rowId);
  styleIdsRef.current = styles.map((style) => style.id);
  styleIdRef.current = rowId;
  // A pill row by its own name; a built-in style (the app's) by the Styles name.
  const styleName =
    styles.find((style) => style.id === styleId)?.name ??
    (styleId?.startsWith("kalima_")
      ? t(`styles.names.${styleId.slice("kalima_".length)}`, {
          defaultValue: styles[0].name,
        })
      : styles[0].name);

  // The window grows for the menu and back, on the pill's edge.
  useEffect(() => {
    if (!isVisible) return;
    const base = live ? LIVE : COMPACT;
    const extra = menuOpen ? MENU_CHROME + styles.length * MENU_ROW : 0;
    commands.resizeRecordingOverlay(base.w, base.h + extra);
  }, [menuOpen, live, isVisible, styles.length]);

  const shownNotice = notice && isNoticeState(state) ? notice : null;
  const working =
    state === "transcribing" ||
    state === "processing" ||
    (state === "streaming" && phase === "working");
  const talking =
    !pasted && !working && (state === "recording" || state === "streaming");
  const hasEnhancementChip =
    !!enhancement &&
    !talking &&
    !menuOpen &&
    !shownNotice &&
    (isActiveEnhancement(enhancement.stage) ||
      isTerminalEnhancement(enhancement.stage));
  const docked = (resting || (pasted && keepOnScreen)) && !isVisible;
  if (!isVisible && !shownNotice && !pasted && !docked && !hasEnhancementChip)
    return null;

  const pickStyle = (id: string | null) => {
    setStyleId(id);
    setMenuOpen(false);
    commands.setWritingStyle(id);
  };

  const barPhase: KalimaBarPhase =
    pasted || !isVisible
      ? docked && peek
        ? "peek"
        : "hidden"
      : working
        ? "work"
        : "talk";
  // The chips come in as you start talking and leave as the work starts.
  const chipsOn = showChips && talking && isVisible;

  const hasText =
    streamText.committed.length > 0 || streamText.tentative.length > 0;
  const noticeText =
    shownNotice && live && !hasText
      ? (noticeDisplay(shownNotice.code).explanation?.(t) ?? shownNotice.detail)
      : null;
  const statusLine =
    modelLoadSlow || (working && modelLoading)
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

  const enhancementBadge = (() => {
    if (!hasEnhancementChip || !enhancement) return null;
    const styleNameLower = (enhancement.style_label ?? "").toLowerCase();
    const isPrompt = styleNameLower.includes("prompt");
    const isEdit = styleNameLower.includes("voice edit");

    switch (enhancement.stage) {
      case "transcribing":
        return {
          tone: "working" as const,
          sparkle: false,
          check: false,
          label: t("overlay.enhance.transcribing"),
        };
      case "refining_prompt":
        return {
          tone: "active" as const,
          sparkle: true,
          check: false,
          label: t("overlay.enhance.refiningPrompt"),
        };
      case "polishing":
        return {
          tone: "active" as const,
          sparkle: true,
          check: false,
          label: t("overlay.enhance.polishing"),
        };
      case "editing":
        return {
          tone: "active" as const,
          sparkle: true,
          check: false,
          label: t("overlay.enhance.editing"),
        };
      case "enhanced":
        return {
          tone: "done" as const,
          sparkle: true,
          check: true,
          label: isEdit
            ? t("overlay.enhance.edited")
            : isPrompt
              ? t("overlay.enhance.promptRefined")
              : t("overlay.enhance.completed"),
        };
      case "unchanged":
      case "skipped_fast_path":
        return {
          tone: "neutral" as const,
          sparkle: false,
          check: false,
          label: t("overlay.enhance.originalKept"),
        };
      case "unavailable":
      case "timed_out":
      case "rejected":
      case "failed":
        return {
          tone: "fallback" as const,
          sparkle: false,
          check: false,
          label: t("overlay.enhance.originalUsed"),
        };
      default:
        return null;
    }
  })();

  return (
    <div
      dir={direction}
      className={`kp-stage ${position} ${isVisible || pasted || docked || hasEnhancementChip || !!switchedLang ? "show" : ""}`}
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
              <span className="kp-key">
                {os === "macos" && i < 5 ? "⌘" + i : ""}
              </span>
              <span className="kp-menu-name">{s.name}</span>
              <Check className="kp-check" size={13} aria-hidden="true" />
            </button>
          ))}
          <div className="kp-menu-foot" aria-hidden="true">
            <span className="kp-key">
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
          <div
            className="kp-chips"
            data-on={
              chipsOn ||
              menuOpen ||
              !!enhancementBadge ||
              !!switchedLang ||
              undefined
            }
          >
            {switchedLang && !enhancementBadge ? (
              <div
                key={`lang-${switchedLang}`}
                className="kp-chip kp-enhance kp-enhance-done"
                role="status"
                aria-live="polite"
              >
                <span>
                  {switchedLang === "auto"
                    ? t("languages.detection.automatic")
                    : languageName(switchedLang, i18n.language)}
                </span>
              </div>
            ) : enhancementBadge ? (
              <div
                key={enhancement?.stage}
                className={`kp-chip kp-enhance kp-enhance-${enhancementBadge.tone}`}
                role="status"
                aria-live="polite"
              >
                {enhancementBadge.sparkle && (
                  <SparkleGlyph
                    className={
                      enhancementBadge.tone === "active"
                        ? "kp-sparkle-pulse"
                        : "kp-sparkle-pop"
                    }
                  />
                )}
                {enhancementBadge.tone === "working" && (
                  <span className="kp-dot-pulse" aria-hidden="true" />
                )}
                <span>{enhancementBadge.label}</span>
                {enhancementBadge.check && (
                  <Check
                    className="kp-enhance-check"
                    size={11}
                    strokeWidth={2.4}
                    aria-hidden="true"
                  />
                )}
              </div>
            ) : (
              <>
                {destination && (
                  <div
                    className="kp-chip kp-dest"
                    aria-label={t("overlay.destination", {
                      app: destination.name,
                    })}
                  >
                    {destination.icon ? (
                      <img
                        src={destination.icon}
                        alt=""
                        width={16}
                        height={16}
                      />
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
                      <span className="kp-key">{"⌘" + styleIndex}</span>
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
                {context && styleId !== null && (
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
                )}
              </>
            )}
          </div>
          {docked ? (
            <button
              type="button"
              className="kp-bar kp-handle"
              aria-label={t("overlay.rest.label", {
                keys: holdKeys ? formatKeyCombination(holdKeys, os) : "",
              })}
              title={t("overlay.rest.label", {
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
                level={level}
                still={reduceMotion}
                stay
              />
            </button>
          ) : (
            <div className={`kp-bar ${captureReady ? "" : "arming"}`}>
              <KalimaBar
                phase={barPhase}
                level={level}
                still={reduceMotion}
                stay={keepOnScreen}
              />
            </div>
          )}
        </>
      )}
    </div>
  );
};

export default RecordingOverlay;
