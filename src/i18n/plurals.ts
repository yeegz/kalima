type Strings = Record<string, unknown>;

/** The plural forms a language uses: Arabic has six, English two. */
const formsOf = (lang: string): string[] => {
  try {
    return new Intl.PluralRules(lang).resolvedOptions().pluralCategories;
  } catch {
    return ["other"];
  }
};

/**
 * Our files give every language a singular and a general form. Languages with
 * more forms would look for, say, `_few`, miss it, and show the English line
 * instead, so the general form fills in for the ones a file doesn't have.
 */
export const fillPlurals = (
  strings: Strings,
  lang: string,
  forms = formsOf(lang),
): Strings => {
  for (const [key, value] of Object.entries(strings)) {
    if (value && typeof value === "object" && !Array.isArray(value)) {
      fillPlurals(value as Strings, lang, forms);
    } else if (key.endsWith("_other")) {
      const base = key.slice(0, -"other".length);
      for (const form of forms) strings[base + form] ??= value;
    }
  }
  return strings;
};
