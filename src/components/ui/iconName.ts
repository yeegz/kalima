/** What can be an icon on its own: pressed, picked, or a sign with a name. */
export const TIPPED =
  'button, a, [role="button"], [role="tab"], [role="radio"], [role="menuitem"], [role="img"][aria-label], img[alt]:not([alt=""])';

const LARGEST = 64;

/** The name to show for it, or nothing where it has words, or its own tip. */
export const iconName = (el: HTMLElement): string => {
  // A switch has its name beside it.
  if (el.closest('[data-tip], [role="switch"]')) return "";
  if ((el.innerText ?? el.textContent ?? "").trim()) return "";
  const name = (
    el.getAttribute("aria-label") ||
    el.getAttribute("title") ||
    el.getAttribute("alt") ||
    ""
  ).trim();
  // A whole card that can be pressed, or a tick box with its line beside it.
  const large = el.offsetWidth > LARGEST && el.offsetHeight > LARGEST;
  const beside = el.parentElement?.innerText ?? "";
  return large || beside.includes(name) ? "" : name;
};
