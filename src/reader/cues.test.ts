import assert from "node:assert/strict";
import type { Script } from "@/bindings";
import { deliveryCues } from "./cues";

const sample = (text: string): Script => ({
  sections: [],
  words: text.split(" ").map((word, i) => ({
    text: word,
    sentence: 0,
    line: 0,
    section: 0,
    spaced: i > 0,
    silent: word.startsWith("["),
  })),
});
const first = (text: string) => deliveryCues(sample(text))[0];
assert.equal(first("What happens next?"), "curious");
assert.equal(first("كيف الحال؟"), "curious");
assert.equal(first("Ready！"), "energy");
assert.equal(first("Thank you for coming."), "warm");
assert.equal(first("We can take a break."), undefined);
assert.equal(first("[pause] Can we start?"), "curious");
assert.equal(first("هل نبدأ؟"), "curious");
assert.equal(first("The total was 25 percent."), "slow");
assert.equal(first("We are back. [smile]"), undefined);
assert.deepEqual(first("[!Smile] What happens next?"), { custom: "Smile" });

/** As the backend splits text without spaces: a word for every letter. */
const letters = (text: string): Script => ({
  sections: [],
  words: (text.match(/\[!|.[\]。？！]*/gu) ?? []).map((word, i, all) => ({
    text: word,
    sentence: 0,
    line: 0,
    section: 0,
    spaced: i === 0,
    silent: all.slice(i).some((w) => w.includes("]")),
  })),
});
const unspaced = (text: string) => deliveryCues(letters(text))[0];
assert.equal(unspaced("感谢大家今天来到这里"), "warm");
assert.equal(unspaced("ありがとうございます。"), "warm");
assert.equal(unspaced("我们今天要向大家介绍一个全新的产品设计。"), undefined);
assert.equal(unspaced("我们".repeat(20)), "slow");
assert.deepEqual(unspaced("[!微笑]我们开始吧。"), { custom: "微笑" });
console.log("Delivery cues passed");
