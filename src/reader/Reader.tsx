import React, { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { commands, type ReaderState, type Script } from "@/bindings";
import { syncLanguageFromSettings } from "@/i18n";
import { motionMs, useReducedMotion } from "@/lib/utils/motion";
import { followPointer } from "@/lib/utils/pointer";
import { IconTips } from "@/components/ui/IconTips";
import { ReaderCard, type Size } from "./ReaderCard";
import "./Reader.css";

/** Room for the shadow, which the window would cut off. */
const SIDE = 24;
const BELOW = 32;

/** The typeface these words need, or a moment's wait for it: letters that
    arrive late would move every line as the card opens. */
const typeface = (script: Script) => {
  const letters = [...new Set(script.words.flatMap((w) => [...w.text]))].join(
    "",
  );
  const both = ["500", "600"].map((weight) =>
    document.fonts.load(`${weight} 16px Alexandria`, letters || "a"),
  );
  return Promise.race([
    Promise.allSettled(both),
    new Promise((done) => window.setTimeout(done, 400)),
  ]);
};

/** The state the backend last told, and the script that goes with it. */
const useReader = () => {
  const [state, setState] = useState<ReaderState | null>(null);
  const [got, setGot] = useState<{ of: number; script: Script } | null>(null);
  useEffect(() => {
    const off = listen<ReaderState>("reader-state", (e) => setState(e.payload));
    commands.readerState().then((s) => setState((now) => now ?? s));
    return () => {
      off.then((fn) => fn());
    };
  }, []);
  const version = state?.open ? state.version : undefined;
  useEffect(() => {
    if (version === undefined) return;
    let current = true;
    void commands.readerScript(version).then(async (s) => {
      await typeface(s);
      if (current) setGot({ of: version, script: s });
    });
    return () => {
      current = false;
    };
  }, [version]);
  // Never the words of another version: when an answer comes the window is
  // about to be visible in recordings, and their script must not be.
  return { state, script: got && got.of === version ? got.script : null };
};

/** Fits the window to the card: first when it grows, last when it shrinks. */
const useFit = (open: boolean, morph: number) => {
  const reduced = useReducedMotion();
  const had = useRef<Size>({ width: 0, height: 0 });
  const later = useRef(0);
  useEffect(() => {
    if (open) return;
    window.clearTimeout(later.current);
    had.current = { width: 0, height: 0 };
  }, [open]);
  return useCallback(
    (size: Size) => {
      const fit = (to: Size) => {
        had.current = to;
        void commands.readerFit(to.width, to.height, reduced);
      };
      const want = {
        width: size.width + SIDE * 2,
        height: size.height + BELOW,
      };
      fit({
        width: Math.max(want.width, had.current.width),
        height: Math.max(want.height, had.current.height),
      });
      window.clearTimeout(later.current);
      later.current = window.setTimeout(() => fit(want), morph + 60);
    },
    [morph, reduced],
  );
};

/** The reader's window: the card, hung from its top edge. */
const Reader: React.FC = () => {
  const { state, script } = useReader();
  // This window is only ever hidden: Kalima's language may have changed.
  const open = !!state?.open;
  useEffect(() => {
    if (open) void syncLanguageFromSettings();
  }, [open]);
  const still = state?.options.look.motion === "off";
  const ms = (token: `--${string}`, fallback: number) =>
    still ? 0 : motionMs(token, fallback);
  const onSize = useFit(open, ms("--dur-morph", 560));

  useEffect(followPointer, []);

  // Folded back into the notch: now the window can go.
  const fold = ms("--dur-surface", 430);
  useEffect(() => {
    if (!state?.closing) return;
    const id = window.setTimeout(() => void commands.readerClosed(), fold + 30);
    return () => window.clearTimeout(id);
  }, [state?.closing, fold]);

  // Recordings may see the window only once the answer is all there is on it,
  // and that has been painted.
  const painting = useRef(0);
  const onAnswer = useCallback((version: number) => {
    cancelAnimationFrame(painting.current);
    painting.current = requestAnimationFrame(() => {
      painting.current = requestAnimationFrame(
        () => void commands.readerShown(version),
      );
    });
  }, []);
  useEffect(
    () => () => cancelAnimationFrame(painting.current),
    [state?.version],
  );

  // Dragged from anywhere on it; a press that doesn't move is a click. It
  // comes off the notch as it is pulled, not once it is let go.
  const [lifted, setLifted] = useState(false);
  const press = useRef<{ x: number; y: number } | null>(null);
  const onPointerMove = (e: React.PointerEvent) => {
    if (!(e.buttons & 1)) return setLifted(false);
    const from = press.current;
    if (!from) return;
    if (Math.hypot(e.clientX - from.x, e.clientY - from.y) < 4) return;
    press.current = null;
    setLifted(true);
    void getCurrentWindow().startDragging();
  };
  // Letting go is told as a state in which nothing else has changed.
  const before = useRef(state);
  useEffect(() => {
    const was = before.current;
    before.current = state;
    if (was && state && was.place === state.place && was.phase === state.phase)
      setLifted(false);
  }, [state]);

  if (!state?.open) return null;
  return (
    <div className="rd-stage">
      <ReaderCard
        state={state}
        script={script}
        floating={!state.docked || lifted}
        onDo={(command) => void commands.readerDo(command)}
        onGoTo={goTo}
        onSize={onSize}
        onAnswer={onAnswer}
        onPointerDown={(e) => {
          if (e.button === 0) press.current = { x: e.clientX, y: e.clientY };
        }}
        onPointerMove={onPointerMove}
        onPointerUp={() => (press.current = null)}
      />
      <IconTips placement="below" />
    </div>
  );
};

const goTo = (place: number) => void commands.readerGoTo(place);

export default Reader;
