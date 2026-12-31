//! Finds where in a script someone is from the last words heard.
//!
//! The last few heard words are aligned with the script around the current
//! place (a local alignment, so a misheard, skipped or added word costs a
//! little and no more). How much has to match grows with how far the place
//! would move: the next word needs one match, a skipped sentence several in a
//! row, and going back the most. Words that fit nowhere leave the place alone,
//! which is what makes it wait through an aside. When little of it fits near
//! the place, the whole script is searched, for more words in a row.

use icu_segmenter::{options::WordBreakInvariantOptions, WordSegmenter};
use serde::Serialize;
use specta::Type;
use std::time::{Duration, Instant};

/// Lengths in a script are counted in halves of a word: a syllable of Thai or
/// Japanese is about half of one, and a Chinese character about a whole one.
const WORD: i32 = 2;
/// How many of the last heard words are aligned.
const TAIL: i32 = 12 * WORD;
/// Going on further than this leaves something out.
const JUMP: i32 = 5 * WORD;
/// How far ahead and back a place is looked for first.
const AHEAD: i32 = 90 * WORD;
const BACK: i32 = 45 * WORD;
/// What a place further away takes: this many words of theirs in a row, or
/// nearly, with this many letters. That is about two seconds of speech.
const FAR: i32 = 5 * WORD;
const FAR_LETTERS: u32 = 24;

/// Letters said in a second at an ordinary pace, until theirs is known.
const PACE: f32 = 16.0;
/// Letters nobody says more of in a second, and how far off that can be.
const FASTEST: f32 = 28.0;
const FASTEST_OFF: f32 = 6.0;
/// How far back their own pace is measured.
const PACE_OVER: Duration = Duration::from_secs(3);
/// A result stays up until the next one: be right halfway through.
const UNTIL_NEXT: Duration = Duration::from_millis(220);
/// The most words shown ahead of the last one heard.
const LEAD: usize = 1;
/// Not speaking for this long is a pause, and not the gap between two words.
const PAUSED: Duration = Duration::from_millis(200);
/// Quiet this long after something near the last words: that was the end.
const ENDED: Duration = Duration::from_millis(400);
/// And after something that sounded like anything else.
const ENDED_UNHEARD: Duration = Duration::from_millis(900);

const MATCH: i32 = 4;
const CLOSE: i32 = 3;
const DIFFERENT: i32 = -3;
const GAP: i32 = -2;
const NUMBER_GAP: i32 = -1;

/// One word of a script as it is shown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
pub struct ScriptWord {
    pub text: String,
    /// Whether a space comes before it (Chinese and Japanese have none).
    pub spaced: bool,
    /// The sentence it belongs to, counted through the whole script.
    pub sentence: u32,
    /// The section it belongs to.
    pub section: u32,
    /// The line of the text it is on: a paragraph, a heading, a point.
    pub line: u32,
    /// Shown but not said: a heading, or a [note to self].
    pub silent: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Type)]
pub struct Script {
    pub words: Vec<ScriptWord>,
    /// Section titles; empty for words before the first heading.
    pub sections: Vec<String>,
    /// What there is to hear, in order.
    #[serde(skip)]
    sounds: Vec<Sound>,
}

/// Something to hear. Most words are one; "$4.5M" is a number and "dollars",
/// "we're" is "we are", and "twenty twenty-six" is one number of two words.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Sound {
    /// What it is compared by; a number is `#` and its value.
    key: String,
    weight: u32,
    /// How much of a script it is, in halves of a word.
    size: i32,
    /// Its first word, and the one after its last.
    from: usize,
    to: usize,
    /// In a heading or a note: heard now and then, never waited for.
    silent: bool,
}

impl Sound {
    /// How long it takes to say, in letters.
    fn length(&self) -> f32 {
        self.weight as f32 + 1.0
    }
}

/// Chinese characters and Japanese syllables: each is heard by itself.
fn is_character(c: char) -> bool {
    is_kana(c)
        || matches!(c as u32,
            0x3005..=0x3007 | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF
                | 0x20000..=0x2FA1F)
}

/// Without the dot between two names, which is punctuation.
fn is_kana(c: char) -> bool {
    matches!(c as u32, 0x3041..=0x309F | 0x30A1..=0x30FA | 0x30FC..=0x30FF | 0xFF66..=0xFF9F)
}

fn is_hiragana(c: char) -> bool {
    matches!(c, 'ぁ'..='ゟ' | 'ー')
}

/// Thai, Lao, Burmese and Khmer letters and marks, not their digits: heard by
/// the syllable, or close to it.
fn is_syllabic(c: char) -> bool {
    matches!(c as u32,
        0x0E01..=0x0E3A | 0x0E40..=0x0E4E | 0x0E81..=0x0ECE | 0x0EDC..=0x0EDF
            | 0x1000..=0x103F | 0x1050..=0x108F | 0x109A..=0x109F | 0xAA60..=0xAA7F
            | 0x1780..=0x17D3 | 0x17DC | 0x17DD)
}

fn is_unspaced(c: char) -> bool {
    is_character(c) || is_syllabic(c)
}

/// Whether `c` belongs to the syllable `before` is in: a vowel or a mark, or
/// what follows a vowel written ahead of its consonant.
fn goes_on(before: char, c: char, after: Option<char>) -> bool {
    match c as u32 {
        // Thai and Lao vowels after or around a consonant, marks, ฯ and ๆ.
        0x0E2F..=0x0E3A | 0x0E45..=0x0E4E | 0x0EB0..=0x0EBD | 0x0EC6..=0x0ECE => true,
        // Khmer vowels, signs, and the foot of a stacked consonant.
        0x17B4..=0x17D3 | 0x17DD => true,
        0x1780..=0x17B3 => before == '\u{17D2}',
        // Burmese ones, and a last consonant without its vowel.
        0x102B..=0x103E
        | 0x1056..=0x1059
        | 0x105E..=0x1060
        | 0x1062..=0x1064
        | 0x1067..=0x106D
        | 0x1071..=0x1074
        | 0x1082..=0x108D
        | 0x108F
        | 0x109A..=0x109D
        | 0xAA70
        | 0xAA7B..=0xAA7D => true,
        0x1000..=0x102A | 0x103F..=0x108E | 0xAA60..=0xAA7F => {
            before == '\u{1039}' || matches!(after, Some('\u{1039}' | '\u{103A}'))
        }
        // After a Thai or Lao vowel that is written first.
        _ => matches!(before, 'เ'..='ไ' | 'ເ'..='ໄ'),
    }
}

/// Punctuation that belongs to what comes after it.
fn opens(c: char) -> bool {
    "「『（(［[｛{【〔〈《“‘".contains(c) || currency(c).is_some()
}

fn ends_sentence(word: &str) -> bool {
    let word = word.trim_end_matches(['"', '\'', ')', ']', '”', '’', '»', '」', '』', '）', '】']);
    let Some(last) = word.chars().last() else {
        return false;
    };
    if matches!(
        last,
        '!' | '?' | '…' | '؟' | '۔' | '。' | '！' | '？' | '｡' | '।' | '։' | '។' | '៕' | '။'
    ) {
        return true;
    }
    // "Dr." and "e.g." go on; "3." is a list number.
    last == '.' && {
        let stem = word.trim_end_matches('.');
        let short = ["mr", "mrs", "ms", "dr", "prof", "st", "vs", "etc", "no"];
        !stem.contains('.')
            && !short.contains(&stem.to_lowercase().as_str())
            && !(!stem.is_empty() && stem.chars().all(|c| c.is_ascii_digit()) && stem.len() < 3)
    }
}

/// The form two words are compared in: no case, marks or punctuation, and one
/// spelling for the Arabic letters that are often written differently.
fn fold(word: &str) -> String {
    if word.contains(is_hangul) {
        return word.chars().map(hangul).collect::<Vec<_>>().concat();
    }
    word.chars()
        .flat_map(char::to_lowercase)
        .filter_map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => Some('ا'),
            'ى' | 'ئ' => Some('ي'),
            'ؤ' => Some('و'),
            'ة' => Some('ه'),
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => Some('a'),
            'è' | 'é' | 'ê' | 'ë' => Some('e'),
            'ì' | 'í' | 'î' | 'ï' => Some('i'),
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => Some('o'),
            'ù' | 'ú' | 'û' | 'ü' => Some('u'),
            'ç' => Some('c'),
            'ñ' => Some('n'),
            // Harakat, the dagger alef and the tatweel.
            '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}' => None,
            // Hebrew vowels and accents.
            '\u{0591}'..='\u{05C7}' => None,
            // Hindi nasal signs, written one way or another or not at all,
            // and the letters that have a dot below.
            '\u{0901}' | '\u{0902}' => None,
            '\u{0958}'..='\u{095F}' => ['क', 'ख', 'ग', 'ज', 'ड', 'ढ', 'फ', 'य']
                .get(c as usize - 0x958)
                .copied(),
            // "Again": the word before it is said twice.
            'ๆ' | 'ໆ' => None,
            // One spelling for both kinds of kana.
            'ァ'..='ヶ' => char::from_u32(c as u32 - 0x60),
            c if c.is_alphanumeric() => Some(western(c)),
            _ => None,
        })
        .collect()
}

fn is_hangul(c: char) -> bool {
    matches!(c, '가'..='힣')
}

/// A Korean syllable as the letters it is written with, as they sound: a last
/// consonant and the same one at the start of the next syllable are one, and
/// the silent ㅇ is left out.
fn hangul(c: char) -> String {
    const FIRST: [&str; 19] = [
        "ㄱ", "ㄲ", "ㄴ", "ㄷ", "ㄸ", "ㄹ", "ㅁ", "ㅂ", "ㅃ", "ㅅ", "ㅆ", "", "ㅈ", "ㅉ", "ㅊ",
        "ㅋ", "ㅌ", "ㅍ", "ㅎ",
    ];
    const LAST: [&str; 28] = [
        "", "ㄱ", "ㄲ", "ㄱㅅ", "ㄴ", "ㄴㅈ", "ㄴㅎ", "ㄷ", "ㄹ", "ㄹㄱ", "ㄹㅁ", "ㄹㅂ", "ㄹㅅ",
        "ㄹㅌ", "ㄹㅍ", "ㄹㅎ", "ㅁ", "ㅂ", "ㅂㅅ", "ㅅ", "ㅆ", "ㅇ", "ㅈ", "ㅊ", "ㅋ", "ㅌ", "ㅍ",
        "ㅎ",
    ];
    if !is_hangul(c) {
        return fold(c.encode_utf8(&mut [0; 4]));
    }
    let n = c as usize - '가' as usize;
    let vowel = char::from_u32('ㅏ' as u32 + (n / 28 % 21) as u32).unwrap_or_default();
    format!("{}{vowel}{}", FIRST[n / 28 / 21], LAST[n % 28])
}

/// The digits of other scripts as 0 to 9; anything else as it is.
fn western(c: char) -> char {
    // Arabic, Persian, Devanagari, Bengali, Thai, Lao, Burmese, Khmer, and the
    // wide ones of Chinese and Japanese.
    ['٠', '۰', '०', '০', '๐', '໐', '၀', '០', '０']
        .into_iter()
        .find_map(|zero| (c as u32).checked_sub(zero as u32).filter(|n| *n < 10))
        .map_or(c, |n| char::from(b'0' + n as u8))
}

/// A stretch of text as it is heard: a word, or where words are written
/// without spaces, one character or syllable of it.
struct Bit {
    text: String,
    /// Where its first letter is in the text it was cut from.
    at: usize,
}

/// Cuts text without spaces in it into what is heard. Punctuation stays with
/// what is before it, and an opening bracket or quote with what is after it.
fn bits(token: &str) -> Vec<Bit> {
    if !token.contains(is_unspaced) {
        let text = token.to_string();
        return vec![Bit { text, at: 0 }];
    }
    let mut out: Vec<Bit> = Vec::new();
    // The bit still being read, when it is a word or a number.
    let mut open = false;
    let mut opening = String::new();
    let mut before = ' ';
    let mut chars = token.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let after = chars.peek().map(|(_, c)| *c);
        let alone = is_unspaced(c);
        let joins = match out.last() {
            _ if !opening.is_empty() => false,
            None => false,
            Some(_) if alone => is_syllabic(c) && is_syllabic(before) && goes_on(before, c, after),
            Some(_) if c.is_alphanumeric() => open,
            Some(_) => !opens(c),
        };
        match out.last_mut() {
            Some(last) if joins => last.text.push(c),
            _ if alone || c.is_alphanumeric() => {
                let mut text = std::mem::take(&mut opening);
                text.push(c);
                out.push(Bit { text, at });
                open = !alone;
            }
            _ => opening.push(c),
        }
        before = c;
    }
    match out.last_mut() {
        Some(last) => last.text.push_str(&opening),
        None => out.push(Bit {
            text: opening,
            at: 0,
        }),
    }
    out
}

