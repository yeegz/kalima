//! How someone talks, learned on this computer from what they dictated, wrote
//! or picked before, and answers put in those words.

use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::HashMap;

/// What Kalima shows it has learned.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Type)]
pub struct VoiceProfile {
    /// Words it learned from. Below `ENOUGH` it is only a first idea.
    pub words: u32,
    pub enough: bool,
    /// Words in a usual sentence.
    pub sentence_words: u32,
    /// Says "don't" and "I'm" rather than "do not" and "I am".
    pub contractions: bool,
    /// Openers and phrases they come back to, most used first.
    pub phrases: Vec<String>,
    /// Sentences of theirs that sound like them.
    pub examples: Vec<String>,
}

pub const ENOUGH: u32 = 300;

/// An answer that can be taken in at a glance: say the first line, then as
/// many of the points as needed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Type)]
pub struct Suggestion {
    /// What was asked, in a few words.
    pub question: String,
    pub say: String,
    pub points: Vec<String>,
}

fn sentences(text: &str) -> Vec<&str> {
    text.split_inclusive(['.', '!', '?', '\n', '؟', '。'])
        .map(str::trim)
        .filter(|s| s.split_whitespace().count() >= 3)
        .collect()
}

fn plain_words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .replace('’', "'")
                .to_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

const CONTRACTED: [&str; 8] = ["'m", "'re", "'ve", "'ll", "n't", "it's", "that's", "let's"];
const LONG_FORMS: [&str; 8] = [
    "i am", "do not", "it is", "that is", "we are", "i will", "can not", "did not",
];

/// Joining words only: a phrase of nothing else says nothing about anyone.
const JOINING: [&str; 32] = [
    "the", "a", "an", "of", "to", "in", "on", "and", "is", "it", "for", "that", "this", "with",
    "at", "be", "was", "are", "as", "by", "or", "from", "we", "i", "you", "they", "have", "had",
    "has", "will", "were", "our",
];

/// Verbs and answers everyone uses, on top of the joining words.
const EVERYDAY: [&str; 30] = [
    "not", "do", "can", "could", "would", "should", "so", "but", "if", "what", "when", "there",
    "he", "she", "his", "her", "my", "your", "their", "them", "me", "us", "just", "think", "know",
    "get", "see", "one", "yes", "no",
];

fn says_little(word: &str) -> bool {
    word.contains('\'') || JOINING.contains(&word) || EVERYDAY.contains(&word)
}

pub fn learn(samples: &[String]) -> VoiceProfile {
    let all: Vec<&str> = samples.iter().flat_map(|s| sentences(s)).collect();
    let words: usize = samples.iter().map(|s| s.split_whitespace().count()).sum();
    if all.is_empty() {
        return VoiceProfile {
            words: words as u32,
            ..Default::default()
        };
    }
    let mut lengths: Vec<usize> = all.iter().map(|s| s.split_whitespace().count()).collect();
    lengths.sort_unstable();
    let usual = lengths[lengths.len() / 2];

    let joined = plain_words(&samples.join(" ")).join(" ");
    let short = CONTRACTED
        .iter()
        .map(|c| joined.matches(c).count())
        .sum::<usize>();
    let long = LONG_FORMS
        .iter()
        .map(|c| joined.matches(c).count())
        .sum::<usize>();

    let mut counts: HashMap<String, usize> = HashMap::new();
    for sentence in &all {
        let words = plain_words(sentence);
        // One word is a habit only when it opens the sentence.
        if let Some(first) = words.first().filter(|w| !says_little(w)) {
            *counts.entry(first.clone()).or_default() += 1;
        }
        for n in 2..=6 {
            for run in words.windows(n) {
                // "to be fair" is a phrase, "honestly i don't" is cut off.
                if !says_little(&run[n - 1]) {
                    *counts.entry(run.join(" ")).or_default() += 1;
                }
            }
        }
    }
    let mut phrases: Vec<(String, usize)> = counts.into_iter().filter(|(_, n)| *n >= 3).collect();
    phrases.sort_by(|a, b| {
        let worth = |(p, n): &(String, usize)| n * p.split(' ').count();
        worth(b).cmp(&worth(a)).then_with(|| a.0.cmp(&b.0))
    });
    let mut kept: Vec<String> = Vec::new();
    for (phrase, _) in phrases {
        // "at the end" adds nothing to "at the end of the day".
        if !kept
            .iter()
            .any(|k| k.contains(&phrase) || phrase.contains(k.as_str()))
        {
            kept.push(phrase);
        }
        if kept.len() == 6 {
            break;
        }
    }

    // Newest last in `samples`: the latest that are about as long as usual.
    let mut examples: Vec<String> = Vec::new();
    for s in all.iter().rev() {
        let n = s.split_whitespace().count();
        if n + 5 >= usual && n <= usual + 6 && n <= 28 && !examples.iter().any(|e| e == s) {
            examples.push(s.to_string());
        }
        if examples.len() == 6 {
            break;
        }
    }
    VoiceProfile {
        words: words as u32,
        enough: words as u32 >= ENOUGH,
        sentence_words: usual as u32,
        contractions: short > long,
        phrases: kept,
        examples,
    }
}

/// What is needed to read a language: its short words, the ones that ask, that
/// deny, that leave a thing open, and what is said when the notes don't have it.
struct Tongue {
    code: &'static str,
    name: &'static str,
    /// Its letters outside a to z; "" when any may stand in it.
    letters: &'static str,
    /// Common short words, enough to tell the language by.
    short: &'static [&'static str],
    asks: &'static [&'static str],
    denies: &'static [&'static str],
    unsure: &'static [&'static str],
    get_back: &'static str,
    /// The on-device model writes it (`SystemLanguageModel.supportedLanguages`
    /// on macOS 27).
    written: bool,
}

