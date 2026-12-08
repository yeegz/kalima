import React, { useEffect, useRef, useState } from "react";
import { Trans, useTranslation } from "react-i18next";
import { commands, events } from "@/bindings";
import { ActionGlyph } from "@/components/shell/Glyph";
import { useSettings } from "@/hooks/useSettings";
import { useOsType } from "@/hooks/useOsType";
import { keycapLabels } from "@/lib/utils/keyboard";
import { appIconSrc } from "./AppIcon";

/** Apps people dictate into, in the board's order; the first six on this Mac show. */
const APPS = [
  ["com.apple.mail", "Mail"],
  ["com.apple.MobileSMS", "Messages"],
  ["com.apple.Notes", "Notes"],
  ["notion.id", "Notion"],
  ["com.apple.Safari", "Safari"],
  ["com.microsoft.VSCode", "VS Code"],
  ["com.tinyspeck.slackmacgap", "Slack"],
  ["com.google.Chrome", "Chrome"],
  ["net.whatsapp.WhatsApp", "WhatsApp"],
  ["com.apple.iWork.Pages", "Pages"],
  ["com.microsoft.Word", "Word"],
  ["com.apple.TextEdit", "TextEdit"],
] as const;
const SHOWN = 6;
/** Let go sooner than this and it was a tap, not a hold. */
const SHORT_MS = 300;

type Phase = "idle" | "short" | "listening" | "locked" | "working" | "failed";

/** The real icons of apps on this Mac, all at once so they arrive together. */
const useFirstApps = () => {
  const [apps, setApps] = useState<{ name: string; src: string }[]>([]);
  useEffect(() => {
    let alive = true;
    Promise.all(APPS.map(([id]) => appIconSrc(id))).then((srcs) => {
      if (!alive) return;
      const found: { name: string; src: string }[] = [];
      APPS.forEach(([, name], k) => {
        const src = srcs[k];
        if (src && found.length < SHOWN) found.push({ name, src });
      });
      setApps(found);
    });
    return () => {
      alive = false;
    };
  }, []);
  return apps;
};

/**
 * Home before the first dictation (main-window board, `homeFirst`): the apps
 * you can dictate into arrive one by one, "Say your first words", and a
 * button that is the Hold to talk shortcut. Holding it, or the real keys,
 * records for real; the take lands in history and Home switches to the list.
 */
export const FirstDay: React.FC = () => {
  const { t } = useTranslation();
  const os = useOsType();
  const { getSetting } = useSettings();
  const binding = getSetting("bindings")?.transcribe?.current_binding ?? "";
  const keys = binding ? keycapLabels(binding, os) : [];
  const apps = useFirstApps();
  const [phase, setPhase] = useState<Phase>("idle");
  const startedAt = useRef(0);
  const pressedAt = useRef<{
    time: number;
    endsLockedRecording: boolean;
  } | null>(null);
  const pressCommand = useRef<Promise<void>>();
  const cancelledTap = useRef(false);

  // Follow the real recording, whichever way it was started.
  useEffect(() => {
    const offState = events.recordingStateEvent.listen(({ payload }) => {
      switch (payload.phase) {
        case "started":
          startedAt.current = performance.now();
          if (!cancelledTap.current) setPhase("listening");
          break;
        case "locked":
          setPhase("locked");
          break;
        case "stopped":
          setPhase(
            performance.now() - startedAt.current < SHORT_MS
              ? "short"
              : "working",
          );
          break;
        case "cancelled":
          setPhase(cancelledTap.current ? "short" : "idle");
          cancelledTap.current = false;
          break;
      }
    });
    // The first row replaces this page when a take is saved; anything else
    // comes back here.
    const offDone = events.transcriptionCompleteEvent.listen(({ payload }) => {
      if (payload.outcome === "empty" || payload.outcome === "silent") {
        setPhase((current) => (current === "short" ? current : "failed"));
      } else if (payload.outcome === "failed") {
        setPhase("failed");
      } else {
        setPhase("idle");
      }
    });
    return () => {
      void offState.then((f) => f()).catch(console.error);
      void offDone.then((f) => f()).catch(console.error);
    };
  }, []);

  const press = () => {
    if (
      pressedAt.current != null ||
      phase === "listening" ||
      phase === "working"
    )
      return;
    cancelledTap.current = false;
    pressedAt.current = {
      time: performance.now(),
      endsLockedRecording: phase === "locked",
    };
    pressCommand.current = commands.practiceHold(true);
    void pressCommand.current.catch(() => setPhase("failed"));
  };
  const release = () => {
    const started = pressedAt.current;
    if (started == null) return;
    pressedAt.current = null;
    const short = performance.now() - started.time < SHORT_MS;
    if (short && !started.endsLockedRecording) {
      cancelledTap.current = true;
      setPhase("short");
      void pressCommand.current
        ?.then(() => commands.cancelOperation())
        .catch(console.error);
    } else {
      void pressCommand.current
        ?.then(() => commands.practiceHold(false))
        .catch(console.error);
    }
  };
  // Leaving Home mid-hold lets go too.
  useEffect(
    () => () => {
      if (pressedAt.current != null) {
        pressedAt.current = null;
        void pressCommand.current
          ?.then(() => commands.cancelOperation())
          .catch(console.error);
      }
    },
    [],
  );

  const status = phase === "idle" ? "" : t(`home.first.${phase}`);
  const keycaps = (
    <span className="fn-keys" dir="ltr">
      {keys.map((key, i) => (
        <kbd key={i} className="fn-key">
          {key === "fn" && <ActionGlyph name="globe2" />}
          {key}
        </kbd>
      ))}
    </span>
  );

  return (
    <div className="card home-first">
      <div className="home-first-apps">
        {apps.map((a, k) => (
          <img
            key={a.name}
            src={a.src}
            alt=""
            width={48}
            height={48}
            className="arrive"
            style={{ animationDelay: `${k * 40}ms` }}
            draggable={false}
          />
        ))}
      </div>
      <div className="home-first-text">
        <span className="home-first-title">{t("home.first.title")}</span>
        <span className="home-first-line">{t("home.first.line")}</span>
      </div>
      <div className="first-try">
        <button
          type="button"
          className="btn primary large first-try-button"
          onPointerDown={(e) => {
            if (!e.isPrimary || e.button !== 0) return;
            e.currentTarget.setPointerCapture(e.pointerId);
            press();
          }}
          onPointerUp={release}
          onPointerCancel={release}
          onLostPointerCapture={release}
          onKeyDown={(e) => {
            if (e.key === " " || e.key === "Enter") {
              e.preventDefault();
              if (!e.repeat) press();
            }
          }}
          onKeyUp={(e) => {
            if (e.key === " " || e.key === "Enter") release();
          }}
          onBlur={release}
        >
          {keys.length > 0 ? (
            <Trans
              i18nKey="home.first.tryWithKeys"
              components={{ keys: keycaps }}
            />
          ) : (
            t("home.first.tryWithoutKeys")
          )}
        </button>
        <span className={`first-try-example demo-${phase}`} role="status">
          {phase !== "idle" && <ActionGlyph name="wave" />}
          {status}
        </span>
      </div>
    </div>
  );
};