/// What is heard in some text, and whether a space comes before each.
fn pieces(text: &str) -> Vec<(String, bool)> {
    let tokens = text.split_whitespace();
    tokens
        .flat_map(|token| {
            let bits = bits(token).into_iter().enumerate();
            bits.map(|(n, bit)| (bit.text, n == 0))
        })
        .collect()
}

/// A word as it is shown, with what is heard in it.
struct Shown {
    text: String,
    spaced: bool,
    bits: Vec<String>,
}

/// Splits a line on spaces, and what is written without them into words.
fn shown(line: &str) -> Vec<Shown> {
    let japanese = line.contains(is_kana);
    let mut out: Vec<Shown> = Vec::new();
    for token in line.split_whitespace() {
        let bits = bits(token);
        let starts = word_starts(token, &bits, japanese);
        for (n, bit) in bits.into_iter().enumerate() {
            match out.last_mut() {
                Some(word) if n > 0 && !starts.contains(&bit.at) => {
                    word.text.push_str(&bit.text);
                    word.bits.push(bit.text);
                }
                _ => out.push(Shown {
                    text: bit.text.clone(),
                    spaced: n == 0,
                    bits: vec![bit.text],
                }),
            }
        }
    }
    out
}

/// Where the words after the first start, by the dictionaries of Chinese,
/// Japanese, Thai, Lao, Khmer and Burmese that come with ICU.
fn word_starts(token: &str, bits: &[Bit], japanese: bool) -> Vec<usize> {
    if bits.len() < 2 {
        return Vec::new();
    }
    let segmenter = WordSegmenter::new_dictionary(WordBreakInvariantOptions::default());
    let heard: Vec<usize> = bits.iter().map(|b| b.at).collect();
    let kind = |at: usize| {
        token[at..]
            .chars()
            .next()
            .map(|c| (is_character(c), is_syllabic(c)))
    };
    // From one kind of writing to another there is always a new word.
    let mut found: Vec<usize> = heard
        .windows(2)
        .filter(|pair| kind(pair[0]) != kind(pair[1]))
        .map(|pair| pair[1])
        .collect();
    let mut from = 0;
    while from < token.len() {
        let cuts = segmenter.segment_str(&token[from..]).map(|at| from + at);
        let mut last = from;
        let mut again = token.len();
        for at in cuts.filter(|at| *at > from && *at < token.len()) {
            if heard.binary_search(&at).is_ok() {
                found.push(at);
                last = at;
            } else if token.len() < 3000
                && token[at..].starts_with(|c| is_syllabic(c) && !"ๆໆฯ".contains(c))
            {
                // A word that ends in the middle of a syllable was the wrong
                // one: that syllable starts the next.
                let start = heard[heard.partition_point(|h| *h < at) - 1];
                if start > last {
                    found.push(start);
                    again = start;
                    break;
                }
            }
        }
        from = again;
    }
    found.sort_unstable();
    found.dedup();

    // The dictionary's words are shorter than what is read as one.
    let mut starts = Vec::new();
    let mut from = 0;
    for (n, at) in found.iter().enumerate() {
        let end = found.get(n + 1).copied().unwrap_or(token.len());
        if !belongs(&token[from..*at], &token[*at..end], &token[end..], japanese) {
            starts.push(*at);
            from = *at;
        }
    }
    starts
}

/// Whether `word` is read as one with `before`: "2026" and "年", and in
/// Japanese the particles and endings of a word: は, ました.
fn belongs(before: &str, word: &str, after: &str, japanese: bool) -> bool {
    const NUMBERS: &str = "〇零一二两兩三四五六七八九十百千万萬億亿";
    const COUNTED: &str = "年月日号號時时分秒人名位円元回次個个本枚台歳岁週周度万萬億亿千百";
    const PLACES: &str = "都府県市区町村駅";
    /// How particles and endings start, when they are longer than one letter.
    const ENDINGS: [&str; 48] = [
        "ざい", "まし", "ます", "ませ", "です", "でし", "しょ", "せん", "れる", "れた", "れて",
        "れま", "られ", "ので", "のに", "のは", "のが", "のを", "のも", "では", "には", "とは",
        "から", "まで", "だけ", "より", "って", "たら", "たり", "ない", "なか", "なく", "なけ",
        "たい", "たく", "じゃ", "けど", "けれ", "しか", "など", "なが", "さん", "さま", "くん",
        "しま", "した", "さい", "て",
    ];
    /// Short words that are never one.
    const WORDS: [&str; 24] = [
        "この", "その", "あの", "どの", "これ", "それ", "あれ", "どれ", "ここ", "そこ", "どこ",
        "なぜ", "もう", "まだ", "また", "とき", "こと", "もの", "ため", "よう", "いつ", "だれ",
        "する", "ある",
    ];
    let kanji = |c: char| is_character(c) && !is_kana(c);
    let Some(last) = before.chars().last() else {
        return false;
    };
    let letters = word.trim_end_matches(|c: char| !c.is_alphanumeric());
    let count = letters.chars().count();
    let numeral = |c: char| western(c).is_ascii_digit() || NUMBERS.contains(c) || ",.".contains(c);
    if letters.starts_with(|c| COUNTED.contains(c)) && before.chars().all(numeral) {
        return true;
    }
    // 「はい」と
    if !last.is_alphanumeric() {
        return "」』）”".contains(last) && count == 1 && word.starts_with(is_hiragana);
    }
    // 太慢了。
    if count == 1 && "了吗嗎呢吧啊呀嘛".contains(letters) {
        return letters != word || after.is_empty();
    }
    if !japanese {
        return false;
    }
    // お客様, ご連絡
    let honours = |w: &str| matches!(w, "お" | "ご");
    if !letters.chars().all(is_hiragana) {
        return (honours(before) && word.starts_with(kanji))
            || (count == 1 && kanji(last) && letters.contains(|c| PLACES.contains(c)));
    }
    if honours(word) && after.starts_with(kanji) {
        return false;
    }
    let starts = |list: &[&str]| list.iter().any(|e| word.starts_with(e));
    count == 1 || starts(&ENDINGS) || (count == 2 && !is_hiragana(last) && !starts(&WORDS))
}

/// A sign that is said as a word.
fn sign(text: &str) -> Option<&'static str> {
    match text {
        "&" => Some("and"),
        "%" => Some("percent"),
        "+" => Some("plus"),
        "=" => Some("equals"),
        _ => None,
    }
}

fn is_said(text: &str) -> bool {
    sign(text).is_some() || text.chars().any(char::is_alphanumeric)
}

/// Part of a word, before numbers are put together.
#[derive(Clone, Debug, PartialEq)]
enum Part {
    Word(String),
    /// Written in digits.
    Digits(f64),
    /// "seven", "forty".
    Small(u32),
    /// "third" or "3rd": the number is over.
    Ordinal(u32),
    Hundred,
    /// "thousand" and up.
    Scale(f64),
    Point,
    Currency(&'static str),
}

struct Piece {
    part: Part,
    /// Its word, and its last one.
    word: usize,
    last: usize,
    letters: u32,
    /// Punctuation after it: a number doesn't run on past it.
    ends: bool,
}

fn number_word(word: &str) -> Option<Part> {
    const SMALL: [&str; 20] = [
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
    ];
    const TENS: [&str; 8] = [
        "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    let small = |w: &str| {
        let ten = |t: &str| {
            TENS.iter()
                .position(|x| *x == t)
                .map(|i| i as u32 * 10 + 20)
        };
        let one = SMALL.iter().position(|x| *x == w).map(|i| i as u32);
        one.or_else(|| ten(w))
    };
    if let Some(n) = small(word) {
        return Some(Part::Small(n));
    }
    let ordinal = match word {
        "first" => Some(1),
        "second" => Some(2),
        "third" => Some(3),
        "fifth" => Some(5),
        "eighth" => Some(8),
        "ninth" => Some(9),
        "twelfth" => Some(12),
        _ => word
            .strip_suffix("ieth")
            .and_then(|w| small(&format!("{w}y")))
            .or_else(|| word.strip_suffix("th").and_then(small)),
    };
    ordinal.map(Part::Ordinal).or(match word {
        "hundred" => Some(Part::Hundred),
        "thousand" => Some(Part::Scale(1e3)),
        "million" => Some(Part::Scale(1e6)),
        "billion" => Some(Part::Scale(1e9)),
        "trillion" => Some(Part::Scale(1e12)),
        "point" => Some(Part::Point),
        _ => None,
    })
}

fn currency(c: char) -> Option<&'static str> {
    match c {
        '$' => Some("dollars"),
        '£' => Some("pounds"),
        '€' => Some("euros"),
        '¥' | '￥' => Some("yen"),
        _ => None,
    }
}

/// "$4.5M", "1,200", "9:30", "3rd", "10%", "40km".
fn digits(word: &str) -> Option<Vec<Part>> {
    let money = word.chars().find_map(currency);
    let word = word.trim_matches(|c: char| currency(c).is_some());
    let chars: Vec<char> = word.chars().collect();
    let digit = |i: usize| chars.get(i).is_some_and(char::is_ascii_digit);
    let mut number = String::new();
    let mut at = 0;
    while let Some(c) = chars.get(at) {
        match c {
            '0'..='9' => number.push(*c),
            '.' if digit(at + 1) => number.push('.'),
            ',' if digit(at + 1) => {}
            // Nine o'clock is said as nine, and 9:30 as nine thirty.
            ':' if digit(at + 1) && chars[at + 1..].starts_with(&['0', '0']) => at += 2,
            ':' if digit(at + 1) => {}
            _ => break,
        }
        at += 1;
    }
    let value: f64 = number.parse().ok()?;
    let rest: String = chars[at..].iter().collect();
    let (scale, unit) = match rest.as_str() {
        "" => (1.0, None),
        "k" | "K" => (1e3, None),
        "M" | "mn" => (1e6, None),
        "m" if money.is_some() => (1e6, None),
        "bn" | "B" => (1e9, None),
        "st" | "nd" | "rd" | "th" if value < 100.0 => {
            return Some(vec![Part::Ordinal(value as u32)]);
        }
        "%" => (1.0, Some("percent")),
        "km" => (1.0, Some("kilometers")),
        "m" => (1.0, Some("meters")),
        "cm" => (1.0, Some("centimeters")),
        "mm" => (1.0, Some("millimeters")),
        "kg" => (1.0, Some("kilos")),
        _ => return None,
    };
    let mut parts = vec![Part::Digits(value * scale)];
    parts.extend(money.map(Part::Currency));
    parts.extend(unit.map(|u| Part::Word(u.to_string())));
    Some(parts)
}

/// The words a contraction stands for: "we're" is "we are".
fn contraction(word: &str) -> Option<(&str, &'static str)> {
    match word {
        "won't" => return Some(("will", "not")),
        "can't" | "cannot" => return Some(("can", "not")),
        "let's" => return Some(("let", "us")),
        "gonna" => return Some(("going", "to")),
        "wanna" => return Some(("want", "to")),
        _ => {}
    }
    let endings = [
        ("n't", "not"),
        ("'re", "are"),
        ("'ll", "will"),
        ("'ve", "have"),
        ("'m", "am"),
        ("'d", "would"),
    ];
    let found = endings
        .iter()
        .find_map(|(short, long)| Some((word.strip_suffix(short)?, *long)));
    // "the team's" is not "the team is".
    let is = word.strip_suffix("'s").filter(|w| {
        [
            "it", "that", "what", "who", "there", "here", "he", "she", "where", "how",
        ]
        .contains(w)
    });
    found
        .or(is.map(|w| (w, "is")))
        .filter(|(w, _)| !w.is_empty())
}

