//! Makes a take's words fit the text they join: names and file names spelled
//! as they are on screen, sure slips put right, nothing already in the field
//! written twice, and a capital only where a sentence starts.
//!
//! Plain rules, on this device. A small model told to "spell names as they
//! are here" leaves most of them, and sometimes writes the field's text out
//! again. Each rule here only acts when it is sure: a wrong name is worse
//! than an odd spelling, so "Hamid" stays "Hamid" next to "Hamad".

use crate::screen_context::ScreenContext;

/// A word's place in the text and its core, without the marks around it.
struct Token<'a> {
    start: usize,
    end: usize,
    core: &'a str,
    /// First word of a sentence, so its capital says nothing.
    first: bool,
    /// Marks sit between it and the next word.
    closed: bool,
}

fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    let mut first = true;
    let mut at = 0;
    for piece in text.split_inclusive(char::is_whitespace) {
        let from = at;
        at += piece.len();
        let word = piece.trim_end();
        let core = word.trim_matches(|c: char| !c.is_alphanumeric());
        if core.is_empty() {
            first |= piece.contains('\n') || word.contains(['.', '?', '!']);
            continue;
        }
        let start = from + word.find(core).unwrap_or(0);
        let end = start + core.len();
        let mark = &text[end..from + word.len()];
        out.push(Token {
            start,
            end,
            core,
            first,
            closed: !mark.is_empty() || piece.contains('\n'),
        });
        first = mark.contains(['.', '?', '!', '؟', ':']) || piece.contains('\n');
    }
    out
}

/// Lowercase without accents: "José" and "jose" are one word.
fn fold(word: &str) -> String {
    word.chars()
        .flat_map(char::to_lowercase)
        .flat_map(|c| -> Vec<char> {
            let plain = match c {
                'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
                'ç' | 'ć' | 'č' => 'c',
                'ď' | 'đ' => 'd',
                'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
                'ğ' | 'ģ' => 'g',
                'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' | 'ı' => 'i',
                'ķ' => 'k',
                'ł' | 'ļ' | 'ľ' => 'l',
                'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
                'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => 'o',
                'ř' => 'r',
                'ś' | 'š' | 'ş' | 'ș' => 's',
                'ß' => return vec!['s', 's'],
                'ţ' | 'ț' | 'ť' => 't',
                'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => 'u',
                'ý' | 'ÿ' => 'y',
                'ź' | 'ž' | 'ż' => 'z',
                // A combining accent, as "i̇" lowercases to.
                '\u{300}'..='\u{36f}' => return Vec::new(),
                c => c,
            };
            vec![plain]
        })
        .collect()
}

/// A name by its sound, roughly: spellings of one name come out the same.
fn sound(folded: &str) -> Vec<char> {
    let mut s = folded.to_string();
    for (from, to) in [
        ("ph", "f"),
        ("ck", "k"),
        ("ou", "u"),
        ("oo", "u"),
        ("ee", "i"),
        ("ei", "i"),
        ("q", "k"),
        ("z", "s"),
        ("ce", "se"),
        ("ci", "si"),
        ("ch", "x"),
        ("c", "k"),
    ] {
        s = s.replace(from, to);
    }
    let mut out: Vec<char> = Vec::new();
    for (i, c) in s.chars().enumerate() {
        if (c == 'h' && i > 0) || out.last() == Some(&c) {
            continue;
        }
        out.push(c);
    }
    out
}

/// One name, written several ways in Latin letters.
const SPELLINGS: &[&[&str]] = &[
    &[
        "yousof", "yousef", "youssef", "yousuf", "yusuf", "yusef", "youcef",
    ],
    &[
        "mohammed", "mohamed", "mohammad", "mohamad", "muhammad", "muhammed", "muhamad",
    ],
    &["ahmed", "ahmad"],
    &["omar", "umar"],
    &["khaled", "khalid"],
    &[
        "hussein", "hussain", "husain", "husein", "hossein", "hossain",
    ],
    &["mustafa", "mostafa", "moustafa"],
    &["ibrahim", "ebrahim"],
    &["ismail", "ismael", "esmail"],
    &["osman", "usman", "othman", "uthman"],
    &["abdullah", "abdallah", "abdulla"],
    &["abdulrahman", "abdelrahman", "abdurrahman"],
    &["fatima", "fatimah", "fatma", "fatema"],
    &["aisha", "ayesha", "aysha", "aicha"],
    &["layla", "leila", "laila", "leyla"],
    &["nour", "noor", "nur"],
    &["mariam", "maryam", "meriem"],
    &["zainab", "zeinab", "zaynab", "zeynep"],
    &["suleiman", "sulaiman", "soliman", "suleyman"],
    &["hisham", "hesham"],
    &["hatem", "hatim"],
    &["tarek", "tareq", "tariq", "tarik"],
    &["bilal", "belal"],
    &["sergei", "sergey"],
    &["alexei", "alexey", "aleksei", "aleksey"],
    &["dmitri", "dmitry", "dimitri"],
    &["yevgeny", "evgeny", "evgeni"],
];

/// Two spellings of one name: "Yousef" and "Yousof", "Sara" and "Sarah",
/// "Katherine" and "Catherine". Not "Mary" and "Marie", "Karen" and "Karin",
/// "Hamid" and "Hamad", "Colombia" and "Columbia".
fn same_name(a: &str, b: &str) -> bool {
    let (a, b) = (fold(a), fold(b));
    if a == b
        || SPELLINGS
            .iter()
            .any(|s| s.contains(&a.as_str()) && s.contains(&b.as_str()))
    {
        return true;
    }
    let (a, b) = (sound(&a), sound(&b));
    a == b && a.len() >= 3
}