const TONGUES: &[Tongue] = &[
    Tongue {
        code: "en",
        letters: "éèêëïîöôüñçàâä",
        name: "English",
        short: &[
            "the", "a", "of", "to", "in", "and", "is", "it", "for", "that", "you", "we", "i",
            "was", "with", "at", "on", "what", "how", "did", "do", "have", "are", "your", "so",
            "no", "not", "per", "from", "my", "our",
        ],
        asks: &[
            "what", "what's", "how", "how's", "why", "who", "when", "where", "which", "whose",
            "tell", "explain", "describe", "do", "did", "does", "are", "is", "was", "were", "can",
            "could", "will", "would", "have", "has",
        ],
        denies: DENIES,
        unsure: UNSURE,
        get_back: "I'd have to check and get back to you on that.",
        written: true,
    },
    Tongue {
        code: "es",
        letters: "áéíñóúü",
        name: "Spanish",
        short: &[
            "el", "la", "los", "las", "de", "que", "en", "un", "una", "y", "por", "con", "para",
            "es", "se", "lo", "del", "su", "al", "como", "más", "usted", "fue", "qué", "cómo",
            "cuánto", "muy", "gracias", "no", "si", "pero", "os", "eso", "alguien", "hay", "tu",
            "mi", "me", "le", "les", "también", "yo", "nos", "sobre",
        ],
        asks: &[
            "qué",
            "que",
            "cuál",
            "cual",
            "cuáles",
            "cómo",
            "como",
            "por qué",
            "cuánto",
            "cuanto",
            "cuánta",
            "cuántos",
            "cuantos",
            "cuántas",
            "cuándo",
            "cuando",
            "dónde",
            "donde",
            "quién",
            "quien",
            "cuéntame",
            "cuénteme",
            "cuéntanos",
            "háblame",
            "háblanos",
            "explícame",
            "explíqueme",
            "puedes",
            "puede",
            "podrías",
            "podría",
            "tiene",
            "tienes",
        ],
        denies: &[
            "no", "nunca", "jamás", "sin", "nadie", "nada", "ninguno", "ninguna", "ningún",
            "tampoco", "ni",
        ],
        unsure: &[
            "si",
            "debería",
            "deberíamos",
            "deberían",
            "podría",
            "podríamos",
            "quiero",
            "queremos",
            "quisiera",
            "espero",
            "quizás",
            "haría",
            "habría",
            "habríamos",
            "hubiera",
            "gustaría",
            "creo",
        ],
        get_back: "Tendría que comprobarlo y se lo confirmo.",
        written: true,
    },
    Tongue {
        code: "fr",
        letters: "àâæçèéêëîïôœùûüÿ",
        name: "French",
        short: &[
            "le", "la", "les", "de", "des", "du", "un", "une", "et", "est", "que", "en", "dans",
            "pour", "vous", "nous", "je", "au", "avec", "ce", "sur", "votre", "avez", "ça",
            "merci", "pas", "il", "quel", "comment",
        ],
        asks: &[
            "quel",
            "quelle",
            "quels",
            "quelles",
            "comment",
            "pourquoi",
            "combien",
            "quand",
            "où",
            "qui",
            "que",
            "qu",
            "parlez",
            "parle",
            "racontez",
            "raconte",
            "expliquez",
            "pouvez",
            "pourriez",
            "peux",
            "avez",
            "est",
            "êtes",
        ],
        denies: &[
            "ne", "n", "pas", "jamais", "sans", "personne", "rien", "aucun", "aucune", "ni",
        ],
        unsure: &[
            "si",
            "devrait",
            "devrions",
            "devrais",
            "aurait",
            "aurions",
            "aurais",
            "pourrait",
            "pourrions",
            "voudrais",
            "voulons",
            "veux",
            "espère",
            "crois",
            "probablement",
            "souhaite",
        ],
        get_back: "Il faudrait que je vérifie, je reviens vers vous.",
        written: true,
    },
    Tongue {
        code: "de",
        letters: "äöüß",
        name: "German",
        short: &[
            "der", "die", "das", "und", "ist", "ein", "eine", "in", "zu", "den", "mit", "von",
            "für", "sie", "ich", "wir", "auf", "dem", "es", "im", "hat", "haben", "wie", "was",
            "war", "danke", "nicht", "bei", "ihr", "pro", "per",
        ],
        asks: &[
            "was",
            "wie",
            "warum",
            "wieso",
            "weshalb",
            "wer",
            "wen",
            "wem",
            "wann",
            "wo",
            "woher",
            "wohin",
            "welche",
            "welcher",
            "welches",
            "erzählen",
            "erzähl",
            "erklären",
            "können",
            "könnten",
            "kannst",
            "haben",
            "hast",
            "sind",
            "beschreiben",
        ],
        denies: &[
            "nicht", "kein", "keine", "keinen", "keinem", "keiner", "nie", "niemals", "ohne",
            "niemand", "nichts", "weder",
        ],
        unsure: &[
            "wenn",
            "falls",
            "sollte",
            "sollten",
            "hätte",
            "hätten",
            "könnte",
            "könnten",
            "würde",
            "würden",
            "will",
            "wollen",
            "möchte",
            "möchten",
            "vielleicht",
            "wahrscheinlich",
            "hoffe",
            "glaube",
        ],
        get_back: "Das müsste ich nachsehen, ich melde mich dazu.",
        written: true,
    },
    Tongue {
        code: "it",
        letters: "àèéìíîòóù",
        name: "Italian",
        short: &[
            "il", "lo", "la", "gli", "di", "che", "e", "un", "una", "in", "per", "con", "è", "del",
            "della", "non", "si", "ha", "sono", "ci", "le", "mi", "alla", "nel", "come", "grazie",
            "da", "quanto",
        ],
        asks: &[
            "che",
            "cosa",
            "come",
            "perché",
            "quanto",
            "quanta",
            "quanti",
            "quante",
            "quando",
            "dove",
            "chi",
            "quale",
            "quali",
            "raccontami",
            "raccontaci",
            "racconti",
            "parlami",
            "spiegami",
            "può",
            "puoi",
            "potresti",
            "potrebbe",
            "ha",
            "hai",
        ],
        denies: &[
            "non", "mai", "senza", "nessuno", "nessuna", "niente", "nulla", "né",
        ],
        unsure: &[
            "se",
            "dovrei",
            "dovremmo",
            "dovrebbe",
            "avrei",
            "avremmo",
            "potrei",
            "potremmo",
            "potrebbe",
            "vorrei",
            "vorremmo",
            "voglio",
            "vogliamo",
            "forse",
            "spero",
            "credo",
            "probabilmente",
        ],
        get_back: "Dovrei verificare, poi le faccio sapere.",
        written: true,
    },
    Tongue {
        code: "pt",
        letters: "áàâãçéêíóôõú",
        name: "Portuguese",
        short: &[
            "o", "a", "os", "as", "de", "que", "e", "do", "da", "em", "um", "uma", "para", "com",
            "não", "no", "na", "por", "é", "se", "você", "foi", "ao", "como", "mais", "obrigado",
            "obrigada", "nos", "isso", "quanto", "eu", "meu", "sua", "seu", "está", "há", "vocês",
            "mas", "também", "nós", "dos",
        ],
        asks: &[
            "que", "o que", "qual", "quais", "como", "por que", "quanto", "quanta", "quantos",
            "quantas", "quando", "onde", "quem", "conte", "conta", "fale", "fala", "explique",
            "pode", "poderia", "tem",
        ],
        denies: &[
            "não", "nunca", "jamais", "sem", "ninguém", "nada", "nenhum", "nenhuma", "nem",
        ],
        unsure: &[
            "se",
            "deveria",
            "deveríamos",
            "teria",
            "teríamos",
            "poderia",
            "poderíamos",
            "quero",
            "queremos",
            "queria",
            "gostaria",
            "talvez",
            "espero",
            "acho",
            "provavelmente",
        ],
        get_back: "Preciso verificar e depois lhe confirmo.",
        written: true,
    },
    Tongue {
        code: "nl",
        letters: "áéèëïíóöü",
        name: "Dutch",
        short: &[
            "de", "het", "een", "en", "van", "ik", "we", "wij", "je", "dat", "is", "in", "op",
            "te", "zijn", "met", "voor", "niet", "er", "aan", "hoe", "wat", "bedankt", "jullie",
            "heeft", "per", "geen", "was", "dan",
        ],
        asks: &[
            "wat", "hoe", "waarom", "wie", "wanneer", "waar", "welke", "welk", "vertel", "kun",
            "kunt", "kan", "heb", "hebt", "heeft", "leg",
        ],
        denies: &["niet", "geen", "nooit", "zonder", "niemand", "niets"],
        unsure: &[
            "als",
            "zou",
            "zouden",
            "moeten",
            "wil",
            "willen",
            "misschien",
            "hoop",
            "denk",
        ],
        get_back: "Dat moet ik even nakijken, ik kom erop terug.",
        written: true,
    },
    Tongue {
        code: "sv",
        letters: "åäöé",
        name: "Swedish",
        short: &[
            "och", "att", "det", "som", "en", "ett", "på", "är", "av", "för", "med", "till", "den",
            "jag", "vi", "du", "ni", "inte", "om", "hur", "vad", "tack", "tog", "har", "var",
            "per", "i",
        ],
        asks: &[
            "vad",
            "hur",
            "varför",
            "vem",
            "när",
            "var",
            "vilken",
            "vilket",
            "vilka",
            "berätta",
            "kan",
            "kunde",
            "har",
            "förklara",
        ],
        denies: &["inte", "ingen", "inget", "inga", "aldrig", "utan"],
        unsure: &["om", "skulle", "borde", "vill", "kanske", "hoppas", "tror"],
        get_back: "Det behöver jag kolla upp, jag återkommer.",
        written: true,
    },
    Tongue {
        code: "da",
        letters: "æøåéó",
        name: "Danish",
        short: &[
            "og", "at", "det", "som", "en", "et", "på", "er", "af", "for", "med", "til", "den",
            "jeg", "vi", "du", "ikke", "hvor", "hvad", "tak", "tog", "har", "var", "lang", "per",
            "pr", "i",
        ],
        asks: &[
            "hvad", "hvordan", "hvorfor", "hvem", "hvornår", "hvor", "hvilken", "hvilket",
            "fortæl", "kan", "kunne", "har", "forklar",
        ],
        denies: &["ikke", "ingen", "intet", "aldrig", "uden"],
        unsure: &["hvis", "skulle", "burde", "vil", "måske", "håber", "tror"],
        get_back: "Det skal jeg lige undersøge, så vender jeg tilbage.",
        written: true,
    },
    Tongue {
        code: "nb",
        letters: "æøåéóòô",
        name: "Norwegian",
        short: &[
            "og", "at", "det", "som", "en", "et", "på", "er", "av", "for", "med", "til", "den",
            "jeg", "vi", "du", "dere", "ikke", "hvor", "hva", "takk", "tok", "har", "var", "lang",
            "per", "i",
        ],
        asks: &[
            "hva", "hvordan", "hvorfor", "hvem", "når", "hvor", "hvilken", "hvilket", "fortell",
            "kan", "kunne", "har", "forklar",
        ],
        denies: &["ikke", "ingen", "ingenting", "aldri", "uten"],
        unsure: &["hvis", "skulle", "burde", "vil", "kanskje", "håper", "tror"],
        get_back: "Det må jeg sjekke, så kommer jeg tilbake til deg.",
        written: true,
    },
    Tongue {
        code: "tr",
        letters: "çğıöşüâî",
        name: "Turkish",
        short: &[
            "bir",
            "ve",
            "bu",
            "için",
            "ne",
            "da",
            "de",
            "mi",
            "mı",
            "çok",
            "ile",
            "olarak",
            "nasıl",
            "kadar",
            "bize",
            "teşekkürler",
            "sürdü",
            "olan",
            "var",
            "ben",
            "biz",
        ],
        asks: &[
            "ne",
            "nasıl",
            "neden",
            "niye",
            "kim",
            "nerede",
            "hangi",
            "kaç",
            "anlatır",
            "anlat",
            "mı",
            "mi",
            "mu",
            "mü",
            "mısınız",
            "misiniz",
        ],
        denies: &["değil", "yok", "hiç", "hiçbir", "asla"],
        unsure: &["eğer", "belki", "umarım", "istiyorum", "isterim"],
        get_back: "Bunu kontrol edip size dönmem gerekir.",
        written: true,
    },
    Tongue {
        code: "vi",
        letters: "",
        name: "Vietnamese",
        short: &[
            "là", "và", "của", "có", "không", "một", "cho", "với", "đã", "bạn", "tôi", "được",
            "những", "trong", "bao", "lâu", "cảm", "ơn", "về", "mất",
        ],
        asks: &[
            "gì",
            "sao",
            "tại sao",
            "thế nào",
            "ai",
            "khi nào",
            "đâu",
            "nào",
            "bao",
            "mấy",
            "hãy",
            "kể",
            "không",
        ],
        denies: &["không", "chưa", "chẳng"],
        unsure: &["nếu", "nên", "muốn", "có lẽ", "sẽ"],
        get_back: "Tôi cần kiểm tra lại rồi sẽ trả lời bạn sau.",
        written: true,
    },
    Tongue {
        code: "ja",
        letters: "",
        name: "Japanese",
        short: &[],
        asks: &[
            "何",
            "なに",
            "なん",
            "なぜ",
            "どう",
            "どこ",
            "いつ",
            "誰",
            "だれ",
            "どれ",
            "どの",
            "どんな",
            "いくら",
            "いくつ",
            "教えて",
            "聞かせて",
            "ですか",
            "ますか",
            "ましたか",
        ],
        denies: &["ない", "ません", "なかった", "なく", "なし", "ず"],
        unsure: &["べき", "たい", "かもしれ", "たら", "れば", "思い"],
        get_back: "確認して、改めてご連絡します。",
        written: true,
    },
    Tongue {
        code: "ko",
        letters: "",
        name: "Korean",
        short: &[],
        asks: &[
            "무엇",
            "뭐",
            "뭘",
            "왜",
            "어떻게",
            "어떤",
            "어디",
            "언제",
            "누구",
            "누가",
            "얼마",
            "몇",
            "어느",
            "말해",
            "말씀해",
            "설명해",
            "까요",
            "나요",
            "습니까",
            "인가요",
        ],
        denies: &["않", "못", "없", "아니"],
        unsure: &["면", "싶", "아마", "했어야", "겠"],
        get_back: "확인한 뒤에 다시 말씀드리겠습니다.",
        written: true,
    },
    Tongue {
        code: "zh",
        letters: "",
        name: "Chinese",
        short: &[],
        asks: &[
            "什么",
            "什麼",
            "怎么",
            "怎麼",
            "怎样",
            "为什么",
            "為什麼",
            "多少",
            "多久",
            "多长",
            "多長",
            "几",
            "幾",
            "哪",
            "谁",
            "誰",
            "吗",
            "嗎",
            "呢",
            "是否",
            "能不能",
            "介绍",
            "介紹",
            "说说",
            "說說",
            "谈谈",
            "談談",
            "讲讲",
            "講講",
        ],
        denies: &["不", "没", "沒", "无", "無", "未", "别"],
        unsure: &[
            "如果", "应该", "應該", "想", "可能", "希望", "也许", "也許", "会", "會",
        ],
        get_back: "这个我需要确认一下，再回复您。",
        written: true,
    },
    Tongue {
        code: "ar",
        letters: "",
        name: "Arabic",
        short: &[],
        asks: &[
            "ما",
            "ماذا",
            "كيف",
            "لماذا",
            "متى",
            "أين",
            "اين",
            "من",
            "كم",
            "هل",
            "أي",
            "إزاي",
            "ازاي",
            "ليه",
            "إيه",
            "ايه",
            "إمتى",
            "امتى",
            "فين",
            "مين",
            "وش",
            "شو",
            "ليش",
            "احكيلي",
            "احكي",
            "قولي",
            "قل",
            "كلمني",
            "حدثني",
            "حدثنا",
            "أخبرني",
            "أخبرنا",
            "اخبرني",
            "اشرح",
            "ممكن",
            "كام",
            "بكام",
            "بكم",
            "بقد",
            "قد",
            "عندك",
            "عندكم",
            "هتعمل",
            "تقدر",
            "كيفية",
        ],
        denies: &[
            "لا", "لم", "لن", "ليس", "ليست", "مش", "ما", "بدون", "دون", "غير", "مفيش", "ولا",
        ],
        unsure: &[
            "لو",
            "إذا",
            "كان ينبغي",
            "ينبغي",
            "يجب",
            "ممكن",
            "ربما",
            "عايز",
            "أريد",
            "نريد",
            "أتمنى",
            "أعتقد",
        ],
        get_back: "محتاج أراجع ده وأرد عليك.",
        written: false,
    },
    Tongue {
        code: "ru",
        name: "Russian",
        letters: "",
        short: &[],
        asks: &[
            "что",
            "чего",
            "чем",
            "чему",
            "как",
            "какой",
            "какая",
            "какие",
            "какое",
            "каков",
            "почему",
            "зачем",
            "кто",
            "когда",
            "где",
            "куда",
            "сколько",
            "расскажите",
            "расскажи",
            "опишите",
            "можете",
            "есть",
        ],
        denies: &["не", "нет", "никогда", "без", "никто", "ничего", "ни"],
        unsure: &[
            "если",
            "бы",
            "должны",
            "должен",
            "хочу",
            "хотим",
            "хотел",
            "надеюсь",
            "возможно",
            "наверное",
        ],
        get_back: "Мне нужно это проверить, позже дам вам ответ.",
        written: false,
    },
    Tongue {
        code: "uk",
        name: "Ukrainian",
        letters: "",
        short: &[],
        asks: &[
            "що",
            "чого",
            "чим",
            "як",
            "який",
            "яка",
            "які",
            "яке",
            "чому",
            "навіщо",
            "хто",
            "коли",
            "де",
            "куди",
            "скільки",
            "розкажіть",
            "розкажи",
            "опишіть",
            "чи",
            "можете",
        ],
        denies: &["не", "ні", "немає", "ніколи", "без", "ніхто", "нічого"],
        unsure: &[
            "якщо",
            "би",
            "б",
            "повинні",
            "хочу",
            "хочемо",
            "сподіваюся",
            "можливо",
            "мабуть",
        ],
        get_back: "Мені потрібно це перевірити, відповім вам пізніше.",
        written: false,
    },
    Tongue {
        code: "bg",
        name: "Bulgarian",
        letters: "",
        short: &[],
        asks: &[
            "какво",
            "как",
            "какъв",
            "каква",
            "какви",
            "защо",
            "кой",
            "коя",
            "кои",
            "кога",
            "къде",
            "колко",
            "разкажете",
            "разкажи",
            "опишете",
            "можете",
            "има",
            "имате",
        ],
        denies: &["не", "няма", "никога", "без", "никой", "нищо"],
        unsure: &[
            "ако",
            "би",
            "трябва",
            "бих",
            "искам",
            "искаме",
            "надявам",
            "вероятно",
            "може",
        ],
        get_back: "Трябва да проверя това и ще ви отговоря по-късно.",
        written: false,
    },
    Tongue {
        code: "he",
        name: "Hebrew",
        letters: "",
        short: &[],
        asks: &[
            "מה",
            "איך",
            "למה",
            "מדוע",
            "מי",
            "מתי",
            "איפה",
            "היכן",
            "כמה",
            "איזה",
            "איזו",
            "האם",
            "ספר",
            "ספרי",
            "תספר",
            "תספרי",
        ],
        denies: &["לא", "אין", "אף", "בלי", "ללא", "מעולם"],
        unsure: &[
            "אם",
            "הייתי",
            "היינו",
            "רוצה",
            "רוצים",
            "צריך",
            "צריכים",
            "אולי",
            "מקווה",
        ],
        get_back: "זה משהו שצריך לבדוק, אחזור אליך עם תשובה.",
        written: false,
    },
    Tongue {
        code: "hi",
        name: "Hindi",
        letters: "",
        short: &[],
        asks: &[
            "क्या",
            "कैसे",
            "कैसा",
            "कैसी",
            "क्यों",
            "कौन",
            "कब",
            "कहाँ",
            "कहां",
            "कितना",
            "कितने",
            "कितनी",
            "किस",
            "किन",
            "बताइए",
            "बताओ",
            "बताएं",
        ],
        denies: &["नहीं", "न", "मत", "बिना", "कभी"],
        unsure: &[
            "अगर",
            "यदि",
            "चाहिए",
            "चाहता",
            "चाहती",
            "चाहते",
            "शायद",
            "उम्मीद",
        ],
        get_back: "इसकी जाँच करनी होगी, जवाब बाद में दिया जाएगा।",
        written: false,
    },
    Tongue {
        code: "ne",
        name: "Nepali",
        letters: "",
        short: &[],
        asks: &[
            "के",
            "कसरी",
            "किन",
            "कहिले",
            "कहाँ",
            "कति",
            "कुन",
            "कस्तो",
            "बताउनुहोस्",
        ],
        denies: &["छैन", "होइन", "थिएन", "नभई", "बिना", "कहिल्यै"],
        unsure: &["यदि", "भने", "चाहन्छु", "चाहन्छौं", "सायद", "आशा"],
        get_back: "यो जाँच्नुपर्छ, जवाफ पछि दिनेछु।",
        written: false,
    },
    Tongue {
        code: "th",
        name: "Thai",
        letters: "",
        short: &[],
        asks: &[
            "อะไร",
            "อย่างไร",
            "ยังไง",
            "ทำไม",
            "ใคร",
            "เมื่อไหร่",
            "เมื่อไร",
            "ที่ไหน",
            "เท่าไหร่",
            "เท่าไร",
            "กี่",
            "ไหม",
            "มั้ย",
            "หรือเปล่า",
            "หรือไม่",
            "เล่า",
        ],
        denies: &["ไม่", "ไร้"],
        unsure: &["ถ้า", "ควร", "อยาก", "อาจ", "หวัง", "น่าจะ"],
        get_back: "ขอตรวจสอบก่อน แล้วจะแจ้งให้ทราบอีกครั้ง",
        written: false,
    },
    Tongue {
        code: "hy",
        name: "Armenian",
        letters: "",
        short: &[],
        asks: &[
            "ինչ",
            "ինչպես",
            "ինչու",
            "ով",
            "երբ",
            "որտեղ",
            "քանի",
            "որքան",
            "ինչքան",
            "պատմեք",
        ],
        denies: &["չի", "չեմ", "ոչ", "չկա", "առանց", "երբեք"],
        unsure: &["եթե", "պետք", "ուզում", "գուցե", "հուսով"],
        get_back: "Պետք է ստուգեմ, հետո կպատասխանեմ ձեզ։",
        written: false,
    },
    Tongue {
        code: "el",
        name: "Greek",
        letters: "",
        short: &[],
        asks: &[
            "τι",
            "πώς",
            "πως",
            "γιατί",
            "ποιος",
            "ποια",
            "ποιο",
            "ποιες",
            "πότε",
            "πού",
            "πόσο",
            "πόσα",
            "πόσοι",
            "πόσες",
            "πείτε",
        ],
        denies: &["δεν", "όχι", "μην", "ποτέ", "χωρίς", "κανείς", "τίποτα"],
        unsure: &["αν", "θα", "ίσως", "θέλω", "θέλουμε", "ελπίζω"],
        get_back: "Πρέπει να το ελέγξω και θα σας απαντήσω αργότερα.",
        written: false,
    },
    Tongue {
        code: "fa",
        name: "Persian",
        letters: "",
        short: &[],
        asks: &[
            "چه",
            "چرا",
            "چطور",
            "چگونه",
            "کی",
            "کجا",
            "چند",
            "چقدر",
            "کدام",
            "آیا",
            "بگویید",
        ],
        denies: &["نه", "نیست", "بدون", "هیچ", "هرگز", "نمی"],
        unsure: &["اگر", "باید", "شاید", "می‌خواهم", "امیدوارم"],
        get_back: "باید این را بررسی کنم، بعداً به شما جواب می‌دهم.",
        written: false,
    },
    Tongue {
        code: "ur",
        name: "Urdu",
        letters: "",
        short: &[],
        asks: &[
            "کیا",
            "کیسے",
            "کیوں",
            "کون",
            "کب",
            "کہاں",
            "کتنا",
            "کتنے",
            "کتنی",
            "کس",
            "بتائیے",
        ],
        denies: &["نہیں", "نہ", "بغیر", "کبھی"],
        unsure: &["اگر", "چاہیے", "شاید", "چاہتا", "چاہتی", "امید"],
        get_back: "یہ دیکھنا ہوگا، جواب بعد میں دیا جائے گا۔",
        written: false,
    },
    Tongue {
        code: "pl",
        name: "Polish",
        letters: "ąćęłńóśźż",
        short: &[
            "i", "w", "na", "z", "do", "się", "nie", "to", "jest", "że", "po", "od", "był", "było",
            "były", "mam", "pan", "pani", "pana", "przez", "za", "dla", "jest", "o", "was",
        ],
        asks: &[
            "co",
            "jak",
            "jaki",
            "jaka",
            "jakie",
            "dlaczego",
            "czemu",
            "kto",
            "kiedy",
            "gdzie",
            "ile",
            "czy",
            "który",
            "która",
            "opowiedz",
            "opowiedzieć",
        ],
        denies: &["nie", "nigdy", "bez", "nikt", "nic", "żaden"],
        unsure: &[
            "jeśli",
            "gdyby",
            "powinniśmy",
            "powinien",
            "chcę",
            "chcemy",
            "chciałbym",
            "chciałabym",
            "może",
            "mam",
        ],
        get_back: "Muszę to sprawdzić, dam znać później.",
        written: false,
    },
    Tongue {
        code: "cs",
        name: "Czech",
        letters: "áčďéěíňóřšťúůýž",
        short: &[
            "a", "se", "v", "na", "je", "to", "že", "s", "z", "do", "pro", "jsem", "jste", "máte",
            "byl", "bylo", "byla", "ne", "při", "u", "vás", "o", "k",
        ],
        asks: &[
            "co",
            "jak",
            "jaký",
            "jaká",
            "jaké",
            "proč",
            "kdo",
            "kdy",
            "kde",
            "kolik",
            "který",
            "která",
            "řekněte",
            "povězte",
            "můžete",
        ],
        denies: &[
            "ne", "není", "nikdy", "bez", "nikdo", "nic", "nebyl", "nebylo",
        ],
        unsure: &[
            "kdyby", "jestli", "pokud", "bych", "měli", "chci", "chceme", "možná", "doufám",
        ],
        get_back: "To si musím ověřit, ozvu se vám později.",
        written: false,
    },
    Tongue {
        code: "hu",
        name: "Hungarian",
        letters: "áéíóöőúüű",
        short: &[
            "a", "az", "és", "hogy", "nem", "egy", "is", "van", "meg", "volt", "de", "ön", "önnek",
            "el", "még", "csak", "ki",
        ],
        asks: &[
            "mi",
            "mit",
            "milyen",
            "hogyan",
            "miért",
            "kicsoda",
            "mikor",
            "hol",
            "mennyi",
            "mennyibe",
            "hány",
            "hányan",
            "melyik",
            "meséljen",
        ],
        denies: &["nem", "nincs", "soha", "nélkül", "senki", "semmi"],
        unsure: &[
            "ha",
            "kellene",
            "szeretnék",
            "szeretnénk",
            "talán",
            "remélem",
        ],
        get_back: "Ennek utána kell néznem, később visszatérek rá.",
        written: false,
    },
    Tongue {
        code: "ca",
        name: "Catalan",
        letters: "àçèéíïòóúü·",
        short: &[
            "el", "la", "els", "les", "de", "que", "i", "en", "un", "una", "per", "amb", "és",
            "més", "va", "vau", "són", "al", "molt", "seva", "seu", "dels", "del", "no", "hi",
            "ha",
        ],
        asks: &[
            "què", "com", "quan", "on", "qui", "quant", "quants", "quanta", "quantes", "quina",
            "quin", "quins", "expliqui",
        ],
        denies: &["no", "mai", "sense", "ningú", "res", "cap"],
        unsure: &[
            "si", "hauria", "hauríem", "voldria", "vull", "volem", "potser", "espero",
        ],
        get_back: "Ho hauria de comprovar, ja li confirmaré.",
        written: false,
    },
    Tongue {
        code: "id",
        name: "Indonesian",
        letters: "é",
        short: &[
            "yang", "dan", "di", "ke", "dari", "untuk", "dengan", "ini", "itu", "anda", "saya",
            "kami", "tidak", "ada", "dalam", "per", "pada", "adalah", "akan", "sudah", "tim",
        ],
        asks: &[
            "apa",
            "bagaimana",
            "mengapa",
            "kenapa",
            "siapa",
            "kapan",
            "berapa",
            "ceritakan",
            "apakah",
            "mana",
            "jelaskan",
        ],
        denies: &["tidak", "bukan", "belum", "tanpa", "jangan", "pernah"],
        unsure: &[
            "jika",
            "kalau",
            "harus",
            "seharusnya",
            "ingin",
            "mungkin",
            "semoga",
        ],
        get_back: "Saya perlu memeriksanya dulu, nanti saya kabari.",
        written: false,
    },
    Tongue {
        code: "ro",
        name: "Romanian",
        letters: "ăâîșțşţ",
        short: &[
            "și", "în", "de", "la", "cu", "pe", "nu", "este", "un", "o", "care", "pentru", "mai",
            "ați", "sunt", "din", "a", "ai", "avut", "să",
        ],
        asks: &[
            "ce",
            "cum",
            "cine",
            "când",
            "unde",
            "cât",
            "câți",
            "câte",
            "povestiți",
            "spuneți",
        ],
        denies: &["nu", "niciodată", "fără", "nimeni", "nimic"],
        unsure: &[
            "dacă", "ar", "trebui", "aș", "vreau", "vrem", "poate", "sper",
        ],
        get_back: "Trebuie să verific și revin cu un răspuns.",
        written: false,
    },
    Tongue {
        code: "fi",
        name: "Finnish",
        letters: "äöå",
        short: &[
            "ja", "on", "ei", "se", "että", "oli", "olen", "kun", "mutta", "ovat", "te", "teidän",
            "siitä", "sen", "olla", "oliko",
        ],
        asks: &[
            "mitä", "mikä", "miten", "miksi", "kuka", "milloin", "missä", "kuinka", "montako",
            "kerro", "paljonko",
        ],
        denies: &["ei", "en", "emme", "eivät", "ilman", "koskaan"],
        unsure: &["jos", "pitäisi", "haluan", "haluamme", "ehkä", "toivon"],
        get_back: "Minun pitää tarkistaa tämä, palaan asiaan.",
        written: false,
    },
];