/// What one written word sounds like, in parts.
fn parts(text: &str) -> Vec<Part> {
    if let Some(said) = sign(text) {
        return vec![Part::Word(said.to_string())];
    }
    let text: String = text
        .chars()
        .map(|c| match c {
            '’' => '\'',
            c => western(c),
        })
        .collect();
    let keep = |c: char| c.is_alphanumeric() || c == '%' || currency(c).is_some();
    let whole = text.trim_matches(|c| !keep(c));
    match whole {
        "1/2" | "½" => return vec![Part::Word("half".to_string())],
        "1/4" | "¼" => return vec![Part::Word("quarter".to_string())],
        _ => {}
    }
    let mut out = Vec::new();
    for bit in whole.split(['-', '‑', '–', '—', '־', '/']) {
        let bit = bit.trim_matches(|c| !keep(c));
        let lower = bit.to_lowercase();
        if let Some(number) = digits(bit) {
            out.extend(number);
        } else if let Some(number) = number_word(&fold(bit)) {
            out.push(number);
        } else if let Some((word, more)) = contraction(&lower) {
            out.push(Part::Word(fold(word)));
            out.push(Part::Word(more.to_string()));
        } else {
            let key = fold(bit);
            if !key.is_empty() {
                out.push(Part::Word(key));
            }
        }
    }
    out
}

/// Without the punctuation around it, and whether there is some after it.
fn bare(text: &str) -> (&str, bool) {
    let start = text.trim_start_matches(|c: char| !c.is_alphanumeric());
    let bare = start.trim_end_matches(|c: char| !c.is_alphanumeric() && !is_syllabic(c));
    (bare, bare.len() < start.len())
}

/// A number written in Chinese, Japanese, Thai or Arabic words, or a word
/// that goes with one, and how many words it took. `counted`: right after a
/// number in digits, as 万 in 5万.
fn spoken(words: &[(usize, &str)], counted: bool) -> Option<(Vec<Part>, usize)> {
    let first = words[0].1.chars().find(|c| c.is_alphanumeric())?;
    if ('\u{0620}'..='\u{064A}').contains(&first) {
        return spoken_arabic(words, counted);
    }
    if !is_unspaced(first) {
        return None;
    }
    let percent = || Part::Word("percent".to_string());
    for name in ["パーセント", "เปอร์เซ็นต์"] {
        if let Some(used) = spells(words, name) {
            return Some((vec![percent()], used));
        }
    }
    if let Some(used) = spells(words, "百分之") {
        let rest = &words[used..];
        let (value, more) = match rest.first().map(|(_, text)| digits(bare(text).0)) {
            Some(Some(parts)) => match parts[..] {
                [Part::Digits(value)] => (value, 1),
                _ => return None,
            },
            _ => decimal(rest, 1)?,
        };
        return Some((vec![Part::Digits(value), percent()], used + more));
    }
    if counted {
        let (value, used) = numeral(words).filter(|(value, _)| *value >= 100.0)?;
        return Some((vec![Part::Scale(value)], used));
    }
    let (value, used) = decimal(words, 2)?;
    Some((vec![Part::Digits(value)], used))
}

/// How many of `words` it takes to write `name`, when they start with it.
fn spells(words: &[(usize, &str)], name: &str) -> Option<usize> {
    if !name.starts_with(words.first()?.1.chars().next()?) {
        return None;
    }
    let mut left = name;
    for (n, (_, text)) in words.iter().enumerate() {
        let (text, ends) = bare(text);
        left = left.strip_prefix(text).filter(|_| !text.is_empty())?;
        if left.is_empty() {
            return Some(n + 1);
        }
        if ends {
            return None;
        }
    }
    None
}

/// One Chinese or Japanese numeral, or a Thai one.
fn numeral(words: &[(usize, &str)]) -> Option<(f64, usize)> {
    const THAI: [(&str, f64); 18] = [
        ("ศูนย์", 0.0),
        ("หนึ่ง", 1.0),
        ("เอ็ด", 1.0),
        ("สอง", 2.0),
        ("ยี่", 2.0),
        ("สาม", 3.0),
        ("สี่", 4.0),
        ("ห้า", 5.0),
        ("หก", 6.0),
        ("เจ็ด", 7.0),
        ("แปด", 8.0),
        ("เก้า", 9.0),
        ("สิบ", 10.0),
        ("ร้อย", 1e2),
        ("พัน", 1e3),
        ("หมื่น", 1e4),
        ("แสน", 1e5),
        ("ล้าน", 1e6),
    ];
    let (text, _) = bare(words.first()?.1);
    let c = text.chars().next()?;
    if is_syllabic(c) {
        let mut names = THAI.iter().filter(|(name, _)| name.starts_with(text));
        return names.find_map(|(name, value)| Some((*value, spells(words, name)?)));
    }
    let value = match text {
        "〇" | "零" => 0.0,
        "两" | "兩" => 2.0,
        "百" => 1e2,
        "千" => 1e3,
        "万" | "萬" => 1e4,
        "億" | "亿" => 1e8,
        "兆" => 1e12,
        _ => {
            "一二三四五六七八九十"
                .chars()
                .position(|n| text == n.to_string())? as f64
                + 1.0
        }
    };
    Some((value, 1))
}

/// A number of at least `least` numerals: 四百五十億, 二〇二四.
fn decimal(words: &[(usize, &str)], least: usize) -> Option<(f64, usize)> {
    let thai = words.first()?.1.contains(is_syllabic);
    // What counts everything before it, and not just the last digit.
    let group = if thai { 1e6 } else { 1e4 };
    let (mut total, mut part, mut digit) = (0.0, 0.0, None);
    let (mut at, mut count, mut scaled) = (0, 0, false);
    while let Some((value, used)) = numeral(&words[at..]) {
        if value < 10.0 {
            digit = match digit {
                None | Some(0.0) => Some(value),
                Some(d) if !scaled => Some(d * 10.0 + value),
                Some(_) => break,
            };
        } else {
            if value < group {
                part += digit.unwrap_or(1.0) * value;
            } else if count == 0 {
                return None;
            } else {
                total += (part + digit.unwrap_or(0.0)) * value;
                part = 0.0;
            }
            digit = None;
            scaled = true;
        }
        at += used;
        count += 1;
        if bare(words[at - 1].1).1 {
            break;
        }
    }
    // "Two, three" in Thai is not a number, and has no comma.
    let enough = count >= least && (scaled || !thai);
    enough.then_some((total + part + digit.unwrap_or(0.0), at))
}

/// ألفين وأربعة وعشرين, أربعمئة وخمسين مليون.
fn spoken_arabic(words: &[(usize, &str)], counted: bool) -> Option<(Vec<Part>, usize)> {
    let percent = |word: &str| matches!(word, "الميه" | "المايه");
    let word = |at: usize| words.get(at).map(|(_, text)| fold(text));
    let first = word(0)?;
    if first.strip_prefix('ب').is_some_and(percent) {
        return Some((vec![Part::Word("percent".to_string())], 1));
    }
    if counted {
        if first == "في" && percent(&word(1)?) {
            return Some((vec![Part::Word("percent".to_string())], 2));
        }
        let scale = arabic_scale(&first).filter(|scale| *scale >= 1e3)?;
        return Some((vec![Part::Scale(scale)], 1));
    }
    // "Million" by itself is a word like others.
    let alone = arabic_number(&first);
    let start = alone.or_else(|| arabic_scale(&first))?;
    let (mut total, mut below) = if start >= 1e3 {
        (start, 0.0)
    } else {
        (0.0, start)
    };
    let mut at = 1;
    while let Some(next) = word(at).filter(|_| !bare(words[at - 1].1).1) {
        let tens = |n: f64| (20.0..100.0).contains(&n);
        let units = below % 100.0;
        let few = (1.0..10.0).contains(&units);
        if let Some(scale) = arabic_scale(&next).filter(|_| below > 0.0) {
            if scale == 100.0 {
                if below >= 10.0 {
                    break;
                }
                below *= scale;
            } else {
                total += below * scale;
                below = 0.0;
            }
        } else if matches!(next.as_str(), "عشر" | "عشره") && few {
            below += 10.0;
        } else {
            // "And twenty" goes on with it; "twenty" is another number.
            let more = next
                .strip_prefix('و')
                .and_then(|w| arabic_number(w).or_else(|| arabic_scale(w).filter(|_| total > 0.0)));
            match more {
                Some(n)
                    if (tens(n) && few) || (n < 100.0 && units == 0.0 && below + total > 0.0) =>
                {
                    below += n;
                }
                Some(n) if n < 1e3 && below == 0.0 => below = n,
                Some(n) if n >= 1e3 && below == 0.0 && n < total => total += n,
                _ => break,
            }
        }
        at += 1;
    }
    (alone.is_some() || at > 1).then(|| (vec![Part::Digits(total + below)], at))
}

fn arabic_scale(word: &str) -> Option<f64> {
    match word {
        "ميه" | "مايه" => Some(1e2),
        "الف" | "الفا" | "الاف" => Some(1e3),
        "مليون" | "مليونا" | "ملايين" => Some(1e6),
        "مليار" | "مليارا" | "مليارات" => Some(1e9),
        "تريليون" | "تريليونا" | "تريليونات" => Some(1e12),
        _ => None,
    }
}

/// A number that is one word, in its folded form.
fn arabic_number(word: &str) -> Option<f64> {
    let unit = |word: &str| {
        Some(match word {
            "ثلاث" | "تلات" | "ثلث" | "تلت" => 3,
            "اربع" | "ربع" => 4,
            "خمس" => 5,
            "ست" => 6,
            "سبع" => 7,
            "ثمان" | "ثماني" | "تمان" | "تمن" => 8,
            "تسع" => 9,
            _ => return None,
        })
    };
    let value = match word {
        "صفر" => 0,
        "واحد" | "واحده" => 1,
        "اثنان" | "اثنين" | "اتنين" | "اثنا" | "اثني" | "اثنتا" | "اثنتي" | "اثنتان" | "اثنتين" => {
            2
        }
        "سته" => 6,
        "ثمانيه" | "تمانيه" => 8,
        "عشر" | "عشره" => 10,
        "عشرون" | "عشرين" => 20,
        "ميه" | "مايه" => 100,
        "ميتان" | "ميتين" | "ميتي" | "مايتان" | "مايتين" | "مايتي" => {
            200
        }
        "الف" | "الفا" => 1000,
        "الفان" | "الفين" | "الفي" => 2000,
        "مليونان" | "مليونين" => 2_000_000,
        // "Half", "quarter" and "a third" are said of other things.
        "ربع" | "ثلث" | "تلت" => return None,
        _ => {
            // خمسمئة, خمسون, خمسة
            let hundreds = word.strip_suffix("ميه").or(word.strip_suffix("مايه"));
            let tens = || word.strip_suffix("ون").or(word.strip_suffix("ين"));
            if let Some(n) = hundreds.and_then(unit) {
                n * 100
            } else if let Some(n) = tens().and_then(unit) {
                n * 10
            } else {
                unit(word.strip_suffix('ه').unwrap_or(word))?
            }
        }
    };
    Some(f64::from(value))
}

/// What there is to hear in some words, each given with its place.
fn sounds<'a>(words: impl Iterator<Item = (usize, &'a str)>) -> Vec<Sound> {
    let words: Vec<(usize, &str)> = words.collect();
    let mut all: Vec<Piece> = Vec::new();
    let mut from = 0;
    while let Some(&(word, first)) = words.get(from) {
        let counted = matches!(all.last(), Some(p) if !p.ends && matches!(p.part, Part::Digits(_)));
        let (parts, used) = spoken(&words[from..], counted).unwrap_or_else(|| (parts(first), 1));
        let whole = &words[from..from + used];
        let (last, text) = whole[used - 1];
        from += used;
        let count = parts.len();
        let letters = |c: char| if c.is_ascii_digit() { 2 } else { 1 };
        let length: u32 = whole
            .iter()
            .flat_map(|(_, text)| text.chars())
            .filter(|c| c.is_alphanumeric())
            .map(letters)
            .sum();
        let stop =
            text.ends_with(|c: char| !c.is_alphanumeric() && c != '%' && currency(c).is_none());
        for (n, part) in parts.into_iter().enumerate() {
            all.push(Piece {
                part,
                word,
                last,
                letters: length / count as u32,
                ends: stop && n + 1 == count,
            });
        }
    }
    let mut out = Vec::new();
    let mut at = 0;
    while at < all.len() {
        let (from, first) = (all[at].word, at);
        let mut unit = None;
        let key = if let Some((value, end, money)) = number(&all, at) {
            at = end;
            unit = money;
            format!("#{value}")
        } else {
            at += 1;
            match &all[first].part {
                Part::Word(key) => key.clone(),
                Part::Currency(name) => (*name).to_string(),
                Part::Point => "point".to_string(),
                _ => continue,
            }
        };
        let to = all[at - 1].last + 1;
        let says = if key.starts_with('#') {
            let letters: u32 = all[first..at].iter().map(|p| p.letters).sum();
            letters.clamp(1, 8)
        } else {
            weight(&key)
        };
        out.push(Sound {
            size: size(&key),
            key,
            weight: says,
            from,
            to,
            silent: false,
        });
        if let Some(name) = unit {
            out.push(Sound {
                key: name.to_string(),
                weight: weight(name),
                size: WORD,
                from: to - 1,
                to,
                silent: false,
            });
        }
    }
    out
}

