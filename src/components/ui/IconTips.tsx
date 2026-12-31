import React, { useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { motionEase, motionMs, prefersReducedMotion } from "@/lib/utils/motion";
import { iconName, TIPPED } from "./iconName";

const DELAY = 380;
const EDGE = 8;
const GAP = 7;

/** `next`: takes over from the name of the icon beside it. */
type Tip = { of: HTMLElement; name: string; next: boolean };

/**
 * The name of any icon that has no words on it, on hover and on keyboard
 * focus. Mounted once for a window: it reads the name each control already
 * has for screen readers, so a new icon needs nothing more.
 */
export const IconTips: React.FC<{
  placement?: "above" | "below";
  className?: string;
}> = ({ placement = "above", className = "" }) => {
  const [tip, setTip] = useState<Tip | null>(null);
  const [at, setAt] = useState<{ left: number; top: number } | null>(null);
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    let timer = 0;
    let over: HTMLElement | null = null;
    let title: string | null = null;
    let shown = false;
    let hidden = 0;
    // Pressed, or sent away: not again until the pointer has been elsewhere.
    let done: HTMLElement | null = null;

    const leave = () => {
      window.clearTimeout(timer);
      // The system's own slower tooltip was held back meanwhile.
      if (over && title !== null && !over.hasAttribute("title"))
        over.setAttribute("title", title);
      if (shown) hidden = Date.now();
      over = title = null;
      shown = false;
      setTip(null);
      setAt(null);
    };
    const enter = (el: HTMLElement, now: boolean) => {
      if (el === over) return;
      leave();
      if (!iconName(el)) return;
      over = el;
      title = el.getAttribute("title");
      if (title !== null) el.removeAttribute("title");
      // Along a row of icons, the next one's name comes at once.
      const next = Date.now() - hidden < 600;
      const show = () => {
        // What it does may have changed since: play, then pause.
        const name = el.isConnected && iconName(el);
        if (!name) return leave();
        shown = true;
        setTip({ of: el, name, next });
      };
      if (now || next) show();
      else timer = window.setTimeout(show, DELAY);
    };
    const find = (e: Event) =>
      e.target instanceof Element
        ? e.target.closest<HTMLElement>(TIPPED)
        : null;

    const onOver = (e: PointerEvent) => {
      if (e.pointerType === "touch") return;
      const el = find(e);
      if (el !== done) done = null;
      if (el && !done) enter(el, false);
      else if (over) leave();
    };
    // Under a pointer that stayed, what scrolled there has no "over" of its own.
    const onMove = (e: PointerEvent) => {
      if (!over) onOver(e);
    };
    const dismiss = () => {
      done = over ?? done;
      leave();
    };
    const onDown = (e: PointerEvent) => {
      dismiss();
      done = find(e);
    };
    const onFocus = (e: FocusEvent) => {
      const el = find(e);
      if (el?.matches(":focus-visible")) enter(el, true);
    };
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && dismiss();
    // Out of the window altogether.
    const onOut = (e: PointerEvent) => !e.relatedTarget && leave();
    document.addEventListener("pointerover", onOver);
    document.addEventListener("pointermove", onMove);
    document.addEventListener("pointerout", onOut);
    document.addEventListener("pointerdown", onDown, true);
    document.addEventListener("focusin", onFocus);
    document.addEventListener("focusout", leave);
    document.addEventListener("keydown", onKey);
    // Anything scrolling moves the icon out from under its name.
    window.addEventListener("scroll", leave, true);
    window.addEventListener("blur", leave);
    return () => {
      leave();
      document.removeEventListener("pointerover", onOver);
      document.removeEventListener("pointermove", onMove);
      document.removeEventListener("pointerout", onOut);
      document.removeEventListener("pointerdown", onDown, true);
      document.removeEventListener("focusin", onFocus);
      document.removeEventListener("focusout", leave);
      document.removeEventListener("keydown", onKey);
      window.removeEventListener("scroll", leave, true);
      window.removeEventListener("blur", leave);
    };
  }, []);

  useLayoutEffect(() => {
    const el = box.current;
    if (!tip || !el) return;
    const a = tip.of.getBoundingClientRect();
    const [w, h] = [el.offsetWidth, el.offsetHeight];
    const above = a.top - GAP - h >= EDGE;
    const under = a.bottom + GAP + h <= window.innerHeight;
    const below = placement === "below" ? under || !above : !above;
    setAt({
      left: Math.max(
        EDGE,
        Math.min(a.left + a.width / 2 - w / 2, window.innerWidth - w - EDGE),
      ),
      top: below ? a.bottom + GAP : a.top - GAP - h,
    });
    // The one before it was there a moment ago: another fade would blink.
    if (tip.next) return;
    const still = prefersReducedMotion();
    el.animate(
      still
        ? { opacity: [0, 1] }
        : { opacity: [0, 1], translate: [`0 ${below ? -3 : 3}px`, "0 0"] },
      {
        duration: motionMs(still ? "--dur-micro" : "--dur-pop", 220),
        easing: motionEase("--ease-out", "cubic-bezier(0.23, 1, 0.32, 1)"),
      },
    );
  }, [tip, placement]);

  if (!tip) return null;
  return createPortal(
    // Screen readers have the name from the icon itself.
    <div
      ref={box}
      aria-hidden="true"
      dir="auto"
      className={`k-icon-tip ${className}`}
      style={{
        left: at?.left ?? -9999,
        top: at?.top ?? -9999,
        visibility: at ? "visible" : "hidden",
      }}
    >
      {tip.name}
    </div>,
    document.body,
  );
};
