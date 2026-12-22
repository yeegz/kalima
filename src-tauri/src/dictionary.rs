//! Kalima's Dictionary: words ("Kalima hears → It writes"), snippets ("When I
//! say → It writes") and filler words.
//!
//! Words with the same spelling on both sides go to the model as a vocabulary
//! hint (`custom_words`, which also drives the fuzzy correction in
//! `audio_toolkit::text`). Words with a different spelling are replaced after
//! transcription and before tidy-up, matching whole phrases,
//! case-insensitively, ignoring punctuation and spacing. Snippets are marked
//! at the same point and their text goes in after tidy-up, so it is written
//! exactly and never sent anywhere.

use crate::settings::AppSettings;
use serde::{Deserialize, Serialize};
use specta::Type;
use strsim::levenshtein;

/// An earlier preview seeded this as a custom override, bypassing language checks.
const LEGACY_FILLER_WORDS: [&str; 5] = ["um", "uh", "er", "يعني", "اممم"];

/// A word Kalima should always spell right.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Type)]
pub struct DictionaryWord {
    /// What Kalima hears (often the same as `written`).
    pub heard: String,
    /// What it writes.
    pub written: String,
}

/// A short phrase that becomes a longer text.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Type)]
pub struct DictionarySnippet {
    /// When I say…
    pub said: String,
    /// …it writes (may span lines).
    pub written: String,
}

/// Which list an imported file fills.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum DictionaryImportKind {
    Words,
    Snippets,
}

/// Longest phrase looked at, in words.
const MAX_PHRASE_WORDS: usize = 8;
/// Fuzzy matching only for keys at least this long; shorter ones are too easy to confuse.
const MIN_FUZZY_KEY: usize = 4;

/// A token's match key: letters and digits only, lowercase, with Arabic
/// spelling variants folded (أ/إ/آ → ا, ة → ه, ى → ي) and tatweel, harakat and
/// Hebrew points dropped, so "Sign-off," matches "sign off" and "كلمة" matches "كلمه".
pub(crate) fn match_key(token: &str) -> String {
    token
        .chars()
        .filter(|c| c.is_alphanumeric())
        // Vowel marks count as letters to Rust, and nobody dictates them.
        .filter(|c| {
            !matches!(*c as u32, 0x0640 | 0x064B..=0x065F | 0x0670 | 0x06D6..=0x06ED | 0x0591..=0x05C7)
        })
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ة' => 'ه',
            'ى' => 'ي',
            other => other,
        })
        .collect()
}

struct Token {
    start: usize,
    end: usize,
    key: String,
}

fn tokens(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices() {
        match (c.is_whitespace(), start) {
            (false, None) => start = Some(i),
            (true, Some(s)) => {
                out.push(Token {
                    start: s,
                    end: i,
                    key: match_key(&text[s..i]),
                });
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push(Token {
            start: s,
            end: text.len(),
            key: match_key(&text[s..]),
        });
    }
    out
}

/// Punctuation before the first letter and after the last one.
fn edges(token: &str) -> (&str, &str) {
    let first = token
        .char_indices()
        .find(|(_, c)| c.is_alphanumeric())
        .map(|(i, _)| i)
        .unwrap_or(token.len());
    let last = token
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_alphanumeric())
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(first);
    (&token[..first], &token[last.max(first)..])
}

struct Rule<'a> {
    /// The phrase's words, each as a match key.
    words: usize,
    joined: String,
    out: &'a str,
    /// Close spellings match too. Only for a word that is itself what gets
    /// written: "Steven → Stephen" must not catch "seven".
    loose: bool,
}

impl<'a> Rule<'a> {
    fn new(phrase: &str, out: &'a str) -> Option<Self> {
        let keys: Vec<String> = phrase
            .split_whitespace()
            .map(match_key)
            .filter(|k| !k.is_empty())
            .collect();
        if keys.is_empty() || keys.len() > MAX_PHRASE_WORDS || out.trim().is_empty() {
            return None;
        }
        Some(Self {
            words: keys.len(),
            joined: keys.concat(),
            out,
            loose: match_key(phrase) == match_key(out),
        })
    }

    fn fuzzy_ok(&self) -> bool {
        self.loose
            && self.joined.chars().count() >= MIN_FUZZY_KEY
            && self.joined.chars().all(|c| c.is_ascii_alphanumeric())
    }
}