/// The number that starts at `at`, where it ends, and the money it is in.
/// "four point five million", "4.5 million" and "4.5M" are one number, and so
/// are "twenty twenty-six" and "2026".
fn number(all: &[Piece], at: usize) -> Option<(f64, usize, Option<&'static str>)> {
    let part = |i: usize| all.get(i).map(|p| &p.part);
    let goes_on = |i: usize| !all[i - 1].ends;
    // Below a hundred: "forty", "forty two".
    let small = |i: usize| -> Option<(u32, usize, bool)> {
        match part(i)? {
            Part::Ordinal(n) => Some((*n, i + 1, true)),
            Part::Small(n) if *n >= 20 && goes_on(i + 1) => match part(i + 1) {
                Some(Part::Small(u @ 1..=9)) => Some((n + u, i + 2, false)),
                Some(Part::Ordinal(u @ 1..=9)) => Some((n + u, i + 2, true)),
                _ => Some((*n, i + 1, false)),
            },
            Part::Small(n) => Some((*n, i + 1, false)),
            _ => None,
        }
    };
    // Below a thousand, or as it is written in digits.
    let group = |i: usize| -> Option<(f64, usize, bool)> {
        let (value, next, over) = match part(i)? {
            Part::Digits(n) => (*n, i + 1, false),
            Part::Hundred => (1.0, i, false),
            _ => small(i).map(|(n, next, over)| (f64::from(n), next, over))?,
        };
        if over || (next > i && !goes_on(next)) || part(next) != Some(&Part::Hundred) {
            return Some((value, next, over));
        }
        let (value, next) = (value * 100.0, next + 1);
        if !goes_on(next) {
            return Some((value, next, false));
        }
        let and = usize::from(part(next) == Some(&Part::Word("and".to_string())));
        Some(match small(next + and) {
            Some((n, end, over)) => (value + f64::from(n), end, over),
            None => (value, next, false),
        })
    };
    let (mut value, mut next, over) = match part(at)? {
        Part::Scale(_) => (1.0, at, false),
        // "point five"
        Part::Point if matches!(part(at + 1), Some(Part::Small(0..=9))) => (0.0, at, false),
        _ => group(at)?,
    };
    if over {
        return Some((value, next, None));
    }
    let spoken = matches!(part(at), Some(Part::Small(_)));
    let more = |next: usize| next == at || goes_on(next);
    if more(next) && part(next) == Some(&Part::Point) {
        let mut place = 0.1;
        let mut end = next + 1;
        while let Some(Part::Small(n @ 0..=9)) = part(end).filter(|_| goes_on(end)) {
            value += f64::from(*n) * place;
            place /= 10.0;
            end += 1;
        }
        if end > next + 1 {
            next = end;
        }
        // 4.5 added up from its digits is 4.5 again.
        value = (value * 1e6).round() / 1e6;
    } else if spoken && value < 100.0 && more(next) {
        // "nineteen ninety eight", "nine thirty"
        if let Some((n @ 10.., end, false)) = small(next) {
            return Some((value * 100.0 + f64::from(n), end, None));
        }
    }
    let mut money = None;
    let mut total = 0.0;
    loop {
        if let (Some(Part::Currency(name)), true) = (part(next), more(next)) {
            money = Some(*name);
            next += 1;
        }
        let Some(Part::Scale(scale)) = part(next).filter(|_| more(next)) else {
            break;
        };
        total += value * scale;
        value = 0.0;
        next += 1;
        if !goes_on(next) {
            break;
        }
        let and = usize::from(part(next) == Some(&Part::Word("and".to_string())));
        match group(next + and) {
            Some((n, end, over)) if n < *scale => {
                value = n;
                next = end;
                if over {
                    break;
                }
            }
            _ => break,
        }
    }
    Some((total + value, next, money))
}

impl Script {
    /// Reads the editor's text: `# ` starts a section, a line or a full stop
    /// ends a sentence, and [square brackets] hold a note that isn't said.
    pub fn parse(text: &str) -> Self {
        let mut script = Self::default();
        let mut sentence = 0u32;
        let mut bracket = false;
        for (number, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let hashes = line.chars().take_while(|c| *c == '#').count();
            let heading = hashes > 0 && line[hashes..].starts_with(' ');
            let line = if heading { line[hashes..].trim() } else { line };
            if heading {
                script.sections.push(line.to_string());
            } else if script.sections.is_empty() {
                script.sections.push(String::new());
            }
            let section = script.sections.len() as u32 - 1;
            let mut open = false;
            let first = script.words.len();
            let shown = shown(line);
            for Shown { text, spaced, .. } in &shown {
                bracket |= text.starts_with('[');
                let silent = heading || bracket || !is_said(text);
                if text.contains(']') {
                    bracket = false;
                }
                let ends = !heading && ends_sentence(text);
                script.words.push(ScriptWord {
                    text: text.clone(),
                    spaced: *spaced,
                    sentence,
                    section,
                    line: number as u32,
                    silent,
                });
                open = !ends;
                if ends {
                    sentence += 1;
                }
            }
            if open {
                sentence += 1;
            }
            // A bracket left open doesn't swallow the rest of the script.
            bracket = false;
            let mut from = first;
            for words in script.words[first..].chunk_by(|a, b| a.silent == b.silent) {
                let all = shown[from - first..][..words.len()].iter().enumerate();
                let heard = sounds(
                    all.flat_map(|(i, w)| w.bits.iter().map(move |b| (from + i, b.as_str()))),
                );
                script.sounds.extend(heard.into_iter().map(|s| Sound {
                    silent: words[0].silent,
                    ..s
                }));
                from += words.len();
            }
        }
        script
    }

    /// `at`, or the first word after it that is said.
    fn said_from(&self, at: usize) -> usize {
        (at..self.words.len())
            .find(|i| !self.words[*i].silent)
            .unwrap_or(self.words.len())
    }