fn tongue(code: &str) -> Option<&'static Tongue> {
    TONGUES.iter().find(|t| t.code == code)
}

/// Written without spaces between the words, or with endings that hang on them.
fn runs_together(code: &str) -> bool {
    ["ja", "zh", "ko", "th"].contains(&code)
}

/// The language of a text, by its script, then by its short words. One this
/// can't tell apart is "", which is a language of its own.
fn language(text: &str) -> &'static str {
    let count = |of: fn(char) -> bool| text.chars().filter(|c| of(*c)).count();
    let kana = count(|c| ('\u{3040}'..='\u{30ff}').contains(&c));
    let han = count(|c| ('\u{4e00}'..='\u{9fff}').contains(&c));
    let hangul = count(|c| ('\u{ac00}'..='\u{d7af}').contains(&c));
    let arabic = count(is_arabic);
    let latin =
        count(|c| c.is_alphabetic() && c < '\u{250}' || ('\u{1e00}'..='\u{1eff}').contains(&c));
    // A sign of Japanese or Chinese is a whole word next to a letter.
    if (kana + han) * 3 > latin && kana + han > hangul {
        return if kana * 8 > han { "ja" } else { "zh" };
    }
    if hangul * 2 > latin {
        return "ko";
    }
    let has = |letters: &str| text.contains(|c| letters.contains(c));
    if arabic * 3 > latin * 2 {
        // Urdu and Persian have letters of their own.
        return match (has("ٹڈےںھ"), has("گچپژی")) {
            (true, _) => "ur",
            (_, true) => "fa",
            _ => "ar",
        };
    }
    if latin * 2 < text.chars().filter(|c| c.is_alphabetic()).count() {
        let lower = text.to_lowercase();
        let within = |from: char, to: char| count_in(&lower, from, to) > latin / 2;
        return match () {
            _ if within('\u{590}', '\u{5ff}') => "he",
            _ if within('\u{e00}', '\u{e7f}') => "th",
            _ if within('\u{530}', '\u{58f}') => "hy",
            _ if within('\u{370}', '\u{3ff}') => "el",
            _ if within('\u{900}', '\u{97f}') => {
                let nepali = [
                    "छ",
                    "छन्",
                    "हुन्छ",
                    "थियो",
                    "थिए",
                    "कति",
                    "कसरी",
                    "तपाईंको",
                    "छैन",
                    "हो",
                    "गर्नुभयो",
                ];
                if spelled(text).iter().any(|w| nepali.contains(&w.as_str())) {
                    "ne"
                } else {
                    "hi"
                }
            }
            _ if within('\u{400}', '\u{4ff}') => match whatlang::detect(text).map(|g| g.lang()) {
                _ if lower.contains(['і', 'ї', 'є', 'ґ']) => "uk",
                _ if lower.contains(['ы', 'э', 'ё']) => "ru",
                // Serbian and Macedonian.
                _ if lower.contains(['ј', 'љ', 'њ', 'ћ', 'ђ', 'џ', 'ќ', 'ѓ']) => "",
                Some(whatlang::Lang::Bul) => "bg",
                Some(whatlang::Lang::Ukr) => "uk",
                _ if spelled(text).iter().any(|w| {
                    [
                        "какво",
                        "защо",
                        "колко",
                        "къде",
                        "кога",
                        "беше",
                        "във",
                        "със",
                        "сте",
                    ]
                    .contains(&w.as_str())
                }) =>
                {
                    "bg"
                }
                _ => "ru",
            },
            _ => "",
        };
    }
    let words = spelled(text);
    let score = |t: &Tongue| score(t, text, &words);
    let best = TONGUES.iter().map(score).max().unwrap_or(0);
    let mut leaders = TONGUES.iter().filter(|t| best > 0 && score(t) == best);
    let guess = whatlang::detect(text);
    let sure = guess.as_ref().is_some_and(|g| g.is_reliable());
    let code = guess.map_or("", |g| match code_of(g.lang()) {
        "" => g.lang().code(),
        ours => ours,
    });
    match leaders.next() {
        // Short words of ours say little of a language we have no list for.
        Some(_) if sure && tongue(code).is_none() && best * 3 < words.len() => code,
        // As many of one as of the other.
        Some(first) => {
            let near = |t: &&Tongue| score(t) > 0 && score(t) + usize::from(t.written) >= best;
            tongue(code)
                .filter(near)
                .filter(|t| t.written || !first.written)
                .unwrap_or(first)
                .code
        }
        // Of two words there is no telling, but of whose letters they aren't.
        None if tongue(code).is_some_and(|t| foreign_letters(t, text)) => "",
        None => code,
    }
}

fn count_in(text: &str, from: char, to: char) -> usize {
    text.chars().filter(|c| (from..=to).contains(c)).count()
}

/// How much a text looks like this language: its short words, and those it asks with.
fn score(t: &Tongue, text: &str, words: &[String]) -> usize {
    if t.short.is_empty() || foreign_letters(t, text) {
        return 0;
    }
    let of = |list: &[&str]| words.iter().filter(|w| list.contains(&w.as_str())).count();
    of(t.short) * 2 + of(t.asks)
}

/// Letters the language doesn't have, but for those in names.
fn foreign_letters(t: &Tongue, text: &str) -> bool {
    !t.letters.is_empty()
        && text
            .split_whitespace()
            .filter(|w| !w.starts_with(char::is_uppercase))
            .flat_map(str::chars)
            .any(|c| c.is_alphabetic() && !c.is_ascii() && !t.letters.contains(c))
}

/// Whether a text can be in this language: no other one looks clearly more like it.
fn could_be(text: &str, code: &str) -> bool {
    let words = spelled(text);
    let of = |t: &Tongue| score(t, text, &words);
    match tongue(code) {
        Some(t) if !t.short.is_empty() => {
            text.chars()
                .filter(|c| c.is_alphabetic())
                .all(|c| c < '\u{250}' || ('\u{1e00}'..='\u{1eff}').contains(&c))
                && TONGUES
                    .iter()
                    .filter(|other| other.written)
                    .all(|other| of(other) <= of(t))
        }
        _ => language(text) == code,
    }
}

fn code_of(lang: whatlang::Lang) -> &'static str {
    use whatlang::Lang::*;
    match lang {
        Eng => "en",
        Spa => "es",
        Fra => "fr",
        Deu => "de",
        Ita => "it",
        Por => "pt",
        // Afrikaans and Azerbaijani: a short question looks just like them.
        Nld | Afr => "nl",
        Swe => "sv",
        Dan => "da",
        Nob => "nb",
        Tur | Aze => "tr",
        Vie => "vi",
        Pol => "pl",
        Ces => "cs",
        Hun => "hu",
        Cat => "ca",
        Ind => "id",
        Ron => "ro",
        Fin => "fi",
        _ => "",
    }
}

/// Whether a sentence asks for something, mark or no mark.
fn asks(sentence: &str) -> bool {
    if sentence.ends_with(['?', '？', '؟']) {
        return true;
    }
    let code = language(sentence);
    let Some(t) = tongue(code) else { return false };
    if runs_together(code) {
        let end = sentence.trim_end_matches(['.', '。', '！', '!', ' ']);
        return t.asks.iter().any(|a| sentence.contains(a)) || code == "ja" && end.ends_with('か');
    }
    /// These ask only when they open the sentence: "have you", not "we have".
    const OPENS: &[&str] = &[
        "do", "did", "does", "are", "is", "was", "were", "can", "could", "will", "would", "have",
        "has", "que", "qu", "che", "como", "come", "cuando", "quando", "quand", "donde", "onde",
        "dove", "quien", "quem", "qui", "chi", "cual", "cuanto", "tiene", "tienes", "puede",
        "puedes", "podría", "podrías", "avez", "est", "êtes", "pouvez", "pourriez", "peux",
        "haben", "hast", "sind", "können", "könnten", "kannst", "ha", "hai", "può", "puoi",
        "potrebbe", "potresti", "tem", "pode", "poderia", "conta", "heb", "hebt", "heeft", "kan",
        "kunt", "kun", "har", "kunde", "kunne", "var", "når", "när", "conte", "fala", "من", "ما",
        "أي", "ممكن",
    ];
    const BEFORE: &[&str] = &[
        "and", "so", "but", "okay", "ok", "y", "pero", "et", "mais", "und", "aber", "e", "ma", "o",
        "mas", "a", "en", "de", "com", "con", "por", "para", "alors", "also", "dann", "allora",
        "então", "entonces", "bueno", "vale", "og", "och", "men", "maar", "dus", "طيب", "و",
        "يعني", "هو",
    ];
    // At the start, after an "and" or "so": "the man who came" asks nothing.
    // Turkish and Vietnamese ask further on.
    let reach = if ["tr", "vi", "hi", "ne", "ur", "fa", "id", "hu", "he"].contains(&code) {
        usize::MAX
    } else {
        3
    };
    let words = spelled(sentence);
    let mut words = words.iter().filter(|w| *w != ",").take(reach);
    let mut led_in = true;
    words.any(|w| {
        let opening = led_in;
        led_in = led_in && BEFORE.contains(&w.as_str());
        if OPENS.contains(&w.as_str()) && !opening {
            return false;
        }
        t.asks.contains(&w.as_str())
            || code == "ar"
                && w.strip_prefix(['و', 'ف'])
                    .is_some_and(|w| t.asks.contains(&w))
    })
}

/// The question in what was heard, in its own words, for the heading. A
/// generated paraphrase can change the subject of the question or pick up an
/// earlier speaker.
pub fn question(heard: &str) -> Option<&str> {
    let parts: Vec<&str> = heard
        .split_inclusive(['.', '!', '?', '؟', '。', '！', '？', '\n'])
        .map(str::trim)
        .filter(|s| s.chars().filter(|c| c.is_alphanumeric()).count() >= 3)
        .collect();
    let last = parts.last()?;
    let asked = parts.iter().rev().find(|s| asks(s));
    Some(asked.unwrap_or(last))
}

/// Whether nothing was asked, as far as it shows. A small model finds a question
/// in anything.
pub fn only_talk(heard: &str) -> bool {
    /// Doubts want an answer too.
    const DOUBTS: &[&str] = &[
        "pero",
        "caro",
        "cara",
        "demasiado",
        "mais",
        "cher",
        "trop",
        "aber",
        "teuer",
        "zu",
        "ma",
        "troppo",
        "mas",
        "muito",
        "maar",
        "duur",
        "te",
        "men",
        "dyrt",
        "ama",
        "pahalı",
        "nhưng",
        "đắt",
        "でも",
        "高い",
        "しかし",
        "지만",
        "비싸",
        "但",
        "贵",
        "貴",
        "太",
        "لكن",
        "بس",
        "غالي",
    ];
    let code = language(heard);
    let Some(t) = tongue(code) else { return false };
    if heard.contains(['?', '？', '؟']) {
        return false;
    }
    if code == "en" {
        return only_talk_in_english(heard);
    }
    let words = spelled(heard);
    // One short sentence may ask without a word that shows it.
    if words.len() <= 10 || runs_together(code) && heard.chars().count() <= 25 {
        return false;
    }
    let has = |list: &[&str]| match runs_together(code) {
        true => list.iter().any(|a| heard.contains(a)),
        false => words.iter().any(|w| list.contains(&w.as_str())),
    };
    !has(t.asks) && !has(DOUBTS) && !(code == "ja" && asks(heard))
}

/// The instructions for an answer in this person's words.
pub fn instructions(profile: &VoiceProfile) -> String {
    let longest = match profile.sentence_words {
        0 => 14,
        n => n.clamp(10, 16),
    };
    let mut out = format!(
        "You help the user answer out loud when someone asks them something. You write the words \
         the user can say back, as the user.\n\n\
         First work out what the other person really wants to know. They may ramble, make small \
         talk, or be misheard by the microphone. Then find the notes that answer it.\n\n\
         SAY: the answer itself, in one full spoken sentence. If they ask about something the \
         user did, say what came of it.\n\
         Nothing after that line.\n\n\
         Rules:\n\
         - It is at most {longest} words and is something a person would say out loud.\n\
         - Say only what the notes say, in the words the notes use. Add no reasons, results, \
         feelings or promises of your own.\n\
         - Copy numbers and names exactly, with the words they belong to.\n\
         - Keep \"we\", \"not\", \"about\", \"if\", \"should\" and \"used to\" where the notes have them.\n\
         - The user is \"I\", never \"you\". Never mention the notes.\n\
         - If the notes don't have the answer, SAY is: I don't have that with me.\n"
    );
    if profile.contractions {
        out.push_str("- Say \"I'm\" and \"don't\", not \"I am\" and \"do not\".\n");
    }
    if !profile.phrases.is_empty() {
        out.push_str(&format!(
            "- The user often says: {}. Use one of these at most, only where it fits.\n",
            profile.phrases.join("; ")
        ));
    }
    out.push_str(EXAMPLES);
    out
}

/// Someone else's answers, so that a small model sees the form filled in: a
/// worry, a fact that isn't there, and two questions at once.
const EXAMPLES: &str = "
Examples, for a baker whose notes say: Sold 40 loaves a day in 2019, 200 now. Hired two people. We should have hired sooner. A loaf is 5 euros. The flour is from a mill nearby.

The other person: Five euros is a lot for bread, isn't it?
SAY: A loaf is 5 euros, and the flour is from a mill nearby.

The other person: How many wedding cakes did you make last year?
SAY: I don't have that with me.

The other person: So, lovely shop. Um, has it been growing, and what would you change?
SAY: We sold 40 loaves a day in 2019, it's 200 now, and we should have hired sooner.
";

/// Words that ask for something, for a question written without its mark, and
/// words of doubt, which want an answer too.
const ASKING: [&str; 30] = [
    "what",
    "what's",
    "how",
    "how's",
    "why",
    "who",
    "when",
    "where",
    "which",
    "whose",
    "tell",
    "explain",
    "describe",
    "walk",
    "talk",
    "wonder",
    "wondering",
    "wondered",
    "curious",
    "question",
    "any",
    "but",
    "too",
    "expensive",
    "worried",
    "worry",
    "concerned",
    "concern",
    "sure",
    "problem",
];

/// Whether nothing was asked, as far as English shows it. A small model finds
/// a question in anything, so it is told.
fn only_talk_in_english(heard: &str) -> bool {
    let words = plain_words(heard);
    let english = words
        .iter()
        .filter(|w| JOINING.contains(&w.as_str()))
        .count()
        * 8
        >= words.len();
    let asks = |w: &String| ASKING.contains(&w.as_str());
    // "Do you", "could you", "are you", but not "thank you".
    let asks_you = |w: &[String]| {
        w[1] == "you"
            && [
                "do", "did", "are", "were", "have", "can", "could", "will", "would",
            ]
            .contains(&w[0].as_str())
    };
    english && !heard.contains('?') && !words.iter().any(asks) && !words.windows(2).any(asks_you)
}

/// The parts of the notes, each heading with what stands under it.
fn sections(notes: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut from, mut at) = (0, 0);
    for block in notes.split("\n\n") {
        let end = at + block.len();
        // Japanese and Chinese have no spaces to count.
        let heading = block.split_whitespace().count() <= 6
            && block.chars().count() <= longest_heading(block)
            && !block
                .trim_end()
                .ends_with(['.', '!', '?', ':', '؟', '。', '！', '？']);
        if !heading || end == notes.len() {
            parts.push(notes[from..end].trim());
            from = (end + 2).min(notes.len());
        }
        at = end + 2;
    }
    parts.retain(|p| !p.is_empty());
    parts
}

/// One thing the notes say, and where it stands.
struct Fact<'a> {
    text: &'a str,
    heading: &'a str,
    section: usize,
    terms: Vec<Term>,
}

/// A word that carries meaning, ready to be compared.
#[derive(Clone, Debug)]
struct Term {
    stem: String,
    number: bool,
    /// Under a "not", "no" or "never".
    denied: bool,
    /// Place among all the words, for what stands next to what.
    at: usize,
}