/// Replaces every phrase in `rules`, longest match first. With `fuzzy`,
/// loose ASCII rules also match spellings within that edit-distance ratio. With
/// `bare_whole`, a phrase that is the whole text comes out without the
/// punctuation around it (a snippet said on its own).
fn replace_phrases(text: &str, rules: &[Rule], fuzzy: Option<f64>, bare_whole: bool) -> String {
    if rules.is_empty() {
        return text.to_string();
    }
    let toks = tokens(text);
    let longest = rules.iter().map(|r| r.words + 1).max().unwrap_or(1);
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0;
    let mut i = 0;
    while i < toks.len() {
        let mut found: Option<(usize, &str)> = None;
        // Exact, longest first. A phrase may be heard with one word more or
        // less ("sign off" / "signoff", "cal eema" / "caleema").
        for n in (1..=longest.min(toks.len() - i)).rev() {
            let span = &toks[i..i + n];
            if span.iter().any(|t| t.key.is_empty()) {
                continue;
            }
            let joined: String = span.iter().map(|t| t.key.as_str()).collect();
            if let Some(rule) = rules
                .iter()
                .find(|r| r.joined == joined && n <= r.words + 1)
            {
                found = Some((n, rule.out));
                break;
            }
        }
        if found.is_none() {
            if let Some(threshold) = fuzzy {
                let mut best: Option<(f64, usize, &str)> = None;
                for rule in rules.iter().filter(|r| r.fuzzy_ok()) {
                    for n in rule.words.saturating_sub(1).max(1)..=(rule.words + 1) {
                        if i + n > toks.len() {
                            break;
                        }
                        let span = &toks[i..i + n];
                        if span.iter().any(|t| t.key.is_empty()) {
                            continue;
                        }
                        let joined: String = span.iter().map(|t| t.key.as_str()).collect();
                        if !joined.chars().all(|c| c.is_ascii_alphanumeric()) {
                            continue;
                        }
                        let longer = joined.len().max(rule.joined.len()) as f64;
                        let score = levenshtein(&joined, &rule.joined) as f64 / longer;
                        if score <= threshold && best.is_none_or(|(s, _, _)| score < s) {
                            best = Some((score, n, rule.out));
                        }
                    }
                }
                found = best.map(|(_, n, out)| (n, out));
            }
        }

        match found {
            Some((n, replacement)) => {
                let first = &toks[i];
                let last = &toks[i + n - 1];
                let whole = i == 0
                    && i + n == toks.len()
                    && text[..first.start].trim().is_empty()
                    && text[last.end..].trim().is_empty();
                if bare_whole && whole {
                    return replacement.to_string();
                }
                let (before, _) = edges(&text[first.start..first.end]);
                let (_, after) = edges(&text[last.start..last.end]);
                out.push_str(&text[cursor..first.start]);
                out.push_str(before);
                out.push_str(replacement);
                out.push_str(after);
                cursor = last.end;
                i += n;
            }
            None => i += 1,
        }
    }
    out.push_str(&text[cursor..]);
    out
}

/// Writes each word the way the user spelled it.
pub fn apply_words(text: &str, words: &[DictionaryWord], fuzzy_threshold: f64) -> String {
    let rules: Vec<Rule> = words
        .iter()
        .filter(|w| match_key(&w.heard) != match_key(&w.written) || w.heard != w.written)
        .filter_map(|w| Rule::new(&w.heard, &w.written))
        .collect();
    replace_phrases(text, &rules, Some(fuzzy_threshold), false)
}

/// Puts `marks[n]` where snippet `n` was said; its text replaces the mark after
/// tidy-up (`personal_info::fill`).
pub fn mark_snippets(text: &str, snippets: &[DictionarySnippet], marks: &[String]) -> String {
    let rules: Vec<Rule> = snippets
        .iter()
        .zip(marks)
        .filter(|(s, _)| !s.written.trim().is_empty())
        .filter_map(|(s, mark)| Rule::new(&s.said, mark))
        .collect();
    replace_phrases(text, &rules, None, true)
}

/// Expands each snippet.
#[cfg(test)]
pub fn apply_snippets(text: &str, snippets: &[DictionarySnippet]) -> String {
    let rules: Vec<Rule> = snippets
        .iter()
        .filter_map(|s| Rule::new(&s.said, &s.written))
        .collect();
    replace_phrases(text, &rules, None, true)
}

