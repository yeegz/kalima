//! What a style can rely on whatever the model does: a spoken correction
//! ("Tuesday, no sorry, Thursday") is settled before the model reads it, and
//! the text it gives back gets the capitals and marks its style promises.

use crate::kalima_styles::{plain, KalimaStyle};

/// Words that mean "what I just said was wrong", as `plain` writes them.
/// Longer ones first, so "no i mean" isn't read as "i mean".
const MARKERS: &[&str] = &[
    "no wait sorry",
    "sorry no wait",
    "no sorry i mean",
    "actually make it",
    "actually make that",
    "no make it",
    "no make that",
    "no i mean",
    "sorry i mean",
    "wait no",
    "no wait",
    "no sorry",
    "sorry no",
    "wait sorry",
    "no actually",
    "or rather",
    "scratch that",
    "never mind",
    "i mean",
    "لا اقصد",
    "لا قصدي",
    "لا اسف",
    "لا استني",
    "لا لا",
    "يعني لا",
    "اقصد",
    "قصدي",
    "нет подожди",
    "нет подождите",
    "нет извини",
    "нет извините",
    "нет стой",
    "ой нет",
    "точнее",
    "вернее",
];

/// Small words that may stand between the correction and its new value
/// ("no wait, at 12").
const LEADS: &[&str] = &[
    "on",
    "at",
    "to",
    "for",
    "by",
    "the",
    "in",
    "its",
    "الساعه",
    "يوم",
    "علي",
    "في",
    "в",
    "на",
    "к",
    "до",
    "во",
];

/// A value that can only be swapped for another of its kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Value {
    /// A day, numbered so that its names in one language or several agree.
    Day(u8),
    Month(u8),
    Number,
}

const DAYS: &[(u8, &[&str])] = &[
    (0, &["monday", "الاثنين", "الاتنين", "понедельник"]),
    (1, &["tuesday", "الثلاثاء", "التلات", "вторник"]),
    (
        2,
        &[
            "wednesday",
            "الاربعاء",
            "الاربع",
            "среда",
            "среду",
            "среды",
            "среде",
        ],
    ),
    (3, &["thursday", "الخميس", "четверг"]),
    (4, &["friday", "الجمعه", "пятниц"]),
    (5, &["saturday", "السبت", "суббот"]),
    (6, &["sunday", "الاحد", "الحد", "воскресен"]),
    (7, &["today", "اليوم", "النهارده", "النهاردا", "сегодня"]),
    (8, &["tomorrow", "بكره", "بكرا", "غدا", "غد", "завтра"]),
    (9, &["tonight", "الليله", "الليلادي"]),
    (10, &["yesterday", "امبارح", "امس", "вчера"]),
];

const MONTHS: &[&str] = &[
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
];

const NUMBER_WORDS: &[&str] = &[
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
    "thirty",
    "forty",
    "fifty",
    "sixty",
    "seventy",
    "eighty",
    "ninety",
    "hundred",
    "thousand",
    "واحده",
    "اتنين",
    "ثلاثه",
    "تلاته",
    "اربعه",
    "خمسه",
    "سته",
    "سبعه",
    "ثمانيه",
    "تمانيه",
    "تسعه",
    "عشره",
];

fn day_of(word: &str) -> Option<u8> {
    DAYS.iter()
        .find(|(_, names)| {
            names.iter().any(|n| {
                word == *n
                    // "Tuesday's", Russian endings, and the Arabic "ل" and "ب".
                    || (word.strip_prefix(*n).is_some_and(|rest| {
                        rest == "s" || (!n.is_ascii() && (0x0400..=0x04FF).contains(&(n.chars().next().unwrap_or('a') as u32)) && rest.chars().count() <= 3)
                    }))
                    || (word.chars().next().is_some_and(|c| matches!(c, 'ل' | 'ب' | 'و'))
                        && word.char_indices().nth(1).is_some_and(|(i, _)| word[i..] == **n))
            })
        })
        .map(|(id, _)| *id)
}

fn value_of(token: &str) -> Option<Value> {
    let word = plain(token);
    if word.is_empty() || word.contains(' ') {
        return None;
    }
    if word.starts_with(char::is_numeric) || NUMBER_WORDS.contains(&word.as_str()) {
        return Some(Value::Number);
    }
    if let Some(day) = day_of(&word) {
        return Some(Value::Day(day));
    }
    MONTHS
        .iter()
        .position(|m| word == *m)
        // "may" is a month only when it is written as one.
        .filter(|i| *i != 4 || token.starts_with(char::is_uppercase))
        .map(|i| Value::Month(i as u8))
}