/// Names that don't sound the way they are spelled, and what is heard.
const HIDDEN: &[(&str, &[&str])] = &[
    (
        "Siobhan",
        &[
            "shivon", "shivan", "shivaun", "chevonne", "shevon", "shavon",
        ],
    ),
    ("Niamh", &["neve", "neev", "neave", "nieve"]),
    ("Aoife", &["eefa", "efa", "ifa"]),
    ("Saoirse", &["sersha", "searsha", "sorsha", "seersha"]),
    ("Caoimhe", &["keeva", "kweeva", "queeva"]),
    ("Sean", &["shawn", "shaun", "shon"]),
    ("Shaun", &["shawn", "sean"]),
    ("Shawn", &["shaun", "sean"]),
    ("Stephen", &["steven"]),
    ("Steven", &["stephen"]),
    ("Geoff", &["jeff"]),
    ("Geoffrey", &["jeffrey"]),
    ("Jeff", &["geoff"]),
    ("Joaquin", &["wakeen", "hwakin"]),
    ("Xavier", &["zavier", "savier", "havier"]),
    ("Jorge", &["horhe", "hor hey"]),
    ("Nguyen", &["nwin", "nuyen", "newin"]),
    ("Xiao", &["shao", "shau"]),
    ("Zhang", &["jang"]),
    ("Björn", &["byorn", "beorn"]),
];

/// Capitalised only because a sentence, line or title starts with them.
const PLAIN: &[&str] = &[
    "the", "this", "that", "then", "than", "there", "these", "those", "they", "them", "their",
    "with", "what", "when", "where", "which", "while", "will", "would", "were", "was", "who",
    "why", "how", "here", "have", "has", "had", "hello", "hey", "hi", "dear", "thanks", "thank",
    "please", "yes", "yeah", "not", "now", "new", "next", "and", "but", "for", "from", "form",
    "are", "all", "any", "ask", "can", "call", "could", "should", "did", "does", "done", "each",
    "first", "last", "find", "get", "good", "great", "just", "let", "like", "look", "make", "made",
    "many", "more", "most", "need", "note", "notes", "our", "out", "over", "read", "reply", "send",
    "sent", "set", "she", "some", "still", "sure", "take", "tell", "today", "tomorrow", "use",
    "very", "want", "well", "you", "your", "about", "after", "also", "back", "because", "been",
    "before", "being", "best", "both", "draft", "every", "found", "see", "sorry", "sounds", "work",
    "works", "team", "meeting", "review", "report", "project",
];

/// Words that are also names, or look like one: at the start of a sentence
/// nothing says which. "Mark the exam" next to "Marc".
const ORDINARY: &[&str] = &[
    "mark", "bill", "rob", "art", "gene", "grant", "frank", "faith", "hope", "grace", "joy",
    "rose", "ray", "sue", "pat", "chase", "wade", "dean", "dawn", "eve", "jack", "lance", "miles",
    "nick", "rich", "skip", "drew", "pierce", "penny", "robin", "resume", "expose", "cafe", "lame",
    "attache", "pate", "own", "reed", "read", "road", "bob", "cole", "carry", "mary", "jean",
];

/// Capitalised words that name a time and never stand in for a person.
const DATES: &[&str] = &[
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];

/// Whether the text is German, where every noun has a capital and an umlaut
/// makes another word: "Mutter" is not "Mütter".
fn is_german(text: &str) -> bool {
    const SURE: &[&str] = &[
        "der", "das", "und", "ist", "nicht", "ich", "wir", "sie", "ein", "eine", "mit", "auf",
        "für", "sind", "den", "dem", "zu", "wird", "haben", "müssen",
    ];
    tokens(text)
        .iter()
        .filter(|t| SURE.contains(&t.core.to_lowercase().as_str()))
        .take(2)
        .count()
        == 2
}

/// Joined names that are two everyday words.
const BRANDS: &[&str] = &[
    "github",
    "gitlab",
    "youtube",
    "linkedin",
    "whatsapp",
    "javascript",
    "typescript",
    "postgresql",
    "powerpoint",
    "macbook",
    "wordpress",
    "paypal",
    "tiktok",
    "openai",
    "chatgpt",
    "snapchat",
    "airpods",
    "facetime",
    "soundcloud",
    "onedrive",
    "airdrop",
    "macos",
    "numpy",
    "oauth",
    "iphone",
];

/// What a file's name ends in.
const ENDINGS: &[&str] = &[
    "ts", "tsx", "js", "jsx", "mjs", "py", "rs", "go", "rb", "json", "md", "css", "html", "yml",
    "yaml", "toml", "java", "kt", "swift", "dart", "sql", "sh", "txt", "csv", "env", "lock", "cpp",
    "php", "xml", "svg", "png", "pdf",
];

/// What the screen spells: people, products, files, functions.
struct Term {
    text: String,
    /// `auth.ts`, `screen_context.rs`: said with "dot", "underscore".
    file: bool,
    /// `getUser`: code, where "GitHub" is a name.
    code: bool,
    /// Its capital is its own, and not the start of a sentence.
    named: bool,
}