/// The dictionary's pass over a finished transcript: words, then snippets.
#[cfg(test)]
pub fn apply(settings: &AppSettings, text: &str) -> String {
    let text = apply_words(
        text,
        &settings.dictionary_words,
        settings.word_correction_threshold,
    );
    apply_snippets(&text, &settings.dictionary_snippets)
}

/// Most dictionary words named in a tidy-up prompt.
const PROMPT_WORDS: usize = 60;

/// A prompt line naming the person's own words, so tidy-up can fix one the
/// speech model misheard ("cooper netties" → "Kubernetes") from what the
/// sentence is about: the dictionary's exact and spelling-distance passes
/// can't tell a misheard word from an ordinary one.
pub fn prompt_hint(words: &[DictionaryWord]) -> Option<String> {
    let words = written_words(words);
    if words.is_empty() {
        return None;
    }
    let list = words
        .iter()
        .take(PROMPT_WORDS)
        .map(|w| format!("\"{w}\""))
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!(
        "Their own words, spelled their way: {list}. Speech recognition often mishears these. When a word or phrase in the dictation sounds like one of them and fits what the sentence is about, write it exactly as spelled here. Leave ordinary words that only look alike."
    ))
}

/// The vocabulary hint: every written word, once.
pub fn written_words(words: &[DictionaryWord]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in words {
        let written = word.written.trim();
        if !written.is_empty() && !out.iter().any(|w| w.eq_ignore_ascii_case(written)) {
            out.push(written.to_string());
        }
    }
    out
}

/// Trims, drops blanks, fills a missing spelling with what's heard, keeps the
/// last entry for a heard phrase.
pub fn clean_words(words: Vec<DictionaryWord>) -> Vec<DictionaryWord> {
    let mut out: Vec<DictionaryWord> = Vec::new();
    for word in words {
        let heard = word.heard.trim().to_string();
        let written = word.written.trim().to_string();
        let (heard, written) = match (heard.is_empty(), written.is_empty()) {
            (true, true) => continue,
            (true, false) => (written.clone(), written),
            (false, true) => (heard.clone(), heard),
            (false, false) => (heard, written),
        };
        let key = match_key(&heard);
        match out.iter_mut().find(|w| match_key(&w.heard) == key) {
            Some(existing) => existing.written = written,
            None => out.push(DictionaryWord { heard, written }),
        }
    }
    out
}

/// Trims and drops snippets missing either side; keeps the last one per phrase.
pub fn clean_snippets(snippets: Vec<DictionarySnippet>) -> Vec<DictionarySnippet> {
    let mut out: Vec<DictionarySnippet> = Vec::new();
    for snippet in snippets {
        let said = snippet.said.trim().to_string();
        let written = snippet.written.trim().to_string();
        if match_key(&said).is_empty() || written.trim().is_empty() {
            continue;
        }
        let key = match_key(&said);
        match out.iter_mut().find(|s| match_key(&s.said) == key) {
            Some(existing) => existing.written = written,
            None => out.push(DictionarySnippet { said, written }),
        }
    }
    out
}

/// Stores the word list and keeps the model's vocabulary hint in step.
pub fn set_words(settings: &mut AppSettings, words: Vec<DictionaryWord>) {
    settings.dictionary_words = clean_words(words);
    settings.custom_words = written_words(&settings.dictionary_words);
}

/// Splits one line of an imported file into its fields.
fn split_line(line: &str) -> Vec<String> {
    for arrow in ["→", "=>", "->", "\t"] {
        if let Some((a, b)) = line.split_once(arrow) {
            return vec![a.to_string(), b.to_string()];
        }
    }
    // CSV: commas (or semicolons, or the Arabic comma), with "quoted, fields".
    let sep = [',', ';', '،']
        .into_iter()
        .find(|s| line.contains(*s))
        .unwrap_or(',');
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' if field.trim().is_empty() && !quoted => {
                field.clear();
                quoted = true;
            }
            '"' if quoted => quoted = false,
            c if c == sep && !quoted => fields.push(std::mem::take(&mut field)),
            c => field.push(c),
        }
    }
    fields.push(field);
    fields
}

const HEADER_WORDS: [&str; 12] = [
    "heard",
    "written",
    "word",
    "words",
    "from",
    "to",
    "phrase",
    "text",
    "kalima hears",
    "it writes",
    "when i say",
    "replacement",
];

