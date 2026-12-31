import React, {
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import type { ReaderLook, ReaderView, Script } from "@/bindings";
import { beatAt, beatsOf, isUnspaced } from "./beats";
import { drawn, FONTS, kindsOf, measure, type WordKind } from "./look";
import { Swap } from "./Swap";

export type TextProps = {
  script: Script;
  place: number;
  look: ReaderLook;
  onGoTo?: (place: number) => void;
};

const px = (n: number) => `${n}px`;

/** Lengths live on the text itself, so one that is leaving keeps its own. */
const styleOf = (look: ReaderLook, view: ReaderView): React.CSSProperties => {
  const { text, line, lines, column } = measure(look, view);
  return {
    "--text": px(text),
    "--line": px(line),
    // An answer: its first line, the ones after it, and the space between.
    "--first": px(Math.round(text * 1.36)),
    "--rest": px(Math.round(text * 1.06)),
    "--between": px(Math.round(text * 0.32)),
    "--lines": lines,
    width: column,
    fontFamily: FONTS[look.font],
    textAlign: look.centered || view !== "words" ? "center" : "start",
  } as React.CSSProperties;
};

/** Does it without the glide there, its own or that of the words in it. */
const atOnce = (el: HTMLElement, set: () => void) => {
  el.classList.add("rd-still");
  set();
  void el.offsetWidth;
  el.classList.remove("rd-still");
};

/** Runs again once the typeface has arrived, if it hasn't yet. */
const useTypeface = (then: () => void) =>
  useEffect(() => {
    if (document.fonts.status === "loaded") return;
    let current = true;
    void document.fonts.ready.then(() => current && then());
    return () => {
      current = false;
    };
  }, [then]);

type Spot = { x: number; y: number; width: number; height: number };

/** Where a word is on the track, whatever is being moved between the two. */
const placeOn = (track: HTMLElement, word: HTMLElement): Spot => {
  let [x, y] = [0, 0];
  let el: HTMLElement | null = word;
  while (el && el !== track) {
    x += el.offsetLeft;
    y += el.offsetTop;
    el = el.offsetParent as HTMLElement | null;
  }
  // One that breaks over two lines is marked where it starts: its own width
  // and height are those of a box around both parts.
  const [first, more] = word.getClientRects();
  const zoom = track.getBoundingClientRect().width / track.offsetWidth || 1;
  if (word.classList.contains("rd-unspaced")) {
    // Its box is as tall as the line: the letters are what is marked.
    const letters = document.createRange();
    letters.selectNodeContents(word);
    const { top, height } = letters.getBoundingClientRect();
    return {
      x,
      y: y + (top - first.top) / zoom,
      width: word.offsetWidth,
      height: height / zoom,
    };
  }
  return more
    ? { x, y, width: first.width / zoom, height: first.height / zoom }
    : { x, y, width: word.offsetWidth, height: word.offsetHeight };
};

const pen = document.createElement("canvas").getContext("2d");
/** The smallest a long word is made, beside the others and in points. */
const LEAST = 0.6;
const READABLE = 13;

/** Letters that run into each other (see .rd-joined). */
const joined = (text: string) =>
  /\p{sc=Arab}/u.test(text) ? " rd-joined" : "";

/**
 * A word stays on one line, a little smaller where it is wider than the
 * column. One that would become too small to read, like a web address, breaks
 * instead.
 */
const fitOf = (
  text: string,
  size: number,
  weight: number,
  column: number,
  font: ReaderLook["font"],
): { className: string; style?: React.CSSProperties } => {
  const word = `rd-word${joined(text)}`;
  const breaks = `${word} rd-breaks`;
  const whole = isUnspaced(text) ? `${word} rd-unspaced` : word;
  if (text.length * size <= column) return { className: whole };
  let width = text.length * size * 0.61;
  if (pen) {
    pen.font = `${weight} ${size}px ${FONTS[font]}`;
    width = pen.measureText(text).width;
  }
  // A point to spare: measured here, drawn there.
  const by = (column - 1) / width;
  if (by >= 1) return { className: whole };
  if (by < LEAST || size * by < READABLE) return { className: breaks };
  return {
    className: whole,
    style: { fontSize: `min(1em, ${(size * by).toFixed(2)}px)` },
  };
};

/**
 * What marks the word to say: its light, and a line or a box. It glides from
 * word to word; at the end of a line it runs out and another starts on the
 * next, rather than crossing the words between.
 */
const useMark = () => {
  const els = useRef<(HTMLSpanElement | null)[]>([]);
  const on = useRef<{ y: number; which: number } | null>(null);
  // `row` is the line it is on, where that isn't told by its place.
  const move = useCallback(
    (spot: Spot, there: boolean, rtl = false, row = spot.y) => {
      const was = on.current;
      const same = !!was && Math.abs(was.y - row) < 4;
      const which = !was ? 0 : same ? was.which : 1 - was.which;
      const mark = els.current[which];
      const other = els.current[1 - which];
      if (!mark || !other) return;
      const put = () => {
        mark.style.width = px(spot.width);
        mark.style.height = px(spot.height);
        mark.style.translate = `${spot.x}px ${spot.y}px`;
        mark.style.setProperty("--low", rtl ? "0.24em" : "0em");
      };
      if (same) put();
      else {
        // Out at the end of its line, in at the start of the next; the other
        // way round going back.
        const back = !!was && row < was.y;
        const [start, end] = rtl ? ["100% 0", "0 0"] : ["0 0", "100% 0"];
        other.style.transformOrigin = back ? start : end;
        other.style.setProperty("--run", "0");
        atOnce(mark, () => {
          put();
          mark.style.transformOrigin = back ? end : start;
          mark.style.setProperty("--run", was || !there ? "0" : "1");
        });
      }
      mark.style.setProperty("--run", there ? "1" : "0");
      on.current = { y: row, which };
    },
    [],
  );
  const forget = useCallback(() => (on.current = null), []);
  const marks = [0, 1].map((n) => (
    <span
      key={n}
      ref={(el) => {
        els.current[n] = el;
      }}
      className="rd-marker"
      aria-hidden="true"
    />
  ));
  return { move, forget, marks, started: () => !!on.current };
};

/** The word to say: `place`, or the first one shown after it. */
const aimAt = (
  kinds: WordKind[],
  look: Parameters<typeof drawn>[1],
  place: number,
) => {
  let at = place;
  while (at < kinds.length && !drawn(kinds[at], look)) at++;
  return at;
};

const RTL = /[\u0590-\u08ff\ufb1d-\ufdff\ufe70-\ufefc]/;
/** Which way the line a word is in runs: a name or a number in it doesn't
    turn it around. As `dir="auto"` has it, from its first letter. */
const wayOf = (
  { words }: Script,
  kinds: WordKind[],
  look: Parameters<typeof drawn>[1],
  i: number,
) => {
  const line = words[i]?.line;
  let from = i;
  while (from > 0 && words[from - 1].line === line) from--;
  for (let n = from; n < words.length && words[n].line === line; n++) {
    const letter = drawn(kinds[n], look) && words[n].text.match(/\p{L}/u);
    if (letter) return RTL.test(letter[0]) ? "rtl" : "ltr";
  }
  return "ltr";
};

const isRtl = (el: Element) => getComputedStyle(el).direction === "rtl";
const stateOf = (i: number, at: number) =>
  i < at ? "said" : i === at ? "now" : "";

/**
 * The script as running text, a few lines of it in sight. Only the words that
 * change are touched, so an hour-long script moves as lightly as a short one.
 * With `whole`, all of it is in sight (an answer).
 */
export const Lines: React.FC<TextProps & { whole?: boolean }> = ({
  script,
  place,
  look,
  onGoTo,
  whole,
}) => {
  const { line, lines, column, text: size } = measure(look, "words");
  const { show_parts, show_notes, font } = look;
  const track = useRef<HTMLDivElement>(null);
  const spans = useRef<(HTMLSpanElement | null)[]>([]);
  const before = useRef(0);
  const inSight = useRef(new Set<HTMLElement>());
  const { move, forget, marks, started } = useMark();
  const kinds = useMemo(() => kindsOf(script.words), [script]);
  const at = aimAt(kinds, { show_parts, show_notes }, place);

  const follow = useCallback(() => {
    const el = track.current;
    const { words } = script;
    if (!el) return;
    let last = Math.min(at, words.length - 1);
    while (last > 0 && !spans.current[last]) last--;
    const seen = spans.current[last];
    if (!seen) return;
    const spot = placeOn(el, seen);
    const paragraph = seen.parentElement ?? el;
    if (!whole) {
      const rowOf = ({ y, height }: Spot) =>
        Math.round((y + height / 2) / line - 0.5);
      // A long one can run on over the rows after its first.
      const more = (word: HTMLElement, { height }: Spot) =>
        Math.round((word.offsetHeight - height) / line);
      const rows = Math.round(el.offsetHeight / line);
      const row = rowOf(spot);
      // What was just said stays above it, where there is room for that.
      const above = lines < 3 ? 0 : lines < 5 ? 1 : 2;
      const all = Math.min(row, row + more(seen, spot) - lines + 1);
      const top = Math.max(
        0,
        Math.min(Math.max(row - above, all), rows - lines),
      );
      const go = () => (el.style.transform = `translateY(${-top * line}px)`);
      const bottom = top + lines - 1;
      const next = new Map<HTMLElement, { edge: boolean; near: boolean }>();
      const sentence = words[last].sentence;
      const reach = (i: number) => {
        const word = spans.current[i];
        if (!word) return true;
        const at = placeOn(el, word);
        const its = rowOf(at);
        if (its < top || its > bottom) return false;
        // Not half of it, unless it is the one to say.
        if (i !== last && its + more(word, at) > bottom) return false;
        next.set(word, {
          edge: lines > 2 && its === bottom && bottom < rows - 1 && its !== row,
          near: words[i].sentence === sentence,
        });
        return true;
      };
      for (let i = last; i >= 0 && reach(i); i--);
      for (let i = last + 1; i < words.length && reach(i); i++);
      const show = () => {
        for (const word of inSight.current)
          if (!next.has(word)) delete word.dataset.in;
        for (const [word, { edge, near }] of next) {
          word.dataset.in = edge ? "edge" : "yes";
          word.dataset.near = String(near);
        }
        inSight.current = new Set(next.keys());
      };
      if (started()) {
        go();
        show();
      } else atOnce(el, () => (go(), show()));
    } else {
      // An answer taller than its card follows the word to say, with the row
      // after it in sight.
      const block = el.closest<HTMLElement>(".rd-block");
      if (block && block.scrollHeight > block.clientHeight) {
        const [rect] = seen.getClientRects();
        const y = rect.top - block.getBoundingClientRect().top;
        if (y < 0 || y + rect.height * 2.2 > block.clientHeight)
          block.scrollTo({ top: block.scrollTop + y - rect.height * 0.3 });
      }
    }
    move(spot, at < words.length, isRtl(paragraph));
  }, [script, at, line, lines, whole, move, started]);

  useLayoutEffect(() => {
    const [from, to] = [before.current, at].sort((a, b) => a - b);
    for (let i = from; i <= to; i++) {
      const el = spans.current[i];
      if (el) el.dataset.at = stateOf(i, at);
    }
    before.current = at;
    follow();
  }, [at, follow]);
  useTypeface(
    useCallback(() => {
      forget();
      follow();
    }, [forget, follow]),
  );

  const text = useMemo(() => {
    const paragraphs: number[][] = [];
    script.words.forEach((w, i) => {
      if (!drawn(kinds[i], { show_parts, show_notes })) return;
      const last = paragraphs[paragraphs.length - 1];
      if (last && script.words[last[0]].line === w.line) last.push(i);
      else paragraphs.push([i]);
    });
    return paragraphs.map((all, nth) => {
      const part = kinds[all[0]] === "part";
      // As ReaderCard.css has them.
      const type: [number, number] = whole
        ? nth
          ? [size * 0.7, 500]
          : [size * 0.96, 600]
        : part
          ? [size * 0.66, 600]
          : [size, 500];
      return (
        <p key={all[0]} dir="auto" className={part ? "rd-title" : ""}>
          {all.map((i, n) => (
            <React.Fragment key={i}>
              {script.words[i].spaced && n > 0 ? " " : ""}
              <span
                ref={(el) => {
                  spans.current[i] = el;
                }}
                data-w={i}
                data-kind={kinds[i]}
                {...fitOf(script.words[i].text, ...type, column, font)}
                onClick={() => onGoTo?.(i)}
              >
                {script.words[i].text}
              </span>
            </React.Fragment>
          ))}
        </p>
      );
    });
  }, [
    script,
    kinds,
    show_parts,
    show_notes,
    onGoTo,
    column,
    size,
    font,
    whole,
  ]);

  return (
    <div
      className={`rd-text ${whole ? "rd-whole" : "rd-view"}`}
      style={styleOf(look, "words")}
    >
      <div ref={track} className="rd-track">
        {text}
        {marks}
      </div>
    </div>
  );
};

/** One sentence at a time: the next rises in as the last one leaves. */
export const Sentence: React.FC<TextProps> = (props) => {
  const { script, place, look } = props;
  const beats = useMemo(() => beatsOf(script.words), [script]);
  const at = beatAt(beats, place);
  const [last, setLast] = useState({ at, way: 1 });
  if (last.at !== at) setLast({ at, way: at > last.at ? 1 : -1 });
  const beat = beats[at];
  if (!beat) return null;
  return (
    <div className="rd-text rd-one" style={styleOf(look, "sentence")}>
      <Swap id={at} by={14 * last.way}>
        <Beat {...props} {...beat} />
      </Swap>
    </div>
  );
};

/** Smaller until it fits: a long sentence, or large letters. */
const FITS = [1, 0.9, 0.8, 0.7, 0.6, 0.5];

const Beat: React.FC<TextProps & { from: number; to: number }> = ({
  script,
  place,
  look,
  onGoTo,
  from,
  to,
}) => {
  const paragraph = useRef<HTMLParagraphElement>(null);
  const { height, column, text: size } = measure(look, "sentence");
  const { move, forget, marks } = useMark();
  const kinds = useMemo(() => kindsOf(script.words), [script]);
  const at = aimAt(kinds, look, place);
  const fit = useCallback(() => {
    const el = paragraph.current;
    if (!el) return;
    const all = [...el.querySelectorAll<HTMLElement>("[data-w]")];
    for (const span of all) span.style.display = "";
    for (const by of FITS) {
      el.style.setProperty("--fit", String(by));
      if (el.offsetHeight <= height + 1) return;
    }
    // At the largest type on a narrow card a beat can still be taller
    // than the viewport. Keep a readable excerpt around the current word.
    const farthest = all.sort(
      (a, b) =>
        Math.abs(Number(b.dataset.w) - at) - Math.abs(Number(a.dataset.w) - at),
    );
    for (const span of farthest) {
      if (Number(span.dataset.w) === at || el.offsetHeight <= height + 1) break;
      span.style.display = "none";
    }
  }, [height, at]);
  const mark = useCallback(() => {
    const el = paragraph.current;
    if (!el) return;
    const all = [...el.querySelectorAll<HTMLElement>("[data-w]")].filter(
      (w) => w.style.display !== "none",
    );
    const word = all.find((w) => Number(w.dataset.w) >= at);
    const seen = word ?? all[all.length - 1];
    if (seen) move(placeOn(el, seen), !!word, isRtl(el));
  }, [at, move]);
  useLayoutEffect(fit, [fit, script, from, to]);
  useLayoutEffect(mark, [mark]);
  useTypeface(
    useCallback(() => {
      fit();
      forget();
      mark();
    }, [fit, forget, mark]),
  );
  return (
    <p
      ref={paragraph}
      className="rd-beat"
      dir={wayOf(script, kinds, look, from)}
    >
      {script.words.slice(from, to).map((w, k) => {
        const i = from + k;
        return (
          drawn(kinds[i], look) && (
            <React.Fragment key={i}>
              {w.spaced && k > 0 ? " " : ""}
              <span
                data-w={i}
                data-kind={kinds[i]}
                data-at={stateOf(i, at)}
                {...fitOf(w.text, size, 500, column, look.font)}
                onClick={() => onGoTo?.(i)}
              >
                {w.text}
              </span>
            </React.Fragment>
          )
        );
      })}
      {marks}
    </p>
  );
};

/** How large its neighbours are beside the word to say. */
const BESIDE = 0.42;

/**
 * One word at a time, large, the last and the next faint beside it. The next
 * grows into the middle as the last one steps aside.
 */
export const OneWord: React.FC<TextProps> = ({
  script,
  place,
  look,
  onGoTo,
}) => {
  const { text, column } = measure(look, "word");
  const { show_parts, show_notes } = look;
  const { move, marks, started } = useMark();
  const box = useRef<HTMLDivElement>(null);
  const placed = useRef(new WeakSet<Element>());
  const kinds = useMemo(() => kindsOf(script.words), [script]);
  const shown = useMemo(
    () =>
      kinds.flatMap((kind, i) =>
        drawn(kind, { show_parts, show_notes }) ? [i] : [],
      ),
    [kinds, show_parts, show_notes],
  );
  const found = shown.findIndex((i) => i >= place);
  const middle = found < 0 ? shown.length - 1 : found;
  const radius = look.show_neighbours ? 2 : 0;
  const start = Math.max(0, middle - radius);
  const near = shown.slice(start, middle + radius + 1);
  const way = wayOf(script, kinds, look, shown[middle]);

  const arrange = useCallback(() => {
    const el = box.current;
    if (!el) return;
    const words = [...el.querySelectorAll<HTMLElement>("[data-w]")];
    const at = words.findIndex((w) => w.dataset.off === "0");
    if (at < 0) return;
    const wide = words.map((w) => w.offsetWidth);
    const main = Math.min(1, column / wide[at]);
    const small = Math.min(0.8, Math.max(BESIDE, 13 / text));
    const flip = way === "rtl" ? -1 : 1;
    const gap = text * 0.42;
    const put = (n: number, x: number, scale: number) => {
      const word = words[n];
      const set = () => {
        word.style.transform = `translateX(-50%) translateX(${x * flip}px) scale(${scale})`;
      };
      if (placed.current.has(word)) set();
      else {
        atOnce(word, set);
        placed.current.add(word);
      }
      word.dataset.in = Math.abs(Number(word.dataset.off)) < 2 ? "yes" : "";
    };
    put(at, 0, main);
    for (const way of [-1, 1]) {
      let edge = (wide[at] * main) / 2;
      for (let n = at + way; words[n]; n += way) {
        const half = (wide[n] * small) / 2;
        put(n, way * (edge + gap + half), small);
        edge += gap + half * 2;
      }
    }
    const { offsetTop: y, offsetHeight: height } = words[at];
    const width = wide[at] * main;
    // Close under a word made smaller too: they grow from 66% of their height
    // (ReaderCard.css).
    const spot = {
      x: (el.offsetWidth - width) / 2,
      y: y + height * 0.66 * (1 - main),
      width,
      height: height * main,
    };
    move(spot, found >= 0, way === "rtl", y);
  }, [column, text, found, way, move]);
  useLayoutEffect(() => {
    // The first ones are simply there: only then can they be flown to.
    if (box.current && !started()) atOnce(box.current, arrange);
    else arrange();
  });
  useTypeface(arrange);

  return (
    <div className="rd-text rd-alone" style={styleOf(look, "word")}>
      <div ref={box} className="rd-reel" dir={way}>
        {near.map((i, n) => (
          <span
            key={i}
            data-w={i}
            data-off={start + n - middle}
            data-kind={kinds[i]}
            data-at={found < 0 ? "said" : stateOf(i, shown[middle])}
            className={`rd-word${joined(script.words[i].text)}`}
            onClick={() => onGoTo?.(i)}
          >
            {script.words[i].text}
          </span>
        ))}
        {marks}
      </div>
    </div>
  );
};
