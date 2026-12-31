import React, {
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import type { Script } from "@/bindings";
import { parseCssTime, prefersReducedMotion } from "@/lib/utils/motion";
import { beatAt, beatsOf } from "./beats";

/** The card's own durations and curves: its look can change or stop them. */
const token = (el: Element, name: string) =>
  getComputedStyle(el).getPropertyValue(name).trim();
const timeOf = (el: Element, name: string, fallback: number) => {
  const ms = parseCssTime(token(el, name));
  return Number.isFinite(ms) ? ms : fallback;
};

export type Id = string | number;

/**
 * Shows one thing at a time: what was there goes as the next comes. Changed
 * again before it is done, each goes on from where it was, so quick presses
 * never flash or queue up. `by` is how far they move, up when positive.
 */
export const Swap: React.FC<{
  id: Id;
  by?: number;
  /** Both are in the page, before either has moved. */
  onSwap?: (was: HTMLElement, now: HTMLElement) => void;
  /** The one that is left once the others are out of the page, or null. */
  onAlone?: (id: Id | null) => void;
  children: React.ReactNode;
}> = ({ id, by = 0, onSwap, onAlone, children }) => {
  const [now, setNow] = useState(id);
  const [going, setGoing] = useState<{ id: Id; node: React.ReactNode }[]>([]);
  const node = useRef(children);
  const swapped = useRef(onSwap);
  const layers = useRef(new Map<Id, HTMLElement>());
  const was = useRef(id);
  if (now !== id) {
    setNow(id);
    setGoing((g) => [
      ...g.filter((l) => l.id !== id && l.id !== now),
      { id: now, node: node.current },
    ]);
  }
  useLayoutEffect(() => {
    node.current = children;
    swapped.current = onSwap;
  });
  useLayoutEffect(() => {
    const from = layers.current.get(was.current);
    const to = layers.current.get(id);
    if (was.current !== id && from && to) swapped.current?.(from, to);
    was.current = id;
  }, [id]);
  const alone = going.length ? null : id;
  useEffect(() => onAlone?.(alone), [alone, onAlone]);

  const onGone = useCallback(
    (which: Id) => setGoing((g) => g.filter((l) => l.id !== which)),
    [],
  );
  const hold = useCallback((which: Id, el: HTMLElement | null) => {
    if (el) layers.current.set(which, el);
    else layers.current.delete(which);
  }, []);
  // The first one is simply there.
  const [fresh, setFresh] = useState(true);
  useEffect(() => setFresh(false), []);
  return (
    <>
      {[...going, { id, node: children }].map((l) => (
        <Layer
          key={l.id}
          id={l.id}
          by={by}
          still={fresh}
          going={l.id !== id}
          hold={hold}
          onGone={onGone}
        >
          {l.node}
        </Layer>
      ))}
    </>
  );
};

const Layer: React.FC<{
  id: Id;
  by: number;
  still: boolean;
  going: boolean;
  hold: (id: Id, el: HTMLElement | null) => void;
  onGone: (id: Id) => void;
  children: React.ReactNode;
}> = ({ id, by, still, going, hold, onGone, children }) => {
  const el = useRef<HTMLDivElement | null>(null);
  const moving = useRef<Animation | null>(null);
  const how = useRef({ by, still });
  how.current = { by, still };
  const keep = useCallback(
    (node: HTMLDivElement | null) => {
      el.current = node;
      hold(id, node);
    },
    [hold, id],
  );
  useLayoutEffect(() => {
    const node = el.current;
    if (!node || (how.current.still && !going)) return;
    const shift = how.current.by * (parseFloat(token(node, "--rd-shift")) || 0);
    const { opacity, transform } = getComputedStyle(node);
    const from =
      moving.current || going
        ? { opacity, transform }
        : { opacity: "0", transform: `translateY(${shift}px)` };
    moving.current?.cancel();
    const move = node.animate(
      going
        ? [from, { opacity: "0", transform: `translateY(${-shift}px)` }]
        : [from, { opacity: "1", transform: "none" }],
      going
        ? {
            duration: timeOf(node, "--dur-micro", 120),
            easing: token(node, "--ease-out-soft") || "ease-out",
            fill: "forwards",
          }
        : {
            // Once the last one is nearly gone: two texts at once are neither.
            delay: moving.current ? 0 : timeOf(node, "--dur-press", 80),
            duration: timeOf(node, "--dur-smooth", 340),
            easing: token(node, "--ease-out") || "ease-out",
            fill: "backwards",
          },
    );
    moving.current = move;
    if (going) move.onfinish = () => onGone(id);
  }, [going, id, onGone]);
  return (
    <div ref={keep} className="rd-layer" aria-hidden={going || undefined}>
      {children}
    </div>
  );
};

/**
 * Between two views of the same words, the sentence being said doesn't fade:
 * each of its words flies from its old place and size to its new one. The
 * words in the page wait unseen while copies make the trip.
 */
export const useFlight = (host: React.RefObject<HTMLDivElement>) => {
  const waiting = useRef<HTMLElement[]>([]);
  const trip = useRef(0);
  const land = useCallback(() => {
    trip.current++;
    host.current?.replaceChildren();
    waiting.current.forEach((el) => (el.style.visibility = ""));
    waiting.current = [];
  }, [host]);
  const carry = useCallback(
    (was: HTMLElement, now: HTMLElement, script: Script, place: number) => {
      const air = host.current;
      const beats = beatsOf(script.words);
      const beat = beats[beatAt(beats, place)];
      const duration = air ? timeOf(air, "--dur-surface", 430) : 0;
      if (!air || !beat || !duration || prefersReducedMotion()) return land();
      const box = air.getBoundingClientRect();
      // Smaller in a preview: lengths are measured on the screen, set in css.
      const zoom = box.height / air.offsetHeight || 1;
      // Mirrored, what is on the right of the screen is on the left in css.
      const mirrored = !!air.closest('[data-mirror="true"]');
      const leftOf = (rect: DOMRect) =>
        (mirrored ? box.right - rect.right : rect.left - box.left) / zoom;
      const find = (inside: HTMLElement, i: number) =>
        inside.querySelector<HTMLElement>(`[data-w="${i}"]`);
      // In sight, and on one line.
      const spot = (el: HTMLElement | null) => {
        const [rect, more] = el?.getClientRects() ?? [];
        if (!el || !rect || more) return null;
        const { color, textShadow } = getComputedStyle(el);
        const seen =
          rect.bottom > box.top &&
          rect.top < box.bottom &&
          !/, 0\)$/.test(color);
        return seen ? { rect, color, textShadow } : null;
      };
      const words = Array.from({ length: beat.to - beat.from }, (_, n) => {
        const i = beat.from + n;
        const [old, target] = [find(was, i), find(now, i)];
        const [from, to] = [spot(find(air, i)) ?? spot(old), spot(target)];
        return old && target && from && to
          ? [{ i, old, target, from, to }]
          : [];
      }).flat();
      land();
      // Where the lines break elsewhere, words would cross each other on the
      // way: then the one text just makes way for the other.
      const together = (a: DOMRect, b: DOMRect) =>
        Math.abs(a.top - b.top) < Math.min(a.height, b.height) / 2;
      const crossing = words.some((word, n) => {
        const last = words[n - 1];
        return (
          last &&
          together(last.from.rect, word.from.rect) !==
            together(last.to.rect, word.to.rect)
        );
      });
      if (!words.length || crossing) return;
      // Nor over the words that go or come beside it: one word would pass
      // through half a sentence on the way to its place.
      const flying = new Set(words.flatMap((word) => [word.old, word.target]));
      const others = [was, now].flatMap((view) =>
        [
          ...view.querySelectorAll<HTMLElement>(
            ".rd-beat .rd-word, .rd-word[data-in]",
          ),
        ].flatMap((el) => (flying.has(el) ? [] : [...el.getClientRects()])),
      );
      const inTheWay = words.some(({ from: { rect: a }, to: { rect: b } }) =>
        others.some(
          (o) =>
            o.right - 2 > Math.min(a.left, b.left) &&
            o.left + 2 < Math.max(a.right, b.right) &&
            o.bottom - 2 > Math.min(a.top, b.top) &&
            o.top + 2 < Math.max(a.bottom, b.bottom),
        ),
      );
      if (inTheWay) return;
      const timing: KeyframeAnimationOptions = {
        duration,
        easing: token(air, "--spring-surface") || "ease-out",
        fill: "both",
      };
      const flights = words.map(({ i, old, target, from, to }) => {
        const copy = document.createElement("span");
        const style = getComputedStyle(target);
        const height = to.rect.height / zoom;
        copy.textContent = target.textContent;
        copy.dataset.w = String(i);
        Object.assign(copy.style, {
          left: `${leftOf(to.rect)}px`,
          top: `${(to.rect.top - box.top) / zoom}px`,
          lineHeight: `${height}px`,
          // A word that is shown scaled is copied at the size it is seen.
          fontSize: `${(parseFloat(style.fontSize) * height) / target.offsetHeight}px`,
          fontFamily: style.fontFamily,
          fontWeight: style.fontWeight,
          direction: style.direction,
        });
        air.append(copy);
        waiting.current.push(old, target);
        const x = leftOf(from.rect) - leftOf(to.rect);
        const y = (from.rect.top - to.rect.top) / zoom;
        const scale = from.rect.height / to.rect.height;
        return copy.animate(
          [
            {
              transform: `translate(${x}px, ${y}px) scale(${scale})`,
              color: from.color,
              textShadow: from.textShadow,
            },
            { transform: "none", color: to.color, textShadow: to.textShadow },
          ],
          timing,
        ).finished;
      });
      waiting.current.forEach((el) => (el.style.visibility = "hidden"));
      const mine = trip.current;
      Promise.all(flights).then(
        () => trip.current === mine && land(),
        // Cut short: whoever did that has already landed them.
        () => {},
      );
    },
    [host, land],
  );
  return { carry, land };
};
