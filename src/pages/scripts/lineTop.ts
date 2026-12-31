/** How far down a text field the line with the character `at` begins, in its
    scrolled content. Lines wrap, so only laying the text out can tell. */
export const lineTop = (el: HTMLTextAreaElement, at: number): number => {
  const css = getComputedStyle(el);
  const copy = document.createElement("div");
  Object.assign(copy.style, {
    position: "absolute",
    top: "0",
    left: "0",
    visibility: "hidden",
    boxSizing: "border-box",
    width: `${el.clientWidth}px`,
    padding: css.padding,
    font: css.font,
    letterSpacing: css.letterSpacing,
    whiteSpace: "pre-wrap",
    overflowWrap: "break-word",
    direction: css.direction,
  });
  // Something on the last line, or it has no height.
  copy.textContent = `${el.value.slice(0, at)}\u200b`;
  // Beside the field, so that both are scaled alike.
  el.after(copy);
  const top =
    copy.scrollHeight -
    parseFloat(css.paddingTop) -
    parseFloat(css.paddingBottom) -
    parseFloat(css.lineHeight);
  copy.remove();
  return Math.max(0, top);
};