fn terms(screen: &ScreenContext) -> Vec<Term> {
    let mut out: Vec<Term> = Vec::new();
    let sources = [
        (screen.draft.as_deref(), true),
        (screen.title.as_deref(), false),
    ];
    for (source, prose) in sources {
        let Some(source) = source else { continue };
        for token in tokens(source) {
            let core = token
                .core
                .strip_suffix("'s")
                .or_else(|| token.core.strip_suffix("’s"))
                .unwrap_or(token.core);
            // "getUser()" and "user.name," have lost their marks already.
            let letters = core.chars().filter(|c| c.is_alphabetic()).count();
            if letters < 3 || core.chars().count() > 60 || core.contains(['@', ':', '(', '…']) {
                continue;
            }
            let file = core.contains(['.', '_'])
                && core
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'))
                && !core.contains("..");
            let mut chars = core.chars();
            let upper = chars.next().is_some_and(char::is_uppercase);
            let inner = chars.clone().any(char::is_uppercase);
            let lower = core.chars().any(char::is_lowercase);
            let word = core.chars().all(char::is_alphabetic);
            let mixed = !file && word && inner && lower;
            let name =
                !file && word && upper && !inner && !PLAIN.contains(&core.to_lowercase().as_str());
            if !(file || mixed || name) {
                continue;
            }
            let named = prose && !token.first;
            match out.iter_mut().find(|t| t.text == core) {
                Some(term) => term.named |= named,
                None => out.push(Term {
                    text: core.to_string(),
                    file,
                    code: file || (mixed && !upper),
                    named,
                }),
            }
        }
    }
    out
}

/// A file or function name, as the words and marks someone says.
fn spoken_parts(term: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut last_lower = false;
    for c in term.chars() {
        if c.is_alphanumeric() {
            let split = c.is_uppercase() && last_lower;
            match parts.last_mut() {
                Some(part) if !split && part.chars().all(char::is_alphanumeric) => {
                    part.extend(c.to_lowercase())
                }
                _ => parts.push(c.to_lowercase().collect()),
            }
            last_lower = c.is_lowercase();
        } else {
            parts.push(c.to_string());
            last_lower = false;
        }
    }
    parts
}

/// How many of `words` say `parts`, if they do: "user dash profile dot t s x".
fn says(words: &[Token], parts: &[String]) -> Option<usize> {
    // "github", in one word.
    if parts.iter().all(|p| p.chars().all(char::is_alphanumeric))
        && words
            .first()
            .is_some_and(|w| w.core.to_lowercase() == parts.concat())
    {
        return Some(1);
    }
    let mut at = 0;
    for part in parts {
        let mark: &[&str] = match part.as_str() {
            "." => &["dot"],
            "_" => &["underscore"],
            "-" => &["dash", "hyphen"],
            "/" => &["slash"],
            _ => &[],
        };
        if !mark.is_empty() {
            let said = words
                .get(at)
                .is_some_and(|w| mark.contains(&w.core.to_lowercase().as_str()));
            // Nobody says every underscore; the dot of a file name is said.
            if said {
                at += 1;
            } else if part == "." || part == "/" {
                return None;
            }
            continue;
        }
        let mut heard = String::new();
        while heard.len() < part.len() {
            let word = words.get(at)?;
            heard.push_str(&word.core.to_lowercase());
            at += 1;
            if !part.starts_with(&heard) {
                return None;
            }
        }
    }
    // One phrase: no comma or full stop in the middle of a name.
    words[..at - 1].iter().all(|w| !w.closed).then_some(at)
}

/// Words that sound alike, only one of which is meant beside its neighbours:
/// (heard, meant, neighbours). They change only when the screen has the word
/// that's meant.
const SOUNDALIKES: &[(&str, &str, &[&str])] = &[
    (
        "sail",
        "sale",
        &[
            "team",
            "target",
            "targets",
            "rep",
            "reps",
            "call",
            "calls",
            "report",
            "figures",
            "numbers",
            "pipeline",
            "manager",
            "department",
            "deck",
        ],
    ),
    (
        "sails",
        "sales",
        &[
            "team",
            "target",
            "targets",
            "rep",
            "reps",
            "call",
            "calls",
            "report",
            "figures",
            "numbers",
            "pipeline",
            "manager",
            "lead",
            "leads",
            "department",
            "deck",
            "review",
        ],
    ),
    (
        "cash",
        "cache",
        &[
            "clear",
            "redis",
            "invalidate",
            "browser",
            "hit",
            "miss",
            "key",
            "keys",
            "flush",
            "layer",
            "stale",
        ],
    ),
    (
        "root",
        "route",
        &[
            "express",
            "api",
            "endpoint",
            "endpoints",
            "router",
            "handler",
        ],
    ),
    (
        "roots",
        "routes",
        &[
            "express",
            "api",
            "endpoint",
            "endpoints",
            "router",
            "handler",
        ],
    ),
    (
        "colonel",
        "kernel",
        &[
            "linux", "driver", "module", "panic", "panics", "version", "build", "patch", "space",
        ],
    ),
    (
        "pole",
        "poll",
        &[
            "vote", "voted", "votes", "answer", "results", "question", "create",
        ],
    ),
    (
        "sink",
        "sync",
        &[
            "worker", "data", "database", "device", "devices", "server", "tabs",
        ],
    ),
    (
        "bite",
        "byte",
        &["buffer", "array", "read", "write", "size", "per"],
    ),
    (
        "bites",
        "bytes",
        &["buffer", "array", "read", "write", "size", "per"],
    ),
    (
        "cereal",
        "serial",
        &["port", "number", "numbers", "console", "cable"],
    ),
    (
        "cue",
        "queue",
        &[
            "job", "jobs", "message", "messages", "worker", "task", "tasks", "print",
        ],
    ),
    (
        "jason",
        "JSON",
        &[
            "file", "parse", "body", "response", "payload", "schema", "object", "api", "return",
            "valid",
        ],
    ),
    (
        "sequel",
        "SQL",
        &[
            "query",
            "queries",
            "server",
            "database",
            "statement",
            "injection",
        ],
    ),
];

