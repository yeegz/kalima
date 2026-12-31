import type { DocLine } from "@/bindings";

/** Loaded with the first PDF: most people never open one here. */
const load = async () => {
  // The build for older browsers: macOS 13's web view is one.
  const pdfjs = await import("pdfjs-dist/legacy/build/pdf.mjs");
  pdfjs.GlobalWorkerOptions.workerSrc = new URL(
    "pdfjs-dist/legacy/build/pdf.worker.min.mjs",
    import.meta.url,
  ).toString();
  return pdfjs;
};

/** What pdf.js asks for by name. Many Chinese, Japanese and Korean PDFs have
    no readable text without these tables. */
class Tables {
  async fetch({ kind, filename }: { kind: string; filename: string }) {
    const all = import.meta.glob<string>(
      "../../../node_modules/pdfjs-dist/cmaps/*.bcmap",
      { query: "?url&no-inline", import: "default", eager: true },
    );
    const url = all[`../../../node_modules/pdfjs-dist/cmaps/${filename}`];
    // Its fonts and colours are only for drawing the page.
    if (kind !== "cMapUrl" || !url) throw new Error(`No ${filename}`);
    return new Uint8Array(await (await fetch(url)).arrayBuffer());
  }
}

/** A few words at one place on the page, `x` from the left, `y` from below. */
type Piece = {
  str: string;
  x: number;
  y: number;
  width: number;
  size: number;
  bold?: boolean;
};

/** Which way text runs on the page as it is stored, in quarter turns. */
const RIGHT = [
  [1, 0],
  [0, 1],
  [-1, 0],
  [0, -1],
];
type Placed = Piece & { turn: number };
const turnOf = (a: number, b: number) =>
  Math.round(Math.atan2(b, a) / (Math.PI / 2)) & 3;

/** A page that is shown turned has its text stored along its height. This
    turns it by the direction most of its letters run in, with its width. */
const upright = (pieces: Placed[], [x0, y0, x1, y1]: number[]) => {
  const letters = [0, 0, 0, 0];
  for (const p of pieces) letters[p.turn] += p.str.trim().length;
  const [x, y] = RIGHT[letters.indexOf(Math.max(...letters))];
  return {
    pieces: pieces.map((p) => ({
      ...p,
      x: p.x * x + p.y * y,
      y: p.y * x - p.x * y,
    })),
    width: (x0 + x1) * x + (y0 + y1) * y,
  };
};

/** Pieces side by side, with no wide space between them. */
type Part = {
  pieces: Piece[];
  y: number;
  size: number;
  x0: number;
  x1: number;
};

/** Letters as they are shaped at one place in a word, as the letters. */
const whole = (shaped: string) => shaped.normalize("NFKC");
const RTL =
  /[\u0590-\u05ff\u0620-\u065f\u066e-\u06ef\u06fa-\u08ff\ufb1d-\ufdff\ufe70-\ufefc]/;
const LETTER = /\p{L}/u;
const WORD = /[\p{L}\p{N}]/u;
const HAN = /[\u2e80-\u30ff\u3400-\u9fff\uf900-\ufaff\uff00-\uffef]/;

const count = (text: string, what: RegExp) =>
  text.match(new RegExp(what, "gu"))?.length ?? 0;

/** `Math.min(...all)` can't take the lines of a very long page. */
const least = (all: number[]) => all.reduce((a, b) => Math.min(a, b), Infinity);
const most = (all: number[]) => all.reduce((a, b) => Math.max(a, b), -Infinity);

/** The size of most of the letters: not of a large first one, or a small
    number after a word. */
const sizeOf = (pieces: Piece[]) => {
  const sizes = new Map<number, number>();
  for (const p of pieces) {
    const n = p.str.trim().length;
    if (n) sizes.set(p.size, (sizes.get(p.size) ?? 0) + n);
  }
  return [...sizes].sort((a, b) => b[1] - a[1])[0]?.[0] ?? 0;
};

const apart = (a: { x0: number; x1: number }, b: { x0: number; x1: number }) =>
  Math.max(a.x0, b.x0) - Math.min(a.x1, b.x1);
const span = (p: Piece) => ({ x0: p.x, x1: p.x + p.width });
const level = (
  a: { y: number; size: number },
  b: { y: number; size: number },
) => Math.abs(a.y - b.y) < Math.max(a.size, b.size) * 0.5;