/// Words that claim nothing on their own. Not here on purpose: "most", "only",
/// "every", "always", "now", "before", "more", which do.
const LIGHT: &[&str] = &[
    "the", "a", "an", "of", "to", "in", "on", "and", "is", "it", "for", "that", "this", "with",
    "at", "be", "was", "are", "as", "by", "or", "from", "we", "i", "you", "they", "have", "had",
    "has", "were", "our", "am", "been", "being", "do", "did", "does", "done", "get", "got", "go",
    "went", "gone", "going", "take", "took", "taken", "make", "made", "work", "worked", "working",
    "spent", "but", "he", "she", "him", "her", "his", "my", "me", "us", "them", "their", "your",
    "its", "its", "there", "here", "what", "which", "who", "how", "when", "where", "then", "also",
    "just", "so", "well", "really", "actually", "honestly", "yeah", "yes", "okay", "thing", "way",
    "bit", "into", "onto", "not", "no", "would", "should", "could", "will", "can", "if", "used",
    "these", "those", "such", "time", "up", "out", "myself", "than", "takes", "goes", "makes",
    "gets", "mine", "ours", "one's", "since", "while", "about", "around",
];

/// Words for the same thing, and verbs that change shape. Kept to pairs that
/// can stand in for each other without changing what is claimed.
const SAME: &[&[&str]] = &[
    &["lead", "led", "leading", "leads"],
    &["build", "built", "building"],
    &["speak", "spoke", "spoken", "talk", "talked", "talking"],
    &["earlier", "sooner"],
    &["big", "bigger", "large", "larger"],
    &[
        "cut", "drop", "dropped", "fell", "fall", "down", "reduced", "lower",
    ],
    &["begin", "began", "start", "started", "starting"],
    &["come", "came", "coming", "comes"],
    &["win", "won", "winning"],
    &["write", "wrote", "written", "writing"],
    &["keep", "kept", "keeping"],
    &["sell", "sold", "selling"],
    &["find", "found", "finding"],
    &["feel", "felt", "feels"],
    &["leave", "left", "leaving"],
    &["know", "knew", "known"],
    &["say", "said", "saying"],
    &["buy", "bought"],
    &["teach", "taught"],
    &["give", "gave", "given"],
    &["pay", "paid", "paying"],
    &["shrink", "smaller", "small"],
    &["hard", "difficult", "tough"],
    &["everyone", "everybody"],
    &["stuck", "stick"],
    &["because", "due", "therefore", "why", "reason"],
];

/// A thing that was wished, guessed or planned is not a thing that happened.
const UNSURE: &[&str] = &[
    "would",
    "should",
    "could",
    "might",
    "may",
    "maybe",
    "perhaps",
    "if",
    "want",
    "wants",
    "wanted",
    "wish",
    "hope",
    "guess",
    "planning",
    "will",
    "probably",
    "unless",
    "أعتقد",
    "ممكن",
    "لو",
    "عايز",
];

/// "Most owners" is not "owners", "under half" is not "half".
const LIMITS: &[&str] = &[
    "most",
    "some",
    "under",
    "over",
    "almost",
    "nearly",
    "only",
    "few",
    "less",
    "more",
    "least",
    "sometimes",
    "often",
    "usually",
];

const DENIES: &[&str] = &[
    "not", "no", "never", "without", "nobody", "nothing", "none", "neither", "nor", "مش", "ما",
    "لا", "لم", "لن", "ليس", "بدون", "مفيش",
];

fn is_arabic(c: char) -> bool {
    ('\u{600}'..='\u{6ff}').contains(&c)
}

/// Lower case, one spelling: "I'd" is "i would", "780,000" is "780000",
/// "twenty nine" is "29" and "30%" is "30 percent". A comma or the like stays
/// as a word of its own, for where a "not" ends.
fn spelled(text: &str) -> Vec<String> {
    let mut plain = String::new();
    // "No-shows" are not a "no".
    let text = text.to_lowercase().replace('’', "'").replace(" no-", " no");
    // The wide signs of Japanese and Chinese.
    let text: String = text
        .chars()
        .map(|c| match c {
            '０'..='９' | '，' | '．' | '％' | '：' => {
                char::from_u32(c as u32 - 0xfee0).unwrap_or(c)
            }
            '、' => ',',
            _ => c,
        })
        .collect();
    let mut letters = text.chars().peekable();
    while let Some(c) = letters.next() {
        let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
        match c {
            ',' if digit(plain.chars().last()) && digit(letters.peek().copied()) => {}
            '٠'..='٩' => plain.push(char::from(b'0' + (c as u32 - '٠' as u32) as u8)),
            '۰'..='۹' => plain.push(char::from(b'0' + (c as u32 - '۰' as u32) as u8)),
            '%' | '٪' => plain.push_str(" percent "),
            '£' => plain.push_str(" pound "),
            '€' => plain.push_str(" euro "),
            '$' => plain.push_str(" dollar "),
            ',' | ';' | ':' | '،' | '؛' | '(' | ')' => plain.extend([c, ' ']),
            '-' | '–' | '—' | '/' => plain.push(' '),
            _ => plain.push(c),
        }
    }
    let mut words: Vec<String> = Vec::new();
    // The last word is the start of a number like "780 000".
    let mut goes_on = false;
    for word in plain.split_whitespace() {
        let stop = word.ends_with([',', ';', ':', '،', '؛', '(', ')']);
        let bare = word.trim_matches(|c: char| !c.is_alphanumeric());
        let whole = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
        let last = words.last().filter(|l| whole(l)).cloned();
        let went_on = std::mem::replace(&mut goes_on, whole(bare) && bare.len() <= 3);
        if whole(bare) {
            match last {
                Some(l) if went_on && bare.len() == 3 => {
                    *words.last_mut().unwrap() = l + bare;
                }
                _ => words.push(bare.to_string()),
            }
        } else if let Some(n) = number_word(bare) {
            match (last.and_then(|l| l.parse::<u64>().ok()), n) {
                (Some(l), 100 | 1_000 | 1_000_000) => {
                    *words.last_mut().unwrap() = (l * n).to_string()
                }
                (Some(l), 1..=9) if (20..100).contains(&l) && l % 10 == 0 => {
                    *words.last_mut().unwrap() = (l + n).to_string();
                }
                _ => words.push(n.to_string()),
            }
        } else if let Some(start) = bare.strip_suffix("n't") {
            let start = match start {
                "ca" => "can",
                "wo" => "will",
                s => s,
            };
            words.extend([start.to_string(), "not".into()]);
        } else if let Some((start, end)) = bare.split_once('\'') {
            words.push(start.to_string());
            words.extend(match end {
                "d" => Some("would".to_string()),
                "ll" => Some("will".to_string()),
                "m" | "re" | "ve" => Some("am".to_string()),
                _ => None,
            });
        } else if bare == "cannot" {
            words.extend(["can".to_string(), "not".into()]);
        } else if !bare.is_empty() {
            words.push(bare.to_string());
        }
        if stop {
            words.push(",".into());
        }
    }
    words
}

fn number_word(word: &str) -> Option<u64> {
    const ONES: [&str; 21] = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
        "twenty",
    ];
    const TENS: [&str; 7] = [
        "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    if let Some(n) = ONES.iter().position(|w| *w == word) {
        return Some(n as u64);
    }
    if let Some(n) = TENS.iter().position(|w| *w == word) {
        return Some(n as u64 * 10 + 30);
    }
    match word {
        "hundred" => Some(100),
        "thousand" => Some(1_000),
        "million" => Some(1_000_000),
        _ => None,
    }
}

/// The word without its ending, so that "drilling" meets "drilled".
fn stem(word: &str) -> String {
    if let Some(same) = SAME.iter().find(|s| s.contains(&word)) {
        return same[0].to_string();
    }
    if word.chars().any(is_arabic) {
        let mut w = word;
        for start in ["وال", "بال", "لل", "ال", "و", "ب", "ل"] {
            if let Some(rest) = w.strip_prefix(start).filter(|r| r.chars().count() >= 3) {
                w = rest;
                break;
            }
        }
        for end in ["ها", "نا", "ات", "ين", "ون", "ة", "ه", "ت", "ش"] {
            if let Some(rest) = w.strip_suffix(end).filter(|r| r.chars().count() >= 3) {
                w = rest;
                break;
            }
        }
        return w.to_string();
    }
    if !word.is_ascii() {
        return word.to_string();
    }
    let mut w = word.to_string();
    for (end, least, put) in [
        ("ment", 9, ""),
        ("ies", 5, "y"),
        ("ing", 6, ""),
        ("ed", 5, ""),
        ("es", 5, "e"),
        ("s", 4, ""),
    ] {
        if w.len() >= least && w.ends_with(end) && !w.ends_with("ss") {
            w.truncate(w.len() - end.len());
            w.push_str(put);
            break;
        }
    }
    let b = w.as_bytes();
    if w.len() > 3 && b[b.len() - 1] == b[b.len() - 2] && !w.ends_with("ss") && !w.ends_with("ll") {
        w.pop();
    }
    if w.len() > 3 && w.ends_with('e') {
        w.pop();
    }
    match SAME.iter().find(|s| s.contains(&w.as_str())) {
        Some(same) => same[0].to_string(),
        None => w,
    }
}

fn terms(text: &str) -> Vec<Term> {
    let words = spelled(text);
    let mut out: Vec<Term> = Vec::new();
    // How many more words a "not" reaches.
    let mut reach = 0;
    for (at, word) in words.iter().enumerate() {
        if [",", "and", "but", "because", "so", "و", "بس"].contains(&word.as_str()) {
            reach = 0;
            continue;
        }
        if DENIES.contains(&word.as_str()) {
            reach = 4;
        }
        let number = word.chars().all(|c| c.is_ascii_digit());
        let quiet = LIGHT.contains(&word.as_str()) || UNSURE.contains(&word.as_str());
        if number || !quiet && !(DENIES.contains(&word.as_str()) && !word.starts_with("no")) {
            out.push(Term {
                stem: if number { word.clone() } else { stem(word) },
                number,
                denied: reach > 0 && !DENIES.contains(&word.as_str()),
                at,
            });
            reach -= i32::from(reach > 0);
        }
    }
    out
}

/// Everything the notes say, one thing at a time. What stands under one heading
/// belongs together; without a heading, what stands on one line does.
fn facts(notes: &str) -> Vec<Fact<'_>> {
    let mut out: Vec<Fact> = Vec::new();
    let mut section = 0;
    for part in sections(notes) {
        let mut heading = "";
        let before = out.len();
        for line in part.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let bullet = line.starts_with(['-', '•', '*']);
            let line = line.trim_start_matches(['-', '•', '*', '#', ' ']);
            let short = line.split_whitespace().count() <= 8
                && line.chars().count() <= longest_heading(line);
            if short
                && !bullet
                && out.len() == before
                && heading.is_empty()
                && !line.ends_with(['.', '!', '?', '؟', '。', '।', '۔', '։', ';'])
            {
                heading = line.trim_end_matches(':');
                continue;
            }
            if heading.is_empty() && out.len() > before {
                section += 1;
            }
            // Not inside "4.5".
            for text in line
                .split_inclusive(['!', '?', '؟', '。', '！', '？', '।', '۔', '։', ';', '؛'])
                .flat_map(|l| l.split_inclusive(". "))
            {
                let text = text.trim().trim_end_matches([';', '؛']);
                if !text.is_empty() {
                    out.push(Fact {
                        text,
                        heading,
                        section,
                        terms: terms(text),
                    });
                }
            }
        }
        // A part with a heading only: that is what it says.
        if !heading.is_empty() && out.len() == before {
            out.push(Fact {
                text: heading,
                heading,
                section,
                terms: terms(heading),
            });
        }
        section += 1;
    }
    out
}

/// In signs: without spaces, one is a word, or close to it.
fn longest_heading(line: &str) -> usize {
    match line.contains(|c: char| {
        ('\u{e00}'..='\u{e7f}').contains(&c) || ('\u{3040}'..='\u{9fff}').contains(&c)
    }) {
        true => 20,
        false => 60,
    }
}

/// Whether a fact is a wish, a guess or a plan.
fn unsure(words: &[String]) -> bool {
    has_any(words, UNSURE)
        || words
            .windows(2)
            .any(|w| w[0].starts_with("plan") && w[1] == "to")
}

fn has_any(words: &[String], list: &[&str]) -> bool {
    words.iter().any(|w| list.contains(&w.as_str()))
}

/// Whether these words of a line say what the fact says, and nothing else.
fn agrees(line: &[String], part: &[Term], fact: &Fact, before: &[Fact]) -> bool {
    let words = spelled(fact.text);
    // A name in place of the "him" that stands for it, or where the note has
    // no subject: "29 pounds a month".
    let stands_for = |t: &Term| {
        (has_any(&words, &["he", "him", "his", "she", "her", "they", "them"])
            || fact.terms.first().is_some_and(|f| f.number && f.at == 0))
            && before
                .iter()
                .any(|f| f.section == fact.section && is_name(&t.stem, f.text))
    };
    let mut found: Vec<usize> = Vec::new();
    for t in part {
        let same = |f: &&Term| {
            f.stem == t.stem
                && f.denied == t.denied
                && (!t.number || same_thing(line, t, &words, f, fact))
        };
        match fact.terms.iter().find(same) {
            Some(f) => found.push(f.at),
            None if stands_for(t) => {}
            None => return false,
        }
    }
    // The other way round is another claim: "from 11 to 4", "from 4 to 11".
    let mut longest = vec![1; found.len()];
    for i in 0..found.len() {
        for j in 0..i {
            if found[j] <= found[i] {
                longest[i] = longest[i].max(longest[j] + 1);
            }
        }
    }
    if longest
        .iter()
        .max()
        .is_some_and(|l| l * 3 < found.len() * 2)
    {
        return false;
    }
    let numbers: Vec<usize> = part
        .iter()
        .filter(|t| t.number)
        .filter_map(|t| {
            fact.terms
                .iter()
                .find(|f| f.number && f.stem == t.stem)
                .map(|f| f.at)
        })
        .collect();
    if numbers.windows(2).any(|n| n[0] > n[1]) {
        return false;
    }
    if !keeps_heads(&words, fact, &found) {
        return false;
    }
    // "Most", "under" and the like go with the word they limit.
    for (i, limit) in words
        .iter()
        .enumerate()
        .filter(|(_, w)| LIMITS.contains(&w.as_str()))
    {
        let limited = fact.terms.iter().find(|f| f.at > i && f.at <= i + 2);
        if limited.is_some_and(|f| found.contains(&f.at)) && !line.contains(limit) {
            return false;
        }
    }
    // Under "What I want next", a bare line is a wish too.
    let bare = !has_any(&words, &["i", "we"]);
    let wish = unsure(&words) || bare && unsure(&spelled(fact.heading));
    if unsure(line) != wish || words.contains(&"used".into()) != line.contains(&"used".into()) {
        return false;
    }
    if has_any(line, &["because"]) && !fact.terms.iter().any(|f| f.stem == "because") {
        return false;
    }
    // Who did it. "Led a team" is "I led a team", "Jonas led" is not.
    let first_person = has_any(line, &["i", "we"]);
    if first_person && !has_any(&words, &["i", "we"]) {
        let about_me = has_any(&spelled(fact.heading), &["me", "myself", "my", "i"]);
        let theirs = has_any(&words[..words.len().min(1)], &["he", "she", "they", "it"]);
        let opens = fact.terms.first().zip(part.first());
        let opens = opens.is_some_and(|(f, p)| f.number && f.at == 0 || f.stem == p.stem)
            && !has_any(&words[..1], &["the", "a", "an"]);
        let not_mine = about_me && !line.contains(&"i".into());
        if theirs || not_mine || !about_me && !opens {
            return false;
        }
    }
    let third = ["he", "she", "his", "him"];
    !(line.first().is_some_and(|w| w == "you") && !words.contains(&"you".into()))
        && !(has_any(line, &third) && !has_any(&words, &["he", "she", "his", "him", "her"]))
}

/// Whether every clause that is used keeps what it is about. Without its
/// "stops", "that stops the swarm getting stuck" says the opposite.
fn keeps_heads(words: &[String], fact: &Fact, found: &[usize]) -> bool {
    let ends = |w: &String| [",", "and", "but", "which", "so", "because"].contains(&w.as_str());
    // In Arabic the "and" is part of the next word.
    let joined = |w: &String| w.starts_with('و') && w.chars().count() > 3;
    let mut from = 0;
    while from < words.len() {
        let to = words
            .iter()
            .enumerate()
            .skip(from)
            .find(|(i, w)| ends(w) || *i > from && joined(w))
            .map_or(words.len(), |(i, _)| i);
        let subject = words[from..to]
            .iter()
            .take(4)
            .position(|w| ["i", "we", "he", "she", "they", "it"].contains(&w.as_str()))
            .map_or(from, |n| from + n);
        let head = fact.terms.iter().find(|t| {
            (subject..to).contains(&t.at)
                && !["later", "now", "then", "first", "responsible"].contains(&words[t.at].as_str())
        });
        let used = found.iter().any(|at| (from..to).contains(at));
        if used && head.is_some_and(|h| !found.contains(&h.at)) {
            return false;
        }
        from = to + usize::from(words.get(to).is_some_and(ends));
    }
    true
}