/// Reads a .txt or .csv: one word per line, or `heard,written` (also
/// `heard → written` or tab-separated). For snippets each line needs both
/// sides; `\n` in the text becomes a new line. A header row and `#` comments
/// are skipped.
pub fn parse_import(content: &str, kind: DictionaryImportKind) -> Vec<(String, String)> {
    let content = content.strip_prefix('\u{FEFF}').unwrap_or(content);
    let mut out = Vec::new();
    for (index, line) in content.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<String> = split_line(line)
            .into_iter()
            .map(|f| f.trim().to_string())
            .collect();
        if index == 0
            && fields
                .iter()
                .all(|f| HEADER_WORDS.contains(&f.to_lowercase().as_str()))
        {
            continue;
        }
        let first = fields.first().cloned().unwrap_or_default();
        let rest = fields[1.min(fields.len())..]
            .iter()
            .filter(|f| !f.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        match kind {
            DictionaryImportKind::Words => {
                if first.is_empty() && rest.is_empty() {
                    continue;
                }
                let written = if rest.is_empty() { first.clone() } else { rest };
                let heard = if first.is_empty() {
                    written.clone()
                } else {
                    first
                };
                out.push((heard, written));
            }
            DictionaryImportKind::Snippets => {
                if first.is_empty() || rest.is_empty() {
                    continue;
                }
                out.push((first, rest.replace("\\n", "\n")));
            }
        }
    }
    out
}

/// Adds imported entries to the lists; returns how many were new or changed.
pub fn merge_import(
    settings: &mut AppSettings,
    kind: DictionaryImportKind,
    entries: Vec<(String, String)>,
) -> usize {
    match kind {
        DictionaryImportKind::Words => {
            let before = settings.dictionary_words.clone();
            let mut words = before.clone();
            words.extend(
                entries
                    .into_iter()
                    .map(|(heard, written)| DictionaryWord { heard, written }),
            );
            set_words(settings, words);
            settings
                .dictionary_words
                .iter()
                .filter(|w| !before.contains(w))
                .count()
        }
        DictionaryImportKind::Snippets => {
            let before = settings.dictionary_snippets.clone();
            let mut snippets = before.clone();
            snippets.extend(
                entries
                    .into_iter()
                    .map(|(said, written)| DictionarySnippet { said, written }),
            );
            settings.dictionary_snippets = clean_snippets(snippets);
            settings
                .dictionary_snippets
                .iter()
                .filter(|s| !before.contains(s))
                .count()
        }
    }
}

/// Migrate Handy's flat dictionary. Restore language-aware removal in preview
/// stores that still have the exact list Kalima seeded.
pub fn migrate(settings: &mut AppSettings) -> bool {
    let seeded_fillers = settings.kalima_dictionary_migrated
        && settings
            .custom_filler_words
            .as_ref()
            .is_some_and(|words| words.iter().map(String::as_str).eq(LEGACY_FILLER_WORDS));
    if seeded_fillers {
        settings.custom_filler_words = None;
    }
    if settings.kalima_dictionary_migrated {
        return seeded_fillers;
    }
    if settings.dictionary_words.is_empty() && !settings.custom_words.is_empty() {
        let words = settings
            .custom_words
            .iter()
            .map(|w| DictionaryWord {
                heard: w.clone(),
                written: w.clone(),
            })
            .collect();
        settings.dictionary_words = clean_words(words);
    }
    settings.kalima_dictionary_migrated = true;
    true
}