const partsOf = (pieces: Piece[]) => {
  const parts: Part[] = [];
  for (const p of pieces) {
    const part = parts[parts.length - 1];
    const at = span(p);
    if (part && level(part, p) && apart(part, at) < Math.max(p.size, 1) * 1.5) {
      part.pieces.push(p);
      if (!p.str.trim()) continue;
      part.x0 = Math.min(part.x0, at.x0);
      part.x1 = Math.max(part.x1, at.x1);
      part.size = Math.max(part.size, p.size);
    } else if (p.str.trim()) {
      parts.push({ pieces: [p], y: p.y, size: p.size, ...at });
    }
  }
  return parts;
};

/** Where the space between two columns ends, if the page has two. */
const secondColumn = (parts: Part[]) => {
  const left = least(parts.map((p) => p.x0));
  const wide = most(parts.map((p) => p.x1)) - left;
  let best: { x: number; across: number } | undefined;
  for (const x of new Set(parts.map((p) => Math.floor(p.x0)))) {
    if (x < left + wide * 0.3 || x > left + wide * 0.7) continue;
    const a = parts.filter((p) => p.x1 <= x);
    const b = parts.filter((p) => p.x0 >= x);
    const across = parts.length - a.length - b.length;
    // Lines of text, and not a table's cells or dates beside a list.
    const text = (side: Part[]) =>
      side.length >= 5 &&
      side.filter((p) => p.x1 - p.x0 > wide * 0.3).length > side.length / 2;
    if (across > parts.length * 0.25 || !text(a) || !text(b)) continue;
    if (!best || across < best.across) best = { x, across };
  }
  return best?.x;
};

/** Which column a part is in; 0 is across both. */
const sideOf = (p: Part, second: number | undefined) =>
  second === undefined ? 0 : p.x1 <= second ? 1 : p.x0 >= second ? 2 : 0;

/** The left column and then the right one, where a file has them line by
    line across the page. */
const byColumn = (parts: Part[], second: number | undefined) => {
  const sides = parts.map((p) => sideOf(p, second));
  const back = sides.filter((s, i) => i && s === 1 && sides[i - 1] === 2);
  if (back.length < 3) return parts;
  // A centred folio may fall just inside one column. Keep isolated
  // lines outside both columns at the page edge for header removal.
  const top = [1, 2].map((side) =>
    most(parts.filter((_, i) => sides[i] === side).map((p) => p.y)),
  );
  const bottom = [1, 2].map((side) =>
    least(parts.filter((_, i) => sides[i] === side).map((p) => p.y)),
  );
  parts.forEach((p, i) => {
    if (
      (p.y > Math.min(...top) + 2 * p.size ||
        p.y < Math.max(...bottom) - 2 * p.size) &&
      p.x1 - p.x0 < p.size * 12 &&
      p.pieces.some(({ str }) => /\p{N}/u.test(str))
    )
      sides[i] = 0;
  });
  const across = parts.filter((_, i) => !sides[i]).map((p) => p.y);
  // Above how many of the lines across the page it is.
  const band = (p: Part) => across.filter((y) => y >= p.y).length;
  return parts
    .map((p, i) => ({ p, side: sides[i], band: band(p) }))
    .sort((a, b) => a.band - b.band || a.side - b.side || b.p.y - a.p.y)
    .map(({ p }) => p);
};

/** Marks from another font, drawn into a space in the middle of a piece, put
    back in there. */
const withMarks = (pieces: Piece[]) => {
  const out = pieces.filter((p) => p.str).map((p) => ({ ...p }));
  return out.filter((p) => {
    if (!/^\p{P}+$/u.test(p.str)) return true;
    const right = p.x + p.width;
    const around = out.find(
      (o) => o.x < p.x && right < o.x + o.width && RTL.test(o.str),
    );
    if (!around) return true;
    const { str, x, width } = around;
    const at = ((x + width - right) / width) * str.length;
    const spaces = [...str.matchAll(/ /g)].map((m) => m.index);
    const space = spaces.sort((a, b) => Math.abs(a - at) - Math.abs(b - at))[0];
    if (space === undefined) return true;
    const to = space + (/^\p{Ps}/u.test(p.str) ? 1 : 0);
    around.str = str.slice(0, to) + p.str + str.slice(to);
    return false;
  });
};