/// Whether a number counts the same thing in both: "six weeks" is not "six
/// people".
fn same_thing(line: &[String], t: &Term, words: &[String], f: &Term, fact: &Fact) -> bool {
    let counted = |words: &[String], at: usize| -> Vec<String> {
        words[at + 1..]
            .iter()
            .filter(|w| !["a", "of", "the"].contains(&w.as_str()))
            .take(3)
            .take_while(|w| {
                !LIGHT.contains(&w.as_str())
                    && *w != ","
                    && !w.starts_with(|c: char| c.is_ascii_digit())
            })
            .map(|w| stem(w))
            .collect()
    };
    let (here, there) = (counted(line, t.at), counted(words, f.at));
    match (here.first(), there.is_empty()) {
        (Some(unit), false) => there.contains(unit),
        // "310 000 euros against a plan of 280 000": the euros go for both. But
        // "week two" is not "two weeks".
        (Some(unit), true) => fact
            .terms
            .iter()
            .any(|x| x.stem == *unit && x.at + 1 != f.at),
        // "A team of five" is not "five weeks".
        (None, _) if t.at > 1 && line[t.at - 1] == "of" => {
            let whole = stem(&line[t.at - 2]);
            words[f.at.saturating_sub(3)..f.at]
                .iter()
                .any(|w| stem(w) == whole)
        }
        (None, _) => true,
    }
}

/// Written with a capital inside a sentence.
fn is_name(stem_of: &str, text: &str) -> bool {
    text.split_whitespace().any(|w| {
        w.starts_with(char::is_uppercase) && spelled(w).first().is_some_and(|s| stem(s) == stem_of)
    })
}

/// The facts a line comes from, when it says nothing they don't. A line may
/// join two that stand close together.
fn comes_from(line: &str, facts: &[Fact]) -> Option<Vec<usize>> {
    if let Some(i) = facts.iter().position(|f| claim(f.text) == claim(line)) {
        return Some(vec![i]);
    }
    let words = spelled(line);
    let said = terms(line);
    // "Five years there": where?
    if words.last().is_some_and(|w| w == "there") {
        return None;
    }
    if said.is_empty() || said.len() == 1 && !said[0].number {
        return None;
    }
    let sound = |part: &[Term], i: usize| agrees(&words, part, &facts[i], &facts[..i]);
    let denies = |i: usize| has_any(&spelled(facts[i].text), DENIES);
    if let Some(i) =
        (0..facts.len()).find(|i| sound(&said, *i) && (!has_any(&words, DENIES) || denies(*i)))
    {
        return Some(vec![i]);
    }
    for i in 0..facts.len() {
        for j in 0..facts.len() {
            if i == j || facts[i].section != facts[j].section || i.abs_diff(j) > 2 {
                continue;
            }
            if has_any(&words, DENIES) && !denies(i) && !denies(j) {
                continue;
            }
            for cut in 2..said.len().saturating_sub(1) {
                // Put side by side with nothing in between, two things run into one.
                let between = &words[said[cut - 1].at + 1..said[cut].at];
                if !has_any(between, &[",", "and", "but", "to", "then"]) {
                    continue;
                }
                if sound(&said[..cut], i) && sound(&said[cut..], j) {
                    return Some(vec![i, j]);
                }
            }
        }
    }
    None
}

fn claim(text: &str) -> String {
    spelled(text)
        .join(" ")
        .trim_end_matches([',', ' '])
        .to_string()
}

/// Starts with a word that stands for something said before. "It's 29 pounds"
/// does well enough alone.
fn leans(text: &str) -> bool {
    !["It's ", "It is ", "It costs "]
        .iter()
        .any(|s| text.starts_with(s))
        && has_any(
            &spelled(text)[..1],
            &["that", "it", "this", "he", "she", "they", "these", "those"],
        )
}

/// "I don't have that number", and nothing more.
fn does_not_know(line: &str) -> bool {
    let words = spelled(line);
    has_any(&words, &["not"])
        && has_any(&words, &["have", "know", "sure"])
        && terms(line).iter().all(|t| {
            [
                "have", "know", "number", "figure", "detail", "sure", "sorry", "yet", "answer",
            ]
            .contains(&t.stem.as_str())
        })
}

/// Whether a point only says again what the lines before it do.
fn said_already(point: &str, answer: &Suggestion) -> bool {
    let before = terms(&format!("{} {}", answer.say, answer.points.join(" ")));
    let words = terms(point);
    let again = words
        .iter()
        .filter(|w| before.iter().any(|b| b.stem == w.stem))
        .count();
    again * 5 >= words.len() * 4
}

/// A line without its bullet, label, quotes and "Yes,", which would answer more
/// than the rest of it does.
fn tidy(line: &str) -> String {
    let line = line
        .replace("**", "")
        .replace(" — ", ", ")
        .replace(" – ", ", ")
        .replace('—', ", ");
    let bullet = |c: char| c.is_whitespace() || "\"“”-•*".contains(c);
    let mut line = line.trim_matches(bullet);
    if let Some((number, rest)) = line.split_once(". ") {
        if number.len() == 1 && number.starts_with(|c: char| c.is_ascii_digit()) {
            line = rest.trim_matches(bullet);
        }
    }
    for label in ["SAY:", "Say:", "say:"] {
        line = line
            .strip_prefix(label)
            .unwrap_or(line)
            .trim_matches(bullet);
    }
    for yes in [
        "Yes, ",
        "No, ",
        "Yeah, ",
        "Well, ",
        "نعم، ",
        "أيوه، ",
        "لا، ",
    ] {
        line = line.strip_prefix(yes).unwrap_or(line);
    }
    // "iOS" keeps its small letter.
    let small = line
        .split(' ')
        .next()
        .is_some_and(|w| !w.contains(char::is_uppercase));
    let mut letters = line.chars();
    match letters.next() {
        Some(first) if small => first.to_uppercase().chain(letters).collect(),
        _ => line.to_string(),
    }
}

/// What the model wrote, as far as the notes bear it out.
#[derive(Default)]
struct Written {
    /// It says the notes don't have it.
    unknown: bool,
    /// The answer itself, with the fact it comes from.
    say: Option<(String, usize)>,
    points: Vec<(String, usize)>,
}

/// Checks each line the model wrote. A small model makes things up, so a line
/// only stays when the notes say it. When it is their sentence in other words
/// that can't be checked, their sentence takes its place.
fn read_answer(raw: &str, facts: &[Fact], notes: &str) -> Written {
    // The form and its examples, given back instead of filled in.
    let bare = |line: &str| line.trim_end_matches('.').to_lowercase();
    let form: Vec<String> = instructions(&VoiceProfile::default())
        .lines()
        .map(|l| bare(&tidy(l)))
        .collect();
    let mut out = Written::default();
    let raw = plain_reply(raw);
    // "Sure, here it is:" may come before.
    let label = |l: &&str| l.trim_start().to_uppercase().starts_with("SAY");
    let raw = match raw.lines().position(|l| label(&l)) {
        Some(at) => raw.lines().skip(at).collect::<Vec<_>>().join("\n"),
        None => raw,
    };
    let mut first = true;
    // Now and then it puts all of it on one line.
    let rows: Vec<String> = raw.lines().map(tidy).collect();
    for line in rows.iter().flat_map(|l| l.split_inclusive(". ")).map(tidy) {
        if does_not_know(&line) {
            out.unknown |= first;
            first = false;
            continue;
        }
        if line.is_empty() || line.ends_with(['?', '؟']) || form.contains(&bare(&line)) {
            continue;
        }
        // "I would suggest: we should have hired sooner."
        let after = line.split_once(": ").map(|(_, rest)| tidy(rest));
        let said = [Some(line.clone()), after]
            .into_iter()
            .flatten()
            .find_map(|l| Some((comes_from(&l, facts)?, l)));
        let found = match said {
            Some((from, text)) => {
                let text = with_name(as_we(text, &from, facts), from[0], facts, notes);
                Some((text, from[0]))
            }
            None => closest(&line, facts)
                .map(|i| (with_name(facts[i].text.to_string(), i, facts, notes), i)),
        };
        match found {
            Some(say) if first => out.say = Some(say),
            Some(point) => out.points.push(point),
            None => {}
        }
        first = false;
    }
    out
}

/// The fact a line puts in other words: most of what it says is in there.
fn closest(line: &str, facts: &[Fact]) -> Option<usize> {
    let said = terms(line);
    let shared = |f: &Fact| {
        said.iter()
            .filter(|t| f.terms.iter().any(|x| x.stem == t.stem))
            .count()
    };
    let (i, n) = facts
        .iter()
        .map(shared)
        .enumerate()
        .rev()
        .max_by_key(|(_, n)| *n)?;
    (n > 0 && n * 2 >= said.len() && !leans(facts[i].text)).then_some(i)
}

/// The answer as it is shown: their sentence, and what the notes add to it in
/// the same place. A very long one is made shorter when that can be checked.
fn put_together<E>(
    profile: &VoiceProfile,
    asking: &str,
    from: usize,
    facts: &[Fact],
    notes: &str,
    write: &mut impl FnMut(&str, &str, i32) -> Result<String, E>,
) -> Result<Suggestion, E> {
    const POINTS: usize = 2;
    let words = |s: &str| s.split_whitespace().count();
    let near = |i: &usize| {
        facts
            .get(*i)
            .is_some_and(|f| f.section == facts[from].section)
    };
    let mut say = in_full(profile, asking, from, facts, notes);
    let before = from.wrapping_sub(1);
    if words(&say) > LONG {
        let raw = write(
            &instructions(profile),
            &request(asking, &[&facts[from]]),
            100,
        )?;
        let shorter = read_answer(&raw, facts, notes)
            .say
            .filter(|(s, i)| *i == from && is_whole(s, facts[from].text));
        say = shorter.map_or(say, |(s, _)| s);
    }
    let mut answer = Suggestion {
        say,
        ..Default::default()
    };
    for i in [from + 1, from + 2, before].into_iter().filter(near) {
        let text = facts[i].text;
        if answer.points.len() < POINTS && words(text) > 2 && !said_already(text, &answer) {
            answer.points.push(aloud(profile, i, facts, notes));
        }
    }
    Ok(answer)
}

/// More words than this are a lot to say in one go.
const LONG: usize = 30;

/// The sentence as it is said, with the one before it where it can't do without:
/// "It had no tests" needs what it is about.
fn in_full(
    profile: &VoiceProfile,
    asking: &str,
    from: usize,
    facts: &[Fact],
    notes: &str,
) -> String {
    let say = aloud(profile, from, facts, notes);
    // "What does it cost?" has said what "it" is.
    let known = say.to_lowercase().starts_with("it ") && has_any(&spelled(asking), &["it"]);
    let Some(before) = from
        .checked_sub(1)
        .filter(|b| facts[*b].section == facts[from].section)
    else {
        return say;
    };
    let count = |s: &str| s.split_whitespace().count();
    match !known
        && (leans(&say) || goes_on(&say) || whom(&say))
        && count(&say) + count(facts[before].text) <= LONG
    {
        true => format!("{} {say}", aloud(profile, before, facts, notes)),
        false => say,
    }
}

/// "I met her the same week": who?
fn whom(text: &str) -> bool {
    let words = spelled(text);
    has_any(
        &words[..words.len().min(6)],
        &["he", "she", "they", "him", "her", "them", "his", "their"],
    )
}

/// "Since then I ask first" tells the second half of something.
fn goes_on(text: &str) -> bool {
    let text = text.to_lowercase();
    [
        "since then",
        "after that",
        "before that",
        "then ",
        "in the end",
        "so ",
        "but ",
    ]
    .iter()
    .any(|s| text.starts_with(s))
}

/// A line of the model's own that can't come out as "We have 9 shops sell it":
/// it has "I have" only where the notes do.
fn is_whole(line: &str, note: &str) -> bool {
    let (line, note) = (spelled(line), spelled(note));
    let has = |words: &[String]| {
        words.windows(2).any(|w| {
            ["i", "we"].contains(&w[0].as_str()) && ["have", "had"].contains(&w[1].as_str())
        })
    };
    has_any(&line, &["i", "we", "my", "our", "it", "the"]) && (!has(&line) || has(&note))
}

/// A sentence of the notes the way it is said: "Led a team of five" gets its
/// "I". Only where that is sure to be right; any other stays as it stands.
fn aloud(profile: &VoiceProfile, from: usize, facts: &[Fact], notes: &str) -> String {
    /// Never "made in Italy" and the like: they don't stand for "was made".
    const DID: &[&str] = &[
        "led", "took", "began", "went", "chose", "wrote", "sold", "bought", "lost", "won", "ran",
        "grew", "gave", "taught", "want", "like", "love", "enjoy", "prefer", "am", "would", "can",
        "tend", "hope", "know", "speak",
    ];
    /// These do, unless they say what was made.
    const MAYBE: &[&str] = &[
        "built", "made", "kept", "cut", "held", "set", "got", "found", "brought",
    ];
    const WHAT: &[&str] = &[
        "a", "an", "the", "my", "our", "two", "three", "four", "five", "six", "more", "new",
    ];
    let text = with_name(facts[from].text.to_string(), from, facts, notes);
    let words = spelled(&text);
    let word = |i: usize| words.get(i).map_or("", String::as_str);
    let what = WHAT.contains(&word(1)) || word(1).starts_with(|c: char| c.is_ascii_digit());
    let does = DID.contains(&word(0)) && !["by", "be"].contains(&word(1))
        || what && (MAYBE.contains(&word(0)) || word(0).ends_with("ed"));
    let is = ["good", "best", "bad", "better", "slow"].contains(&word(0))
        && ["at", "with"].contains(&word(1));
    let ours = || {
        let part = facts
            .iter()
            .filter(|f| f.section == facts[from].section)
            .flat_map(|f| spelled(f.text))
            .collect::<Vec<_>>();
        has_any(&part, &["we"]) && !has_any(&part, &["i"])
    };
    let mut letters = text.chars();
    let small = letters
        .next()
        .map(|c| c.to_lowercase().collect::<String>())
        .unwrap_or_default()
        + letters.as_str();
    let mut out = match (does, is) {
        // Was it "we"? Nobody leads a team together.
        (true, _) if !["am", "led"].contains(&word(0)) && ours() => text,
        (true, _) => format!("I {small}"),
        (_, true) => format!("I'm {small}"),
        _ => text,
    };
    // Lists are often written without capitals; "iOS" is meant that way.
    if out
        .split(' ')
        .next()
        .is_some_and(|w| !w.contains(char::is_uppercase))
    {
        let mut letters = out.chars();
        out = letters
            .next()
            .map(|c| c.to_uppercase().collect::<String>())
            .unwrap_or_default()
            + letters.as_str();
    }
    if out.ends_with(char::is_alphanumeric) && words.len() > 3 {
        out.push('.');
    }
    if profile.contractions {
        for (long, short) in [
            ("I am ", "I'm "),
            (" do not ", " don't "),
            (" did not ", " didn't "),
            (" does not ", " doesn't "),
            (" cannot ", " can't "),
        ] {
            out = out.replace(long, short);
        }
    }
    out
}