/// Grammar slips that have one reading, whatever the text is about. Where
/// both readings are English ("on your right", "their parking lot"), the words
/// stay as they were heard.
fn slips(words: &[Token]) -> Vec<(usize, usize, String)> {
    let low = |i: usize| {
        words
            .get(i)
            .map(|w| w.core.to_lowercase().replace('’', "'"))
            .unwrap_or_default()
    };
    let mut out = Vec::new();
    for i in 0..words.len() {
        // The words around it, in its own sentence.
        let next = if words[i].closed {
            String::new()
        } else {
            low(i + 1)
        };
        let ends = words.get(i + 1).is_none_or(|w| w.closed) || i + 2 >= words.len();
        let after = if ends { String::new() } else { low(i + 2) };
        let before = if i == 0 || words[i].first || words[i - 1].closed {
            String::new()
        } else {
            low(i - 1)
        };
        // An organisation: "ITS the department".
        if words[i].core.chars().filter(|c| c.is_uppercase()).count() > 1 {
            continue;
        }
        let someone = matches!(
            before.as_str(),
            "i" | "you" | "he" | "she" | "it" | "we" | "they" | "that" | "this" | "who"
        );
        let fixed = match (low(i).as_str(), next.as_str()) {
            ("could" | "should" | "would", "of") if !ends && after != "course" => {
                out.push((i + 1, i + 1, "have".to_string()));
                None
            }
            // "the might of the army", "is dat een must of niet".
            ("must" | "might", "of") if !ends && someone && after != "course" => {
                out.push((i + 1, i + 1, "have".to_string()));
                None
            }
            ("your", "gonna" | "not") => Some("you're"),
            ("your", "going") if after == "to" => Some("you're"),
            ("your", "right" | "wrong")
                if (before == "think" && ends) || (words[i].first && after == "about") =>
            {
                Some("you're")
            }
            ("its", "a" | "an" | "the" | "been" | "not" | "too") => Some("it's"),
            ("its", "going") if after == "to" => Some("it's"),
            ("its", "okay" | "ok") if ends => Some("it's"),
            ("there", "going") if words[i].first && after == "to" => Some("they're"),
            (
                "there",
                "bringing" | "coming" | "taking" | "getting" | "making" | "giving" | "sending"
                | "asking" | "trying" | "telling" | "leaving",
            ) if words[i].first && !ends => Some("they're"),
            ("they're", "own") => Some("their"),
            _ => None,
        };
        if let Some(fixed) = fixed {
            out.push((i, i, fixed.to_string()));
        }
    }
    out
}

/// Two everyday words that are also a function's name: "set up", "log in".
const PARTICLES: &[&str] = &[
    "up", "in", "out", "on", "off", "down", "back", "to", "over", "away",
];
/// What someone calls a thing in code, said beside its name.
const CODE_NOUNS: &[&str] = &[
    "function",
    "functions",
    "method",
    "variable",
    "field",
    "column",
    "table",
    "hook",
    "class",
    "file",
    "test",
    "constant",
    "parameter",
    "module",
];

/// Whether the words heard at `i..i + n` mean the joined name on screen.
fn means_joined(words: &[Token], i: usize, n: usize, term: &Term, code: bool) -> bool {
    let low = |w: &Token| w.core.to_lowercase();
    let said = &words[i..i + n];
    let capital = said
        .iter()
        .any(|w| !w.first && w.core.starts_with(char::is_uppercase));
    if BRANDS.contains(&term.text.to_lowercase().as_str()) {
        return true;
    }
    // "dot" and "slash" have been said by now; an underscore need not be.
    if term.file && (term.text.contains(['.', '/']) || said.iter().any(|w| low(w) == "underscore"))
    {
        return true;
    }
    if n == 1 {
        // "react" is not `ReAct`, "dos" is not "DoS".
        return term.text.chars().count() >= 6 && ((code && term.code) || (capital && !term.code));
    }
    let called = words
        .get(i + n)
        .is_some_and(|w| !words[i + n - 1].closed && CODE_NOUNS.contains(&low(w).as_str()))
        || (i > 0 && CODE_NOUNS.contains(&low(&words[i - 1]).as_str()));
    // "I will set up a meeting" is not `set_up`.
    // Nor "checks if it is module code" `isModule`.
    if n == 2
        && (PARTICLES.contains(&low(&said[1]).as_str())
            || matches!(low(&said[0]).as_str(), "is" | "has" | "can" | "should"))
    {
        return code && called;
    }
    code || (!term.code && capital)
}

