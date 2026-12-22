import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import i18next from "i18next";
import { fillPlurals } from "./plurals";

// Every counted line, in every language, at every kind of number, comes from
// that language's own file and never falls back to English.
type Strings = Record<string, unknown>;
const root = path.join(import.meta.dirname, "locales");
const langs = fs.readdirSync(root).filter((l) => !l.includes("."));

const merge = (a: Strings, b: Strings): Strings => {
  for (const [k, v] of Object.entries(b))
    a[k] =
      v && typeof v === "object"
        ? merge((a[k] as Strings) ?? {}, v as Strings)
        : v;
  return a;
};
const load = (lang: string) =>
  fs
    .readdirSync(path.join(root, lang))
    .reduce<Strings>(
      (all, f) =>
        merge(
          all,
          JSON.parse(fs.readFileSync(path.join(root, lang, f), "utf8")),
        ),
      {},
    );
const counted = (o: Strings, pre = ""): string[] =>
  Object.entries(o).flatMap(([k, v]) =>
    v && typeof v === "object"
      ? counted(v as Strings, pre + k + ".")
      : k.endsWith("_other")
        ? [pre + k.slice(0, -"_other".length)]
        : [],
  );

const keys = counted(load("en"));
assert.ok(keys.length > 5);
let seen = 0;
for (const lng of langs) {
  const i18n = i18next.createInstance();
  await i18n.init({
    lng,
    fallbackLng: false,
    resources: { [lng]: { translation: fillPlurals(load(lng), lng) } },
  });
  for (const key of keys)
    for (const count of [0, 1, 2, 3, 5, 11, 21, 25, 100, 1000000]) {
      assert.notEqual(i18n.t(key, { count }), key, `${lng} ${key} ${count}`);
      seen++;
    }
}
console.log(`plurals: ${seen} counted lines, none in English by mistake`);
