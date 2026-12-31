import { listen } from "@tauri-apps/api/event";

/**
 * For a window that never takes the focus. On macOS WebKit tells such a page
 * nothing of a pointer that only rests on it, so Rust does (`follow_pointer`),
 * and the page gets the events it would have had. What the pointer is over
 * has `data-over`, for css, as `:hover` can't be set from here.
 */
export const followPointer = () => {
  let real = -Infinity;
  /** What the pointer is over, and all that is in. */
  let path: Element[] = [];
  let marked: Element | null = null;
  const seen = (e: Event) => {
    if (e.isTrusted) real = performance.now();
  };
  const go = (to: Element | null, x: number, y: number) => {
    const fire = (type: string, on: Element, other: Element | null) =>
      on.dispatchEvent(
        new PointerEvent(type, {
          bubbles: true,
          composed: true,
          clientX: x,
          clientY: y,
          pointerType: "mouse",
          relatedTarget: other,
        }),
      );
    // It may be gone from the page: then it is what held it that is left.
    const from = path.find((el) => el.isConnected) ?? null;
    if (to === from) return;
    path = [];
    for (let el = to; el; el = el.parentElement) path.push(el);
    marked?.removeAttribute("data-over");
    marked = to?.closest("button") ?? null;
    marked?.setAttribute("data-over", "");
    if (from) fire("pointerout", from, to);
    if (to) fire("pointerover", to, from);
  };
  const off = listen<[number, number] | null>("reader-pointer", (e) => {
    const [x, y] = e.payload ?? [-1, -1];
    // Where the page does hear of the pointer itself, that is enough.
    if (e.payload && performance.now() - real < 500) return;
    go(e.payload && document.elementFromPoint(x, y), x, y);
  });
  window.addEventListener("pointermove", seen, true);
  return () => {
    void off.then((stop) => stop());
    window.removeEventListener("pointermove", seen, true);
    marked?.removeAttribute("data-over");
  };
};