/// "He helped me" and "won him over" with the name in it, when that part of the
/// notes has one name only.
fn with_name(line: String, from: usize, facts: &[Fact], notes: &str) -> String {
    let part = facts[..from]
        .iter()
        .filter(|f| f.section == facts[from].section);
    let mut names: Vec<&str> = part
        .flat_map(|f| f.text.split_whitespace())
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|w| w.starts_with(char::is_uppercase) && w.len() > 2)
        // A capital in the middle of a sentence too, so not just its first word.
        .filter(|w| {
            notes.match_indices(*w).any(|(i, _)| {
                notes[..i].ends_with(' ') && notes[..i].trim_end().ends_with(char::is_alphabetic)
            })
        })
        .collect();
    names.dedup();
    match names.as_slice() {
        [name] if !line.contains(name) => line
            .split(' ')
            .map(|w| {
                if ["He", "he", "him"].contains(&w) {
                    name
                } else {
                    w
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
        _ => line,
    }
}

/// "I moved it" where the notes say "we moved it".
fn as_we(line: String, from: &[usize], facts: &[Fact]) -> String {
    let ours = from.iter().all(|i| {
        let words = spelled(facts[*i].text);
        has_any(&words, &["we"]) && !has_any(&words, &["i"])
    });
    let next = line.split(' ').nth(1).unwrap_or_default();
    match line.strip_prefix("I ") {
        Some(rest) if ours && !["am", "was"].contains(&next) => format!("We {rest}"),
        _ => line,
    }
}

/// What goes with the instructions: the notes, and what was heard.
fn request(heard: &str, facts: &[&Fact]) -> String {
    let mut notes = String::new();
    let mut last: Option<&Fact> = None;
    for f in facts {
        match last {
            Some(l) if l.section == f.section => notes.push(' '),
            _ if f.heading.is_empty() => notes.push('\n'),
            _ => notes.push_str(&format!("\n\n{}\n", f.heading)),
        }
        notes.push_str(f.text);
        last = Some(f);
    }
    format!(
        "The user's own notes:\n{}\n\nThe other person: {heard}\n\n\
         Answer as the user, whose notes these are. Write \"SAY:\" and the answer to that, in one line.",
        notes.trim()
    )
}

/// The answer to what was heard, in the language it was asked in. `write` asks
/// the model on this computer: instructions, request, how long it may get.
/// `None` when nothing was asked or there are no notes.
///
/// First the model picks the notes that answer, by number: none, and the answer
/// is that they'd have to check. Of several it copies out the sentence that
/// answers, and what is shown is that sentence as it stands in the notes. When
/// the question is in another language it is translated, and back again: if it
/// comes back different, their own sentence is shown.
pub fn answer<E>(
    profile: &VoiceProfile,
    heard: &str,
    notes: &str,
    mut write: impl FnMut(&str, &str, i32) -> Result<String, E>,
) -> Result<Option<Suggestion>, E> {
    let Some(asked) = question(heard).filter(|_| !only_talk(heard)) else {
        return Ok(None);
    };
    let facts = facts(notes);
    if facts.is_empty() {
        return Ok(None);
    }
    // Two words say little about their language.
    let short = asked.split_whitespace().count() < 3 && !runs_together(language(asked));
    let theirs = language(if short { heard } else { asked });
    let ours = language(notes);
    let foreign = theirs != ours;
    let picked = match about_them(heard, notes) {
        true => Vec::new(),
        false => pick(heard, &facts, &mut write)?,
    };
    let found = match picked.as_slice() {
        [] => None,
        _ if ours == "en" && !foreign => {
            in_their_words(profile, heard, notes, &facts, &picked, &mut write)?
        }
        // The yes or no after it is worth nothing in other languages: it is
        // always a yes.
        _ => match first_of(heard, &facts, &picked, &mut write)? {
            Some(i) if ours == "en" => {
                Some(put_together(profile, heard, i, &facts, notes, &mut write)?)
            }
            Some(i) => Some(as_it_stands(i, &facts, &picked)),
            None => None,
        },
    };
    let Some(mut answer) = found else {
        let line = [theirs, ours, "en"]
            .iter()
            .find_map(|code| tongue(code))
            .map_or("", |t| t.get_back);
        return Ok(Some(Suggestion {
            question: asked.to_string(),
            say: line.to_string(),
            ..Default::default()
        }));
    };
    answer.question = asked.to_string();
    // A language the model doesn't write comes out broken: their own sentence
    // is better.
    if foreign && tongue(theirs).is_some_and(|t| t.written) {
        // Someone is waiting, and each line there and back takes a second: only
        // the answer itself.
        let mut lines = vec![answer.say.clone()];
        // The answer is there already: without a translation it stays as it is.
        // Between two others the way goes over English, which the model knows best.
        let mut from = ours;
        for to in ["en", theirs] {
            if from != to {
                lines = across(&lines, from, to, &mut write).unwrap_or_default();
                from = to;
            }
            if from == theirs {
                break;
            }
        }
        if let Some(say) = lines.pop() {
            answer.say = say;
        }
        answer.points.clear();
    }
    Ok(Some(answer))
}

/// The facts that answer, as the model sees it. Long notes go along in pieces.
fn pick<E>(
    asking: &str,
    facts: &[Fact],
    write: &mut impl FnMut(&str, &str, i32) -> Result<String, E>,
) -> Result<Vec<usize>, E> {
    /// Someone is waiting.
    const PIECES: usize = 4;
    let mut out = Vec::new();
    let (mut from, mut pieces) = (0, 0);
    while from < facts.len() && pieces < PIECES {
        let mut room = ROOM;
        let more = facts[from..].iter().take_while(|f| {
            let n = size(f.text) + 5;
            let fits = n <= room;
            room = room.saturating_sub(n);
            fits
        });
        let to = from + more.count().max(1);
        let raw = write(PICK, &pick_from(asking, &facts[from..to]), 48)?;
        out.extend(read_picks(&raw, to - from).into_iter().map(|i| from + i));
        (from, pieces) = (to, pieces + 1);
    }
    Ok(out)
}

/// The sentence of their notes that answers, from notes in English. `None` when
/// none of them does. The model only points at it: what is shown is theirs.
fn in_their_words<E>(
    profile: &VoiceProfile,
    asking: &str,
    notes: &str,
    facts: &[Fact],
    picked: &[usize],
    write: &mut impl FnMut(&str, &str, i32) -> Result<String, E>,
) -> Result<Option<Suggestion>, E> {
    let asking = asking.trim();
    let fits = |i: usize| !other_amount(asking, facts[i].text);
    let shown = |i: usize| in_full(profile, asking, i, facts, notes);
    let strictly = |i: usize| {
        format!(
            "{TOLD_APART}Asked: {asking}\nSaid: {}\nAnswers it:",
            shown(i)
        )
    };
    let first = first_of(asking, facts, picked, write)?;
    let mut tried = Vec::new();
    if let Some(i) = first {
        // "I plan routes" is what a small model answers to any "can you" and
        // "do you" it finds nothing for.
        let (system, asked) = match i == 0 && yes_or_no(asking) {
            true => (STRICT, strictly(i)),
            false => (
                JUDGE,
                format!(
                    "Question: {asking}\nAnswer: {}\nDoes it answer the question, yes or no?",
                    shown(i)
                ),
            ),
        };
        if fits(i) && read_yes(&write(system, &asked, 16)?) == Some(true) {
            return Ok(Some(put_together(profile, asking, i, facts, notes, write)?));
        }
        // A strict no stands.
        if system == JUDGE {
            tried.push(i);
        }
    }
    // Another look, at everything. After a miss the bar is higher: it has to be
    // told apart from what doesn't answer. The same one again gets that chance.
    let mut room = ROOM;
    let all = (0..facts.len()).filter(|i| {
        room = room.saturating_sub(size(facts[*i].text));
        room > 0
    });
    let again = copied(asking, facts, &all.collect::<Vec<_>>(), write)?;
    let others = picked
        .iter()
        .copied()
        .filter(|i| Some(*i) != first && Some(*i) != again && !leans(facts[*i].text));
    let mut next: Vec<usize> = again.into_iter().chain(others).collect();
    if tried.is_empty() {
        next.retain(|i| Some(*i) != first);
    }
    for i in next.into_iter().take(3).filter(|i| fits(*i)) {
        if read_yes(&write(STRICT, &strictly(i), 16)?) == Some(true) {
            return Ok(Some(put_together(profile, asking, i, facts, notes, write)?));
        }
    }
    Ok(None)
}

/// "Can you", "do you": a question for a yes or a no.
fn yes_or_no(asked: &str) -> bool {
    let words = spelled(question(asked).unwrap_or(asked));
    let ask = [
        "can", "could", "do", "does", "did", "are", "is", "was", "were", "will", "would", "have",
        "has",
    ];
    let opens = words
        .iter()
        .position(|w| !["so", "and", "but", "okay", "well", "or", ","].contains(&w.as_str()));
    opens.is_some_and(|i| {
        ask.contains(&words[i].as_str())
            && words.get(i + 2).is_none_or(|w| {
                !["tell", "describe", "explain", "walk", "give"].contains(&w.as_str())
            })
    })
}

/// The one of the picked sentences that answers. It is often next to the one
/// that names the subject, so those come along.
fn first_of<E>(
    asking: &str,
    facts: &[Fact],
    picked: &[usize],
    write: &mut impl FnMut(&str, &str, i32) -> Result<String, E>,
) -> Result<Option<usize>, E> {
    if let [one] = picked {
        return Ok(Some(*one));
    }
    let near = |i: &usize| {
        picked
            .iter()
            .any(|p| facts[*p].section == facts[*i].section && p.abs_diff(*i) <= 1)
    };
    copied(
        asking,
        facts,
        &(0..facts.len()).filter(near).collect::<Vec<_>>(),
        write,
    )
}

/// Which of these sentences the model copies out as the answer.
fn copied<E>(
    asking: &str,
    facts: &[Fact],
    among: &[usize],
    write: &mut impl FnMut(&str, &str, i32) -> Result<String, E>,
) -> Result<Option<usize>, E> {
    if among.is_empty() {
        return Ok(None);
    }
    let lines: Vec<&str> = among.iter().map(|i| facts[*i].text).collect();
    let request = format!(
        "The notes:\n{}\n\nThey ask: {}\n\nThe sentence that answers it:",
        lines.join("\n"),
        asking.trim()
    );
    Ok(read_copy(&write(COPY, &request, 80)?, facts, among))
}

const COPY: &str = "Copy the one sentence of the notes that answers the question, word for word. When none does, write: none";

fn read_copy(raw: &str, facts: &[Fact], among: &[usize]) -> Option<usize> {
    let raw = plain_reply(raw);
    let said = claim(&raw);
    let place = |i: &usize| said.find(&claim(facts[*i].text));
    // "Three mechanics. One of them was late.": the first one that says something.
    let little = |i: usize| facts[i].text.split_whitespace().count() < 3;
    if let Some((_, _, i)) = among
        .iter()
        .filter_map(|i| Some((little(*i), place(i)?, *i)))
        .min()
    {
        return Some(i);
    }
    // Cut short, or a word changed.
    let line = raw
        .lines()
        .map(tidy)
        .find(|l| !l.is_empty() && !does_not_know(l))?;
    let part = claim(&line);
    among
        .iter()
        .copied()
        .find(|i| part.split(' ').count() > 2 && claim(facts[*i].text).contains(&part))
        .or_else(|| closest(&line, facts).filter(|i| among.contains(i)))
}

/// Asked for one amount, told another: what they are raising is not what they
/// are worth.
fn other_amount(asked: &str, said: &str) -> bool {
    const KINDS: &[&[&str]] = &[
        &["valuation", "valued", "worth"],
        &[
            "raise",
            "raising",
            "raised",
            "funding",
            "investment",
            "round",
        ],
        &["revenue", "turnover", "sales", "sell", "sold"],
        &["profit", "profits", "margin", "margins", "keep"],
        &[
            "loan", "loans", "borrow", "borrowed", "debt", "debts", "owe",
        ],
        &["budget", "plan", "planned"],
        &["cost", "costs", "spend", "spent", "spending"],
        &["salary", "wage", "wages"],
        &["rent"],
        &["deposit"],
    ];
    let (question, words) = (spelled(asked), spelled(said));
    let amount = [
        "how much",
        "what is",
        "what was",
        "what are",
        "what were",
        "what's",
    ];
    let amount = amount
        .iter()
        .any(|a| asked.to_lowercase().replace('’', "'").contains(a));
    let wanted = || KINDS.iter().filter(|k| has_any(&question, k));
    amount
        && !numbers(said).is_empty()
        && wanted().next().is_some()
        && !wanted().any(|k| has_any(&words, k))
        && KINDS.iter().any(|k| has_any(&words, k))
}

const JUDGE: &str =
    "You check answers. You get a question and an answer. Reply with one word: yes when the \
    answer tells them something of what they asked, no when it is about something else.";

const STRICT: &str = "Somebody was asked a question and said something back. Say whether what they said answers \
    the question. Something true that is about another matter does not answer it. Reply with yes or no only.";

/// None of this is ever shown: the reply is a yes or a no.
const TOLD_APART: &str = "Asked: Do you play an instrument?\nSaid: I have two brothers.\nAnswers it: no\n\n\
    Asked: What scares you?\nSaid: I can't look down from a high bridge.\nAnswers it: yes\n\n\
    Asked: Which car do you drive?\nSaid: I learned to drive at thirty.\nAnswers it: no\n\n\
    Asked: Tell me about a good day you had.\nSaid: We won the cup in the last minute.\nAnswers it: yes\n\n";

/// "What do you know about our company?" asks about the one who asks. Notes that
/// never speak to them, or name what they ask about, don't tell.
fn about_them(asked: &str, notes: &str) -> bool {
    let words = spelled(asked);
    let notes = spelled(notes);
    words.windows(2).enumerate().any(|(i, w)| {
        let about = w[0] == "about" && ["us", "our"].contains(&w[1].as_str());
        let named = words
            .get(i + 2)
            .is_some_and(|w| notes.iter().any(|n| stem(n) == stem(w)));
        about && !named && !has_any(&notes, &["you", "your"])
    })
}

/// The sentence itself, and what else was picked from the same part.
fn as_it_stands(from: usize, facts: &[Fact], picked: &[usize]) -> Suggestion {
    let rest = picked
        .iter()
        .filter(|i| **i != from && facts[**i].section == facts[from].section);
    Suggestion {
        say: facts[from].text.to_string(),
        points: rest.take(2).map(|i| facts[*i].text.to_string()).collect(),
        ..Default::default()
    }
}

/// Lines put into another language, those that still say the same.
fn across<E>(
    lines: &[String],
    from: &str,
    to: &str,
    write: &mut impl FnMut(&str, &str, i32) -> Result<String, E>,
) -> Option<Vec<String>> {
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let there = translate(&lines, to, write).ok()??;
    let back = translate(
        &there.iter().map(String::as_str).collect::<Vec<_>>(),
        from,
        write,
    )
    .ok()??;
    let all = lines.iter().zip(there).zip(&back);
    let held = all.filter(|((line, there), back)| {
        carries(line, from, there, to) && comes_back(line, back, from)
    });
    Some(held.map(|((_, there), _)| there).collect())
}

/// Lines in another language, or `None` when not every one of them came back.
fn translate<E>(
    lines: &[&str],
    into: &str,
    write: &mut impl FnMut(&str, &str, i32) -> Result<String, E>,
) -> Result<Option<Vec<String>>, E> {
    let Some(t) = tongue(into).filter(|_| !lines.is_empty()) else {
        return Ok(None);
    };
    let system = format!(
        "You translate what someone says out loud into {0}. Write each numbered line in {0}, the way \
         people speak it, with its number, and nothing else. Keep every number in digits, every name, \
         and every \"I\", \"we\", \"not\", \"should\" and \"if\". Where a line doesn't say who did \
         it, the speaker did. Add nothing and answer nothing.",
        t.name
    );
    let listed: Vec<String> = lines
        .iter()
        .enumerate()
        .map(|(i, l)| format!("{}. {}", i + 1, l.replace('\n', " ")))
        .collect();
    let raw = write(&system, &listed.join("\n"), 200)?;
    let raw = plain_reply(&raw);
    let mut rows: Vec<&str> = raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    // "Here is the translation:" and the like have no number.
    if rows.iter().any(|l| l.starts_with(char::is_numeric)) {
        rows.retain(|l| l.starts_with(char::is_numeric));
    }
    let number = |l: &str| {
        l.trim_start_matches(char::is_numeric)
            .trim_start_matches(['.', ')', '．', '、', ':', ' '])
            .to_string()
    };
    // A single line may itself start with a figure.
    let out: Vec<String> = rows
        .iter()
        .map(|l| number(l))
        .map(|l| l.trim_matches(['"', '“', '”', ' ']).to_string())
        .collect();
    let right = out.len() == lines.len() && could_be(&out.join(" "), into);
    Ok(right.then_some(out))
}

/// The numbers in a line, whatever digits they are in: "2 millones" and
/// "200万" are 2000000.
fn numbers(text: &str) -> Vec<String> {
    const MILLIONS: &[&str] = &[
        "million",
        "millions",
        "millón",
        "millones",
        "millionen",
        "milione",
        "milioni",
        "milhão",
        "milhões",
        "miljoen",
        "miljon",
        "miljoner",
        "millioner",
        "milyon",
        "triệu",
        "مليون",
    ];
    let mut all: Vec<u64> = Vec::new();
    for word in spelled(text) {
        // "5人" and "18000円" are one word.
        let mut sign = word.chars().peekable();
        let mut number = String::new();
        if MILLIONS.contains(&word.as_str()) {
            if let Some(n) = all.last_mut() {
                *n *= 1_000_000;
            }
        }
        while let Some(c) = sign.next() {
            if c.is_ascii_digit() {
                number.push(c);
            }
            if sign.peek().is_some_and(|c| c.is_ascii_digit()) {
                continue;
            }
            let times = match sign.peek() {
                Some('万' | '萬' | '만') => 10_000,
                Some('千' | '천') => 1_000,
                Some('百' | '백') => 100,
                Some('億' | '亿' | '억') => 100_000_000,
                _ => 1,
            };
            all.extend(
                std::mem::take(&mut number)
                    .parse::<u64>()
                    .ok()
                    .map(|n| n * times),
            );
        }
    }
    all.sort_unstable();
    all.iter().map(u64::to_string).collect()
}

/// Whether a translation has the figures, names and "not" of its line. Other
/// words are looked at when it comes back.
fn carries(line: &str, ours: &str, there: &str, theirs: &str) -> bool {
    // One that is spelled out, "deux", is seen when it comes back.
    let mut known = numbers(line);
    for n in numbers(there) {
        match known.iter().position(|k| *k == n) {
            Some(at) => known.remove(at),
            None => return false,
        };
    }
    // German writes every noun with a capital.
    let latin = !runs_together(theirs) && theirs != "ar";
    if latin && ours != "de" {
        let names = line
            .split_whitespace()
            .skip(1)
            .filter(|w| w.starts_with(char::is_uppercase));
        let mut names = names
            .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
            .filter(|w| w.chars().count() > 2);
        if !names.all(|n| there.contains(n)) {
            return false;
        }
    }
    denied(line, ours) == denied(there, theirs)
}

fn denied(text: &str, code: &str) -> bool {
    has_word(text, code, |t| t.denies)
}

fn has_word(text: &str, code: &str, list: fn(&Tongue) -> &'static [&'static str]) -> bool {
    let Some(t) = tongue(code) else { return false };
    match runs_together(code) {
        true => list(t).iter().any(|w| text.contains(w)),
        false => has_any(&spelled(text), list(t)),
    }
}

/// Whether a line still says the same after the way there and back.
fn comes_back(line: &str, back: &str, code: &str) -> bool {
    /// Words that change on the way and mean the same.
    const TURNS: &[&[&str]] = &[
        &["shop", "store", "salon", "studio"],
        &["tell", "told", "inform", "notify", "warn", "say"],
        &["customer", "client", "person", "people"],
        &["downtime", "interruption", "outage", "stop"],
        &["month", "monthly"],
        &["ask", "request", "want"],
        &["set", "configure", "install"],
        &["evening", "night", "afternoon"],
        &["move", "transfer", "migrate", "relocate"],
        &["lead", "run", "manage", "head"],
        &["each", "every", "per"],
        &["against", "compared", "versus"],
    ];
    if numbers(line) != numbers(back) || denied(line, code) != denied(back, code) {
        return false;
    }
    if has_word(line, code, |t| t.unsure) != has_word(back, code, |t| t.unsure) {
        return false;
    }
    let alike = |a: &[String], b: &[String]| {
        let missing = |a: &[String], b: &[String]| a.iter().filter(|w| !b.contains(w)).count();
        !a.is_empty() && missing(a, b) * 3 <= a.len() && missing(b, a) * 3 <= b.len()
    };
    if code == "en" {
        let turned = |w: String| {
            let of = TURNS.iter().find(|t| t.iter().any(|x| stem(x) == w));
            of.map_or(w, |t| stem(t[0]))
        };
        let of = |text: &str| {
            terms(text)
                .into_iter()
                .map(|t| turned(t.stem))
                .collect::<Vec<_>>()
        };
        let who = |text: &str| {
            let words = spelled(text);
            [
                &["i", "my", "me"][..],
                &["we", "our", "us"],
                &["he", "she", "his", "her"],
            ]
            .map(|w| has_any(&words, w))
        };
        // One word lost is a wrong word there: a ferry came back as a flag.
        let (line_has, back_has) = (of(line), of(back));
        return who(line) == who(back)
            && line_has.iter().all(|w| back_has.contains(w))
            && alike(&line_has, &back_has);
    }
    let (line, back) = (pieces(line, code), pieces(back, code));
    if code == "ar" {
        // Notes in a dialect come back in the written language: a third of
        // the words is what can be asked.
        return line.iter().filter(|w| back.contains(w)).count() * 3 >= line.len();
    }
    alike(&line, &back)
}

/// What to compare a text by when there is no stemmer for its language: the
/// starts of its longer words, or each two signs where words aren't spaced.
fn pieces(text: &str, code: &str) -> Vec<String> {
    let mut out: Vec<String> = if ["ja", "zh"].contains(&code) {
        // Numbers are looked at apart.
        let signs: Vec<char> = text.chars().filter(|c| c.is_alphabetic()).collect();
        // The small signs of Japanese are grammar.
        let light = |c: &char| ('\u{3040}'..='\u{309f}').contains(c);
        signs
            .windows(2)
            .filter(|w| !w.iter().any(light))
            .map(|w| w.iter().collect())
            .collect()
    } else {
        let light = tongue(code).map_or(&[][..], |t| t.short);
        let start = if code == "ko" { 2 } else { 5 };
        spelled(text)
            .iter()
            .filter(|w| w.as_str() != "," && !light.contains(&w.as_str()))
            .filter(|w| {
                w.chars().count()
                    > if code == "ko" {
                        1
                    } else if code == "ar" {
                        2
                    } else {
                        3
                    }
                    || w.chars().all(|c| c.is_ascii_digit())
            })
            .map(|w| {
                if code == "ar" {
                    stem(w)
                } else {
                    w.chars().take(start).collect()
                }
            })
            .collect()
    };
    out.sort();
    out.dedup();
    out
}

const PICK: &str =
    "Someone is asked something in a conversation. You get what they were asked and \
    numbered sentences from their own notes. Choose the sentences that answer it.\n\n\
    Reply with the numbers only, the one that answers it best first, three at most\n\
    Leave out any that is about something else. When no sentence answers it, reply: 0";

/// How much of the notes goes along. A sign of Japanese or Chinese takes as
/// much room as a word.
const ROOM: usize = 5000;

fn size(text: &str) -> usize {
    text.chars()
        .map(|c| if c.len_utf8() > 2 { 4 } else { c.len_utf8() })
        .sum()
}

fn pick_from(asking: &str, facts: &[Fact]) -> String {
    let mut out = String::from("The notes:\n");
    let mut section = usize::MAX;
    for (i, f) in facts.iter().enumerate() {
        if f.section != section {
            section = f.section;
            if !f.heading.is_empty() {
                out.push_str(&format!("\n[{}]\n", f.heading));
            }
        }
        out.push_str(&format!("{}. {}\n", i + 1, f.text));
    }
    out + &format!(
        "\nThey were asked: {}\n\nThe numbers of the sentences that answer it:",
        asking.trim()
    )
}

/// The numbers in the reply, from 0, at most three. "2 and 3", "[2, 3]", a list
/// with the sentences copied after their numbers: all the same.
fn read_picks(raw: &str, of: usize) -> Vec<usize> {
    let raw = plain_reply(raw);
    let mut out: Vec<usize> = Vec::new();
    for line in raw.lines() {
        let line = line.trim_start_matches(|c: char| !c.is_alphanumeric());
        let number = |w: &str| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .parse::<usize>()
                .ok()
        };
        let digits = line.len() - line.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let after = line[digits..].trim_start_matches(['.', ')', ':', ' ', '-']);
        // "2. We moved 6 people": the rest is the sentence.
        let copied = digits > 0
            && after.starts_with(char::is_alphabetic)
            && !after.starts_with("and ")
            && !after.starts_with("or ");
        // What stands between quotes is the sentence too.
        let line = if copied {
            &line[..digits]
        } else {
            line.split(['"', '“', '«']).next().unwrap_or_default()
        };
        for n in line
            .split(|c: char| c.is_whitespace() || [',', '-', '–', '/', '&', ';'].contains(&c))
            .filter_map(number)
        {
            if (1..=of).contains(&n) && out.len() < 3 && !out.contains(&(n - 1)) {
                out.push(n - 1);
            }
        }
    }
    out
}