    /// The same for sounds.
    fn heard_from(&self, at: usize) -> usize {
        (at..self.sounds.len())
            .find(|i| !self.sounds[*i].silent)
            .unwrap_or(self.sounds.len())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Alike {
    Same,
    Close,
    No,
}

fn alike(script: &str, heard: &str, may_go_on: bool) -> Alike {
    if script == heard {
        return Alike::Same;
    }
    // Two amounts or years that differ by a digit are two of them, and a whole
    // pasted address isn't worth comparing letter by letter.
    let digit = |w: &str| w.bytes().any(|b| b.is_ascii_digit());
    if digit(script) || digit(heard) || script.len().max(heard.len()) > 128 {
        return Alike::No;
    }
    let (a, b): (Vec<char>, Vec<char>) = (script.chars().collect(), heard.chars().collect());
    let short = a.len().min(b.len());
    // The last word may still be on its way: "presen" for "presentation".
    if may_go_on && b.len() >= 3 && script.starts_with(heard) {
        return Alike::Close;
    }
    let allowed = match short {
        0..=3 => return Alike::No,
        4..=6 => 1,
        7..=10 => 2,
        _ => 3,
    };
    if a.len().abs_diff(b.len()) > allowed {
        return Alike::No;
    }
    if distance(&a, &b) <= allowed {
        Alike::Close
    } else {
        Alike::No
    }
}

/// How many letters have to change to make one the other.
fn distance(a: &[char], b: &[char]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut before = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let changed = before + usize::from(x != y);
            before = row[j + 1];
            row[j + 1] = changed.min(before + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

/// Follows one reading of a script.
pub struct Follower {
    script: Script,
    /// The word to say next; the script's length once it is over.
    place: usize,
    /// What to hear next: a word can be half said.
    next: usize,
    /// Heard after the last word that was found: they may have left the script.
    loose: i32,
    /// Where they likely are by now, when that is past `place`.
    ahead: Option<usize>,
    /// When everything heard was last in the script.
    sure: Option<Instant>,
    /// When and how far they were lately, for their pace.
    marks: Vec<(Instant, usize)>,
}

/// A run of heard words found in the script.
#[derive(Clone, Copy, Default)]
struct Run {
    score: i32,
    matched: i32,
    /// Letters in the matched words: "the of a" says little about a place.
    letters: u32,
    /// The same, of the words not said before: what a move ahead rests on.
    /// Those before it were true already, whatever is being said now.
    new_matched: i32,
    new_letters: u32,
    /// The same, of what was heard since they were last where they were, for
    /// going further: "today" in a greeting is no proof of a later "today".
    since_matched: i32,
    since_letters: u32,
    /// How long that took to say, in letters.
    since_length: f32,
    /// Matched since then at any place, for going back: after a sentence that
    /// was in the script before, that sentence is no proof of the first one.
    fresh_matched: i32,
    fresh_letters: u32,
    /// Of the numbers in digits after where they were, those heard as such.
    numbers: i32,
    /// Matched since the last one that was not, and whether words that fit
    /// nowhere were heard in its place.
    after_matched: i32,
    after_letters: u32,
    in_words: bool,
}

impl Follower {
    pub fn new(script: Script) -> Self {
        let mut follower = Self {
            script,
            place: 0,
            next: 0,
            loose: 0,
            ahead: None,
            sure: None,
            marks: Vec::new(),
        };
        follower.go_to(0);
        follower
    }

    pub fn script(&self) -> &Script {
        &self.script
    }

    pub fn place(&self) -> usize {
        self.ahead.unwrap_or(self.place)
    }

    pub fn finished(&self) -> bool {
        self.place >= self.script.words.len()
    }

    pub fn go_to(&mut self, place: usize) {
        self.place = self.script.said_from(place.min(self.script.words.len()));
        self.next = self
            .script
            .heard_from(self.script.sounds.partition_point(|s| s.to <= self.place));
        self.ahead = None;
        self.sure = None;
        self.marks.clear();
    }

    /// The start of the sentence `step` away. Going back from the middle of
    /// one returns to its start first, like a music player.
    pub fn step_sentence(&mut self, step: i32) {
        let words = &self.script.words;
        let Some(last) = words.last() else { return };
        let here = words
            .get(self.place)
            .map_or(last.sentence + 1, |w| w.sentence);
        let start_of = |s: u32| words.iter().position(|w| w.sentence == s && !w.silent);
        if step > 0 {
            let next = (here + 1..=last.sentence).find_map(start_of);
            let place = next.unwrap_or(words.len());
            self.go_to(place);
            return;
        }
        let start = start_of(here).unwrap_or(self.place);
        if self.place > start + 1 {
            self.go_to(start);
        } else if let Some(before) = (0..here).rev().find_map(start_of) {
            self.go_to(before);
        }
    }

    /// Moves to where `heard` (what was said lately, oldest first) ends in
    /// the script, for a voice being followed as it speaks. Whether it was
    /// found there, moved or not.
    ///
    /// A result is late: by the time it comes (`now`) they have gone on since
    /// the sound it is from ended (`taken`), so the place goes on with them, at
    /// their own pace, by a word. It never does so into the next sentence, in a
    /// pause (`quiet`: how long nobody had spoken by `taken`), or in an aside.
    pub fn hear_live(
        &mut self,
        heard: &str,
        taken: Instant,
        now: Instant,
        quiet: Duration,
    ) -> bool {
        let (before, shown) = (self.next, self.ahead);
        // An engine that finishes a phrase by itself ("thank you" and more)
        // is ahead of the voice: that is no jump.
        let sayable = self.sure.map_or(f32::INFINITY, |at| {
            taken.saturating_duration_since(at).as_secs_f32() * FASTEST + FASTEST_OFF
        });
        let found = self.find(heard, true, sayable);
        if self.ended(heard, quiet) {
            self.go_to(self.script.words.len());
            return true;
        }
        if !found {
            return false;
        }
        if led(&self.script.sounds, self.next, &tail(heard)) {
            self.sure = Some(taken);
        }
        // A jump says nothing about their pace.
        let gone = |s: &[Sound]| s.iter().map(|s| s.size).sum::<i32>();
        if self.next < before || gone(&self.script.sounds[before..self.next]) > 8 * WORD {
            self.marks.clear();
        }
        self.marks
            .retain(|(at, _)| taken.saturating_duration_since(*at) <= PACE_OVER);
        self.marks.push((taken, self.next));
        // Going on from the same place, it doesn't step back a word.
        if self.next >= before {
            self.ahead = shown.filter(|at| *at > self.place);
        }
        if quiet < PAUSED && self.loose == 0 {
            let late = now.saturating_duration_since(taken) + UNTIL_NEXT;
            self.ahead = self.ahead.max(self.expected(late));
        }
        true
    }

    /// Whether they are done although the last words weren't recognized: up
    /// to there it was the script, and what came since is about as long as
    /// what was left of it, or sounds like it.
    fn ended(&self, heard: &str, quiet: Duration) -> bool {
        if quiet < ENDED {
            return false;
        }
        let sounds = &self.script.sounds;
        let words = &self.script.words;
        let left: Vec<&Sound> = sounds[self.next..].iter().filter(|s| !s.silent).collect();
        let (Some(first), Some(last)) = (left.first(), left.last()) else {
            return false;
        };
        let count = words[first.from..last.to]
            .iter()
            .filter(|w| !w.silent)
            .count();
        let long: i32 = left.iter().map(|s| s.size).sum();
        if self.next == 0 || count > 2 || long > 4 * WORD {
            return false;
        }
        let before = self.next - 1;
        let heard = tail(heard);
        let same = |i: usize, n: usize| alike(&sounds[i].key, &heard[n].key, false) != Alike::No;
        // Two words in a row, or nearly, so it is not just any "the".
        let led = |n: usize| {
            let also = |n: usize| before == 0 || same(before - 1, n);
            same(before, n) && (before == 0 || (n > 0 && also(n - 1)) || (n > 1 && also(n - 2)))
        };
        let Some(end) = (0..heard.len()).rev().find(|n| led(*n)) else {
            return false;
        };
        let rest = &heard[end + 1..];
        if rest.is_empty() {
            // The last word was cut in the middle.
            return count == 1 && sounds[before].to > first.from;
        }
        let size: i32 = rest.iter().map(|s| s.size).sum();
        let left: Vec<char> = left.iter().flat_map(|s| s.key.chars()).collect();
        let said: Vec<char> = rest.iter().flat_map(|s| s.key.chars()).collect();
        if size > long + 2 * WORD {
            return false;
        }
        left.starts_with(&said)
            || distance(&left, &said) * 5 <= left.len().max(said.len()) * 3
            || (quiet >= ENDED_UNHEARD
                && size <= long + WORD
                && (left.len()..=left.len() * 4).contains(&(said.len() * 2)))
    }

    /// The word they are at `after` the last one heard, if they go on.
    fn expected(&self, after: Duration) -> Option<usize> {
        let sounds = &self.script.sounds;
        let (since, from) = *self.marks.first()?;
        let (last, to) = *self.marks.last()?;
        let said: f32 = sounds[from..to].iter().map(Sound::length).sum();
        // Their pace, leaning on an ordinary one while little is known.
        let pace = (said + PACE) / ((last - since).as_secs_f32() + 1.0);
        let mut reach = pace * after.as_secs_f32();
        let sentence = |s: &Sound| self.script.words[s.from].sentence;
        // One word could be the start of something else.
        let here = sentence(sounds.get(self.next)?);
        if self.next < 2
            || sounds[self.next - 2..self.next]
                .iter()
                .any(|s| sentence(s) != here)
        {
            return None;
        }
        let mut at = None;
        for pair in sounds[self.next..].windows(2) {
            if pair.iter().any(|s| s.silent) {
                break;
            }
            // Thai and the like have a space where others have a comma.
            if pair[1].key.contains(is_syllabic) && self.script.words[pair[1].from].spaced {
                break;
            }
            reach -= pair[0].length();
            if reach < 0.0 || sentence(&pair[1]) != here {
                break;
            }
            let word = pair[1].from;
            if word >= self.place + 1 + LEAD {
                break;
            }
            at = Some(word).filter(|w| *w > self.place);
        }
        at
    }

    /// The same for what was heard at any time.
    #[cfg(test)]
    pub fn hear(&mut self, heard: &str, may_go_on: bool) -> bool {
        self.find(heard, may_go_on, f32::INFINITY)
    }

    /// `may_go_on`: the last word may be cut short. `sayable`: how much could
    /// have been said since they were last surely in the script, in letters.
    fn find(&mut self, heard: &str, may_go_on: bool, sayable: f32) -> bool {
        let heard = tail(heard);
        if heard.is_empty() {
            return false;
        }
        let sounds = &self.script.sounds;
        let reach = |sounds: &mut dyn Iterator<Item = &Sound>, most: i32| {
            let sizes = sounds.scan(0, |sum, s| {
                *sum += s.size;
                Some(*sum)
            });
            sizes.take_while(|sum| *sum <= most).count()
        };
        let from = self.next - reach(&mut sounds[..self.next].iter().rev(), BACK);
        let to = self.next + reach(&mut sounds[self.next..].iter(), AHEAD);
        let near = &sounds[from..to];
        let here = self.next - from;
        // What is said before each, to count a move in.
        let mut said = vec![0];
        said.extend(near.iter().scan(0, |n, s| {
            *n += if s.silent { 0 } else { s.size };
            Some(*n)
        }));
        // The same for numbers in digits, each with its percent or its money.
        let is_number = |s: &Sound| s.key.starts_with('#');
        let mut numbers = vec![0];
        for (n, sound) in near.iter().enumerate() {
            let unit = n > 0 && is_number(&near[n - 1]) && near[n - 1].to > sound.from;
            let counts = !sound.silent && (unit || is_number(sound));
            numbers.push(numbers[n] + if counts { sound.size } else { 0 });
        }

        let width = near.len() + 1;
        let mut above = vec![Run::default(); width];
        let mut best: Option<(i32, usize, i32)> = None;
        let mut correction = 0;
        let mut still_to_come: i32 = heard.iter().map(|s| s.size).sum();
        let heard_size = still_to_come;
        // How much was heard after what led up to where they were. That much
        // was theirs already: only what came since can take them elsewhere.
        let mut since: Option<i32> = None;
        for (h, word) in heard.iter().enumerate() {
            let mut row = vec![Run::default(); width];
            still_to_come -= word.size;
            for (n, sound) in near.iter().enumerate() {
                let (points, mut hit) =
                    match alike(&sound.key, &word.key, may_go_on && still_to_come == 0) {
                        Alike::Same => (MATCH, true),
                        Alike::Close => (CLOSE, true),
                        Alike::No => (DIFFERENT, false),
                    };
                let mut run = above[n];
                run.score += points;
                if hit {
                    // A likeness says less than the word itself.
                    let says = if points == MATCH {
                        sound.weight
                    } else {
                        sound.weight.saturating_sub(2)
                    };
                    run.matched += sound.size;
                    run.letters += says;
                    run.fresh_matched += sound.size;
                    run.fresh_letters += says;
                    run.after_matched += sound.size;
                    run.after_letters += says;
                    if n >= here {
                        run.new_matched += sound.size;
                        run.numbers += numbers[n + 1] - numbers[n];
                        run.new_letters += says;
                        run.since_matched += sound.size;
                        run.since_letters += says;
                        run.since_length += sound.length();
                    }
                }
                // A number in digits can be heard in words nobody taught us.
                let unheard = is_number(sound) && !is_number(word);
                if !hit && unheard {
                    run.score -= DIFFERENT;
                    (run.after_matched, run.after_letters) = (0, 0);
                    run.in_words = true;
                }
                let more = if unheard { NUMBER_GAP } else { GAP };
                // A heading or a note is passed over for nothing.
                let free = sound.silent || numbers[n + 1] > numbers[n];
                let skip = if free { 0 } else { GAP };
                let mut before = row[n];
                if is_number(sound) {
                    (before.after_matched, before.after_letters) = (0, 0);
                    before.in_words = false;
                }
                for (other, cost) in [(above[n + 1], more), (before, skip)] {
                    if other.score + cost > run.score {
                        hit = false;
                        run = other;
                        run.score += cost;
                    }
                }
                if run.score <= 0 {
                    run = Run::default();
                }
                row[n + 1] = run;
                // Only what was said last tells the place, give or take a
                // couple of words misheard or added since.
                if !hit || still_to_come > 2 * WORD || run.matched == 0 {
                    continue;
                }
                let mut moved = said[n + 1] - said[here];
                // A number they said in words was not left out: what comes
                // after it tells.
                let tells = if run.in_words { WORD } else { 2 * WORD };
                if n >= here && run.after_matched >= tells && !says_little(run.after_letters) {
                    moved -= numbers[n + 1] - numbers[here] - run.numbers;
                }
                // A revised transcript can end just behind us, or a few
                // words ahead with too little new evidence to advance.
                // Neither should send us back to an earlier repetition.
                if (-3 * WORD..=TAIL).contains(&moved) {
                    correction = correction.max(run.score * 4 - still_to_come * 3);
                }
                if !believable(moved, run)
                    || (moved - run.since_matched > JUMP && run.since_length > sayable)
                {
                    continue;
                }
                // A stray match inside an aside is weak evidence, especially
                // when the last words no longer agree with the script.
                if moved != 0
                    && run.matched <= WORD
                    && heard_size >= 3 * WORD
                    && (still_to_come > 0 || says_little(run.letters) || points < MATCH)
                {
                    continue;
                }
                // Nor is something like a small word after some that fit nowhere.
                let between = since.map_or(0, |s| s - still_to_come - word.size);
                if moved > 0
                    && run.new_matched <= WORD
                    && between >= 2 * WORD
                    && points < MATCH
                    && says_little(run.new_letters)
                {
                    continue;
                }
                let value = run.score * 4 - still_to_come * 3 - moved.abs().min(60 * WORD) / 4;
                if best.is_none_or(|(v, ..)| value > v) {
                    best = Some((value, from + n, still_to_come));
                }
            }
            // Up to where they were, or a word or two short of it: the engine
            // can take back its last word.
            if (0..=here)
                .rev()
                .take(3 * WORD as usize)
                .any(|at| row[at].matched >= 2 * WORD && led(near, at, &heard[..=h]))
            {
                since = Some(still_to_come);
                for run in &mut row {
                    (run.fresh_matched, run.fresh_letters) = (0, 0);
                }
                for run in &mut row[here + 1..] {
                    (run.since_matched, run.since_letters, run.since_length) = (0, 0, 0.0);
                }
            }
            above = row;
        }
        // Not much of it is near here: they may have started again from the
        // top, or gone on somewhere else altogether.
        if best.is_none_or(|(v, ..)| v < FAR / WORD * MATCH * 4) {
            let new = since.unwrap_or(heard_size);
            let far = self.far(&heard, new, &(from..to), sayable);
            best = far
                .filter(|(v, ..)| best.is_none_or(|(near, ..)| *v > near))
                .or(best);
        }
        let Some((value, last_said, loose)) = best else {
            return false;
        };
        if self.script.heard_from(last_said + 1) < self.next && correction >= value {
            self.loose = 1;
            return true;
        }
        if self.script.heard_from(last_said + 1) < self.next {
            self.marks.clear();
        }
        self.ahead = None;
        self.loose = loose;
        self.next = self.script.heard_from(last_said + 1);
        let next = self.script.sounds.get(self.next);
        self.place = next.map_or(self.script.words.len(), |s| s.from);
        true
    }
}

impl Follower {
    /// Where the last `new` of what was heard ends in the script outside
    /// `near`, word for word: what it is worth, the last sound of it, and how
    /// much was heard after that.
    fn far(
        &self,
        heard: &[Sound],
        new: i32,
        near: &std::ops::Range<usize>,
        sayable: f32,
    ) -> Option<(i32, usize, i32)> {
        let sounds = &self.script.sounds;
        if near.len() == sounds.len() {
            return None;
        }
        let mut above = vec![Run::default(); sounds.len() + 1];
        let mut row = above.clone();
        let mut best = None;
        let mut still_to_come: i32 = heard.iter().map(|s| s.size).sum();
        for word in heard {
            still_to_come -= word.size;
            if still_to_come + word.size > new {
                continue;
            }
            for (n, sound) in sounds.iter().enumerate() {
                let mut run = above[n];
                let hit = sound.key == word.key;
                if hit {
                    run.score += MATCH;
                    run.matched += sound.size;
                    run.letters += sound.weight;
                    run.since_length += sound.length();
                } else {
                    run.score += DIFFERENT;
                    let skip = if sound.silent { 0 } else { GAP };
                    for (other, cost) in [(&above[n + 1], GAP), (&row[n], skip)] {
                        if other.score + cost > run.score {
                            run = *other;
                            run.score += cost;
                        }
                    }
                }
                if run.score <= 0 {
                    run = Run::default();
                }
                row[n + 1] = run;
                if hit
                    && still_to_come <= WORD
                    && run.matched >= FAR
                    && run.letters >= FAR_LETTERS
                    && run.since_length <= sayable
                    && !near.contains(&n)
                {
                    let value = run.score * 4 - still_to_come * 3;
                    // Said in several places, it is the one nearest to here.
                    let away = |n: usize| n.abs_diff(self.next);
                    if best.is_none_or(|(v, at, _)| value > v || (value == v && away(n) < away(at)))
                    {
                        best = Some((value, n, still_to_come));
                    }
                }
            }
            std::mem::swap(&mut above, &mut row);
        }
        best
    }
}

/// The last words of what was heard, as sounds.
fn tail(heard: &str) -> Vec<Sound> {
    let pieces = pieces(heard);
    let mut all = sounds(pieces.iter().enumerate().map(|(i, (w, _))| (i, w.as_str())));
    let mut size = 0;
    let kept = all.iter().rev().take_while(|s| {
        size += s.size;
        size <= TAIL
    });
    let kept = kept.count();
    all.split_off(all.len() - kept)
}

/// How much a word says about a place, about its length in letters. A Chinese
/// character says as much as a short word, and a kana half of that: endings
/// and greetings are written in them, and the same ones come again and again.
fn weight(key: &str) -> u32 {
    let letter = |c| match c {
        c if is_kana(c) => 2,
        c if is_character(c) => 4,
        _ => 1,
    };
    key.chars().map(letter).sum::<u32>().min(8)
}

/// Whether the last two things heard are the two before `at`, side by side.
fn led(sounds: &[Sound], at: usize, heard: &[Sound]) -> bool {
    let (Some(ours), [.., a, b]) = (sounds.get(at.saturating_sub(2)..at), heard) else {
        return false;
    };
    let same = |s: &Sound, h: &Sound| alike(&s.key, &h.key, false) != Alike::No;
    matches!(ours, [x, y] if same(x, a) && same(y, b))
}

/// "The", "and": any talk has them.
fn says_little(letters: u32) -> bool {
    letters < 5
}

/// How much of a script it is, in halves of a word.
fn size(key: &str) -> i32 {
    if key.contains(|c| is_syllabic(c) || is_kana(c)) {
        1
    } else {
        WORD
    }
}

/// Whether a run is enough to move the place by `moved` said words.
fn believable(moved: i32, run: Run) -> bool {
    let (needed, letters) = match (moved.abs() + WORD - 1) / WORD * moved.signum() {
        // Where it already is, and the next word or two.
        0..=1 => (1, 1),
        2 => (WORD, 4),
        3..=5 => (2 * WORD, 8),
        6..=14 => (3 * WORD, 11),
        15.. => (4 * WORD, 17),
        // A word or two back is the engine changing its mind: stay.
        -3..=-1 => return false,
        _ => (4 * WORD, 16),
    };
    // Half of what was lined up at least has to be right.
    let (matched, said) = match moved {
        _ if moved > JUMP => (run.since_matched, run.since_letters),
        _ if moved > WORD => (run.new_matched, run.new_letters),
        _ if moved < 0 => (run.fresh_matched, run.fresh_letters),
        _ => (run.matched, run.letters),
    };
    // A word more than needed makes up for short ones.
    let enough = said >= letters || (matched >= needed + WORD && said + 2 >= letters);
    matched >= needed && enough && run.score >= needed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_inside_text_without_spaces_is_a_note() {
        let script = Script::parse("皆さん[笑って]こんにちは。");
        let silent: String = script
            .words
            .iter()
            .filter(|w| w.silent)
            .map(|w| w.text.as_str())
            .collect();
        let said: String = script
            .words
            .iter()
            .filter(|w| !w.silent)
            .map(|w| w.text.as_str())
            .collect();
        assert_eq!(silent, "[笑って]");
        assert_eq!(said, "皆さんこんにちは。");
    }

    const TALK: &str = "# Opening\nGood morning everyone, and thank you for coming. \
        Today I want to show you how our team cut the waiting time in half.\n\
        # The problem\nLast year a customer waited nine days for an answer. \
        [pause] We thought that was normal. It was not normal, and our customers told us so.\n\
        # What we did\nFirst we read every message ourselves. Then we threw away the old form. \
        Finally we asked one person to own each answer from start to finish.";

    fn talk() -> Follower {
        Follower::new(Script::parse(TALK))
    }

    fn next(f: &Follower) -> &str {
        f.script.words.get(f.place).map_or("", |w| w.text.as_str())
    }

    /// Says `words` one at a time, as a live engine would report them.
    fn say(f: &mut Follower, words: &str) {
        let words: Vec<&str> = words.split_whitespace().collect();
        for end in 1..=words.len() {
            f.hear(&words[..end].join(" "), false);
        }
    }

    #[test]
    fn headings_and_notes_are_not_said() {
        let f = talk();
        assert_eq!(next(&f), "Good");
        assert_eq!(f.script.sections, ["Opening", "The problem", "What we did"]);
        let note = f.script.words.iter().find(|w| w.text == "[pause]").unwrap();
        assert!(note.silent);
    }

    #[test]
    fn it_follows_word_by_word_into_the_next_section() {
        let mut f = talk();
        say(&mut f, "good morning everyone and thank");
        assert_eq!(next(&f), "you");
        say(
            &mut f,
            "you for coming today I want to show you how our team cut the waiting time in half",
        );
        assert_eq!(next(&f), "Last");
    }

    #[test]
    fn misheard_and_added_words_do_not_stop_it() {
        let mut f = talk();
        say(
            &mut f,
            "good mourning everyone um and thanks you for coming",
        );
        assert_eq!(next(&f), "Today");
    }

    #[test]
    fn it_waits_through_an_aside_and_picks_up_again() {
        let mut f = talk();
        say(&mut f, "good morning everyone and thank you for coming");
        let place = f.place;
        say(
            &mut f,
            "sorry can somebody close that door please it is loud out there",
        );
        assert_eq!(f.place, place);
        say(&mut f, "right so today I want to show");
        assert_eq!(next(&f), "you");
    }

    #[test]
    fn it_jumps_over_a_skipped_part() {
        let mut f = talk();
        say(&mut f, "good morning everyone");
        say(&mut f, "last year a customer waited nine days");
        assert_eq!(next(&f), "for");
    }

    #[test]
    fn one_common_word_does_not_jump() {
        let mut f = talk();
        say(&mut f, "good morning");
        f.hear("we", false);
        assert_eq!(next(&f), "everyone,");
        f.hear("our", false);
        assert_eq!(next(&f), "everyone,");
    }

    #[test]
    fn rereading_a_sentence_goes_back() {
        let mut f = talk();
        say(
            &mut f,
            "good morning everyone and thank you for coming today I want to show you how our team",
        );
        say(&mut f, "good morning everyone and thank you");
        assert_eq!(next(&f), "for");
    }

    #[test]
    fn hearing_the_same_words_again_stays() {
        let mut f = talk();
        say(
            &mut f,
            "last year a customer waited nine days for an answer",
        );
        let place = f.place;
        for _ in 0..5 {
            f.hear("a customer waited nine days for an answer", false);
        }
        assert_eq!(f.place, place);
    }

    #[test]
    fn a_repeated_phrase_means_the_nearest_one() {
        let mut f = talk();
        say(
            &mut f,
            "last year a customer waited nine days for an answer",
        );
        say(&mut f, "we thought that was normal");
        assert_eq!(next(&f), "It");
        say(&mut f, "it was not normal");
        assert_eq!(next(&f), "and");
    }

    #[test]
    fn a_word_on_its_way_counts() {
        let mut f = talk();
        assert!(f.hear("good morning every", true));
        assert_eq!(next(&f), "and");
    }

    #[test]
    fn it_ends() {
        let mut f = talk();
        say(&mut f, "to own each answer from start to finish");
        assert!(f.finished());
        f.step_sentence(-1);
        assert_eq!(next(&f), "Finally");
    }

    #[test]
    fn arabic_is_followed_with_or_without_marks() {
        let mut f = Follower::new(Script::parse(
            "صَباحُ الخَيرِ جميعًا، أهلاً بكم في هذه المحاضرة. اليوم سنتحدث عن مدينة القاهرة القديمة.",
        ));
        say(&mut f, "صباح الخير جميعا اهلا بكم في هذه المحاضره");
        assert_eq!(next(&f), "اليوم");
        say(&mut f, "اليوم سنتحدث عن مدينه");
        assert_eq!(next(&f), "القاهرة");
    }

    #[test]
    fn chinese_is_followed_by_character() {
        let mut f = Follower::new(Script::parse("大家好，今天我们谈谈时间。时间很重要。"));
        f.hear("大家好今天我们", false);
        assert_eq!(next(&f), "谈");
    }

    #[test]
    fn stepping_goes_to_sentence_starts() {
        let mut f = talk();
        f.step_sentence(1);
        assert_eq!(next(&f), "Today");
        say(&mut f, "today I want to");
        f.step_sentence(-1);
        assert_eq!(next(&f), "Today");
        f.step_sentence(-1);
        assert_eq!(next(&f), "Good");
        f.step_sentence(-1);
        assert_eq!(next(&f), "Good");
    }

    #[test]
    fn abbreviations_and_numbers_do_not_end_a_sentence() {
        let s = Script::parse("Ask Dr. Lee about 3.5 percent, e.g. today. Then go.");
        assert_eq!(s.words.last().unwrap().sentence, 1);
    }

    #[test]
    fn nothing_breaks_on_empty_input() {
        let mut f = Follower::new(Script::parse(" \n\n"));
        assert!(f.finished());
        assert!(!f.hear("hello", false));
        f.step_sentence(1);
        f.step_sentence(-1);
    }

    /// What `text` sounds like.
    fn keys(text: &str) -> String {
        let words = pieces(text);
        let words = words.iter().enumerate().map(|(i, (w, _))| (i, w.as_str()));
        let keys: Vec<String> = sounds(words).into_iter().map(|s| s.key).collect();
        keys.join(" ")
    }

    #[test]
    fn a_number_is_the_same_however_it_is_written() {
        for (a, b) in [
            ("2026", "twenty twenty six"),
            ("2026", "twenty twenty-six"),
            ("2026", "two thousand and twenty six"),
            ("$4.5M", "four point five million dollars"),
            ("$4.5M", "$4.5 million"),
            ("$1,200", "twelve hundred dollars"),
            ("10%", "ten percent"),
            ("10 %", "10%"),
            ("1,000,000 people", "one million people"),
            ("40,000", "forty thousand"),
            ("1998", "nineteen ninety eight"),
            ("9:30", "nine thirty"),
            ("9:00", "nine"),
            ("the 3rd of May", "the third of May"),
            ("the 21st", "the twenty first"),
            ("345", "three hundred and forty five"),
            ("1.4 km", "one point four km"),
            ("40km", "forty kilometers"),
            ("1/2 of it", "half of it"),
            ("٢٠٢٦", "2026"),
            ("salt & water", "salt and water"),
        ] {
            assert_eq!(keys(a), keys(b), "{a} / {b}");
        }
        // Separate numbers stay so.
        assert_eq!(keys("one, two, three"), "#1 #2 #3");
        assert_eq!(keys("12 investors in 2026."), "#12 investors in #2026");
        assert_eq!(keys("a hundred. Twenty more"), "a #100 #20 more");
        assert_eq!(keys("Q1 and 4x4"), "q1 and 4x4");
    }

    #[test]
    fn contractions_and_joined_words_are_what_they_stand_for() {
        assert_eq!(keys("We're sure it won’t"), keys("we are sure it will not"));
        assert_eq!(keys("they'd say it's fine"), "they would say it is fine");
        assert_eq!(keys("the team's plan"), "the teams plan");
        assert_eq!(keys("a well-known and/or old"), "a well known and or old");
        assert_eq!(keys("time—and money"), "time and money");
    }

    #[test]
    fn numbers_said_in_words_are_followed() {
        let mut f = Follower::new(Script::parse(
            "In 2026 we raised $4.5M from 12 investors. Revenue grew 10% & costs fell.",
        ));
        f.hear("in twenty twenty six we raised four point five", false);
        assert_eq!(next(&f), "$4.5M");
        f.hear("we raised four point five million", false);
        // The dollars are still to come.
        assert_eq!(next(&f), "$4.5M");
        f.hear("raised four point five million dollars from twelve", false);
        assert_eq!(next(&f), "investors.");
        f.hear("twelve investors revenue grew ten percent and", false);
        assert_eq!(next(&f), "costs");
    }

    #[test]
    fn stepping_and_going_to_a_word_work_around_numbers() {
        let mut f = Follower::new(Script::parse(
            "About forty two thousand cars. Then $5 more.",
        ));
        f.go_to(2);
        assert_eq!(next(&f), "two");
        f.hear("cars", false);
        assert_eq!(next(&f), "Then");
        f.step_sentence(-1);
        assert_eq!(next(&f), "About");
        f.go_to(6);
        f.hear("5 dollars", false);
        assert_eq!(next(&f), "more.");
    }

    /// Hears `words` as a live reader would: a word every `gap`, each result
    /// `late` after it.
    struct Live {
        f: Follower,
        at: Instant,
        said: Vec<String>,
    }

    impl Live {
        fn new(script: &str) -> Self {
            Self {
                f: Follower::new(Script::parse(script)),
                at: Instant::now(),
                said: Vec::new(),
            }
        }

        fn say(&mut self, words: &str) {
            for word in words.split_whitespace() {
                self.said.push(word.to_string());
                self.at += Duration::from_millis(330);
                self.result(0);
            }
        }

        fn result(&mut self, quiet: u64) {
            let heard = &self.said[self.said.len().saturating_sub(9)..];
            let late = self.at + Duration::from_millis(350);
            self.f.hear_live(
                &heard.join(" "),
                self.at,
                late,
                Duration::from_millis(quiet),
            );
        }
    }

    #[test]
    fn it_goes_on_with_the_voice_while_a_result_is_on_its_way() {
        let mut live = Live::new(TALK);
        live.say("good morning everyone and thank");
        // "thank" was the last word heard, and "you" is said by now.
        assert_eq!(next(&live.f), "you");
        assert_eq!(live.f.script.words[live.f.place()].text, "for");
    }

    #[test]
    fn it_never_goes_on_into_the_next_sentence() {
        let mut live = Live::new(TALK);
        live.say("good morning everyone and thank you for");
        assert_eq!(live.f.script.words[live.f.place()].text, "coming.");
        live.say("coming");
        assert_eq!(live.f.script.words[live.f.place()].text, "Today");
    }

    #[test]
    fn it_does_not_run_on_in_a_pause_or_an_aside() {
        let mut live = Live::new(TALK);
        live.say("good morning everyone and thank you for coming today I want to");
        let shown = live.f.place();
        for quiet in [300, 700, 1200] {
            live.at += Duration::from_millis(450);
            live.result(quiet);
            assert_eq!(live.f.place(), shown);
        }
        live.say("sorry can somebody close that door please");
        assert_eq!(live.f.place(), shown);
        live.say("okay so today I want to show you");
        assert!(live.f.place() > shown);
        // Going somewhere by hand is exact.
        live.f.go_to(1);
        assert_eq!(live.f.place(), 1);
    }

    #[test]
    fn a_heading_read_aloud_waits_for_its_text() {
        let mut f = Follower::new(Script::parse(
            "# The first year\nThe first year was cold. We had one client and no heating.\n\
             # The second year\nBy then we had moved twice. The second year brought a kettle.",
        ));
        say(&mut f, "the first year");
        assert_eq!(f.place, 3);
        say(
            &mut f,
            "the first year was cold we had one client and no heating",
        );
        assert_eq!(next(&f), "By");
        say(&mut f, "one client and no heating the second year");
        assert_eq!(next(&f), "By");
        say(&mut f, "the second year by then we had");
        assert_eq!(next(&f), "moved");
    }

    #[test]
    fn an_aside_right_after_a_line_does_not_carry_on_from_it() {
        let mut f = Follower::new(Script::parse(
            "The recipe begins with two ripe mangoes and a lime. Cut the fruit into small cubes.",
        ));
        say(&mut f, "the recipe begins with two ripe mangoes and a lime");
        say(&mut f, "ripe mangoes and a lime did you see the match");
        assert_eq!(next(&f), "Cut");
    }

    #[test]
    fn number_forms_match_but_nearby_numbers_do_not() {
        for (script, spoken) in [
            ("We sold ٢٥ tickets", "we sold twenty five"),
            ("We sold twenty-five tickets", "we sold 25"),
            ("We sold twenty five tickets", "we sold 25"),
            ("السعر ١٢ dollars", "السعر twelve"),
            ("نحتاج ٥ boxes", "نحتاج خمسة"),
            ("وصل ۳ فرق", "وصل 3"),
        ] {
            let mut f = Follower::new(Script::parse(script));
            say(&mut f, spoken);
            assert_eq!(f.place(), f.script().words.len() - 1, "{script}");
        }
        let mut f = Follower::new(Script::parse("The year 2025 ends"));
        say(&mut f, "the year 2024");
        assert_eq!(next(&f), "2025");
    }

    #[test]
    fn unrelated_speech_ending_in_a_common_word_is_not_progress() {
        let mut f = Follower::new(Script::parse("Ready now. The next part is short."));
        say(&mut f, "ready now");
        f.hear("please could somebody open the", true);
        assert_eq!(next(&f), "The");
        assert!(f.hear("the next", true));
        assert_eq!(next(&f), "part");
    }

    #[test]
    fn a_missing_word_does_not_rewind_to_the_first_refrain() {
        let refrain = "we took a walk along the river to the station";
        let mut f = Follower::new(Script::parse(&format!(
            "{refrain}. It began to rain. {refrain}."
        )));
        f.go_to(14);
        say(&mut f, "we took a walk along river to the station");
        assert!(f.finished());
    }

    fn words(text: &str) -> String {
        let script = Script::parse(text);
        let words: Vec<&str> = script.words.iter().map(|w| w.text.as_str()).collect();
        words.join("|")
    }

    #[test]
    fn text_without_spaces_is_shown_in_words() {
        for (text, wanted) in [
            (
                "สวัสดีตอนเช้าทุกคน และขอบคุณที่มาในวันนี้ ทีมเล็กๆ",
                "สวัสดี|ตอน|เช้า|ทุก|คน|และ|ขอบคุณ|ที่มา|ใน|วัน|นี้|ทีม|เล็กๆ",
            ),
            ("ສະບາຍດີທຸກຄົນ", "ສະບາຍດີ|ທຸກຄົນ"),
            ("សូមអរគុណដែលបានមក", "សូម|អរគុណ|ដែល|បាន|មក"),
            // The dictionary alone cuts "thank you" in the middle of a syllable.
            ("ရောက်တဲ့အတွက်ကျေးဇူးတင်ပါတယ်။", "ရောက်|တဲ့|အတွက်|ကျေးဇူးတင်|ပါ|တယ်။"),
            (
                "大家早上好，感谢各位今天的到来。",
                "大家|早上|好，|感谢|各位|今天|的|到来。",
            ),
            (
                "今日はお越しいただきありがとうございます。",
                "今日は|お越し|いただき|ありがとうございます。",
            ),
            (
                "価格が理由ではありませんでした。",
                "価格が|理由では|ありませんでした。",
            ),
        ] {
            assert_eq!(words(text), wanted);
            let script = Script::parse(text);
            // Only where there was a space is there one.
            let again: String = script
                .words
                .iter()
                .map(|w| format!("{}{}", if w.spaced { " " } else { "" }, w.text))
                .collect();
            assert_eq!(again.trim(), text);
        }
    }

    #[test]
    fn names_numbers_and_punctuation_among_words_without_spaces() {
        for (text, wanted) in [
            (
                "田中さんはKalimaを2026年4月に発表しました。",
                "田中さんは|Kalimaを|2026年|4月に|発表しました。",
            ),
            (
                "彼は「はい」と言いました（笑）。",
                "彼は|「はい」と|言いました|（笑）。",
            ),
            ("价格是¥99，共10分钟。", "价格|是|¥99，|共|10分钟。"),
            ("他们说太慢了。", "他们|说|太慢了。"),
            ("ราคา ๒๕๐ บาท (ลด 10%)", "ราคา|๒๕๐|บาท|(ลด|10%)"),
            ("ジョン・スミスさん", "ジョン・|スミスさん"),
        ] {
            assert_eq!(words(text), wanted);
        }
        // Nothing changes where there are spaces.
        assert_eq!(
            words("the (old) co-op's 3.5% [wait]"),
            "the|(old)|co-op's|3.5%|[wait]"
        );
        let script = Script::parse("# 始めに\n皆さん[深呼吸]こんにちは。元気ですか？");
        let said: Vec<_> = script.words.iter().filter(|w| !w.silent).collect();
        assert_eq!(said[0].text, "皆さん");
        assert_eq!(said[1].text, "こんにちは。");
        assert_eq!(said[1].sentence + 1, said[2].sentence);
    }

    #[test]
    fn a_word_without_spaces_is_followed_through_its_parts() {
        let mut f = Follower::new(Script::parse("このプロジェクトは二年前に始めました。"));
        f.hear("このプロジェ", false);
        assert_eq!(next(&f), "プロジェクトは");
        // Other characters and another split of the words: "2" for 二.
        f.hear("プロジェクトは2年前に", false);
        assert_eq!(next(&f), "始めました。");
        let mut f = Follower::new(Script::parse("เราเริ่มโครงการนี้เมื่อสองปีก่อนด้วยทีมเล็กๆ"));
        f.hear("เราเริ่มโครง", true);
        assert_eq!(next(&f), "โครงการ");
        f.hear("โครงการนี้เมื่อสอง", true);
        assert_eq!(next(&f), "ปี");
    }

    #[test]
    fn a_part_left_out_is_jumped_over_without_spaces_too() {
        for (script, said, wanted) in [
            (
                "สวัสดีตอนเช้าทุกคน ร้านใหม่อยู่ที่เชียงใหม่และภูเก็ต เราถามลูกค้าสี่ร้อยคน",
                ["สวัสดีตอนเช้าทุกคน", "ทุกคน เราถามลูกค้าสี่ร้อย"],
                "คน",
            ),
            (
                "大家早上好。新的门店在上海和广州，生意都很好。我们问了四百位客户。",
                ["大家早上好", "早上好我们问了四百位"],
                "客户。",
            ),
        ] {
            let mut f = Follower::new(Script::parse(script));
            said.iter().for_each(|s| _ = f.hear(s, true));
            assert_eq!(next(&f), wanted);
        }
    }

    /// What a live engine gave, every 0.4 s: the text, and how long it had
    /// been quiet in milliseconds.
    fn live(f: &mut Follower, results: &[(&str, u64)]) -> Vec<usize> {
        let start = Instant::now();
        let mut places = Vec::new();
        for (n, (text, quiet)) in results.iter().enumerate() {
            let taken = start + Duration::from_millis(400 * n as u64);
            let now = taken + Duration::from_millis(350);
            f.hear_live(text, taken, now, Duration::from_millis(*quiet));
            places.push(f.place());
        }
        places
    }

    const GREETING: &str = "皆さん、おはようございます。今日はお越しいただきありがとうございます。\
        このプロジェクトは二年前に小さなチームで始めました。";

    #[test]
    fn one_polite_ending_is_not_taken_for_another() {
        // Both as really heard: a phrase the engine finished by itself, and
        // the end of "good morning" before something it misheard.
        for heard in [
            "おはようございます。今日はありがとうございます。",
            "おはようございます。今日は起こし一。",
        ] {
            let mut f = Follower::new(Script::parse(GREETING));
            let places = live(
                &mut f,
                &[
                    ("皆さん、おはようございます。", 0),
                    ("皆さんおはようございます。今日は。", 0),
                    (heard, 0),
                    ("おはようございます。今日はお越しいただ", 0),
                    ("今日はお越しいただきありがとうございます。", 0),
                    ("今日はお越しいただきありがとうご", 0),
                    ("お越しいただきありがとうございます。このプ", 0),
                ],
            );
            assert!(places.is_sorted(), "{heard}: {places:?}");
            assert!(f.script.words[places[2]].text != "この", "{heard}");
            assert_eq!(next(&f), "プロジェクトは");
        }
    }

    #[test]
    fn a_word_like_the_next_one_in_an_aside_is_not_it() {
        let mut f = Follower::new(Script::parse(
            "Vì sao mọi người ngừng dùng một ứng dụng mà họ thích? \
             Chúng tôi đã hỏi 400 khách hàng.",
        ));
        live(
            &mut f,
            &[
                ("ngừng dùng một ứng dụng mà họ thích.", 0),
                ("ứng dụng mà họ thích, chờ một chu", 0),
                ("dụng mà họ thích, chờ một chút.", 200),
                ("là họ thích. chờ một chút, tôi.", 0),
            ],
        );
        assert_eq!(next(&f), "Chúng");
    }

    #[test]
    fn it_ends_when_the_last_word_is_misheard_or_cut() {
        for (script, heard) in [
            (
                "قالوا لنا إن التطبيق بطيء في الصباح.",
                "إن التطبيق بطيء في أس صباح.",
            ),
            (
                "They told us it was slow in the morning.",
                "it was slow in the awning",
            ),
            (
                "They told us it was slow in the morning.",
                "it was slow in the m",
            ),
            (
                "They told us it was slow in the morning.",
                "it was slow in the evenings",
            ),
            (
                "朝のアプリが遅いと言われたのです。",
                "アプリが遅いと言われた",
            ),
            ("他们说应用早上太慢了。", "他们说应用早上太"),
            ("พวกเขาบอกว่าแอปช้าในตอนเช้า", "บอกว่าแอปช้าในตอนช้า"),
        ] {
            let mut f = Follower::new(Script::parse(script));
            let first = script.trim_end_matches('.');
            let cut = first.char_indices().nth(first.chars().count() / 2);
            let first = &first[..cut.map_or(0, |(at, _)| at)];
            live(&mut f, &[(first, 0), (heard, 0)]);
            assert!(!f.finished(), "{heard}: while they talk");
            live(&mut f, &[(heard, 200), (heard, 500), (heard, 950)]);
            assert!(f.finished(), "{heard}");
            // And it stays there.
            live(&mut f, &[(heard, 1300)]);
            assert!(f.finished(), "{heard}");
        }
    }

    #[test]
    fn a_pause_before_the_last_words_is_not_the_end() {
        for (script, heard) in [
            (
                "They told us it was slow in the morning.",
                "it was slow in the",
            ),
            (
                "They told us it was slow in the morning.",
                "told us it was slow",
            ),
            (
                "They told us it was slow in the morning.",
                "it was slow in the um",
            ),
            ("朝のアプリが遅いと言われたのです。", "朝のアプリが遅いと"),
            ("他们说应用早上太慢了。", "他们说应用早上"),
            ("พวกเขาบอกว่าแอปช้าในตอนเช้า", "พวกเขาบอกว่าแอปช้าในตอน"),
        ] {
            let mut f = Follower::new(Script::parse(script));
            live(
                &mut f,
                &[(heard, 0), (heard, 500), (heard, 950), (heard, 1350)],
            );
            assert!(!f.finished(), "{heard}");
        }
    }

    /// Where it is after each of these, heard one after the other.
    fn after(f: &mut Follower, results: &[&str]) -> Vec<String> {
        let mut seen = Vec::new();
        for result in results {
            f.hear(result, true);
            seen.push(next(f).to_string());
        }
        seen
    }

    #[test]
    fn a_remark_after_a_repeated_sentence_does_not_go_back_to_the_first() {
        for (script, heard, wanted) in [
            (
                "We waited too long. In the spring a customer left us. She told her friends \
                 about it. Then the phones went quiet for a week. We waited too long. \
                 So Marek built a small tool.",
                [
                    "Then the phones went quiet for a week. We waited too long.",
                    "week. We waited too long. In case you",
                    "too long. In case you wonder, the coffee",
                ],
                "So",
            ),
            (
                "المشاكل الصغيرة تكبر عندما نتجاهلها. في الربيع الماضي انتظر عميل طويلا. \
                 ثم ذهب إلى شركة أخرى ولم يعد. المشاكل الصغيرة تكبر عندما نتجاهلها. \
                 لذلك صنع كريم أداة صغيرة.",
                [
                    "إلى شركة أخرى ولم يعد. المشاكل الصغيرة تكبر عندما نتجاهلها.",
                    "الصغيرة تكبر عندما نتجاهلها. القهوة في",
                    "تكبر عندما نتجاهلها. القهوة في الخارج لمن",
                ],
                "لذلك",
            ),
        ] {
            let mut f = Follower::new(Script::parse(script));
            f.go_to(18);
            assert_eq!(after(&mut f, &heard), [wanted; 3]);
        }
        // Going back to what followed the first one is still possible.
        let mut f = Follower::new(Script::parse(
            "We waited too long. In the spring a customer left us. She told her friends about it. \
             We waited too long. So Marek built a small tool.",
        ));
        f.go_to(20);
        after(
            &mut f,
            &["We waited too long. In the spring a customer left"],
        );
        assert_eq!(next(&f), "us.");
    }

    #[test]
    fn korean_goes_on_after_a_misheard_word_as_fast_as_others() {
        let script = "오늘 우리는 새 도구를 소개합니다. 매주 고객은 많은 문의를 보냅니다. \
                      무엇이 고장 나는지 알려 주세요.";
        let mut f = Follower::new(Script::parse(script));
        after(&mut f, &["오늘 우리는 새 도구를 소개합니다. 매주"]);
        assert_eq!(next(&f), "고객은");
        after(&mut f, &["소개합니다. 매주 고기는 많은 문의를"]);
        assert_eq!(next(&f), "보냅니다.");
        // The same sounds, written another way.
        assert_eq!(fold("고객은"), fold("고개근"));
        let end = "무엇이 고장 났는지 알려 줘요";
        live(
            &mut f,
            &[
                ("많은 문의를 보냅니다", 0),
                (end, 0),
                (end, 500),
                (end, 1300),
            ],
        );
        assert!(f.finished());
    }

    #[test]
    fn short_hindi_words_are_followed_to_the_end() {
        let mut f = Follower::new(Script::parse(
            "अगला सवाल क्या है। आज दोपहर इसे आज़माइए और बताइए कि क्या टूटता है।",
        ));
        let end = "आज दोपहर इसे आजमाएं और बताएं कि क्या तोता है";
        let results = [
            ("अगला सवाल क्या है", 0),
            ("क्या है आज दोपहर इसे", 0),
            ("आज दोपहर इसे आजमाएं और बताएं कि क्या", 0),
            (end, 0),
        ];
        live(&mut f, &results);
        assert_eq!(next(&f), "टूटता");
        live(&mut f, &[(end, 500), (end, 1200)]);
        assert!(f.finished());
    }

    #[test]
    fn hindi_nasal_signs_and_dots_are_one_spelling() {
        for (a, b) in [
            ("हूँ", "हूं"),
            ("हाँ", "हां"),
            ("माँ", "मां"),
            ("आज़ाद", "आजाद"),
            ("ज\u{093C}रा", "\u{095B}रा"),
        ] {
            assert_eq!(fold(a), fold(b));
        }
        let mut f = Follower::new(Script::parse("मैं यहाँ हूँ। मैं आज़ाद हूँ। अब हम शुरू करेंगे।"));
        let heard = ["मैं यहां हूं", "मैं यहां हूं मैं आजाद हूं"];
        assert_eq!(after(&mut f, &heard), ["मैं", "अब"]);
    }

    #[test]
    fn numbers_in_words_are_those_in_digits_in_other_languages() {
        for (a, b) in [
            ("في 2024", "في ألفين وأربعة وعشرين"),
            ("12%", "اثني عشر بالمئة"),
            ("12%", "اثنا عشر في المائة"),
            ("450 مليون", "أربعمئة وخمسين مليون"),
            ("12,500 طلب", "اثنا عشر ألفًا وخمسمئة طلب"),
            ("3 آلاف", "ثلاثة آلاف"),
            ("1,200,000", "مليون ومئتي ألف"),
            ("19 يومًا", "تسعة عشر يومًا"),
            ("1998", "ألف وتسعمئة وثمانية وتسعين"),
            ("二〇二四年", "2024年"),
            ("四百五十亿", "450亿"),
            ("百分之十二", "12%"),
            ("二千二十四年の売上は十二パーセント", "2024年の売上は12%"),
            ("一万二千五百件", "12,500件"),
            ("四億五千万", "4億5000万"),
            ("一百零五", "105"),
            ("สี่ร้อยห้าสิบล้านบาท", "450 ล้านบาท"),
            ("ปีสองพันยี่สิบสี่", "ปี 2024"),
            ("สิบสองเปอร์เซ็นต์", "12%"),
        ] {
            assert_eq!(keys(a), keys(b), "{a} / {b}");
        }
        // These are not one number, or none.
        assert_eq!(keys("ثلاثة وأربعة"), keys("3 وأربعة"));
        assert_eq!(keys("عشرين، خمسة"), "#20 #5");
        assert_eq!(keys("他一个人"), "他 一 个 人");
        assert!(!keys("ความสามารถสองสามอย่าง").contains('#'));
    }

    #[test]
    fn numbers_close_together_do_not_hold_it_up() {
        // The last of these languages has no number words here.
        for (script, heard) in [
            (
                "ارتفعت المبيعات 12% إلى 450 مليون بعد 390 مليون في 2023. كانت سنة جيدة لنا.",
                "ارتفعت المبيعات اثني عشر بالمئة إلى أربعمئة وخمسين مليون بعد ثلاثمئة وتسعين \
                 مليون في ألفين وثلاثة وعشرين كانت سنة",
            ),
            (
                "Der Umsatz stieg um 12 % auf 450 Millionen nach 390 Millionen im Jahr 2023. \
                 Das war ein gutes Jahr.",
                "Der Umsatz stieg um zwölf Prozent auf vierhundertfünfzig Millionen nach \
                 dreihundertneunzig Millionen im Jahr zweitausenddreiundzwanzig das war ein",
            ),
        ] {
            let said: Vec<&str> = heard.split_whitespace().collect();
            let mut f = Follower::new(Script::parse(script));
            let mut places = Vec::new();
            for end in 1..=said.len() {
                let window = said[end.saturating_sub(7)..end].join(" ");
                places.extend(live(&mut f, &[(&window, 0)]));
            }
            assert!(places.is_sorted(), "{places:?}");
            let still = places.chunk_by(|a, b| a == b).map(<[usize]>::len).max();
            assert!(still <= Some(5), "{places:?}");
            assert!(f.script.words[f.place].sentence == 1, "{places:?}");
        }
        // A remark after a number is still no progress.
        let mut f = Follower::new(Script::parse(
            "We sold 450 of them in the spring. That was good.",
        ));
        after(&mut f, &["we sold", "we sold sorry is the door"]);
        assert_eq!(next(&f), "450");
    }

    #[test]
    fn starting_again_or_going_on_far_away_is_followed() {
        let filler = |n: usize| -> String {
            (0..n)
                .map(|i| format!("Line {i} speaks of thing{i} and place{i}. "))
                .collect()
        };
        let script = format!(
            "Good evening, my name is Danny and I bake bread. {}In the end we threw away forty \
             loaves a day. {}Nobody told us that baking would be easy.",
            filler(20),
            filler(30),
        );
        let mut f = Follower::new(Script::parse(&script));
        let middle = f.script.words.iter().position(|w| w.text == "loaves");
        f.go_to(middle.unwrap());
        after(&mut f, &["we threw away forty loaves a day"]);
        assert_eq!(next(&f), "Line");
        let place = f.place;
        // A few words that are also far away are not enough.
        after(&mut f, &["forty loaves a day my name is"]);
        assert_eq!(f.place, place);
        after(&mut f, &["Good evening my name is Danny and I"]);
        assert_eq!(next(&f), "bake");
        after(&mut f, &["nobody told us that baking would be"]);
        assert_eq!(next(&f), "easy.");

        let mut f = Follower::new(Script::parse(&format!(
            "大家晚上好，我叫丹尼，我是做面包的。{}",
            "他们每天都买很多东西然后回家休息。".repeat(6)
        )));
        f.go_to(f.script.words.len() - 3);
        after(&mut f, &["大家晚上好，我叫丹尼，我是"]);
        assert_eq!(next(&f), "做");
    }

    #[test]
    fn a_hebrew_hyphen_joins_two_words() {
        let mut f = Follower::new(Script::parse(
            "דוד בן־גוריון נולד בתל־אביב בבית־ספר קטן. אחר כך הוא למד הרבה.",
        ));
        after(
            &mut f,
            &["דוד בן גוריון נולד", "דוד בן גוריון נולד בתל אביב בבית ספר"],
        );
        assert_eq!(next(&f), "קטן.");
        // Vowels are not written by the engine.
        assert_eq!(fold("שָׁלוֹם"), fold("שלום"));
    }
}