/** A line's pieces in the order they are read. */
const inOrder = (pieces: Piece[], rtl: boolean) => {
  if (!rtl && !pieces.some((p) => RTL.test(p.str))) return pieces;
  const against = (p: Piece) =>
    RTL.test(p.str) ? !rtl : WORD.test(p.str) ? rtl : undefined;
  const out = withMarks(pieces).sort((a, b) =>
    rtl ? b.x + b.width - a.x - a.width : a.x - b.x,
  );
  // Words of the other direction among them run the other way.
  for (let i = 0; i < out.length; i++) {
    if (!against(out[i])) continue;
    let end = i;
    for (let j = i; j < out.length && against(out[j]) !== false; j++) {
      if (against(out[j])) end = j;
    }
    out.splice(i, end - i + 1, ...out.slice(i, end + 1).reverse());
    // "!Two words" is how "Two words!" looks from the left; ".pdf" is a name.
    const mark = /^[.,:;!?]+(?=\p{Script=Latin})/u.exec(out[i].str)?.[0];
    if (rtl && mark && !/^\.([a-z]{2,4}|NET)$/.test(out[i].str)) {
      out[i].str = out[i].str.slice(mark.length);
      out[end].str = out[end].str.trimEnd() + mark;
    }
    i = end;
  }
  if (rtl) {
    for (const p of out.filter((p) => !WORD.test(p.str))) {
      p.str = [...p.str].reverse().join("");
    }
  }
  return out;
};

const textOf = (pieces: Piece[], rtl: boolean) => {
  let text = "";
  pieces.forEach((p, i) => {
    const before = pieces[i - 1];
    const space =
      before &&
      !/\s$/.test(text) &&
      !/^\s/.test(p.str) &&
      apart(span(before), span(p)) > Math.max(p.size, 1) * 0.25;
    text += space ? ` ${p.str}` : p.str;
  });
  if (!rtl) return text.trim();
  return (
    text
      // Between two fonts a space may be seen where there is none.
      .replace(/ +(?=[.,:،؛؟!]( |$))/g, "")
      // Brackets may be given as they look, and from the right that is turned.
      .replace(/(^| )[)(](?=\S)/g, "$1(")
      .replace(/(\S)[)(](?=[ .,:،؛؟!]|$)/g, "$1)")
      .trim()
  );
};

