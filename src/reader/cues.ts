import type { Script, ScriptWord } from "@/bindings";
import { lengthOf, textOf } from "./beats";

export type Cue = "warm" | "curious" | "energy" | "slow" | "pause";

// Suggestions only. No audio analysis, timers, extra words or changes to the
// follower. An explicit [!direction] takes precedence over a suggestion.
const thanks =
  /^(?:thank you|thanks|شكرا|شكرًا|merci|gracias|grazie|danke|спасибо|дякую|благодаря|díky|dziękuję|tak |tack|תודה|धन्यवाद|ขอบคุณ|감사|謝謝|感谢|ありがとう|terima kasih|cảm ơn|obrigad[ao]|köszönöm|շնորհակալ|gràcies|bedankt|teşekkür)/iu;
function suggest(words: ScriptWord[]): Cue | undefined {
  const line = textOf(words);
  const end = line.replace(/["'”’»」』)]+$/u, "");
  if (/[?؟？]$/u.test(end)) return "curious";
  if (thanks.test(line)) return "warm";
  if (/[!！]$/u.test(end)) return "energy";
  if (/\p{N}/u.test(line) || lengthOf(words) > 18) return "slow";
  if (/(?:…|\.\.\.)$/u.test(end)) return "pause";
  return undefined;
}

export function deliveryCues(script: Script) {
  const cues: (Cue | { custom: string } | undefined)[] = [];
  let direction: ScriptWord[] | null = null;
  let sentence = -1;
  let words: ScriptWord[] = [];
  const finish = () => {
    if (sentence >= 0 && !cues[sentence]) cues[sentence] = suggest(words);
    words = [];
  };
  for (const word of script.words) {
    if (word.silent) {
      if (word.text.startsWith("[!")) direction = [];
      if (direction) direction.push(word);
      continue;
    }
    if (word.sentence !== sentence) {
      finish();
      sentence = word.sentence;
    }
    if (direction) {
      const custom = textOf(direction)
        .match(/^\[!([^\]]+)\]/u)?.[1]
        .trim();
      if (custom) cues[sentence] = { custom };
      direction = null;
    }
    words.push(word);
  }
  finish();
  return cues;
}