/// Whether two words are values of one kind: two days, two numbers.
pub(crate) fn same_value_kind(a: &str, b: &str) -> bool {
    matches!((value_of(a), value_of(b)), (Some(a), Some(b)) if same_kind(a, b))
}

fn same_kind(a: Value, b: Value) -> bool {
    std::mem::discriminant(&a) == std::mem::discriminant(&b)
}

/// How many tokens from `at` spell a correction, if any do.
fn marker_at(plains: &[String], at: usize) -> Option<usize> {
    MARKERS.iter().find_map(|m| {
        let words: Vec<&str> = m.split(' ').collect();
        let fits = plains.len() >= at + words.len()
            && words.iter().zip(&plains[at..]).all(|(w, p)| *w == p);
        fits.then_some(words.len())
    })
}

/// Where the speaker's last correction ends, as a byte offset: what follows
/// is what they meant. Commas and full stops in it ("No, wait,") don't matter.
pub fn last_correction_end(text: &str) -> Option<usize> {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let plains: Vec<String> = tokens.iter().map(|t| plain(t)).collect();
    let (at, len) = (0..tokens.len())
        .filter_map(|i| marker_at(&plains, i).map(|n| (i, n)))
        .max_by_key(|(i, n)| i + n)?;
    let last = tokens[at + len - 1];
    Some(last.as_ptr() as usize - text.as_ptr() as usize + last.len())
}