/** One page's pieces of text, put together into its lines from the top. */
export const linesOf = (pieces: Piece[], pageWidth = 0): DocLine[] => {
  const page = pieces.map((p) => p.str).join("");
  const mostlyRtl = count(page, RTL) * 2 > count(page, LETTER);
  const all = partsOf(pieces);
  const second = secondColumn(all);
  const joined: { pieces: Piece[]; side: number; y: number; size: number }[] =
    [];
  for (const part of byColumn(all, second)) {
    const line = joined[joined.length - 1];
    const side = sideOf(part, second);
    if (line && level(line, part) && line.side === side) {
      line.pieces.push(...part.pieces);
      line.size = Math.max(line.size, part.size);
    } else {
      joined.push({
        pieces: [...part.pieces],
        side,
        y: part.y,
        size: part.size,
      });
    }
  }
  const left = least(all.map((p) => p.x0));
  const right = most(all.map((p) => p.x1));
  const lines = joined.map(({ pieces: own, side, y }) => {
    const str = own.map((p) => p.str).join("");
    const shown = own.filter((p) => p.str.trim());
    const x0 = Math.min(...shown.map((p) => p.x));
    const x1 = Math.max(...shown.map((p) => p.x + p.width));
    const size = sizeOf(own);
    const share = count(str, RTL) / Math.max(count(str, LETTER), 1);
    // A line of both starts at the side where it is even with the others.
    const [atLeft, atRight] = [x0 - left < size, right - x1 < size];
    const rtl =
      share > 0.7 ||
      (atLeft === atRight
        ? share > 0 && mostlyRtl
        : atRight && (share > 0 || mostlyRtl));
    return {
      text: textOf(inOrder(own, rtl), rtl),
      side,
      y,
      size,
      bold: shown.every((p) => p.bold),
      rtl,
      // Along the line, from the side where it is read from.
      start: rtl ? pageWidth - x1 : x0,
      end: rtl ? pageWidth - x0 : x1,
    };
  });
  type Line = (typeof lines)[number];
  const alike = (a: Line, b: Line) =>
    Math.abs(a.size - b.size) <= Math.max(a.size, b.size) * 0.1;

  const steps = lines
    .slice(1)
    .map((l, i) => lines[i].y - l.y)
    .filter((d) => d > 0)
    .sort((a, b) => a - b);
  // The step from line to line inside a paragraph is the most usual one.
  const usual = steps[Math.floor(steps.length * 0.3)] ?? 0;
  const sizes = lines.map((l) => l.size).sort((a, b) => a - b);
  const common = sizes[Math.floor(sizes.length / 2)];
  // Large letters have more space between their lines.
  const step = (l: Line) => usual * 1.3 * Math.max(1, l.size / common);

  const cased = lines.some((l) => /\p{Lu}/u.test(l.text));
  const goesOn = (l?: Line) => !!l && /^\p{Ll}/u.test(l.text);
  const goingOn = new Set(lines.filter((_, i) => goesOn(lines[i + 1])));
  const margin = least(lines.map((l) => l.start));
  const edges = new Map<string, number>();
  /** Where a full line ends, by the lines like this one. */
  const edge = (l: Line) => {
    const kind = `${l.side} ${l.rtl} ${l.size}`;
    const known = edges.get(kind);
    if (known !== undefined) return known;
    const like = lines.filter(
      (o) => o.side === l.side && o.rtl === l.rtl && alike(o, l),
    );
    const far = most(like.map((o) => o.end));
    const near = like.filter((o) => far - o.end < l.size * 2);
    // When no line goes on in the next, the longest may be short as well.
    const full = cased ? like.some((o) => goingOn.has(o)) : near.length > 2;
    const end = full || l.side ? far : Math.max(far, pageWidth - margin);
    edges.set(kind, end);
    return end;
  };
  /** The line had room for the word after it, so it was ended on purpose. */
  const ended = (l: Line, next: Line) => {
    if (goesOn(next) || /\p{L}[-\u00ad]$/u.test(l.text)) return false;
    const word = HAN.test(next.text[0]) ? 1 : next.text.split(" ")[0].length;
    const wide = ((next.end - next.start) * word) / next.text.length;
    return edge(l) - l.end > wide + l.size;
  };
  // Books start a paragraph a little further in, with no space above it.
  const indented = new Set<number>();
  lines.forEach((l, i) => {
    const [before, next] = [lines[i - 1], lines[i + 1]];
    if (!before || !next || !alike(l, next) || l.side !== next.side) return;
    // What goes on from "2. " is further in too.
    if (goesOn(l) || /^[^\p{L}\s]{1,4}\s/u.test(before.text)) return;
    const further = (l.start - next.start) / l.size;
    const goes = further > 0.8 && further < 5 && l.y - next.y <= step(l);
    const from = indented.has(i - 1) ? l.start : next.start;
    if (goes && Math.abs(before.start - from) < 1) indented.add(i);
  });
  const gaps = lines.map((l, i) => {
    const before = lines[i - 1];
    if (!before) return false;
    return (
      // A step back up is the next column, which goes on with the text.
      before.y - l.y > step(l) ||
      !alike(before, l) ||
      indented.has(i) ||
      ended(before, l)
    );
  });

  // Bold lines on their own are headings that are no larger than the text.
  const titles = new Set<number>();
  if (lines.filter((l) => l.bold).length * 2 < lines.length) {
    for (let i = 0; i < lines.length; i++) {
      let end = i;
      while (lines[end]?.bold && (end === i || !gaps[end])) end++;
      if (end === i) continue;
      const own = (!i || gaps[i]) && (end === lines.length || gaps[end]);
      if (own && end - i <= 2 && !/[.:,;]$/.test(lines[end - 1].text)) {
        for (let j = i; j < end; j++) titles.add(j);
      }
      i = end - 1;
    }
  }
  return lines.map(({ text, size }, i) => ({
    text,
    size: titles.has(i) ? size * 1.2 : size,
    gap: gaps[i],
  }));
};

/** Letters drawn as one, like the لا of Arabic, come out of pdf.js back to
    front. The page's `glyphs`, each with its own letters, say which ones. */
export const mendRtl = (texts: string[], glyphs: string[]): string[] => {
  const lettersOf = (text: string) => [...text].filter((c) => RTL.test(c));
  const drawn = glyphs
    .map((g) => lettersOf(g.replace(/[\ufb1d-\ufe7f]/g, whole)))
    .filter((g) => g.length);
  if (drawn.every((g) => g.length === 1)) return texts;
  const page = drawn.flat().join("");
  const starts: number[] = [];
  let at = 0;
  for (const g of drawn) {
    starts.push(at);
    at += g.join("").length;
  }
  let from = 0;
  let first = 0;
  return texts.map(
    (text) =>
      // Numbers and Latin words cut a text into parts that were turned alone
      // or, in a text that is mostly Arabic, together.
      turned(text) ??
      text.replace(/[^\p{Script=Latin}]+/gu, (t) => turned(t) ?? t),
  );

  function turned(text: string): string | undefined {
    const letters = lettersOf(text);
    if (!letters.length) return text;
    const found = page.indexOf([...letters].reverse().join(""), from);
    if (found < 0) return undefined;
    while (starts[first] < found) first++;
    if (starts[first] !== found) return undefined;
    const own: string[][] = [];
    for (let n = 0; n < letters.length; n += drawn[first++].length) {
      own.unshift(drawn[first]);
    }
    from = found + letters.join("").length;
    const right = own.flat();
    let i = 0;
    return [...text].map((c) => (RTL.test(c) ? right[i++] : c)).join("");
  }
};

