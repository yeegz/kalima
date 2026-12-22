import React, { useEffect, useState } from "react";

/**
 * Which part of a long page is at the top of the window. Parts carry
 * `data-part` with their number; the last one counts once the end is reached.
 */
export const useReading = (
  root: React.RefObject<HTMLElement>,
  on: boolean,
  changes: unknown,
): number => {
  const [reading, setReading] = useState(0);
  useEffect(() => {
    const page = root.current?.closest(".page");
    if (!page || !on) return;
    let frame = 0;
    const look = () => {
      frame = 0;
      const edge = page.getBoundingClientRect().top + 140;
      let now = 0;
      const parts = [
        ...(root.current?.querySelectorAll<HTMLElement>("[data-part]") ?? []),
      ];
      for (const part of parts)
        if (part.getBoundingClientRect().top <= edge)
          now = Number(part.dataset.part);
      const end =
        page.scrollTop > 0 &&
        page.scrollHeight - page.scrollTop - page.clientHeight < 4;
      setReading(
        end ? Number(parts[parts.length - 1]?.dataset.part ?? now) : now,
      );
    };
    const onScroll = () => {
      if (!frame) frame = requestAnimationFrame(look);
    };
    look();
    page.addEventListener("scroll", onScroll, { passive: true });
    return () => {
      cancelAnimationFrame(frame);
      page.removeEventListener("scroll", onScroll);
    };
  }, [root, on, changes]);
  return reading;
};
