/** Sample speech lines for Welcome's preview card and Try it. Not UI copy, so not in i18n. */
import mailIcon from "../assets/mail.png";
import messagesIcon from "../assets/messages.png";
import notesIcon from "../assets/notes.png";
import notionIcon from "../assets/notion.png";
import {
  isChinese,
  type ChineseScriptChoice,
} from "@/lib/utils/languageSuggestions";

export interface PreviewSample {
  app: string;
  icon: string;
  text: string;
  lang: string;
  rtl?: boolean;
}

const EXAMPLES: PreviewSample[] = [
  {
    app: "Notes",
    icon: notesIcon,
    lang: "en",
    text: "Can we move the review to Thursday afternoon? Bring the new designs, too.",
  },
  {
    app: "Messages",
    icon: messagesIcon,
    lang: "ar",
    rtl: true,
    text: "وصلت، أنا تحت البيت. انزل لما تجهز.",
  },
  {
    app: "Mail",
    icon: mailIcon,
    lang: "en",
    text: "Hi Sara, the contract is signed. I’ll send the invoice tomorrow morning.",
  },
  {
    app: "Notion",
    icon: notionIcon,
    lang: "en",
    text: "Launch plan: نبدأ التجربة يوم الأحد, then the full release on the 20th.",
  },
];

export const PREVIEW_SAMPLES: Record<string, PreviewSample> = {
  en: EXAMPLES[0],
  ar: EXAMPLES[1],
  fr: {
    app: "Messages",
    icon: messagesIcon,
    lang: "fr",
    text: "J’arrive dans dix minutes, garde-moi une place à côté de toi.",
  },
  es: {
    app: "Messages",
    icon: messagesIcon,
    lang: "es",
    text: "Ya llegué, estoy abajo. Baja cuando estés lista.",
  },
  de: {
    app: "Mail",
    icon: mailIcon,
    lang: "de",
    text: "Hallo Jonas, der Vertrag ist unterschrieben. Die Rechnung schicke ich morgen früh.",
  },
  pt: {
    app: "Messages",
    icon: messagesIcon,
    lang: "pt",
    text: "Cheguei, estou lá embaixo. Desce quando estiver pronta.",
  },
  it: {
    app: "Messages",
    icon: messagesIcon,
    lang: "it",
    text: "Sono arrivato, ti aspetto sotto casa. Scendi quando sei pronta.",
  },
  nl: {
    app: "Notes",
    icon: notesIcon,
    lang: "nl",
    text: "Kunnen we de review naar donderdagmiddag verplaatsen? Neem de nieuwe ontwerpen mee.",
  },
  tr: {
    app: "Messages",
    icon: messagesIcon,
    lang: "tr",
    text: "Geldim, aşağıdayım. Hazır olunca in.",
  },
  ru: {
    app: "Messages",
    icon: messagesIcon,
    lang: "ru",
    text: "Я на месте, жду внизу. Спускайся, когда будешь готова.",
  },
  hi: {
    app: "Messages",
    icon: messagesIcon,
    lang: "hi",
    text: "मैं पहुँच गया हूँ, नीचे खड़ा हूँ। तैयार हो जाओ तो आ जाना।",
  },
  ur: {
    app: "Messages",
    icon: messagesIcon,
    lang: "ur",
    rtl: true,
    text: "میں پہنچ گیا ہوں، نیچے کھڑا ہوں۔ تیار ہو جاؤ تو آ جانا۔",
  },
  id: {
    app: "Messages",
    icon: messagesIcon,
    lang: "id",
    text: "Aku sudah sampai, tunggu di bawah ya. Turun kalau sudah siap.",
  },
  ms: {
    app: "Messages",
    icon: messagesIcon,
    lang: "ms",
    text: "Saya dah sampai, tunggu kat bawah. Turun bila dah siap.",
  },
  zh: {
    app: "Messages",
    icon: messagesIcon,
    lang: "zh",
    text: "我到了，在楼下等你。准备好了就下来。",
  },
  "zh-Hans": {
    app: "Messages",
    icon: messagesIcon,
    lang: "zh-Hans",
    text: "我到了，在楼下等你。准备好了就下来。",
  },
  "zh-Hant": {
    app: "Messages",
    icon: messagesIcon,
    lang: "zh-Hant",
    text: "我到了，在樓下等你。準備好了就下來。",
  },
  "zh-HK": {
    app: "Messages",
    icon: messagesIcon,
    lang: "zh-HK",
    text: "我到咗，喺樓下等你。準備好就落嚟。",
  },
  ja: {
    app: "Messages",
    icon: messagesIcon,
    lang: "ja",
    text: "着いたよ。下で待ってるから、準備できたら降りてきて。",
  },
  ko: {
    app: "Messages",
    icon: messagesIcon,
    lang: "ko",
    text: "도착했어, 밑에서 기다릴게. 준비되면 내려와.",
  },
};

/** Flat code -> sample text map (used by build-cjk-font). */
export const SAMPLES: Record<string, string> = Object.fromEntries(
  Object.entries(PREVIEW_SAMPLES).map(([k, v]) => [k, v.text]),
);

/** Ordered preview examples for Welcome: first two spoken languages, plus English+Arabic Notion. */
export const welcomeExamples = (
  languages: string[],
  script: ChineseScriptChoice = "zh-Hans",
): { examples: PreviewSample[]; restAt: number } => {
  const pick = (code: string) =>
    isChinese(code) ? PREVIEW_SAMPLES[script] : PREVIEW_SAMPLES[code];
  const mine = languages.slice(0, 2).map(pick).filter(Boolean);
  const mixed =
    languages.includes("en") && languages.includes("ar") ? [EXAMPLES[3]] : [];
  const examples = mine.length ? [...mine, ...mixed] : EXAMPLES;
  const restAt = mixed.length ? examples.length - 1 : 0;
  return { examples, restAt };
};

/** Practice prompts (Mail preview): prefers the board's Mail-friendly lines. */
const PRACTICE_PROMPTS: Record<string, string> = {
  en: "Hi Sara, the contract is signed. I’ll send the invoice tomorrow morning.",
  ar: "مرحباً سارة، العقد موقّع. سأرسل الفاتورة صباح الغد.",
  fr: "Bonjour Sara, le contrat est signé. J’envoie la facture demain matin.",
  es: "Hola Sara, el contrato está firmado. Mañana por la mañana envío la factura.",
};

/** Whether a spoken language has a practice prompt sentence. */
export const hasPracticeSample = (code: string) =>
  Boolean(PRACTICE_PROMPTS[code] || PREVIEW_SAMPLES[code] || isChinese(code));

/** Practice's sentence to read aloud: the chosen or main language's line. */
export const practiceLine = (
  languages: string[],
  script: ChineseScriptChoice,
  forcedLanguage?: string,
): { language: string; text: string } => {
  const language = forcedLanguage ?? languages[0] ?? "en";
  if (PRACTICE_PROMPTS[language]) {
    return { language, text: PRACTICE_PROMPTS[language] };
  }
  const sample = isChinese(language)
    ? PREVIEW_SAMPLES[script]
    : PREVIEW_SAMPLES[language];
  if (!sample) return { language: "en", text: PRACTICE_PROMPTS.en };
  return { language, text: sample.text };
};