/** Chinese characters that some fonts give as the radicals they look like. */
const RADICALS =
  "⺟母⺠民⻄西⻅见⻆角⻉贝⻋车⻓长⻔门⻘青⻙韦⻚页⻛风⻜飞⻝食⻢马⻣骨⻤鬼⻥鱼⻦鸟⻧卤⻨麦⻩黄⻬齐⻮齿⻰龙⻳龟";
const plain = (text: string, persian: boolean) =>
  text
    .replace(/[\u2e80-\u2fd5]/g, (c) => {
      const at = RADICALS.indexOf(c);
      return at < 0 ? whole(c) : RADICALS[at + 1];
    })
    .replace(/[\ufb50-\ufdfb\ufe70-\ufefc]/g, whole)
    // Shapes that fonts share between Arabic and Persian or Urdu.
    .replace(/[یھ]/g, (c) => (persian ? c : c === "ی" ? "ي" : "ه"));

/** Far more than anyone reads aloud: a small file can unpack to gigabytes. */
export const MOST = { pages: 1000, letters: 1_200_000 };

/** A PDF's text, line by line. Nothing for a scan, which is only pictures.
    Throws `too_big` for one past `MOST`. */
export const readPdf = async (
  base64: string,
  limit = MOST,
): Promise<DocLine[][]> => {
  const pdfjs = await load();
  const file = atob(base64);
  const data = new Uint8Array(file.length);
  for (let i = 0; i < data.length; i++) data[i] = file.charCodeAt(i);
  const task = pdfjs.getDocument({
    data,
    BinaryDataFactory: Tables,
    useWorkerFetch: false,
    // The names of the fonts, and none of the pictures.
    fontExtraProperties: true,
    maxImageSize: 0,
  });
  try {
    const doc = await task.promise;
    if (doc.numPages > limit.pages) throw new Error("too_big");
    const pages: DocLine[][] = [];
    let letters = 0;
    for (let n = 1; n <= doc.numPages; n++) {
      const page = await doc.getPage(n);
      const items: { str: string; fontName: string; at: Placed }[] = [];
      const reader = page.streamTextContent().getReader();
      for (;;) {
        const { done, value } = await reader.read();
        if (done) break;
        for (const item of value.items) {
          if (!("str" in item)) continue;
          letters += item.str.length;
          if (letters > limit.letters) throw new Error("too_big");
          const [a, b, c, d, x, y] = item.transform as number[];
          const { str, fontName, width } = item;
          const size = Math.hypot(c, d);
          const at = { str, x, y, width, size, turn: turnOf(a, b) };
          items.push({ str, fontName, at });
        }
      }
      if (!items.some((i) => i.str.trim())) {
        pages.push([]);
        continue;
      }
      // Drawing the page is what loads its fonts.
      const { fnArray, argsArray } = await page.getOperatorList();
      const bold = (font: string) =>
        page.commonObjs.has(font) &&
        /bold|black|heavy|demi/i.test(page.commonObjs.get(font).name ?? "");
      let texts = items.map((i) => i.str);
      if (texts.some((t) => RTL.test(t))) {
        const glyphs = fnArray.flatMap((fn, i) =>
          fn === pdfjs.OPS.showText
            ? (argsArray[i][0] as { unicode?: string }[]).map(
                (g) => g?.unicode ?? "",
              )
            : [],
        );
        texts = mendRtl(texts, glyphs);
      }
      // Letters that Arabic doesn't have.
      const persian = texts.some((t) => /[پچژگکٹڈڑں]/.test(whole(t)));
      const pieces = items.map(({ at, fontName }, i) => ({
        ...at,
        str: plain(texts[i], persian),
        bold: bold(fontName),
      }));
      const shown = upright(pieces, page.view);
      pages.push(linesOf(shown.pieces, shown.width));
      page.cleanup();
    }
    return pages;
  } finally {
    await task.destroy();
  }
};
