import { beatAt, beatsOf, textOf } from "./beats";
import type { ScriptWord } from "@/bindings";

const words = (text: string, sentence = 0, silent = false): ScriptWord[] =>
  text.split(" ").map((w) => ({
    text: w,
    spaced: true,
    sentence,
    section: 0,
    line: sentence,
    silent,
  }));
const check = (name: string, ok: boolean) => {
  if (!ok) throw new Error(name);
  console.log(`ok ${name}`);
};

const script = [
  ...words("The plan", 0, true),
  ...words("We start small.", 1),
  ...words(
    "Then we ask every customer what went wrong, write it down, and fix the three things they mention most often.",
    2,
  ),
];
const beats = beatsOf(script);
check("headings are left out", beats[0].from === 2);
check(
  "nothing said is lost",
  beats.slice(1).every((b, i) => b.from === beats[i].to) &&
    beats[beats.length - 1].to === script.length,
);
check(
  "a long sentence is cut at a comma",
  script[beats[1].to - 1].text.endsWith(","),
);
check(
  "no part is too long",
  beats.every((b) => b.to - b.from <= 15),
);
check("a heading leads to what follows it", beatAt(beats, 0) === 0);
check("the end stays on the last", beatAt(beats, 99) === beats.length - 1);
check("an empty script has none", beatsOf([]).length === 0);

/** One sentence as the backend splits it: into words, with the punctuation on
    the one before, and a space only where it was written. */
const split = (text: string, language: string): ScriptWord[] => {
  const out: ScriptWord[] = [];
  let spaced = true;
  const words = new Intl.Segmenter(language, { granularity: "word" });
  for (const { segment, isWordLike } of words.segment(text)) {
    if (!segment.trim()) spaced = true;
    else if (isWordLike || !out.length) {
      out.push({
        text: segment,
        spaced,
        sentence: 0,
        section: 0,
        line: 0,
        silent: false,
      });
      spaced = false;
    } else out[out.length - 1].text += segment;
  }
  return out;
};
const partsOf = (text: string, language = "zh") => {
  const all = split(text, language);
  return beatsOf(all).map((b) => textOf(all.slice(b.from, b.to)));
};
check(
  "a Chinese sentence of one breath stays whole",
  partsOf("我们今天要向大家介绍一个全新的产品").length === 1,
);
const chinese = partsOf(
  "我们今天要向大家介绍一个全新的产品，它可以帮助你在任何地方更快地完成工作",
);
check("a full-width comma is a place to cut", chinese[0].endsWith("产品，"));
const plain =
  "我们今天要向大家介绍一个全新的产品它可以帮助你在任何地方更快地完成工作";
const cuts = partsOf(plain);
const starts = new Set(
  [...new Intl.Segmenter("zh", { granularity: "word" }).segment(plain)].map(
    (s) => s.index,
  ),
);
check(
  "Chinese is never cut inside a word",
  cuts.length === 2 && cuts.join("") === plain && starts.has(cuts[0].length),
);
const phrases = [
  "เราเริ่มโครงการนี้เมื่อสองปีก่อนด้วยทีมเล็กๆ",
  "เราอยากรู้ว่าทำไมผู้คนถึงเลิกใช้แอปที่พวกเขาชอบ",
];
check(
  "Thai is cut where a phrase ends",
  partsOf(phrases.join(" "), "th").join("|") === phrases.join("|"),
);
check(
  "one endless word is still shown",
  beatsOf(words("ก".repeat(200))).length === 1,
);
const endless = words("word ".repeat(20000).trim());
const began = performance.now();
check("an endless sentence is cut", beatsOf(endless).length > 1000);
check("and soon", performance.now() - began < 1000);
