import { canMove, moveSection, sectionsOf, spokenWords } from "./outline";
import { problemOf } from "./importScripts";
import { linesOf, mendRtl, readPdf } from "./pdf";
import { runningId } from "./running";

const check = (name: string, ok: boolean) => {
  if (!ok) throw new Error(name);
  console.log(`ok ${name}`);
};
const text = "Hello.\n\n# One\n\nFirst part.\n\n# Two\n\nSecond [slow] part.";
check(
  "sections",
  sectionsOf(text)
    .map((s) => s.title)
    .join() === ",One,Two",
);
check(
  "a section moves with its text",
  moveSection(text, 2, -1) ===
    "Hello.\n\n# Two\n\nSecond [slow] part.\n\n# One\n\nFirst part.",
);
check("the last can't move down", moveSection(text, 2, 1) === text);
check(
  "what comes before the first heading stays first",
  moveSection(text, 0, 1) === text && moveSection(text, 1, -1) === text,
);
const parts = sectionsOf(text);
check(
  "only parts that can move have a way to",
  [0, 1, 2]
    .map((i) => `${+canMove(parts, i, -1)}${+canMove(parts, i, 1)}`)
    .join() === "00,01,10",
);
check(
  "a script that starts with a heading can move its first part",
  moveSection("# One\n\nA.\n\n# Two\n\nB.", 0, 1) ===
    "# Two\n\nB.\n\n# One\n\nA.",
);
check(
  "the script that is read out is known while it is open",
  runningId({ open: true, closing: false, id: "a" }) === "a" &&
    runningId({ open: true, closing: true, id: "a" }) === null &&
    runningId({ open: false, closing: false, id: null }) === null,
);
const alike = "# Questions from investors\n\n# Same\n\n# Same\n\n# Questions";
check(
  "a part is found at its own place",
  sectionsOf(alike)
    .map((s) => s.start)
    .join() === `0,28,36,${alike.lastIndexOf("# Questions")}`,
);
check("notes and headings aren't spoken", spokenWords(text) === 5);

/** A line of text at a place on the page, half its height wide a letter. */
const at = (str: string, x: number, y: number, size = 10, bold = false) => ({
  str,
  x,
  y,
  size,
  bold,
  width: (str.length * size) / 2,
});
const textsOf = (lines: { text: string }[]) =>
  lines.map((l) => l.text).join("|");
const gapsOf = (lines: { gap: boolean }[]) =>
  lines.map((l) => (l.gap ? "g" : "-")).join("");

const lines = linesOf([
  at("Title", 50, 700, 20),
  at("First ", 50, 660),
  at("line", 80, 660),
  at("second line", 50, 646),
  at("third line", 50, 632),
  at("new paragraph", 50, 606),
  at("its end", 50, 592),
]);
check("pieces of a line join", lines[1].text === "First line");
check("paragraphs are told apart", gapsOf(lines) === "-g--g-");

const long = "a line of a paragraph that is as long as they get";
check(
  "a line with room for the next word was ended on purpose",
  gapsOf(
    linesOf([
      at("Open the door", 50, 700),
      at("Then go in and sit down with the others, and take", 50, 686),
      at("a book", 50, 672),
      at("Wait", 50, 658),
    ]),
  ) === "-g-g",
);
check(
  "a paragraph can start further in",
  gapsOf(
    linesOf([
      at(`A${long}`, 50, 700),
      at(long, 50, 686),
      at(`Then ${long}`.slice(0, 48), 65, 672),
      at(long, 50, 658),
    ]),
  ) === "--g-",
);

const columns = [0, 1, 2, 3, 4, 5].flatMap((n) => [
  at(`left ${n} goes on and on here`, 50, 700 - n * 14),
  at(`right ${n} goes on and on here`, 300, 700 - n * 14),
]);
check(
  "two columns are read one after the other",
  linesOf(columns)
    .map((l) => l.text.slice(0, 1))
    .join("") === "llllllrrrrrr",
);
check(
  "a centred page number stays after both columns",
  linesOf([...columns, at("1", 275, 25)]).pop()?.text === "1",
);
check(
  "a date at the end of the line stays on it",
  textsOf(linesOf([at("Designer", 50, 700), at("2021", 480, 700)])) ===
    "Designer 2021",
);

const bold = linesOf([
  at("Experience", 50, 700, 10, true),
  at("I drew things for the railway, and they are still in", 50, 680),
  at("use.", 50, 666),
]);
check("a bold line is a heading", bold[0].size > bold[1].size * 1.15);
const raised = linesOf([
  at("O", 50, 700, 30),
  at("nce there was a harbour by the sea", 66, 700),
]);
check("a large first letter is not a heading", raised[0].size === 10);

