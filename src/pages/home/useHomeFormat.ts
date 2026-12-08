import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { MIXED, baseLanguage, daysAgo, splitMinutes } from "./homeModel";

/** Kalima writes Arabic numbers with Latin digits, as the board does. */
const intlLocale = (language: string) =>
  baseLanguage(language) === "ar" ? `${language}-u-nu-latn` : language;

const capitalize = (s: string, locale: string) =>
  s ? s[0].toLocaleUpperCase(locale) + s.slice(1) : s;

/** Numbers, times, lengths, days and language names in Kalima's language. */
export const useHomeFormat = () => {
  const { t, i18n } = useTranslation();
  const lang = i18n.language;
  return useMemo(() => {
    const locale = intlLocale(lang);
    const numbers = new Intl.NumberFormat(locale);
    const tenths = new Intl.NumberFormat(locale, {
      minimumFractionDigits: 1,
      maximumFractionDigits: 1,
    });
    const clockFormat = new Intl.DateTimeFormat(locale, {
      hour: "numeric",
      minute: "2-digit",
    });
    const weekdayFormat = new Intl.DateTimeFormat(locale, { weekday: "long" });
    const letterFormat = new Intl.DateTimeFormat(locale, {
      weekday: "narrow",
    });
    const dateFormat = new Intl.DateTimeFormat(locale, {
      day: "numeric",
      month: "long",
    });
    const fullDateFormat = new Intl.DateTimeFormat(locale, {
      day: "numeric",
      month: "long",
      year: "numeric",
    });
    let names: Intl.DisplayNames | null = null;
    try {
      names = new Intl.DisplayNames([locale], { type: "language" });
    } catch {
      names = null;
    }
    const fromKey = (key: string) => {
      const [y, m, d] = key.split("-").map(Number);
      return new Date(y, m - 1, d);
    };

    const num = (n: number) => numbers.format(n);

    return {
      num,
      /** "34 min", "1 h 26 min". */
      minutes: (total: number) => {
        const { h, m } = splitMinutes(total);
        if (h === 0) return t("home.week.minutes", { m: num(m) });
        if (m === 0) return t("home.week.hours", { h: num(h) });
        return t("home.week.hoursMinutes", { h: num(h), m: num(m) });
      },
      /** A recording's length: "8 s", "1 min 12 s". */
      clip: (ms: number) => {
        const s = Math.max(1, Math.round(ms / 1000));
        return s < 60
          ? t("home.row.seconds", { s: num(s) })
          : t("home.row.minutesSeconds", {
              m: num(Math.floor(s / 60)),
              s: num(s % 60),
            });
      },
      /** "0.5 s" under ten seconds, whole seconds above. */
      processing: (ms: number) =>
        t("home.row.processingSeconds", {
          s:
            ms < 10_000 ? tenths.format(ms / 1000) : num(Math.round(ms / 1000)),
        }),
      clock: (timestamp: number) => clockFormat.format(timestamp * 1000),
      /** A day header: Today, Yesterday, the weekday this week, else the date. */
      day: (key: string) => {
        const ago = daysAgo(key);
        if (ago === 0) return t("home.today");
        if (ago === 1) return t("home.yesterday");
        const date = fromKey(key);
        if (ago > 1 && ago < 7)
          return capitalize(weekdayFormat.format(date), locale);
        return date.getFullYear() === new Date().getFullYear()
          ? dateFormat.format(date)
          : fullDateFormat.format(date);
      },
      /** The 7-day strip's letter for a day. */
      letter: (key: string) => letterFormat.format(fromKey(key)),
      language: (code: string) => {
        if (code === MIXED) return t("home.filters.mixed");
        const name = names?.of(code);
        return name && name !== code ? capitalize(name, locale) : code;
      },
    };
  }, [lang, t]);
};

export type HomeFormat = ReturnType<typeof useHomeFormat>;