/// Trims, drops blanks and repeats.
pub fn clean_filler_words(words: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in words {
        let word = word.trim().to_string();
        if !word.is_empty() && !out.iter().any(|w| w.to_lowercase() == word.to_lowercase()) {
            out.push(word);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::get_default_settings;

    fn word(heard: &str, written: &str) -> DictionaryWord {
        DictionaryWord {
            heard: heard.to_string(),
            written: written.to_string(),
        }
    }

    fn snip(said: &str, written: &str) -> DictionarySnippet {
        DictionarySnippet {
            said: said.to_string(),
            written: written.to_string(),
        }
    }

    #[test]
    fn heard_words_are_written_the_users_way() {
        let words = [
            word("cal eema", "Kalima"),
            word("tory", "Tauri"),
            word("sunway", "Sunway University"),
        ];
        assert_eq!(
            apply_words("I built cal eema with tory.", &words, 0.18),
            "I built Kalima with Tauri."
        );
        // Spacing and case don't matter.
        assert_eq!(apply_words("Caleema is out", &words, 0.18), "Kalima is out");
        assert_eq!(
            apply_words("at Sunway, today", &words, 0.18),
            "at Sunway University, today"
        );
    }

    #[test]
    fn plain_words_match_close_spellings() {
        let words = [word("kubernetes", "Kubernetes"), word("tory", "Tory")];
        assert_eq!(
            apply_words("on kubernetis!", &words, 0.18),
            "on Kubernetes!"
        );
        assert_eq!(apply_words("on cabinets", &words, 0.18), "on cabinets");
        // "tory" is too short for fuzzy matching: "story" stays.
        assert_eq!(apply_words("a story", &words, 0.18), "a story");
    }

    #[test]
    fn heard_to_written_pairs_match_exactly() {
        let words = [
            word("Steven", "Stephen"),
            word("Peña", "Penya"),
            word("محمد", "Mohamed"),
        ];
        assert_eq!(
            apply_words("let's meet at seven", &words, 0.18),
            "let's meet at seven"
        );
        // Nor does the vocabulary pass before it, which knows "Stephen".
        assert_eq!(
            crate::audio_toolkit::apply_custom_words(
                "let's meet at seven",
                &["Stephen".to_string()],
                0.18
            ),
            "let's meet at seven"
        );
        assert_eq!(
            apply_words("ask steven, or STEVEN!", &words, 0.18),
            "ask Stephen, or Stephen!"
        );
        assert_eq!(apply_words("une peina", &words, 0.18), "une peina");
        assert_eq!(apply_words("con peña", &words, 0.18), "con Penya");
        // Written with its vowel marks, it is the same word.
        assert_eq!(apply_words("مع مُحَمَّد", &words, 0.18), "مع Mohamed");
    }

    #[test]
    fn snippets_leave_a_mark_not_their_text() {
        let snippets = [
            snip("sign off", "Thanks,\nSam"),
            snip("توقيعي", "مع التحية"),
        ];
        let marks = ["<0>".to_string(), "<1>".to_string()];
        assert_eq!(mark_snippets("Sign off.", &snippets, &marks), "<0>");
        assert_eq!(
            mark_snippets("See you, sign off.", &snippets, &marks),
            "See you, <0>."
        );
        assert_eq!(mark_snippets("توقيعي", &snippets, &marks), "<1>");
    }

    #[test]
    fn arabic_words_match_across_spelling_variants() {
        let words = [word("كلمه", "كلمة")];
        assert_eq!(
            apply_words("جربت كلمه اليوم", &words, 0.18),
            "جربت كلمة اليوم"
        );
        assert_eq!(
            apply_words("جربت كلمة، اليوم", &words, 0.18),
            "جربت كلمة، اليوم"
        );
    }

    #[test]
    fn same_spelling_words_are_left_to_the_model_hint() {
        let words = [word("Kalima", "Kalima")];
        assert_eq!(apply_words("kalima rocks", &words, 0.18), "kalima rocks");
        assert_eq!(written_words(&words), vec!["Kalima".to_string()]);
    }

    #[test]
    fn snippets_expand_whole_phrases_only() {
        let snippets = [
            snip("sign off", "Thanks,\nYousof"),
            snip("my address", "12 Example Street, Kuala Lumpur"),
        ];
        // Said on its own: just the text, without the transcript's full stop.
        assert_eq!(apply_snippets("Sign off.", &snippets), "Thanks,\nYousof");
        assert_eq!(apply_snippets("  sign-off  ", &snippets), "Thanks,\nYousof");
        // Inside a sentence: punctuation around it stays.
        assert_eq!(
            apply_snippets("Send it to my address, please.", &snippets),
            "Send it to 12 Example Street, Kuala Lumpur, please."
        );
        // Part of a word or only half the phrase: no.
        assert_eq!(apply_snippets("my addresses", &snippets), "my addresses");
        assert_eq!(apply_snippets("sign the form", &snippets), "sign the form");
    }

    #[test]
    fn arabic_snippets_expand() {
        let snippets = [snip("بسملة", "بسم الله الرحمن الرحيم")];
        assert_eq!(
            apply_snippets("بسملة.", &snippets),
            "بسم الله الرحمن الرحيم"
        );
        assert_eq!(
            apply_snippets("ابدأ بـ بسملة ثم اكتب", &snippets),
            "ابدأ بـ بسم الله الرحمن الرحيم ثم اكتب"
        );
        // Ta marbuta written as ha still matches.
        assert_eq!(apply_snippets("بسمله", &snippets), "بسم الله الرحمن الرحيم");
    }

    #[test]
    fn the_longest_snippet_wins() {
        let snippets = [
            snip("standup", "Yesterday:"),
            snip("standup notes", "Notes:"),
        ];
        assert_eq!(apply_snippets("standup notes", &snippets), "Notes:");
    }

    #[test]
    fn clean_words_fills_and_dedupes() {
        let words = clean_words(vec![
            word("  tory ", ""),
            word("", "Kalima"),
            word("", ""),
            word("Tory", "Tauri"),
        ]);
        assert_eq!(words, vec![word("tory", "Tauri"), word("Kalima", "Kalima")]);
    }

    #[test]
    fn import_reads_lines_csv_and_arrows() {
        let file = "\u{FEFF}heard,written\nKalima\n\"cal eema\",Kalima\ntory → Tauri\nyousef\tYousof\n# note\n\nكلمه،كلمة\n";
        assert_eq!(
            parse_import(file, DictionaryImportKind::Words),
            vec![
                ("Kalima".to_string(), "Kalima".to_string()),
                ("cal eema".to_string(), "Kalima".to_string()),
                ("tory".to_string(), "Tauri".to_string()),
                ("yousef".to_string(), "Yousof".to_string()),
                ("كلمه".to_string(), "كلمة".to_string()),
            ]
        );
    }

    #[test]
    fn import_snippets_need_both_sides() {
        let file =
            "sign off,Thanks\\nYousof\nlonely\nmy address,\"12 Example Street, Kuala Lumpur\"\n";
        assert_eq!(
            parse_import(file, DictionaryImportKind::Snippets),
            vec![
                ("sign off".to_string(), "Thanks\nYousof".to_string()),
                (
                    "my address".to_string(),
                    "12 Example Street, Kuala Lumpur".to_string()
                ),
            ]
        );
    }

    #[test]
    fn import_merges_and_counts_changes() {
        let mut settings = get_default_settings();
        set_words(&mut settings, vec![word("tory", "Tory")]);
        let added = merge_import(
            &mut settings,
            DictionaryImportKind::Words,
            vec![
                ("tory".to_string(), "Tauri".to_string()),
                ("Kalima".to_string(), "Kalima".to_string()),
            ],
        );
        assert_eq!(added, 2);
        assert_eq!(
            settings.custom_words,
            vec!["Tauri".to_string(), "Kalima".to_string()]
        );
    }

    #[test]
    fn migration_turns_custom_words_into_pairs_once() {
        let mut settings = get_default_settings();
        settings.kalima_dictionary_migrated = false;
        settings.custom_words = vec!["Handy".to_string(), "cjpais".to_string()];
        settings.custom_filler_words = None;
        assert!(migrate(&mut settings));
        assert_eq!(
            settings.dictionary_words,
            vec![word("Handy", "Handy"), word("cjpais", "cjpais")]
        );
        assert_eq!(settings.custom_filler_words, None);
        assert!(!migrate(&mut settings));
    }

    #[test]
    fn migration_replaces_the_old_seeded_override_with_language_aware_defaults() {
        let mut settings = get_default_settings();
        settings.kalima_dictionary_migrated = true;
        settings.custom_filler_words = Some(
            ["um", "uh", "er", "يعني", "اممم"]
                .map(String::from)
                .to_vec(),
        );

        assert!(migrate(&mut settings));
        assert_eq!(settings.custom_filler_words, None);
        assert!(!migrate(&mut settings));
    }

    #[test]
    fn migration_keeps_a_chosen_filler_list() {
        let mut settings = get_default_settings();
        settings.kalima_dictionary_migrated = false;
        settings.custom_filler_words = Some(vec![]);
        migrate(&mut settings);
        assert_eq!(settings.custom_filler_words, Some(vec![]));
    }

    #[test]
    fn the_prompt_names_each_written_word_once() {
        let words = vec![
            DictionaryWord {
                heard: "kubernetes".into(),
                written: "Kubernetes".into(),
            },
            DictionaryWord {
                heard: "k8s".into(),
                written: "Kubernetes".into(),
            },
            DictionaryWord {
                heard: "Kalima".into(),
                written: "Kalima".into(),
            },
        ];
        let hint = prompt_hint(&words).unwrap();
        assert_eq!(hint.matches("\"Kubernetes\"").count(), 1);
        assert!(hint.contains("\"Kalima\""));
        assert_eq!(prompt_hint(&[]), None);
    }
}