/// A yes or a no, however much is said around it. `None` when it is neither.
fn read_yes(raw: &str) -> Option<bool> {
    let raw = plain_reply(raw).to_lowercase().replace('’', "'");
    raw.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .find_map(|w| match w {
            "yes" | "true" => Some(true),
            "no" | "not" | "false" | "doesn't" | "isn't" => Some(false),
            _ => None,
        })
}

/// A reply without what a model thinks aloud first, and without its markdown.
fn plain_reply(raw: &str) -> String {
    let mut text = raw.to_string();
    for (from, to) in [("<think>", "</think>"), ("<thinking>", "</thinking>")] {
        if let Some(end) = text.rfind(to) {
            text = text[end + to.len()..].to_string();
        } else if let Some(start) = text.find(from) {
            // Cut off while still thinking.
            text.truncate(start);
        }
    }
    text.lines()
        .filter(|l| !l.trim_start().starts_with("```"))
        .map(|l| l.replace(['*', '`', '#'], ""))
        .collect::<Vec<_>>()
        .join("\n")
}
#[cfg(test)]
mod tests {
    use super::*;

    const NOTES: &str = "About me\nMira Halvorsen, front end developer, Bergen. Five years at Fjordkart.\n\n\
        Payments migration\nLed a team of five. Moved 2 million customers in six weeks with no downtime. \
        We should have told the shops earlier.\n\n\
        Disagreement with Jonas\nJonas, our lead, wanted to keep search on the server. I built a demo in \
        two days. The demo won him over. We did not launch in 2024. Calls went from 11 a week to 4.\n\n\
        Prices\nSlotify takes 2 percent of each booking. 29 pounds a month, no contract. Most owners set it \
        up in one evening.\n\n\
        Bees\nThat stops the swarm getting stuck between two holes. The search took under half a second.\n\n\
        Salary\n\nAsking for 780 000 NOK. Would go to 740 000 for a four day week.";

    fn said(line: &str) -> bool {
        comes_from(&tidy(line), &facts(NOTES)).is_some()
    }

    #[test]
    fn it_learns_length_contractions_and_phrases() {
        let samples = vec![
            "Honestly, I don't think we need it. I'm happy to try though.".to_string(),
            "Honestly I don't mind either way. Let's keep it simple.".to_string(),
            "To be fair it's working. Honestly I don't see the problem. Let's keep it simple."
                .to_string(),
        ];
        let p = learn(&samples);
        assert!(p.contractions);
        assert_eq!(p.phrases, ["honestly"]);
        assert!((4..=7).contains(&p.sentence_words));
        assert!(!p.enough);
        assert!(!p.examples.is_empty());
        assert!(instructions(&p).contains("honestly"));
        // Quoted to a small model, their old sentences came back as answers.
        assert!(!p
            .examples
            .iter()
            .any(|e| instructions(&p).contains(e.as_str())));
    }

    #[test]
    fn nothing_to_learn_from_is_fine() {
        assert_eq!(learn(&[]), VoiceProfile::default());
        assert!(instructions(&VoiceProfile::default()).contains("at most 14 words"));
    }

    #[test]
    fn a_cut_off_phrase_or_a_plain_opener_is_no_habit() {
        let samples: Vec<String> = ["Friday", "Monday", "Sunday"]
            .iter()
            .map(|day| format!("In my view it can wait. I would suggest that we meet on {day}. So we wait for them."))
            .collect();
        let p = learn(&samples);
        assert!(
            p.phrases.contains(&"in my view it can wait".to_string()),
            "{:?}",
            p.phrases
        );
        assert!(
            !p.phrases.iter().any(|x| x == "so" || x.ends_with(" that")),
            "{:?}",
            p.phrases
        );
    }

    #[test]
    fn keep_the_actual_last_question() {
        assert_eq!(
            question("Where were you? Okay. How long did it take? Thanks."),
            Some("How long did it take?")
        );
        assert_eq!(question("مرحبا. ما السعر؟"), Some("ما السعر؟"));
        assert_eq!(question("何時ですか？"), Some("何時ですか？"));
        assert_eq!(question("   "), None);
    }

    #[test]
    fn talk_without_a_question_is_told_apart() {
        for talk in [
            "I'll share my screen. This is the kitchen, and we have lunch together on Wednesdays.",
            "Thank you for coming. There is coffee outside and we are back at eleven.",
        ] {
            assert!(only_talk(talk), "{talk}");
        }
        for asked in [
            "So tell me about the work you did for the bank",
            "And are you happy to travel for it",
            "How was it?",
            "It is too much for a small shop like ours",
            // Not English: there is no telling.
            "احكيلي عن مشكلة صعبة قابلتك",
            "Erzählen Sie mir von Ihrer Arbeit",
        ] {
            assert!(!only_talk(asked), "{asked}");
        }
    }

    #[test]
    fn the_notes_fall_into_parts() {
        assert_eq!(sections("One\n\nTwo"), ["One\n\nTwo"]);
        assert_eq!(
            sections("料金\n一人18000円です。\n\n次\nガイドを雇いたいです。").len(),
            2
        );
        let of = |notes: &str| facts(notes).iter().map(|f| f.section).collect::<Vec<_>>();
        assert_eq!(
            of("Prices\nA loaf is 5 euros. A bun is 2.\n\nPeople\nWe hired two."),
            [0, 0, 1]
        );
        // No headings: each line is about something else.
        assert_eq!(
            of("I run a shop. It is small.\nI speak Turkish.\n- I like bread"),
            [0, 0, 1, 2]
        );
    }

    #[test]
    fn numbers_are_read_however_they_are_written() {
        assert_eq!(spelled("780,000 NOK"), spelled("780 000 NOK"));
        assert_eq!(spelled("twenty nine"), ["29"]);
        assert_eq!(spelled("2 million"), ["2000000"]);
        assert_eq!(
            spelled("in 2019, 200 now"),
            ["in", "2019", ",", "200", "now"]
        );
        assert_eq!(
            spelled("I'd say 30%"),
            ["i", "would", "say", "30", "percent"]
        );
        assert_eq!(spelled("٣٠"), ["30"]);
    }

    #[test]
    fn a_question_is_found_in_every_language_without_its_mark() {
        for (code, heard, asked) in [
            ("ar", "أهلا يا سارة. كام شخص كان في الفريق. شكرا ليكي.", "كام شخص كان في الفريق."),
            ("es", "Gracias por venir. Cuánto tiempo tardó el proyecto. Tenemos diez minutos.", "Cuánto tiempo tardó el proyecto."),
            ("fr", "Merci d'être là. Combien de temps a duré le projet. On a dix minutes.", "Combien de temps a duré le projet."),
            ("de", "Danke fürs Kommen. Wie lange hat das Projekt gedauert. Wir haben zehn Minuten.", "Wie lange hat das Projekt gedauert."),
            ("it", "Grazie di essere qui. Quanto è durato il progetto. Abbiamo dieci minuti.", "Quanto è durato il progetto."),
            ("pt", "Obrigado por vir. Quanto tempo durou o projeto. Nós temos dez minutos.", "Quanto tempo durou o projeto."),
            ("ja", "今日はありがとうございます。プロジェクトはどのくらいかかりましたか。時間は十分です。", "プロジェクトはどのくらいかかりましたか。"),
            ("ko", "와 주셔서 감사합니다. 프로젝트는 얼마나 걸렸나요. 십 분 있습니다.", "프로젝트는 얼마나 걸렸나요."),
            ("zh", "谢谢你来。这个项目花了多长时间。我们有十分钟。", "这个项目花了多长时间。"),
            ("nl", "Bedankt voor je komst. Hoe lang duurde het project. We hebben tien minuten.", "Hoe lang duurde het project."),
            ("sv", "Tack för att du kom. Hur lång tid tog projektet. Vi har tio minuter.", "Hur lång tid tog projektet."),
            ("tr", "Geldiğiniz için teşekkürler. Proje ne kadar sürdü. Bugün on dakikamız var.", "Proje ne kadar sürdü."),
            ("vi", "Cảm ơn bạn đã đến. Dự án mất bao lâu. Chúng ta có mười phút.", "Dự án mất bao lâu."),
        ] {
            assert_eq!(language(heard), code, "{heard}");
            assert_eq!(question(heard), Some(asked));
            assert!(!only_talk(heard));
        }
        for (code, asked) in [
            ("pl", "Ile osób było w pani zespole?"),
            ("cs", "Kolik lidí bylo ve vašem týmu?"),
            ("hu", "Hányan voltak a csapatában?"),
            ("ca", "Quantes persones hi havia al seu equip?"),
            ("id", "Berapa orang yang ada di tim Anda?"),
            ("id", "Berapa harga satu kamar per malam?"),
            ("ro", "Câți oameni ați avut în echipă?"),
            ("fi", "Kuinka monta ihmistä teidän tiimissä oli?"),
            ("ru", "Сколько человек было в вашей команде?"),
            ("uk", "Скільки людей було у вашій команді?"),
            ("bg", "Колко души имаше във вашия екип?"),
            ("he", "כמה אנשים היו בצוות שלך?"),
            ("hi", "आपकी टीम में कितने लोग थे?"),
            ("ne", "तपाईंको टोलीमा कति जना थिए?"),
            ("th", "ทีมของคุณมีกี่คน"),
            ("hy", "Քանի՞ մարդ կար ձեր թիմում"),
            ("el", "Πόσα άτομα ήταν στην ομάδα σας;"),
            ("fa", "چند نفر در تیم شما بودند؟"),
            ("ur", "آپ کی ٹیم میں کتنے لوگ تھے؟"),
            ("es", "¿Cuántas personas había en tu equipo?"),
            ("pt", "Quantas pessoas havia na sua equipe?"),
            ("it", "Quante persone c'erano nella sua squadra?"),
            ("fr", "Combien de personnes y avait-il dans votre équipe ?"),
            ("nl", "Waarom was de verbouwing duurder dan gedacht?"),
            ("tr", "İlk dükkan kaça mal oldu?"),
            ("nl", "Hoeveel mensen zaten er in je team?"),
            ("en", "How many people were in your team?"),
            ("en", "Any regrets?"),
        ] {
            assert_eq!(language(asked), code, "{asked}");
        }
        assert_eq!(
            language("يعني لو التطبيق وقع تاني، how would you handle it؟"),
            "ar"
        );
    }

    #[test]
    fn a_translation_that_changes_the_line_is_found_out() {
        assert!(!comes_back(
            "I repaired a stone bridge in 1990.",
            "I repaired a stone bench in 1990.",
            "en"
        ));
        assert!(comes_back(
            "18 000 people use it each month.",
            "Eighteen thousand people use it every month.",
            "en"
        ));
        // "a" and "no" are Portuguese too, and "per" is Italian.
        assert!(could_be(
            "40 euros a night per room, no deposit, late arrival free.",
            "en"
        ));
        assert!(could_be("40 euro per nacht per kamer, geen borg.", "nl"));
        let line = "I moved 2 million customers in six weeks.";
        assert!(carries(
            line,
            "en",
            "Moví a 2 millones de clientes en 6 semanas.",
            "es"
        ));
        assert!(carries(
            line,
            "en",
            "私は6週間で200万人の顧客を移しました。",
            "ja"
        ));
        assert!(!carries(
            line,
            "en",
            "Moví a 3 millones de clientes en 6 semanas.",
            "es"
        ));
        assert!(!carries(
            line,
            "en",
            "私は6週間で20万人の顧客を移しました。",
            "ja"
        ));
        let price = "Loopdesk is 29 pounds a month per salon, no contract.";
        assert!(carries(
            price,
            "en",
            "Loopdesk kostet 29 Pfund pro Monat pro Salon, ohne Vertrag.",
            "de"
        ));
        assert!(comes_back(
            price,
            "Loopdesk costs 29 pounds per month per salon, without a contract.",
            "en"
        ));
        assert!(!carries("We did not launch.", "en", "Lanzamos.", "es"));
        assert!(!carries(
            "I worked with Jonas.",
            "en",
            "Ich habe mit Johann gearbeitet.",
            "de"
        ));
        assert!(comes_back(
            line,
            "I transferred 2 million clients in 6 weeks.",
            "en"
        ));
        for back in [
            "I moved 2 million customers in five weeks.",
            "He moved 2 million customers in six weeks.",
            "I would move 2 million customers in six weeks.",
            "We used 2 million customers to stop the work in six weeks.",
        ] {
            assert!(!comes_back(line, back, "en"), "{back}");
        }
        assert!(comes_back(
            "La espera bajó de 95 minutos a 40.",
            "La espera bajó de 95 minutos a 40 minutos.",
            "es"
        ));
        assert!(!comes_back(
            "La espera bajó de 95 minutos a 40.",
            "La espera no bajó de 95 minutos a 40.",
            "es"
        ));
        assert_eq!(numbers("٣٠ في المية"), numbers("30%"));
        assert_eq!(numbers("１８，０００円"), ["18000"]);
    }