/// `text` in the case of the word it stands in for.
fn in_case_of(heard: &str, text: &str) -> String {
    let upper = heard.chars().next().is_some_and(char::is_uppercase);
    if !upper || text.chars().next().is_some_and(char::is_uppercase) {
        return text.to_string();
    }
    let mut chars = text.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// What was said, spelled the way the screen spells it, with sure slips put
/// right. `code`: the words go to a coding tool or an assistant, where
/// "get user" may be `getUser`.
pub fn spell(said: &str, screen: Option<&ScreenContext>, code: bool) -> String {
    let words = tokens(said);
    // (first word, last word, what to write)
    let mut swaps: Vec<(usize, usize, String)> = Vec::new();
    if let Some(screen) = screen {
        let terms = terms(screen);
        let on_screen: std::collections::HashSet<String> = [&screen.draft, &screen.title]
            .into_iter()
            .flatten()
            .flat_map(|t| {
                tokens(t)
                    .iter()
                    .map(|t| t.core.to_lowercase())
                    .collect::<Vec<_>>()
            })
            .collect();
        let german = is_german(said) || screen.draft.as_deref().is_some_and(is_german);
        let mut i = 0;
        while i < words.len() {
            let word = &words[i];
            // Files, functions and joined names, the longest first.
            let joined = terms
                .iter()
                .filter(|t| t.file || t.text.chars().skip(1).any(char::is_uppercase))
                .filter_map(|t| {
                    let n = says(&words[i..], &spoken_parts(&t.text))?;
                    let sure = means_joined(&words, i, n, t, code);
                    sure.then_some((n, t))
                })
                .max_by_key(|(n, _)| *n);
            if let Some((n, term)) = joined {
                let as_is = n == 1 && word.core == term.text;
                if !as_is {
                    swaps.push((i, i + n - 1, term.text.clone()));
                }
                i += n;
                continue;
            }
            if let Some(name) = spelled_name(word, &terms, &on_screen, german) {
                swaps.push((i, i, name));
            } else if let Some(meant) = soundalike(&words, i, &on_screen) {
                swaps.push((i, i, in_case_of(word.core, meant)));
            }
            i += 1;
        }
    }
    // "account dot tsx", whether or not that file is on screen.
    for i in 1..words.len().saturating_sub(1) {
        let (name, ending) = (words[i - 1].core, words[i + 1].core.to_lowercase());
        let taken = swaps.iter().any(|(a, b, _)| *a <= i + 1 && i - 1 <= *b);
        if code
            && !taken
            && words[i].core.eq_ignore_ascii_case("dot")
            && ENDINGS.contains(&ending.as_str())
            && !words[i - 1].closed
            && !words[i].closed
            && !SMALL.contains(&name.to_lowercase().as_str())
        {
            swaps.push((i - 1, i + 1, [name, ".", &ending].concat()));
        }
    }
    for (from, to, text) in slips(&words) {
        if !swaps.iter().any(|(a, b, _)| *a <= to && from <= *b) {
            let text = in_case_of(words[from].core, &text);
            swaps.push((from, to, text));
        }
    }
    swaps.sort_by_key(|(from, ..)| *from);
    let mut out = String::with_capacity(said.len() + 16);
    let mut at = 0;
    for (from, to, text) in swaps {
        out.push_str(&said[at..words[from].start]);
        out.push_str(&text);
        at = words[to].end;
    }
    out.push_str(&said[at..]);
    out
}

/// The screen's spelling of a name that was heard, when it is one name.
fn spelled_name(
    word: &Token,
    terms: &[Term],
    on_screen: &std::collections::HashSet<String>,
    german: bool,
) -> Option<String> {
    let (core, tail) = ["'s", "’s"]
        .iter()
        .find_map(|s| word.core.strip_suffix(s).map(|c| (c, *s)))
        .unwrap_or((word.core, ""));
    let low = core.to_lowercase();
    // It must be a name here: "creo que sí" is not "creo Qué sí".
    if core.chars().count() < 3
        || !core.starts_with(char::is_uppercase)
        || on_screen.contains(&low)
        || PLAIN.contains(&low.as_str())
        || DATES.contains(&low.as_str())
        || (word.first && ORDINARY.contains(&low.as_str()))
    {
        return None;
    }
    let folded = fold(core);
    let mut found: Vec<&str> = terms
        .iter()
        .filter(|t| !t.file && !t.code)
        .filter(|t| {
            // And a name there.
            if word.first && !t.named {
                return false;
            }
            let other = fold(&t.text);
            let known = |n: &str| SPELLINGS.iter().any(|s| s.contains(&n));
            if german && !(known(&folded) && known(&other)) {
                return false;
            }
            // Only accents differ: theirs, when they have any.
            if other == folded {
                return !t.text.is_ascii();
            }
            let hidden = HIDDEN
                .iter()
                .any(|(name, heard)| *name == t.text && heard.contains(&low.as_str()));
            hidden || same_name(core, &t.text)
        })
        .map(|t| t.text.as_str())
        .collect();
    found.dedup();
    match found[..] {
        [one] => Some([one, tail].concat()),
        _ => None,
    }
}

/// A name the rewrite took from the screen: nobody said it, or a name like
/// it. "Maria is first" next to "Marie wrote it" stays Maria.
pub fn borrowed_name(screen_text: &str, said: &str, written: &str) -> Option<String> {
    let screen = ScreenContext {
        draft: Some(screen_text.to_string()),
        ..Default::default()
    };
    let names = terms(&screen);
    let said: Vec<String> = tokens(said).iter().map(|t| t.core.to_string()).collect();
    let bare = |w: &str| w.trim_end_matches("'s").trim_end_matches("’s").to_string();
    // "Maria", heard, and "Marie", written.
    let like = |w: &str| {
        let start: String = fold(w).chars().take(3).collect();
        said.iter()
            .any(|s| s.starts_with(char::is_uppercase) && fold(s).starts_with(&start))
    };
    tokens(written)
        .iter()
        .map(|t| (t.first, bare(t.core)))
        .find(|(first, w)| {
            names.iter().any(|n| {
                // "Going well so far." and "Since Monday": a capital that
                // only starts a sentence in both places is no name.
                !n.code && n.text == *w && (n.named || !first || like(w))
            }) && !said.iter().any(|s| same_name(&bare(s), w))
                // "bright oaks" said, `BrightOaks` written.
                && !fold(&said.concat()).contains(&fold(w))
        })
        .map(|(_, w)| w)
}

/// The word that was meant, when one that sounds like it was heard.
fn soundalike(
    words: &[Token],
    at: usize,
    on_screen: &std::collections::HashSet<String>,
) -> Option<&'static str> {
    let heard = words[at].core.to_lowercase();
    let (_, meant, beside) = SOUNDALIKES.iter().find(|(h, ..)| *h == heard)?;
    let low = meant.to_lowercase();
    let stem = low.trim_end_matches('s');
    let seen = on_screen.contains(&low)
        || on_screen.contains(stem)
        || on_screen.contains(&[stem, "s"].concat());
    // "ask Jason to return the file": a name stands apart from the word.
    let reach = if matches!(heard.as_str(), "jason" | "cue" | "sequel") {
        1
    } else {
        3
    };
    let near = words[at.saturating_sub(reach)..(at + reach + 1).min(words.len())]
        .iter()
        .any(|w| beside.contains(&w.core.to_lowercase().as_str()));
    (seen && near && !on_screen.contains(&heard)).then_some(meant)
}