/// The days named in `text`, each as its number.
pub fn days_in(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .flat_map(|t| {
            plain(t)
                .split_whitespace()
                .filter_map(day_of)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// A token without the marks after it, and those marks.
fn split_mark(token: &str) -> (&str, &str) {
    let core = token.trim_end_matches([',', '.', '?', '!', ';', ':', '،', '؟', '…']);
    (core, &token[core.len()..])
}

/// Settles corrections that swap one day, month or number for another: "do
/// 11, no wait, 12" becomes "do 12". Anything less certain is left for the
/// model, which sees the words as they were said.
pub fn settle_corrections(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for (n, line) in text.split('\n').enumerate() {
        if n > 0 {
            out.push("\n".to_string());
        }
        out.push(settle_line(line));
    }
    out.concat()
}

fn settle_line(line: &str) -> String {
    let mut tokens: Vec<String> = line.split_whitespace().map(str::to_string).collect();
    let mut changed = false;
    'again: loop {
        let plains: Vec<String> = tokens.iter().map(|t| plain(t)).collect();
        for at in 1..tokens.len() {
            let Some(len) = marker_at(&plains, at) else {
                continue;
            };
            let mut new = at + len;
            while new < tokens.len() && LEADS.contains(&plains[new].as_str()) && new < at + len + 2
            {
                new += 1;
            }
            let Some(value) = tokens.get(new).and_then(|t| value_of(t)) else {
                continue;
            };
            // The value it replaces: the nearest of its kind, just before.
            let Some(old) = (at.saturating_sub(4)..at)
                .rev()
                .find(|&i| value_of(&tokens[i]).is_some_and(|v| same_kind(v, value)))
            else {
                continue;
            };
            // "twenty five" is one number in two words: not ours to split.
            let spelled = |i: usize| {
                tokens
                    .get(i)
                    .is_some_and(|t| NUMBER_WORDS.contains(&plain(t).as_str()))
            };
            if spelled(old) && old > 0 && spelled(old - 1) || spelled(new) && spelled(new + 1) {
                continue;
            }
            // "во вторник, ой нет, в четверг": the small word changes with it.
            if old > 0
                && new > at + len
                && LEADS.contains(&plains[old - 1].as_str())
                && !tokens[old - 1].starts_with(char::is_uppercase)
            {
                tokens[old - 1] = tokens[new - 1].clone();
            }
            let between = &plains[old + 1..at];
            let after = &plains[new + 1..];
            if between.is_empty() || after.starts_with(between) {
                // "3 pm no wait 4 pm": the second half says it all.
                tokens.drain(old..new);
            } else {
                // "Tuesday for the launch, no sorry, Thursday".
                let (core, mark) = split_mark(&tokens[new]);
                let (core, mark) = (core.to_string(), mark.to_string());
                let old_mark = split_mark(&tokens[old]).1.to_string();
                tokens[old] = [core, old_mark].concat();
                let before = split_mark(&tokens[at - 1]).0.to_string();
                tokens[at - 1] = [before, mark].concat();
                tokens.drain(at..=new);
            }
            changed = true;
            continue 'again;
        }
        break;
    }
    if changed {
        tokens.join(" ")
    } else {
        line.to_string()
    }
}

/// Words that are typed in lower case even at the start of a sentence.
const COMMANDS: &[&str] = &[
    "npm", "npx", "git", "cd", "ls", "bun", "bunx", "yarn", "pnpm", "cargo", "pip", "pip3",
    "python", "python3", "node", "docker", "kubectl", "sudo", "brew", "curl", "ssh", "grep",
    "chmod", "mkdir", "adb", "flutter", "dart", "gh",
];

/// Short forms whose full stop doesn't end a sentence.
const SHORT_FORMS: &[&str] = &["etc", "vs", "dr", "mr", "mrs", "ms", "prof", "no", "approx"];

/// Is this a word written its own way: code, a path, an address, "iPhone"?
fn own_spelling(word: &str) -> bool {
    word.contains(['_', '/', '@', '\\', '=', '<', '(', '`'])
        || split_mark(word).0.contains('.')
        || word.chars().skip(1).any(char::is_uppercase)
        || COMMANDS.contains(&split_mark(word).0)
}

fn capitalised(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Whether a lone "i" is the English "I". It is "and" in Polish and Catalan,
/// "the" in Italian, "in" in Swedish and Danish.
fn lone_i_is_english(text: &str) -> bool {
    const ENGLISH: &[&str] = &[
        "the", "and", "you", "that", "this", "it", "was", "am", "think", "know", "need", "with",
        "would", "could", "should", "not", "but",
    ];
    let words = plain(text);
    if words.split_whitespace().any(|w| ENGLISH.contains(&w)) {
        return true;
    }
    !text.chars().any(|c| c.is_alphabetic() && !c.is_ascii())
        && crate::audio_toolkit::detect_output_language(text, &[]).is_none_or(|lang| lang == "en")
}

/// A capital at the start of each sentence, and "I" for an English "i".
fn sentence_case(line: &str, english_i: bool) -> String {
    let mut starts = true;
    let mut out: Vec<String> = Vec::new();
    for word in line.split(' ') {
        let marker = matches!(word, "-" | "•" | "");
        let mut word_out = word.to_string();
        if starts && !marker && !own_spelling(word) {
            word_out = capitalised(word);
        } else if (english_i && split_mark(word).0 == "i")
            || matches!(
                split_mark(word).0,
                "i'm" | "i’m" | "i'll" | "i’ll" | "i've" | "i’ve" | "i'd" | "i’d"
            )
        {
            word_out = capitalised(word);
        }
        if !marker {
            let (core, mark) = split_mark(word);
            starts = mark.contains(['.', '?', '!', '؟'])
                && !mark.contains('…')
                && !core.contains('.')
                && !SHORT_FORMS.contains(&core.to_lowercase().as_str());
        }
        out.push(word_out);
    }
    out.join(" ")
}

fn is_question(sentence: &str) -> bool {
    const ASKING: &[&str] = &[
        "can", "could", "would", "will", "should", "what", "whats", "when", "where", "why", "how",
        "who", "which", "is", "are", "do", "does", "did", "هل", "ممكن",
    ];
    plain(sentence)
        .split_whitespace()
        .next()
        .is_some_and(|w| ASKING.contains(&w))
}

/// A sentence that can only be a question: "Why does it fail", "How do I".
pub fn is_surely_question(sentence: &str) -> bool {
    let words = plain(sentence);
    let mut words = words.split_whitespace();
    let first = words.next().unwrap_or_default();
    let next = words.next().unwrap_or_default();
    let helper = matches!(
        next,
        "do" | "does" | "did" | "is" | "are" | "was" | "were" | "can" | "should" | "would"
    );
    match first {
        "why" | "how" => helper,
        "when" | "where" | "what" => matches!(next, "do" | "does" | "did" | "should"),
        _ => false,
    }
}

/// The last sentence. A dot inside a name such as config.json doesn't end one.
fn last_sentence(text: &str) -> &str {
    let from = [". ", "? ", "! ", "؟ ", "\n"]
        .iter()
        .filter_map(|mark| text.rfind(mark).map(|at| at + mark.len()))
        .max()
        .unwrap_or(0);
    &text[from..]
}

/// Gives a rewrite the capitals and marks its style promises.
pub fn finish(style: &str, text: &str) -> String {
    use KalimaStyle::*;
    let Some(style) = KalimaStyle::from_id(style) else {
        return text.to_string();
    };
    if style.is_just_my_words() {
        return text.to_string();
    }
    let mut lines: Vec<String> = text
        .lines()
        .map(|line| {
            // "- - Call the bank:" is one item, not a list in a list.
            let mut rest = line.trim_end();
            let mut item = false;
            while let Some(inner) = rest.trim_start().strip_prefix("- ") {
                rest = inner.trim_start();
                item = true;
            }
            if item {
                rest = rest.trim_end_matches(':').trim_end();
                ["- ", rest].concat()
            } else {
                rest.to_string()
            }
        })
        .collect();
    let list = lines.iter().any(|l| l.starts_with("- "));
    let english_i = lone_i_is_english(text);
    for line in &mut lines {
        *line = match style {
            PersonalVeryCasual => line
                .split(' ')
                .map(|w| {
                    if w.contains(['/', '@', '_']) || split_mark(w).0.contains('.') {
                        w.to_string()
                    } else {
                        w.to_lowercase()
                    }
                })
                .collect::<Vec<_>>()
                .join(" "),
            _ => sentence_case(line, english_i),
        };
    }
    let mut out = lines.join("\n");
    // A chat message with every sentence in a paragraph of its own is one
    // paragraph.
    if matches!(
        style,
        WorkFormal | WorkCasual | PersonalFormal | PersonalCasual
    ) && !list
    {
        let paras: Vec<&str> = out.split("\n\n").collect();
        let single = |p: &&str| {
            !p.contains('\n')
                && !p
                    .trim_end_matches(['.', '?', '!'])
                    .contains(['.', '?', '!'])
        };
        if paras.len() >= 3 && paras.iter().all(single) {
            out = paras.join(" ");
        }
    }
    // "Why does it fail." is a question.
    if out.ends_with('.') && !out.ends_with("..") {
        if is_surely_question(last_sentence(&out[..out.len() - 1])) {
            out.pop();
            out.push('?');
        }
    }
    match style {
        // A chat message ends without a full stop.
        PersonalCasual | PersonalVeryCasual => {
            if out.ends_with('.') && !out.ends_with("..") {
                out.pop();
            }
        }
        WorkCasual => {}
        // An email's last line is a name; a list ends as it is.
        EmailFormal | EmailFriendly | EmailShort => {}
        _ if list => {}
        _ => {
            let words = out.split_whitespace().count();
            let last = out.split_whitespace().last().unwrap_or_default();
            let open = out.ends_with(char::is_alphanumeric) && !own_spelling(last);
            if open && words > 2 {
                let sentence = last_sentence(&out);
                let arabic = out
                    .chars()
                    .rev()
                    .find(|c| c.is_alphabetic())
                    .is_some_and(|c| (0x0600..=0x06FF).contains(&(c as u32)));
                out.push(match (is_question(sentence), arabic) {
                    (true, true) => '؟',
                    (true, false) => '?',
                    _ => '.',
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_ends_as_one() {
        for (wrote, right) in [
            (
                "Why does config.json fail to load.",
                "Why does config.json fail to load?",
            ),
            (
                "why is package-lock.json in the diff",
                "Why is package-lock.json in the diff?",
            ),
            (
                "I tried it. How do I undo it.",
                "I tried it. How do I undo it?",
            ),
            ("How it works is simple.", "How it works is simple."),
            ("When it is done, tell me.", "When it is done, tell me."),
            ("What is done is done.", "What is done is done."),
        ] {
            assert_eq!(finish("kalima_ai_clean", wrote), right);
        }
    }

    #[test]
    fn a_corrected_day_or_number_replaces_the_first_one() {
        for (said, meant) in [
            (
                "Let's do 11. No, wait, 12, if that works for you.",
                "Let's do 12, if that works for you.",
            ),
            ("let's do 11 no wait 12", "let's do 12"),
            ("Meet at 3 pm, no sorry, 4 pm.", "Meet at 4 pm."),
            (
                "Move it to Tuesday, no, sorry, Thursday because it isn't finished.",
                "Move it to Thursday because it isn't finished.",
            ),
            (
                "Book Tuesday for the launch, no sorry, Thursday.",
                "Book Thursday for the launch.",
            ),
            ("It costs $50, I mean $60.", "It costs $60."),
            ("Ship on Monday, wait no, on Friday", "Ship on Friday"),
            ("نتغدى الساعة 11، لا قصدي 12", "نتغدى الساعة 12"),
            ("встреча во вторник, ой нет, в четверг", "встреча в четверг"),
            ("5 no wait 6 no wait 7 people", "7 people"),
        ] {
            assert_eq!(settle_corrections(said), meant, "{said}");
        }
    }

    #[test]
    fn anything_less_certain_is_left_as_said() {
        for said in [
            "I mean it, call me on Monday",
            "On Monday I mean to call the bank",
            "Is it Monday? No, Tuesday.",
            "ask Sara no wait ask Omar",
            "twenty five no wait twenty six",
            "It is 5, never mind",
            "Two  spaces\nand a line",
            "",
        ] {
            assert_eq!(settle_corrections(said), said);
        }
    }

    #[test]
    fn the_last_correction_is_found_through_its_commas() {
        let text = "Do 11. No, wait, 12 is better.";
        let end = last_correction_end(text).unwrap();
        assert_eq!(&text[end..], " 12 is better.");
        assert_eq!(last_correction_end("Nothing to fix here."), None);
        // Letters that change length in lower case never split a character.
        let text = "İİİ ẞ no wait, Ömer";
        assert_eq!(&text[last_correction_end(text).unwrap()..], " Ömer");
    }

    #[test]
    fn each_style_keeps_its_promise() {
        assert_eq!(
            finish(
                "kalima_ai_clean",
                "can you check auth.ts i think it fails. don't touch it"
            ),
            "Can you check auth.ts I think it fails. Don't touch it."
        );
        assert_eq!(
            finish("kalima_ai_prompt", "npm install fails"),
            "npm install fails."
        );
        assert_eq!(
            finish("kalima_ai_prompt", "can you fix the login"),
            "Can you fix the login?"
        );
        assert_eq!(
            finish("kalima_personal_casual", "hey are you free. see you there."),
            "Hey are you free. See you there"
        );
        assert_eq!(
            finish(
                "kalima_personal_very_casual",
                "Hey, I sent it to Sara@x.com. See you."
            ),
            "hey, i sent it to Sara@x.com. see you"
        );
        assert_eq!(
            finish(
                "kalima_other_list",
                "- - call the bank:\n- Renew the domain:"
            ),
            "- Call the bank\n- Renew the domain"
        );
        assert_eq!(
            finish("kalima_other_clean", "iPhone is fixed etc. and so on"),
            "iPhone is fixed etc. and so on."
        );
        assert_eq!(
            finish("kalima_other_clean", "هل انت فاضي بكرة"),
            "هل انت فاضي بكرة؟"
        );
        assert_eq!(
            finish(
                "kalima_work_casual",
                "Hey team.\n\nThe build is ready.\n\nCan you check it?"
            ),
            "Hey team. The build is ready. Can you check it?"
        );
        assert_eq!(finish("mine", "left alone"), "left alone");
        assert_eq!(
            finish("kalima_work_just_my_words", "left alone"),
            "left alone"
        );
    }

    #[test]
    fn days_are_the_same_day_in_any_word_for_it() {
        assert_eq!(days_in("بكرة الساعة ٥"), days_in("غداً الساعة ٥"));
        assert_eq!(days_in("See you Tuesday, not tomorrow."), [1, 8]);
        assert!(days_in("the sundae is good").is_empty());
    }

    #[test]
    fn a_lone_i_is_a_capital_only_in_english() {
        let written = |text: &str| finish("kalima_other_clean", text);
        assert_eq!(written("yes i agree."), "Yes I agree.");
        assert_eq!(
            written("the café is where i work."),
            "The café is where I work."
        );
        for said in [
            "Zerknąłem na szkic i tak myślę.",
            "He vist l'esborrany i he pensat que està bé.",
            "Vi ses på kontoret i morgon klockan nio.",
        ] {
            assert_eq!(written(said), said);
        }
    }
}