    #[test]
    fn replies_of_chatty_models_are_read() {
        for (raw, picks) in [
            ("2, 3", &[1, 2][..]),
            ("The answer is 2 and 3.", &[1, 2]),
            ("**2**, **3**", &[1, 2]),
            ("[2, 3]", &[1, 2]),
            (
                "<think>Sentence 5 is about money. 1?</think>\n2, 3",
                &[1, 2],
            ),
            ("<think>Sentence 5 is about", &[]),
            (
                "2. We moved 4 people in 5 weeks.\n3. It took 1 day.",
                &[1, 2],
            ),
            ("Sentence 2: \"We moved 4 people\"", &[1]),
            ("2 and 3 answer it", &[1, 2]),
            ("0", &[]),
            ("0. None of the sentences answers it.", &[]),
            ("None of them.", &[]),
        ] {
            assert_eq!(read_picks(raw, 9), picks, "{raw}");
        }
        for (raw, yes) in [
            ("Yes.", Some(true)),
            ("**Yes**, it does.", Some(true)),
            ("Answer: yes", Some(true)),
            ("no", Some(false)),
            ("The answer does not address the question.", Some(false)),
            ("<think>No? Hmm, yes.</think>\n\nNo", Some(false)),
            ("<think>Yes, it", None),
            ("", None),
        ] {
            assert_eq!(read_yes(raw), yes, "{raw}");
        }
        let facts = facts(LINES);
        for raw in [
            "Sure! Here's a line you can use:\n\n**SAY:** I use Flutter and Swift the most.\n- I have also shipped two apps in Kotlin.",
            "<think>\nThey ask about tools. SAY: something\n</think>\nSAY: I use Flutter and Swift the most.\n* I have also shipped two apps in Kotlin.",
            "Say:\nI use Flutter and Swift the most.\n1. I have also shipped two apps in Kotlin.",
            "SAY: \"I use Flutter and Swift the most.\"\n• I have also shipped two apps in Kotlin.",
        ] {
            let a = read_answer(raw, &facts, LINES);
            assert_eq!(a.say.expect(raw).0, "I use Flutter and Swift the most.");
        }
        let mut write = |_: &str, _: &str, _: i32| -> Result<String, ()> {
            Ok("Here is the translation:\n\n1. **Dirigí un equipo.**".into())
        };
        assert_eq!(
            translate(&["I led a team."], "es", &mut write)
                .unwrap()
                .unwrap(),
            ["Dirigí un equipo."]
        );
    }

    fn get_back(code: &str) -> &'static str {
        tongue(code).unwrap().get_back
    }

    /// Plays the model: its replies in turn.
    fn play(heard: &str, notes: &str, replies: &[&str]) -> Option<Suggestion> {
        let mut replies = replies.iter();
        let write = |s: &str, r: &str, _: i32| {
            replies
                .next()
                .map(|r| r.to_string())
                .ok_or(format!("{s}\n{r}"))
        };
        answer(&VoiceProfile::default(), heard, notes, write).unwrap()
    }

    #[test]
    fn an_answer_is_in_the_language_of_the_question() {
        let asked = "¿Cuántas personas había en tu equipo?";
        let there = ["3", "1. Dirigí un equipo de 5."];
        let a = play(
            asked,
            NOTES,
            &[&there[..], &["1. I led a team of 5."]].concat(),
        )
        .unwrap();
        assert_eq!(
            (a.question.as_str(), a.say.as_str()),
            (asked, "Dirigí un equipo de 5.")
        );
        assert!(a.points.is_empty());
        assert_eq!(
            play(
                asked,
                NOTES,
                &[&there[..], &["1. I led a team of 6."]].concat()
            )
            .unwrap()
            .say,
            "I led a team of five."
        );
        // It comes back as something else, or not at all: their own words.
        assert_eq!(
            play(asked, NOTES, &there).unwrap().say,
            "I led a team of five."
        );
    }

    #[test]
    fn other_notes_are_only_picked_from() {
        let notes = "Preise\nEine Küche kostet ab 14 000 Euro. Eine Küche dauert acht Wochen.\n\nHolz\nWir nehmen nur Eiche.";
        let a = play(
            "Wie lange dauert eine Küche",
            notes,
            &["1, 2", "Eine Küche dauert acht Wochen."],
        )
        .unwrap();
        assert_eq!(a.say, "Eine Küche dauert acht Wochen.");
        assert_eq!(a.points, ["Eine Küche kostet ab 14 000 Euro."]);
        let a = play("Liefern Sie nach Wien?", notes, &["0"]).unwrap();
        assert_eq!(a.say, get_back("de"));
        // No Polish from this model: their own sentence, or the line in Polish.
        assert_eq!(
            play("Ile kosztuje ta kuchnia, proszę państwa?", notes, &["1"])
                .unwrap()
                .say,
            "Eine Küche kostet ab 14 000 Euro."
        );
        assert_eq!(
            play("Czy dostarczacie też do Wiednia?", notes, &["0"])
                .unwrap()
                .say,
            get_back("pl")
        );
        let notes = "काम\nहमने 40 पंखे लगाए। पढ़ाई नहीं रुकी।";
        assert_eq!(
            play("आपने कितने पंखे लगाए", notes, &["1"]).unwrap().say,
            "हमने 40 पंखे लगाए।"
        );
    }

    #[test]
    fn what_the_notes_say_can_be_said_another_way() {
        for line in [
            "I led a team of five.",
            "I led a team of five to move 2 million customers.",
            "I moved two million customers in 6 weeks.",
            "I'm a front end developer in Bergen.",
            "I've worked five years at Fjordkart.",
            "I'm asking for 780,000 NOK.",
            "I'd take 740 000 for four days.",
            "I'd have told the shops sooner.",
            "The demo won Jonas over.",
            "It's 29 pounds a month, no contract.",
            "Yes, I built a demo in two days.",
            "We didn't launch in 2024.",
        ] {
            assert!(said(line), "{line}");
        }
    }

    #[test]
    fn what_the_notes_do_not_say_is_dropped() {
        for line in [
            // Numbers: another one, another thing, another order.
            "I led a team of six.",
            "I led six people.",
            "I moved 2 million customers in five weeks.",
            "It took six people.",
            "Calls went from 4 a week to 11.",
            "I'm asking for 740 000 NOK a week.",
            // Yes for no.
            "We launched in 2024.",
            "There was downtime.",
            "The swarm gets stuck between two holes.",
            // Somebody else's doing.
            "I wanted to keep search on the server.",
            "We take 2 percent of each booking.",
            "Jonas built a demo in two days.",
            "I won him over.",
            // A wish or a limit left out.
            "We told the shops earlier.",
            "Owners set it up in one evening.",
            "The search took half a second.",
            // Names, reasons and results of its own.
            "I worked with Sara on the demo.",
            "The demo won him over because it was fast.",
            "I built a demo in two days and everyone loved it.",
            "I love working with people.",
            "29 pounds works for me.",
            "We have five years at Fjordkart.",
            // Of another time and place.
            "I have five years there.",
            // The examples of the instructions.
            "We sold 40 loaves a day in 2019, and it's 200 now.",
        ] {
            assert!(!said(line), "{line}");
        }
    }

    const LINES: &str = "I am a mobile developer with five years of experience.\nMy team was four people: two developers, \
        one designer and me.\nThe hardest part was the old payment library. It had no tests, so I wrote 120 tests before \
        changing anything.\nI once shipped a release that broke login for two hours. I rolled it back, wrote down what \
        happened, and added a login check to every release since.\nI want to work on a product people use every day, and I \
        like small teams that ship weekly.\nMy weak side is that I take on too much myself. I now hand over at least one \
        task a week.\nI use Flutter and Swift the most. I have also shipped two apps in Kotlin.";

    #[test]
    fn a_line_of_the_notes_needs_no_word_of_the_question() {
        for (heard, replies, say, points) in [
            (
                "What would you say is your biggest weakness?",
                &["9, 10", "My weak side is that I take on too much myself.", "Yes"][..],
                "My weak side is that I take on too much myself.",
                &["I now hand over at least one task a week."][..],
            ),
            // One picked: there is nothing to choose from.
            (
                "Can you walk me through a time you made a mistake at work?",
                &["5", "Yes"],
                "I once shipped a release that broke login for two hours.",
                &["I rolled it back, wrote down what happened, and added a login check to every release since."],
            ),
            ("And why do you want to work here?", &["7", "Yes"], "I want to work on a product people use every day, and I like small teams that ship weekly.", &[]),
            // Copied with a word changed, or half of it.
            (
                "Which technologies are you most comfortable with?",
                &["1, 10", "**I use Flutter and Swift most**", "Yes"],
                "I use Flutter and Swift the most.",
                &["I have also shipped two apps in Kotlin."],
            ),
            // "It" needs what comes before.
            (
                "What did you do about the old code?",
                &["4", "Yes"],
                "The hardest part was the old payment library. It had no tests, so I wrote 120 tests before changing anything.",
                &[],
            ),
            // Twice the same one, against a "no".
            (
                "What do you still have to learn?",
                &["8", "No", "My weak side is that I take on too much myself.", "yes"],
                "My weak side is that I take on too much myself.",
                &["I now hand over at least one task a week."],
            ),
            // The first one doesn't answer; another look finds the one that does.
            (
                "What have you shipped?",
                &["1", "No", "I have also shipped two apps in Kotlin.", "yes"],
                "I have also shipped two apps in Kotlin.",
                &["I use Flutter and Swift the most."],
            ),
        ] {
            let a = play(heard, LINES, replies).unwrap();
            assert_eq!((a.say.as_str(), a.points), (say, points.iter().map(|p| p.to_string()).collect()), "{heard}");
        }
    }

    #[test]
    fn what_the_notes_lack_is_never_answered_with_something_else() {
        let asked = "What is your experience with Kubernetes?";
        // Nothing picked: no more is asked of the model.
        assert_eq!(play(asked, LINES, &["0"]).unwrap().say, get_back("en"));
        // True, but it doesn't answer.
        for replies in [
            &["2", "No", "none"][..],
            &["2", "No", "My team was four people", "no"],
            &["1, 10", "none", "none", "no", "no"],
            &["2", "no", "I run big clusters."],
        ] {
            let a = play(asked, LINES, replies).unwrap();
            assert_eq!((a.say.as_str(), a.points.len()), (get_back("en"), 0));
        }
        // Who they are is no answer to "can you".
        assert!(
            yes_or_no("Right. So, can you work on Sundays?")
                && !yes_or_no("Can you tell me about yourself?")
        );
        let strict = |s: &str, _: &str, _: i32| -> Result<String, ()> {
            Ok(if s == PICK {
                "1"
            } else if s == STRICT {
                "no"
            } else {
                "yes"
            }
            .into())
        };
        let a = answer(
            &VoiceProfile::default(),
            "Can you work on Sundays?",
            LINES,
            strict,
        )
        .unwrap()
        .unwrap();
        assert_eq!(a.say, get_back("en"));
        // About the ones who ask: there is nothing to look for, unless they wrote it down.
        assert_eq!(
            play("What do you know about our company?", LINES, &[])
                .unwrap()
                .say,
            get_back("en")
        );
        let notes = "Their company\nThe company makes pumps for farms.";
        let a = play("What do you know about our company?", notes, &["1", "yes"]);
        assert_eq!(a.unwrap().say, "The company makes pumps for farms.");
    }

    #[test]
    fn one_amount_is_not_given_for_another() {
        for (asked, said, other) in [
            (
                "What was your profit last year?",
                "We sold for 310 000 euros.",
                true,
            ),
            (
                "What was the budget for the bridge?",
                "It cost 4 million in the end.",
                true,
            ),
            (
                "What was the budget for the bridge?",
                "The budget was 3 million and it cost 4.",
                false,
            ),
            ("How much does it cost?", "It is 29 pounds a month.", false),
            (
                "Did you stay within budget?",
                "It cost 310 000 euros.",
                false,
            ),
            ("How big was your team?", "It cost 310 000 euros.", false),
        ] {
            assert_eq!(other_amount(asked, said), other, "{asked} {said}");
        }
        // No yes of the model gets it through.
        let a = play(
            "What was your profit last year?",
            "We sold for 310 000 euros.",
            &["1", "We sold for 310 000 euros."],
        );
        assert_eq!(a.unwrap().say, get_back("en"));
    }

    #[test]
    fn a_note_without_its_i_gets_one_only_where_it_is_sure() {
        for (note, say) in [
            ("Led a team of five.", "I led a team of five."),
            (
                "Lost our biggest client in 2022.",
                "I lost our biggest client in 2022.",
            ),
            ("Built the booking page.", "I built the booking page."),
            ("Best at medical texts.", "I'm best at medical texts."),
            ("Trained 40 new nurses.", "I trained 40 new nurses."),
            ("Moved to the web in 2016.", "Moved to the web in 2016."),
            ("Built in 2016.", "Built in 2016."),
            ("Used in two hospitals.", "Used in two hospitals."),
            ("Trained by the best.", "Trained by the best."),
            (
                "90 bakeries buy flour from us.",
                "90 bakeries buy flour from us.",
            ),
            ("12 people on my rota.", "12 people on my rota."),
            (
                "built a map of broken street lights",
                "I built a map of broken street lights.",
            ),
            (
                "can start on the 1st of March",
                "I can start on the 1st of March.",
            ),
            ("Can be moved in a day.", "Can be moved in a day."),
            ("iOS apps for two banks", "iOS apps for two banks."),
        ] {
            assert_eq!(aloud(&VoiceProfile::default(), 0, &facts(note), note), say);
        }
        assert!(!is_whole(
            "We have 90 bakeries buy flour from us.",
            "90 bakeries buy flour from us."
        ));
        let notes = "Search\nWe had no money. Moved the index onto the device.";
        assert_eq!(
            aloud(&VoiceProfile::default(), 1, &facts(notes), notes),
            "Moved the index onto the device."
        );
    }

    #[test]
    fn who_is_meant_is_said_first() {
        let notes = "Trouble\nA tenant called me every night about the heating. I gave him my plan for the week. Three boilers. Two of them were old.";
        assert_eq!(
            play(
                "How do you deal with complaints?",
                notes,
                &["1, 2", "I gave him my plan for the week.", "yes"]
            )
            .unwrap()
            .say,
            "A tenant called me every night about the heating. I gave him my plan for the week."
        );
        let a = play(
            "What was wrong with the boilers?",
            notes,
            &["3, 4", "Three boilers. Two of them were old.", "yes"],
        )
        .unwrap();
        assert_eq!(a.say, "Three boilers. Two of them were old.");
    }

    #[test]
    fn a_very_long_note_is_said_shorter_when_that_can_be_checked() {
        let notes = "I led the move of 2 million customers to the new payments system in six weeks, which was planned with the \
            bank, the support desk and the two teams in Oslo who had built the old one.";
        let play = |written: &str| {
            play("What did you lead?", notes, &["1", "yes", written])
                .unwrap()
                .say
        };
        assert_eq!(
            play("SAY: I led the move of 2 million customers."),
            "I led the move of 2 million customers."
        );
        assert_eq!(play("SAY: I led the move of 3 million customers."), notes);
    }

    #[test]
    fn talk_and_empty_notes_have_no_answer() {
        assert!(play("What salary are you after?", " \n", &[]).is_none());
        assert!(play(
            "Thank you for coming. There is coffee outside and we are back at eleven.",
            LINES,
            &[]
        )
        .is_none());
    }

    #[test]
    fn every_shape_of_answer_is_read() {
        // No labels, two sentences on a line, bold, numbers and "him" for a name.
        let facts = facts(NOTES);
        let a = read_answer(
            "**I built a demo in two days.** The demo won him over.\n1. NONE\n- a point to add",
            &facts,
            NOTES,
        );
        assert_eq!(a.say.unwrap().0, "I built a demo in two days.");
        assert_eq!(
            a.points.iter().map(|p| p.0.as_str()).collect::<Vec<_>>(),
            ["The demo won Jonas over."]
        );
    }

    #[test]
    fn long_notes_go_along_in_pieces() {
        let filler = "The shop opened again after the winter and we sold bread.\n".repeat(120);
        let notes = format!("{filler}Before the wallet 30 percent of people cancelled.");
        let mut asked = Vec::new();
        let write = |s: &str, r: &str, _: i32| -> Result<String, ()> {
            asked.push(r.len());
            Ok(match (s == PICK, r.contains("wallet 30")) {
                (true, true) => r
                    .lines()
                    .find(|l| l.contains("wallet 30"))
                    .unwrap()
                    .split('.')
                    .next()
                    .unwrap()
                    .to_string(),
                (true, false) => "0".into(),
                _ if s == JUDGE => "yes".into(),
                _ => "Before the wallet 30 percent of people cancelled.".into(),
            })
        };
        let a = answer(
            &VoiceProfile::default(),
            "What did the wallet change?",
            &notes,
            write,
        )
        .unwrap()
        .unwrap();
        assert!(a.say.contains("30 percent"));
        assert!(asked.iter().all(|n| *n < 9000), "{asked:?}");
    }

    #[test]
    fn we_is_not_made_into_i() {
        let notes = "Search\nWe moved the index onto the device.";
        let a = play("How did you speed up search?", notes, &["1", "yes"]);
        assert_eq!(a.unwrap().say, "We moved the index onto the device.");
    }
}