check(
  "a line is read from the right, and numbers in it from the left",
  textsOf(
    linesOf(
      [
        at("تاجرا", 50, 700),
        at(" ", 75, 700),
        at("macOS", 80, 700),
        at(" ", 105, 700),
        at("15", 110, 700),
        at(" ", 120, 700),
        at("كان عددهم", 125, 700),
      ],
      220,
    ),
  ) === "كان عددهم macOS 15 تاجرا",
);
check(
  "a mark goes behind the word it ends",
  textsOf(linesOf([at("!Word", 50, 700), at("مرحبا بكم", 80, 700)], 175)) ===
    "مرحبا بكم Word!",
);
// Drawn from the left: ة ن ي د م ل ا, and لا as one.
check(
  "letters drawn as one are put right",
  mendRtl(["ال المدينة"], ["ة", "ن", "ي", "د", "م", "ل", "ا", " ", "لا"])[0] ===
    "لا المدينة",
);
check(
  "Arabic without them is left alone",
  mendRtl(["المدينة"], ["ة", "ن", "ي", "د", "م", "ل", "ا"])[0] === "المدينة",
);

/** The smallest PDF, without the index a reader can do without. */
const pdf = (says: string, pages = 1, extra = "") => {
  const text = `BT /F 12 Tf 50 700 Td (${says}) Tj ET`;
  const ids = Array.from({ length: pages }, (_, n) => n + 4);
  return btoa(`%PDF-1.4
1 0 obj <</Type/Catalog/Pages 2 0 R>> endobj
2 0 obj <</Type/Pages/Count ${pages}/Kids[${ids.map((n) => `${n} 0 R`).join(" ")}]
/MediaBox[0 0 600 800]
/Resources<</Font<</F<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>>>>>>> endobj
3 0 obj <</Length ${text.length}>> stream
${text}
endstream endobj
${ids.map((n) => `${n} 0 obj <</Type/Page/Parent 2 0 R/Contents 3 0 R>> endobj`).join("\n")}
trailer <</Root 1 0 R${extra}>>`);
};
/** What stops a PDF from being read, as the notice names it. */
const stopped = (file: string, most?: { pages: number; letters: number }) =>
  readPdf(file, most).then(() => "read", problemOf);

// Here there is no web worker for pdf.js, so it is given the code.
const worker = "pdfjs-dist/legacy/build/pdf.worker.min.mjs";
Object.assign(globalThis, { pdfjsWorker: await import(worker) });
console.warn = () => {};
console.log = ((log) => (line: string) => {
  if (!line.startsWith("Warning:")) log(line);
})(console.log);

check("a PDF is read", (await readPdf(pdf("Hello")))[0][0].text === "Hello");
check(
  "a page with nothing on it is empty",
  !(await readPdf(pdf("")))[0].length,
);

/** The same page, stored turned by so many quarters. */
const turnedPdf = (turn: number) => {
  const lines: [string, number, number, number][] = [
    ["What we saw", 20, 50, 560],
    ["The first line of a paragraph that is quite long", 12, 50, 520],
    ["goes on in the second one and stops there.", 12, 50, 504],
    ["Then there is one more of them, after a space.", 12, 50, 470],
  ];
  const drawn = lines.map(([says, size, x, y]) => {
    const at = [
      `1 0 0 1 ${x} ${y}`,
      `0 1 -1 0 ${600 - y} ${x}`,
      `-1 0 0 -1 ${600 - x} ${800 - y}`,
      `0 -1 1 0 ${y} ${800 - x}`,
    ][turn];
    return `/F ${size} Tf ${at} Tm (${says}) Tj`;
  });
  return pdf(`) Tj ${drawn.join(" ")} (`);
};
const shown = async (turn: number) =>
  (await readPdf(turnedPdf(turn)))[0]
    .map((l) => `${Math.round(l.size)}${l.gap ? "g" : "-"}${l.text}`)
    .join("|");
const straight = await shown(0);
check(
  "a page is read line by line",
  straight.split("|").length === 4 && straight.includes("|12-goes on in"),
);
for (const turn of [1, 2, 3]) {
  check(
    `a page turned by ${turn * 90} degrees reads the same`,
    (await shown(turn)) === straight,
  );
}
// A price list on one endless page, where no line goes on in the next.
const started = performance.now();
const list = linesOf(
  Array.from({ length: 10_000 }, (_, n) =>
    at(`Item ${n} costs ${n % 90}`, 50, 140_000 - n * 14),
  ),
  600,
);
check(
  "a page of ten thousand lines doesn't hang",
  list.length === 10_000 && performance.now() - started < 3000,
);
check(
  "nor does one with more lines than a call takes numbers",
  linesOf(Array.from({ length: 150_000 }, (_, n) => at("Aa", 50, -14 * n)))
    .length === 150_000,
);

const most = { pages: 3, letters: 20 };
check("small is fine", (await stopped(pdf("Hello", 3), most)) === "read");
check("too many pages", (await stopped(pdf("a", 4), most)) === "too_big");
check("too much text", (await stopped(pdf("Hello!!", 3), most)) === "too_big");
// The same place again and again: past the edge of the page it isn't read.
const again = ") Tj 1 0 0 1 50 700 Tm (";
const far = Array(24_001).fill("a".repeat(50)).join(again);
check("far too much on one page", (await stopped(pdf(far))) === "too_big");
check("a broken file", (await stopped(btoa("%PDF no"))) === "unreadable");
const key = "ab".repeat(32);
const locked = `/ID[<${key}><${key}>]/Encrypt<</Filter/Standard/V 1/R 2/P -4/O<${key}>/U<${key}>>>`;
check(
  "a file with a password",
  (await stopped(pdf("Hello", 1, locked))) === "protected",
);