/// The rewrite without what the field already says: a small model sometimes
/// starts by writing the field's last sentence again.
pub fn without_echo(draft: Option<&str>, said: &str, written: &str) -> String {
    let Some(draft) = draft else {
        return written.to_string();
    };
    let low =
        |t: &str| -> Vec<String> { tokens(t).iter().map(|t| t.core.to_lowercase()).collect() };
    let field = tokens(draft);
    let field_low = low(draft);
    let said_low = low(said);
    // "sounds um good" said it, too.
    let spoken = |run: &[String]| {
        (0..said_low.len()).any(|from| {
            let mut left = run.iter().peekable();
            for word in said_low[from..].iter().take(run.len() + 3) {
                if left.peek() == Some(&word) {
                    left.next();
                }
            }
            left.peek().is_none()
        })
    };
    let mut rest = written;
    loop {
        let words = tokens(rest);
        let rest_low = low(rest);
        let copied = (0..field.len())
            .filter(|&i| i == 0 || field[i].first)
            .filter_map(|i| {
                let same = field_low[i..]
                    .iter()
                    .zip(&rest_low)
                    .take_while(|(a, b)| a == b)
                    .count();
                // Whole sentences only, up to where the field's ends.
                let end = (1..=same)
                    .rev()
                    .find(|n| i + n == field.len() || field[i + n].first)?;
                (end >= 2 && !spoken(&rest_low[..end])).then_some(end)
            })
            .max();
        let Some(copied) = copied.filter(|n| *n < words.len()) else {
            return rest.to_string();
        };
        // With the marks in front of it: "$50", "¿Cuándo", "⟦me:3⟧".
        let start = rest[..words[copied].start]
            .rfind(char::is_whitespace)
            .map_or(0, |at| {
                at + rest[at..].chars().next().map_or(1, char::len_utf8)
            });
        rest = &rest[start..];
    }
}

/// Words that carry a sentence on.
const JOINING: &[&str] = &[
    "because", "and", "but", "or", "so", "which", "until", "unless", "although", "though",
    "whereas", "instead", "than", "et", "mais", "ou", "parce", "car", "y", "pero", "porque", "und",
    "aber", "oder", "weil", "e", "mas", "ma", "perché",
];
/// Words a sentence doesn't end on.
const OPEN: &[&str] = &[
    "the", "a", "an", "to", "of", "and", "or", "but", "with", "for", "is", "are", "was", "were",
    "my", "your", "our", "their", "his", "because", "if", "in", "on", "at", "from", "buy", "by",
    "about", "than", "as", "be", "have", "has", "will", "would", "can", "could", "should",
];
/// Words with no capital of their own.
const SMALL: &[&str] = &[
    "the", "a", "an", "to", "of", "and", "or", "but", "with", "for", "is", "are", "my", "your",
    "our", "their", "his", "her", "its", "it", "he", "she", "we", "you", "they", "this", "that",
    "these", "those", "there", "then", "if", "in", "on", "at", "from", "by", "about", "as", "be",
    "have", "has", "will", "would", "can", "could", "should", "please", "not", "some", "all",
    "who", "what", "when", "where", "how", "just", "maybe", "also", "thanks",
];

/// Whether the field's text stops in the middle of a sentence, and the words
/// that follow carry it on.
fn carries_on(screen: &ScreenContext, first: &str) -> bool {
    let Some(draft) = screen.draft.as_deref().filter(|_| !screen.new_line) else {
        return false;
    };
    let Some(end) = draft.trim_end().chars().last() else {
        return false;
    };
    let first = first.to_lowercase();
    // "I gave the keys to" "Will".
    if first == "will" {
        return false;
    }
    let last = tokens(draft)
        .last()
        .map(|t| t.core.to_lowercase())
        .unwrap_or_default();
    if end.is_alphanumeric() {
        JOINING.contains(&first.as_str())
            || (OPEN.contains(&last.as_str()) && SMALL.contains(&first.as_str()))
    } else {
        matches!(end, ',' | ';')
            && (JOINING.contains(&first.as_str()) || SMALL.contains(&first.as_str()))
    }
}

/// The text without a capital in the middle of the field's own sentence.
pub fn carry_on(screen: Option<&ScreenContext>, text: &str) -> String {
    let Some(first) = text.split_whitespace().next() else {
        return text.to_string();
    };
    let core = first.trim_matches(|c: char| !c.is_alphanumeric());
    if !text.starts_with(core)
        || !core.starts_with(char::is_uppercase)
        || core.chars().skip(1).any(char::is_uppercase)
        || !screen.is_some_and(|s| carries_on(s, core))
    {
        return text.to_string();
    }
    let mut chars = text.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(draft: &str) -> ScreenContext {
        ScreenContext {
            draft: Some(draft.into()),
            ..Default::default()
        }
    }

    #[test]
    fn one_name_two_spellings() {
        for (a, b) in [
            ("Yousef", "Yousof"),
            ("Youssef", "Yousof"),
            ("Sara", "Sarah"),
            ("Mohammed", "Muhammad"),
            ("Khaled", "Khalid"),
            ("Katherine", "Catherine"),
            ("Jose", "José"),
            ("Jon", "John"),
            ("Mark", "Marc"),
            ("Phillip", "Filip"),
        ] {
            assert!(same_name(a, b) && same_name(b, a), "{a} / {b}");
        }
        for (a, b) in [
            ("Maria", "Marie"),
            ("Daniel", "Danielle"),
            ("Hamid", "Hamad"),
            ("Hassan", "Hussein"),
            ("Jane", "June"),
            ("John", "Jane"),
            ("Eric", "Erica"),
            ("Karim", "Karam"),
            ("Tom", "Tim"),
            ("Anna", "Anne"),
            ("Carl", "Carol"),
            ("Paul", "Paula"),
            ("Amir", "Omar"),
            ("Lena", "Lina"),
            ("July", "Julie"),
            ("Mary", "Marie"),
            ("Karen", "Karin"),
            ("Kay", "Kai"),
            ("Salem", "Salim"),
            ("Colombia", "Columbia"),
        ] {
            assert!(!same_name(a, b) && !same_name(b, a), "{a} / {b}");
        }
    }

    #[test]
    fn names_are_spelled_as_on_screen() {
        let spell = |said: &str, draft: &str| spell(said, Some(&on(draft)), false);
        assert_eq!(
            spell("tell Shivon the slides are ready", "Hi Siobhan, thanks."),
            "tell Siobhan the slides are ready"
        );
        assert_eq!(
            spell("ask Yousef's team", "Lunch with Yousof?"),
            "ask Yousof's team"
        );
        assert_eq!(
            spell("then Jose called me", "So far: José, me."),
            "then José called me"
        );
        // Another person, or a word that only looks like a name.
        for (said, draft) in [
            ("Hassan will join us", "Hussein can't make it."),
            ("I will mark the exam", "Mark is on leave."),
            ("Then we left", "Than Nguyen is here."),
            ("Read the plan", "Road works on Main Street."),
            // Both are on screen: nothing to correct.
            ("ask Sara", "Sara and Sarah are here."),
            ("See you in July", "I met Julie there."),
            ("We leave in May", "I asked Mai about it."),
            ("Give it to Mary", "I asked Marie about it."),
            ("Tell Karen", "I met Karin today."),
            ("Tell Owen", "Ask Eoin today."),
            ("The team in Colombia", "I work at Columbia now."),
            ("Mark the exam", "I met Marc today."),
            ("Resume the job", "My Résumé is attached."),
            // An accent makes another word.
            ("creo que sí", "Vale. Qué tal mañana?"),
            ("esta casa es grande", "Está bien."),
            ("il y a des pommes", "Dès lundi, on commence."),
            ("ich habe das schon gemacht", "Schön, dass du da bist."),
            ("please resume the job", "My Résumé is attached."),
            ("Wir müssen die Kosten senken", "Die Küsten sind lang."),
            ("Das ist die Mutter", "Heute sind die Mütter da."),
        ] {
            assert_eq!(spell(said, draft), said);
        }
    }

    #[test]
    fn files_and_functions_are_spelled_as_on_screen() {
        let code = |said: &str, draft: &str| spell(said, Some(&on(draft)), true);
        assert_eq!(
            code(
                "open auth dot ts and rename the get user function",
                "In auth.ts, inside getUser()."
            ),
            "open auth.ts and rename the getUser function"
        );
        assert_eq!(
            code(
                "look at screen underscore context dot rs first",
                "We changed screen_context.rs."
            ),
            "look at screen_context.rs first"
        );
        assert_eq!(
            code(
                "rename user dash profile dot t s x",
                "user-profile.tsx renders twice."
            ),
            "rename user-profile.tsx"
        );
        assert_eq!(
            code("rename it to account dot tsx, please", "Nothing"),
            "rename it to account.tsx, please"
        );
        assert_eq!(code("put a dot there", "auth.ts"), "put a dot there");
        // In a message, "get user" stays words; "GitHub" is a name anywhere.
        let chat = |said: &str, draft: &str| spell(said, Some(&on(draft)), false);
        assert_eq!(
            chat("get user feedback", "getUser is slow."),
            "get user feedback"
        );
        assert_eq!(
            chat("push it to git hub", "The GitHub repo."),
            "push it to GitHub"
        );
        assert_eq!(
            chat("push it to github", "The GitHub repo."),
            "push it to GitHub"
        );
        for (said, draft) in [
            ("the user list is long", "UserList is slow."),
            ("I will set up a meeting", "Please call set_up first."),
            ("I will follow up tomorrow", "See follow_up for more."),
            ("what is the user id", "The user_id column."),
            ("I react badly to nuts", "The ReAct paper."),
            ("tengo dos perros", "A DoS attack."),
        ] {
            assert_eq!(chat(said, draft), said);
        }
        assert_eq!(
            code("what is the user id", "The user_id column."),
            "what is the user_id"
        );
        assert_eq!(
            code("I will set up a meeting", "Please call set_up first."),
            "I will set up a meeting"
        );
        assert_eq!(
            code("it is module code", "Call isModule() first."),
            "it is module code"
        );
        assert_eq!(
            code("rename the set up function", "Please call set_up first."),
            "rename the set_up function"
        );
    }

    #[test]
    fn soundalikes_need_the_screen_and_a_neighbour() {
        let spell = |said: &str, draft: &str| spell(said, Some(&on(draft)), false);
        assert_eq!(
            spell("the sails team won", "Q3 sales review:"),
            "the sales team won"
        );
        assert_eq!(
            spell(
                "add the new root to the express server",
                "Express routes for login."
            ),
            "add the new route to the express server"
        );
        for (said, draft) in [
            ("we found the root cause", "The bus routes page."),
            ("bring cash for the taxi", "The cache is cleared."),
            ("take a break at noon", "The brake pads arrive."),
            ("the sails are torn", "Q3 sales review"),
            ("clear the cash", "Nothing about it"),
            ("let that sink in", "Sync the data."),
            ("disable root login", "The route is wrong."),
            ("the root of the server", "The route is wrong."),
            ("ask Jason to return the file", "The JSON is valid."),
            ("a few bites of cake", "It read 12 bytes."),
            ("stand close to the pole", "The poll is open."),
            ("pay cash at the server", "Clear the cache."),
        ] {
            assert_eq!(spell(said, draft), said);
        }
    }

    #[test]
    fn sure_slips_are_put_right() {
        for (said, meant) in [
            ("we could of left", "we could have left"),
            ("Your going to love this", "You're going to love this"),
            (
                "its a good idea but its cost is high",
                "it's a good idea but its cost is high",
            ),
            ("there bringing laptops", "they're bringing laptops"),
            ("on they're own", "on their own"),
            ("it must of been late", "it must have been late"),
            ("I think your right.", "I think you're right."),
            ("you're right", "you're right"),
        ] {
            assert_eq!(spell(said, None, false), meant);
        }
        for said in [
            "your right hand",
            "could of course be late",
            "their meeting is at two",
            "I was thinking they're late",
            "there is a problem",
            "their building was sold",
            "its colour",
            "The kitchen is on your right.",
            "Here is your welcome pack.",
            "your right to privacy matters",
            "your going rate is too high",
            "read its fine print",
            "its going rate is ten dollars",
            "Their parking lot was full.",
            "Their existing contract ends in May.",
            "Their swimming pool is open",
            "Their testing team is small",
            "the might of the Roman army",
            "Is dat een must of niet?",
            "ITS the department",
            "تعال بكرة",
            "",
        ] {
            assert_eq!(spell(said, None, false), said);
        }
    }

    #[test]
    fn a_name_from_the_screen_is_not_borrowed() {
        let took = |screen: &str, said: &str, out: &str| borrowed_name(screen, said, out);
        assert_eq!(
            took(
                "Marie wrote the slides.",
                "Maria is first",
                "Marie is first."
            ),
            Some("Marie".into())
        );
        assert_eq!(
            took("Call Omar.", "send it to him", "Send it to Omar."),
            Some("Omar".into())
        );
        assert_eq!(took("Ask Yousof.", "ask Yousef", "Ask Yousof."), None);
        assert_eq!(
            took(
                "The BrightOaks site.",
                "the bright oaks page",
                "The BrightOaks page."
            ),
            None
        );
        for (screen, said, out) in [
            ("The plan is ready.", "we need a plan", "We need a plan."),
            (
                "Going well so far.",
                "gonna head to the shop later",
                "Going to head to the shop later.",
            ),
            (
                "Since Monday it is broken.",
                "cuz the client is late",
                "Since the client is late.",
            ),
        ] {
            assert_eq!(took(screen, said, out), None);
        }
    }

    #[test]
    fn the_field_is_not_written_twice() {
        let echo = |draft: &str, said: &str, out: &str| without_echo(Some(draft), said, out);
        assert_eq!(
            echo(
                "John sent the budget.",
                "Jane will send the report",
                "John sent the budget. Jane will send the report."
            ),
            "Jane will send the report."
        );
        assert_eq!(
            echo(
                "We should leave by eight",
                "because the venue closes",
                "We should leave by eight because the venue closes."
            ),
            "because the venue closes."
        );
        // They said it themselves, or it only starts alike.
        assert_eq!(
            echo(
                "See you soon.",
                "see you soon and bring Sam",
                "See you soon and bring Sam."
            ),
            "See you soon and bring Sam."
        );
        assert_eq!(
            echo(
                "The plan is ready.",
                "the plan needs work",
                "The plan needs work."
            ),
            "The plan needs work."
        );
        assert_eq!(echo("Hi Omar.", "hi Omar", "Hi Omar."), "Hi Omar.");
        assert_eq!(
            echo(
                "Sounds good.",
                "sounds um good i will bring the slides",
                "Sounds good. I will bring the slides."
            ),
            "Sounds good. I will bring the slides."
        );
        // What stands before the next word goes with it.
        for (draft, said, rest) in [
            ("Here you go.", "and call me", "⟦me:3⟧ and call me."),
            ("Lunch was paid.", "fifty dollars", "$50 is what I paid."),
            ("Hola Ana.", "cuando llegas", "¿Cuándo llegas?"),
        ] {
            assert_eq!(echo(draft, said, &[draft, " ", rest].concat()), rest);
        }
    }

    #[test]
    fn a_sentence_carries_on_without_a_capital() {
        let go = |draft: &str, text: &str| carry_on(Some(&on(draft)), text);
        assert_eq!(
            go("We should leave by eight", "Because it closes."),
            "because it closes."
        );
        assert_eq!(go("I would like to buy", "The blue one."), "the blue one.");
        assert_eq!(
            go("Hi Omar,", "Thanks for the file."),
            "thanks for the file."
        );
        for (draft, text) in [
            ("We left.", "Because it closed."),
            ("See you tomorrow", "Thanks for the file."),
            ("I spoke to", "Omar about it."),
            ("I gave the keys to", "Will yesterday."),
            ("Notes:", "The plan."),
            ("I think", "GitHub is down."),
        ] {
            assert_eq!(go(draft, text), text);
        }
        let mut fresh = on("Hi Omar,");
        fresh.new_line = true;
        assert_eq!(carry_on(Some(&fresh), "Thanks."), "Thanks.");
    }
}
