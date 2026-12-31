//! Me: facts about you that Kalima writes when you hand them over.
//!
//! Say "here's my LinkedIn" and the link is written; say "I updated my
//! LinkedIn yesterday" and the words stay as said. Each item has its own
//! switch, and `personal_info_enabled` turns them all off.
//!
//! Values never reach a language model. Before a tidy-up, each insertion
//! becomes a placeholder (`⟦me:3⟧`); the model is told to keep it, and
//! Kalima fills in the value on this machine afterwards. If the model drops
//! or mangles a placeholder, the caller falls back to the untidied text.
//! Snippets travel the same way, numbered on from the last item.

use crate::dictionary::match_key;
use crate::screen_context::Writer;
use crate::settings::{get_settings, write_settings, AppSettings};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::AppHandle;

const OPEN: &str = "⟦me:";
const CLOSE: char = '⟧';

/// Longest cue looked at, in words.
const MAX_CUE_WORDS: usize = 6;

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum PersonalKind {
    Name,
    Email,
    Phone,
    Link,
    Handle,
    Address,
    Text,
}

/// One fact about the user.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Type)]
pub struct PersonalItem {
    pub id: String,
    pub kind: PersonalKind,
    /// Shown in the list ("LinkedIn").
    pub label: String,
    /// What Kalima writes.
    pub value: String,
    /// What you say for it. Empty means the defaults from the label.
    #[serde(default)]
    pub cues: Vec<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Styles may read it (name, role, company), to spell it and sign off.
    #[serde(default)]
    pub use_as_context: bool,
}

fn default_true() -> bool {
    true
}

/// The cues an item answers to: its own, or ones made from its label.
pub fn cues(item: &PersonalItem) -> Vec<String> {
    let own: Vec<String> = item
        .cues
        .iter()
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty())
        .collect();
    if !own.is_empty() {
        return own;
    }
    default_cues(item.kind, &item.label)
}

/// "my LinkedIn", "my LinkedIn link"; Arabic labels get Arabic forms.
pub fn default_cues(kind: PersonalKind, label: &str) -> Vec<String> {
    let label = label.trim();
    if label.is_empty() {
        return Vec::new();
    }
    if label.chars().any(is_arabic) {
        return vec![format!("{label} الخاص بي"), format!("{label} حقي")];
    }
    let lower = label.to_lowercase();
    // Said in lower case unless it is a name with capitals inside ("LinkedIn").
    let label: &str = if label.chars().skip(1).any(char::is_uppercase) {
        label
    } else {
        &lower
    };
    let mut out = vec![format!("my {label}")];
    let extra: &[&str] = match kind {
        PersonalKind::Link => &["link", "profile"],
        PersonalKind::Email => &["address"],
        PersonalKind::Phone => &["number"],
        PersonalKind::Handle => &["handle"],
        PersonalKind::Name => &[],
        PersonalKind::Address => &["address"],
        PersonalKind::Text => &[],
    };
    for word in extra {
        if !lower.ends_with(word) {
            out.push(format!("my {label} {word}"));
        }
    }
    if kind == PersonalKind::Name && !lower.contains("name") {
        out.push("my full name".into());
    }
    out
}

fn is_arabic(c: char) -> bool {
    matches!(c, '\u{0600}'..='\u{06FF}' | '\u{0750}'..='\u{077F}' | '\u{08A0}'..='\u{08FF}')
}

/// How insertions come out. (`Values` is for callers with no model step.)
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// The value itself (no model runs).
    Values,
    /// A placeholder the model must keep (`⟦me:N⟧`).
    Placeholders,
}

struct Token {
    start: usize,
    end: usize,
    key: String,
    /// The token ends a sentence (". ! ? ؟" after its last letter).
    ends_sentence: bool,
    /// The sentence it ends is a question.
    asks: bool,
    /// The token ends with ":" (a label, "Contact: my email").
    ends_label: bool,
    /// The token ends with a comma (a list goes on).
    ends_comma: bool,
}

fn tokens(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    let push = |out: &mut Vec<Token>, s: usize, e: usize| {
        let raw = &text[s..e];
        let tail: String = raw
            .chars()
            .rev()
            .take_while(|c| !c.is_alphanumeric())
            .collect();
        out.push(Token {
            start: s,
            end: e,
            key: match_key(raw),
            ends_sentence: tail
                .chars()
                .any(|c| matches!(c, '.' | '!' | '?' | '؟' | '।' | '。' | '！' | '？')),
            asks: tail.contains(['?', '؟', '？']),
            ends_label: tail.contains(':'),
            ends_comma: tail.contains(',') || tail.contains('،'),
        });
    };
    for (i, c) in text.char_indices() {
        match (c.is_whitespace(), start) {
            (false, None) => start = Some(i),
            (true, Some(s)) => {
                push(&mut out, s, i);
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        push(&mut out, s, text.len());
    }
    out
}

/// Words right before a cue that mean "I am giving you this".
const GIVE_ONE: &[&str] = &["heres", "هذا", "هذه", "هاي", "اليك", "تفضل"];
/// Verbs that hand something over only as an instruction, at the start of a
/// sentence: "Send my email", not "Did you send my email?".
const TELL: &[&str] = &[
    "add",
    "insert",
    "paste",
    "include",
    "send",
    "sending",
    "share",
    "sharing",
    "attach",
    "attaching",
    "attached",
    "ارسل",
    "ارسلي",
    "ابعت",
    "شارك",
    "ارفق",
    "اضف",
    "ادخل",
];
/// Words that may stand before an instruction ("Okay, please send my email").
const TELL_LEADS: &[&str] = &[
    "please", "just", "and", "then", "now", "also", "so", "ok", "okay", "um", "uh", "من", "فضلك",
    "لو", "سمحت", "رجاء", "ثم", "طيب",
];
const GIVE_TWO: &[[&str; 2]] = &[
    ["here", "is"],
    ["here", "are"],
    ["this", "is"],
    ["me", "at"],
    ["me", "on"],
    ["me", "via"],
    ["is", "at"],
];
/// Words that may follow an insertion in the same sentence.
const CONTINUE_OK: &[&str] = &[
    "and", "or", "if", "so", "for", "to", "please", "thanks", "thank", "when", "in", "on", "too",
    "as", "but", "then", "anytime", "اذا", "لو", "عشان", "لكي", "او", "شكرا",
];

/// Words that chain a second item onto one just handed over ("and my email").
const CHAIN: &[&str] = &["and", "or", "plus", "also", "او"];

/// Words that, shortly before a cue, mean "do not hand it over".
const NEGATIONS: &[&str] = &[
    "not", "never", "dont", "doesnt", "didnt", "wont", "cant", "shouldnt", "no", "without", "stop",
    "لا", "ما", "مش", "بدون", "لن", "لم",
];
/// How many words back a negation still counts ("don't ever send my email").
const NEGATION_REACH: usize = 3;

/// Whether `span` (token indices `i..i+n`) is being handed over.
/// `prev_insert_end` is the last token of the previous insertion, if any.
fn is_giving(toks: &[Token], i: usize, n: usize, prev_insert_end: Option<usize>) -> bool {
    let last = i + n - 1;
    // "Never share my address", "don't send my email".
    let mut back = i;
    while back > 0 && i - back < NEGATION_REACH && !toks[back - 1].ends_sentence {
        back -= 1;
        if NEGATIONS.contains(&toks[back].key.as_str()) {
            return false;
        }
    }
    // The sentence around the cue.
    let starts_sentence = i == 0 || toks[i - 1].ends_sentence;
    let ends_sentence = toks[last].ends_sentence || last + 1 == toks.len();

    // What follows must not carry the phrase on ("my LinkedIn post").
    if !ends_sentence {
        let next = &toks[last + 1].key;
        let ok = CONTINUE_OK.contains(&next.as_str()) || next.starts_with('و');
        if !ok && !toks[last].ends_label && !toks[last].ends_comma {
            return false;
        }
    }

    // The cue is a sentence of its own ("My LinkedIn.").
    if starts_sentence && ends_sentence {
        return true;
    }
    if starts_sentence {
        return false;
    }
    let prev = &toks[i - 1];
    if prev.ends_label {
        return true;
    }
    // "my LinkedIn and my email", "my LinkedIn, my email".
    if prev_insert_end == Some(i - 1) {
        return true;
    }
    if i >= 2 && prev_insert_end == Some(i - 2) && CHAIN.contains(&prev.key.as_str()) {
        return true;
    }
    if GIVE_ONE.contains(&prev.key.as_str()) || is_told(toks, i - 1) {
        return true;
    }
    if i >= 2 && !toks[i - 2].ends_sentence {
        let pair = [toks[i - 2].key.as_str(), prev.key.as_str()];
        if GIVE_TWO.iter().any(|g| g[0] == pair[0] && g[1] == pair[1]) {
            return true;
        }
    }
    false
}

/// Whether token `at` opens its sentence as an instruction: nothing before it
/// but a "please" or the like, and the sentence is no question.
fn is_told(toks: &[Token], at: usize) -> bool {
    if !TELL.contains(&toks[at].key.as_str()) {
        return false;
    }
    let mut back = at;
    while back > 0 && !toks[back - 1].ends_sentence {
        back -= 1;
        if !TELL_LEADS.contains(&toks[back].key.as_str()) {
            return false;
        }
    }
    !toks[at..]
        .iter()
        .find(|t| t.ends_sentence)
        .is_some_and(|t| t.asks)
}

struct Cue {
    item: usize,
    joined: String,
    words: usize,
}

fn active_cues(settings: &AppSettings) -> Vec<Cue> {
    if !settings.personal_info_enabled {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (idx, item) in settings.personal_items.iter().enumerate() {
        if !item.enabled || item.value.trim().is_empty() {
            continue;
        }
        for cue in cues(item) {
            let keys: Vec<String> = cue
                .split_whitespace()
                .map(match_key)
                .filter(|k| !k.is_empty())
                .collect();
            if keys.is_empty() || keys.len() > MAX_CUE_WORDS {
                continue;
            }
            out.push(Cue {
                item: idx,
                words: keys.len(),
                joined: keys.concat(),
            });
        }
    }
    // Longest first, so "my work email" wins over "my email".
    out.sort_by(|a, b| b.words.cmp(&a.words));
    out
}

/// Writes each handed-over item, as its value or as a placeholder.
pub fn expand(settings: &AppSettings, text: &str, mode: Mode) -> String {
    let cues = active_cues(settings);
    if cues.is_empty() || text.trim().is_empty() {
        return text.to_string();
    }
    let toks = tokens(text);
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0;
    let mut i = 0;
    let mut prev_insert_end: Option<usize> = None;
    while i < toks.len() {
        let mut found: Option<(usize, usize)> = None;
        for cue in &cues {
            let n = cue.words;
            if i + n > toks.len() {
                continue;
            }
            let span = &toks[i..i + n];
            if span.iter().any(|t| t.key.is_empty()) {
                continue;
            }
            let joined: String = span.iter().map(|t| t.key.as_str()).collect();
            if joined == cue.joined && is_giving(&toks, i, n, prev_insert_end) {
                found = Some((n, cue.item));
                break;
            }
        }
        match found {
            Some((n, item)) => {
                let first = &toks[i];
                let last = &toks[i + n - 1];
                let (before, _) = edges(&text[first.start..first.end]);
                let (_, after) = edges(&text[last.start..last.end]);
                out.push_str(&text[cursor..first.start]);
                out.push_str(before);
                match mode {
                    Mode::Values => out.push_str(settings.personal_items[item].value.trim()),
                    Mode::Placeholders => out.push_str(&placeholder(item)),
                }
                out.push_str(after);
                cursor = last.end;
                prev_insert_end = Some(i + n - 1);
                i += n;
            }
            None => i += 1,
        }
    }
    out.push_str(&text[cursor..]);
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

fn placeholder(item: usize) -> String {
    format!("{OPEN}{item}{CLOSE}")
}

/// A dictation with its snippets and details as placeholders, and which ones
/// it holds, in order. This is all a tidy-up model sees.
pub fn mark(settings: &AppSettings, transcription: &str) -> (String, Vec<usize>) {
    let worded = crate::dictionary::apply_words(
        transcription,
        &settings.dictionary_words,
        settings.word_correction_threshold,
    );
    let first = settings.personal_items.len();
    let marks: Vec<String> = (0..settings.dictionary_snippets.len())
        .map(|n| placeholder(first + n))
        .collect();
    let worded = crate::dictionary::mark_snippets(&worded, &settings.dictionary_snippets, &marks);
    let text = expand(settings, &worded, Mode::Placeholders);
    let inserted = placeholders_in(&text);
    (text, inserted)
}

/// The placeholders a text holds, in order.
pub fn placeholders_in(text: &str) -> Vec<usize> {
    pieces(text)
        .map(|pieces| pieces.iter().filter_map(|(_, slot)| *slot).collect())
        .unwrap_or_default()
}

/// The placeholders a text opens and closes with.
pub fn placeholders_at_ends(text: &str) -> (Option<usize>, Option<usize>) {
    let Some(pieces) = pieces(text) else {
        return (None, None);
    };
    let silent = |said: &str| !said.contains(char::is_alphanumeric);
    let opening = pieces.first().filter(|(said, _)| silent(said));
    let closing = match pieces.as_slice() {
        [.., (_, slot), (after, None)] if silent(after) => *slot,
        _ => None,
    };
    (opening.and_then(|(_, slot)| *slot), closing)
}

/// What a placeholder stands for: one of Me's items, or a snippet.
pub fn value_of(settings: &AppSettings, slot: usize) -> Option<&str> {
    match settings.personal_items.get(slot) {
        Some(item) => Some(item.value.trim()),
        None => settings
            .dictionary_snippets
            .get(slot - settings.personal_items.len())
            .map(|s| s.written.as_str()),
    }
}

/// The text cut at its placeholders: each piece, then the placeholder after
/// it (none after the last). `None` if one is malformed.
fn pieces(text: &str) -> Option<Vec<(&str, Option<usize>)>> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(OPEN) {
        let after = &rest[at + OPEN.len()..];
        let end = after.find(CLOSE)?;
        out.push((&rest[..at], Some(after[..end].parse().ok()?)));
        rest = &after[end + CLOSE.len_utf8()..];
    }
    out.push((rest, None));
    Some(out)
}

/// Whether the text is nothing but placeholders: no words left to tidy.
pub fn only_placeholders(text: &str) -> bool {
    pieces(text).is_some_and(|pieces| {
        pieces.len() > 1
            && pieces
                .iter()
                .all(|(said, _)| !said.contains(char::is_alphanumeric))
    })
}

/// Puts a placeholder the text ends with in a paragraph of its own, without
/// a full stop after it (a snippet that signs off an email).
pub fn set_last_apart(text: &str, slot: usize) -> String {
    let mark = placeholder(slot);
    match text
        .trim_end()
        .trim_end_matches(['.', ',', '،', '。'])
        .strip_suffix(mark.as_str())
    {
        Some(before) if !before.trim().is_empty() => {
            [before.trim_end(), "\n\n", mark.as_str()].concat()
        }
        _ => text.to_string(),
    }
}

/// Replaces each placeholder with its value. `None` when the text does not
/// hold exactly the placeholders `inserted` expects (the model changed one):
/// the caller then uses the untidied text instead.
pub fn fill(settings: &AppSettings, text: &str, inserted: &[usize]) -> Option<String> {
    let mut left = inserted.to_vec();
    let mut out = String::with_capacity(text.len());
    // In one pass, so a value that looks like a placeholder stays as written.
    for (said, slot) in pieces(text)? {
        // A value that ends its own sentence needs no second full stop.
        let doubled = said.starts_with(['.', '。'])
            && !said.starts_with("..")
            && out.ends_with(['.', '!', '?', '؟', '。', '！', '？', '।']);
        out.push_str(if doubled {
            &said[said.chars().next().map_or(0, char::len_utf8)..]
        } else {
            said
        });
        if let Some(slot) = slot {
            left.swap_remove(left.iter().position(|s| *s == slot)?);
            out.push_str(value_of(settings, slot)?);
        }
    }
    left.is_empty().then_some(out)
}

/// The prompt line that tells the model to keep placeholders, when any.
pub fn placeholder_rule(inserted: &[usize]) -> Option<String> {
    (!inserted.is_empty()).then(|| {
        "The text contains placeholders such as ⟦me:0⟧. Keep every placeholder exactly as written, once each, in the same place in the sentence. Do not translate, explain or remove them.".to_string()
    })
}

/// Whether the tidy-up model runs on this machine (Apple Intelligence, or
/// a server on localhost). Only then may it read details marked for styles.
pub fn tidy_is_on_device(settings: &AppSettings) -> bool {
    if settings.post_process_provider_id == crate::settings::APPLE_INTELLIGENCE_PROVIDER_ID {
        return true;
    }
    settings.active_post_process_provider().is_some_and(|p| {
        // Asked for here, but answered on Ollama's servers.
        let model = settings.post_process_models.get(&p.id);
        if model.is_some_and(|m| crate::local_llm::runs_elsewhere(m)) {
            return false;
        }
        let url = p.base_url.trim().to_lowercase();
        let host = url
            .split("://")
            .nth(1)
            .unwrap_or(&url)
            .split(['/', '?'])
            .next()
            .unwrap_or("");
        let host = host.rsplit_once('@').map_or(host, |(_, h)| h);
        let host = if host.starts_with('[') {
            host.split(']').next().map_or(host, |h| &h[1..])
        } else {
            host.split(':').next().unwrap_or(host)
        };
        matches!(host, "localhost" | "127.0.0.1" | "::1") || host.ends_with(".localhost")
    })
}

/// What styles may know about the speaker: the items marked for it. Never
/// for a model that runs off this machine.
pub fn context_line(settings: &AppSettings) -> Option<String> {
    if !settings.personal_info_enabled || !tidy_is_on_device(settings) {
        return None;
    }
    let facts: Vec<String> = settings
        .personal_items
        .iter()
        .filter(|i| i.enabled && i.use_as_context && !i.value.trim().is_empty())
        .map(|i| format!("{}: {}", i.label.trim(), i.value.trim()))
        .collect();
    (!facts.is_empty()).then(|| {
        format!(
            "About the speaker, only to spell their details right and to sign off: {}. Never add these details unless the speaker says them.",
            facts.join("; ")
        )
    })
}

/// Who signs emails: the first name of a Name item marked for styles, nobody
/// when Me is off or its Name isn't marked, and the computer's account while
/// Me has no Name at all. Kalima adds it after the rewrite, so it holds for a
/// cloud model too, which never sees it.
pub fn sign_off(settings: &AppSettings) -> Writer {
    if !settings.personal_info_enabled {
        return Writer::Nobody;
    }
    let mut names = settings
        .personal_items
        .iter()
        .filter(|i| i.kind == PersonalKind::Name && !i.value.trim().is_empty())
        .peekable();
    if names.peek().is_none() {
        return Writer::Account;
    }
    names
        .find(|i| i.enabled && i.use_as_context)
        .and_then(|i| i.value.split_whitespace().next())
        .map_or(Writer::Nobody, |name| Writer::Named(name.to_string()))
}

/// Trims items, drops ones with no label, and gives each an id.
pub fn clean_items(items: Vec<PersonalItem>) -> Vec<PersonalItem> {
    let mut out: Vec<PersonalItem> = Vec::new();
    for (n, mut item) in items.into_iter().enumerate() {
        item.label = item.label.trim().to_string();
        item.value = item.value.trim().to_string();
        item.cues = item
            .cues
            .into_iter()
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty())
            .collect();
        if item.label.is_empty() {
            continue;
        }
        if item.id.trim().is_empty() || out.iter().any(|o| o.id == item.id) {
            item.id = format!("me-{n}-{}", match_key(&item.label));
        }
        out.push(item);
    }
    out
}

/// Replaces the list of personal items (Dictionary › Me).
#[tauri::command]
#[specta::specta]
pub fn set_personal_items(app: AppHandle, items: Vec<PersonalItem>) -> Result<(), String> {
    let mut settings = get_settings(&app);
    settings.personal_items = clean_items(items);
    write_settings(&app, settings);
    Ok(())
}

/// The main switch: off, nothing is written and styles learn nothing.
#[tauri::command]
#[specta::specta]
pub fn set_personal_info_enabled(app: AppHandle, enabled: bool) -> Result<(), String> {
    let mut settings = get_settings(&app);
    settings.personal_info_enabled = enabled;
    write_settings(&app, settings);
    Ok(())
}

/// What you can say for an item before you set your own cues.
#[tauri::command]
#[specta::specta]
pub fn personal_default_cues(kind: PersonalKind, label: String) -> Vec<String> {
    default_cues(kind, &label)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(kind: PersonalKind, label: &str, value: &str) -> PersonalItem {
        PersonalItem {
            id: label.to_lowercase(),
            kind,
            label: label.into(),
            value: value.into(),
            cues: Vec::new(),
            enabled: true,
            use_as_context: false,
        }
    }

    fn settings() -> AppSettings {
        let mut s = crate::settings::get_default_settings();
        s.personal_info_enabled = true;
        s.personal_items = vec![
            item(
                PersonalKind::Link,
                "LinkedIn",
                "https://linkedin.com/in/sam",
            ),
            item(PersonalKind::Email, "email", "sam@example.com"),
            item(PersonalKind::Email, "work email", "sam@work.example"),
            item(PersonalKind::Phone, "phone", "+44 20 7946 0000"),
        ];
        s
    }

    fn values(text: &str) -> String {
        expand(&settings(), text, Mode::Values)
    }

    #[test]
    fn inserts_when_handed_over() {
        assert_eq!(
            values("Here's my LinkedIn."),
            "Here's https://linkedin.com/in/sam."
        );
        assert_eq!(
            values("here is my LinkedIn link"),
            "here is https://linkedin.com/in/sam"
        );
        assert_eq!(values("My email."), "sam@example.com.");
        assert_eq!(values("my email"), "sam@example.com");
        assert_eq!(
            values("You can reach me at my phone number if that's easier."),
            "You can reach me at +44 20 7946 0000 if that's easier."
        );
        assert_eq!(values("Contact: my email"), "Contact: sam@example.com");
        assert_eq!(values("insert my email"), "insert sam@example.com");
    }

    #[test]
    fn leaves_mentions_alone() {
        for said in [
            "I updated my LinkedIn yesterday.",
            "Did you see my LinkedIn post?",
            "Here's my LinkedIn post from Monday.",
            "My email is full again.",
            "Check my email later",
            "Never share my address.",
            "Don't send my email.",
            "Please don't ever paste my phone number.",
            "لا ترسل البريد الخاص بي",
        ] {
            assert_eq!(values(said), said, "{said}");
        }
    }

    #[test]
    fn a_mention_is_not_an_instruction() {
        for said in [
            "I'll use my phone.",
            "Use my work email",
            "Did you send my email?",
            "I'll send my email.",
            "Can you share my LinkedIn?",
            "Send my email?",
            "I attached my LinkedIn.",
            "We should include my phone.",
            "They added everything, including my email.",
        ] {
            assert_eq!(values(said), said, "{said}");
        }
        assert_eq!(values("Send my email."), "Send sam@example.com.");
        assert_eq!(
            values("Hello there. Okay, please share my LinkedIn."),
            "Hello there. Okay, please share https://linkedin.com/in/sam."
        );
        assert_eq!(
            values("Attach my LinkedIn and my email."),
            "Attach https://linkedin.com/in/sam and sam@example.com."
        );
    }

    #[test]
    fn arabic_instructions_get_the_same_care() {
        let mut s = settings();
        s.personal_items = vec![item(PersonalKind::Email, "ايميل", "sam@example.com")];
        s.personal_items[0].cues = vec!["ايميلي".into()];
        let values = |text: &str| expand(&s, text, Mode::Values);
        for said in [
            "هل يمكنك ان ارسل ايميلي؟",
            "احمد ارسل ايميلي.",
            "ارسل ايميلي؟",
        ] {
            assert_eq!(values(said), said, "{said}");
        }
        assert_eq!(values("أرسل ايميلي."), "أرسل sam@example.com.");
        assert_eq!(
            values("من فضلك أرسل ايميلي."),
            "من فضلك أرسل sam@example.com."
        );
        assert_eq!(values("هذا ايميلي."), "هذا sam@example.com.");
    }

    #[test]
    fn a_cue_in_any_language_works_on_its_own_or_after_a_colon() {
        let mut s = settings();
        s.personal_items[1].cues = vec!["meine E-Mail".into(), "मेरा ईमेल".into()];
        let values = |text: &str| expand(&s, text, Mode::Values);
        assert_eq!(values("Meine E-Mail."), "sam@example.com.");
        assert_eq!(values("Kontakt: meine E-Mail"), "Kontakt: sam@example.com");
        assert_eq!(values("मेरा ईमेल।"), "sam@example.com।");
        let said = "Hast du meine E-Mail gesendet?";
        assert_eq!(values(said), said);
    }

    #[test]
    fn several_in_one_sentence_and_longest_cue_wins() {
        assert_eq!(
            values("Here's my LinkedIn and my email."),
            "Here's https://linkedin.com/in/sam and sam@example.com."
        );
        assert_eq!(
            values("Here's my LinkedIn, my email and my phone."),
            "Here's https://linkedin.com/in/sam, sam@example.com and +44 20 7946 0000."
        );
        assert_eq!(
            values("I love my LinkedIn and my email."),
            "I love my LinkedIn and my email."
        );
        assert_eq!(
            values("Send it to my work email."),
            "Send it to my work email."
        );
        assert_eq!(values("Add my work email."), "Add sam@work.example.");
    }

    #[test]
    fn switches_turn_items_off() {
        let mut s = settings();
        s.personal_items[0].enabled = false;
        assert_eq!(
            expand(&s, "Here's my LinkedIn.", Mode::Values),
            "Here's my LinkedIn."
        );
        let mut s = settings();
        s.personal_info_enabled = false;
        assert_eq!(
            expand(&s, "Here's my email.", Mode::Values),
            "Here's my email."
        );
    }

    #[test]
    fn placeholders_round_trip() {
        let s = settings();
        let (text, inserted) = mark(&s, "Here's my LinkedIn. My email.");
        assert_eq!(text, "Here's ⟦me:0⟧. ⟦me:1⟧.");
        assert_eq!(inserted, vec![0, 1]);
        // A model that kept them.
        let tidied = "Here is ⟦me:0⟧. ⟦me:1⟧.";
        assert_eq!(
            fill(&s, tidied, &inserted).as_deref(),
            Some("Here is https://linkedin.com/in/sam. sam@example.com.")
        );
        // A model that dropped or changed one.
        assert_eq!(fill(&s, "Here is my LinkedIn. ⟦me:1⟧.", &inserted), None);
        assert_eq!(fill(&s, "Here is ⟦me:0⟧ ⟦me:0⟧. ⟦me:1⟧.", &inserted), None);
        assert_eq!(fill(&s, "⟦me:7⟧", &[]), None);
        assert_eq!(fill(&s, "⟦me:7⟧", &[7]), None);
        assert_eq!(fill(&s, "⟦me:x⟧", &[]), None);
        assert_eq!(fill(&s, "plain", &[]).as_deref(), Some("plain"));
    }

    fn with_snippets() -> AppSettings {
        let mut s = settings();
        s.dictionary_snippets = [
            ("sign off", "Thanks,\nSam"),
            ("bank details", "IBAN  gb00 – my email, ⟦me:0⟧"),
            ("عنواني", "12 شارع النيل"),
        ]
        .map(|(said, written)| crate::dictionary::DictionarySnippet {
            said: said.into(),
            written: written.into(),
        })
        .to_vec();
        s
    }

    #[test]
    fn snippets_travel_as_placeholders_and_come_back_exactly() {
        let mut s = with_snippets();
        let (text, inserted) = mark(&s, "Here's my email. Um, bank details, thanks.");
        assert_eq!(text, "Here's ⟦me:1⟧. Um, ⟦me:5⟧, thanks.");
        assert_eq!(inserted, vec![1, 5]);
        // Nothing inside a snippet is read as a cue or a placeholder.
        assert_eq!(
            fill(&s, "Here's ⟦me:1⟧. ⟦me:5⟧, thanks.", &inserted).as_deref(),
            Some("Here's sam@example.com. IBAN  gb00 – my email, ⟦me:0⟧, thanks.")
        );
        // They have nothing to do with Me's switch.
        s.personal_info_enabled = false;
        let (text, inserted) = mark(&s, "أسكن في عنواني");
        assert_eq!(text, "أسكن في ⟦me:6⟧");
        assert_eq!(
            fill(&s, &text, &inserted).as_deref(),
            Some("أسكن في 12 شارع النيل")
        );
    }

    #[test]
    fn a_snippet_on_its_own_has_nothing_to_tidy() {
        let s = with_snippets();
        let (text, inserted) = mark(&s, "Sign off.");
        assert!(only_placeholders(&text));
        assert_eq!(fill(&s, &text, &inserted).as_deref(), Some("Thanks,\nSam"));
        assert!(!only_placeholders(&mark(&s, "See you, sign off.").0));
        assert!(!only_placeholders("Hello"));
        assert!(!only_placeholders(""));
    }

    #[test]
    fn a_text_knows_what_it_opens_and_closes_with() {
        assert_eq!(placeholders_at_ends("⟦me:4⟧, see you."), (Some(4), None));
        assert_eq!(placeholders_at_ends("See you. ⟦me:4⟧."), (None, Some(4)));
        assert_eq!(placeholders_at_ends("Hi ⟦me:4⟧ there"), (None, None));
        assert_eq!(placeholders_at_ends("Hi there"), (None, None));
    }

    #[test]
    fn a_snippet_that_ends_its_sentence_gets_no_second_full_stop() {
        let mut s = with_snippets();
        s.dictionary_snippets[0].written = "Talk soon!".into();
        assert_eq!(
            fill(&s, "Bye. ⟦me:4⟧. Then", &[4]).as_deref(),
            Some("Bye. Talk soon! Then")
        );
    }

    #[test]
    fn a_closing_snippet_gets_its_own_paragraph() {
        assert_eq!(set_last_apart("See you. ⟦me:4⟧.", 4), "See you.\n\n⟦me:4⟧");
        assert_eq!(set_last_apart("⟦me:4⟧", 4), "⟦me:4⟧");
        assert_eq!(set_last_apart("⟦me:4⟧ then", 4), "⟦me:4⟧ then");
    }

    #[test]
    fn arabic_cues() {
        let mut s = settings();
        s.personal_items = vec![item(
            PersonalKind::Link,
            "لينكدإن",
            "https://linkedin.com/in/sam",
        )];
        assert_eq!(
            expand(&s, "هذا لينكدإن الخاص بي", Mode::Values),
            "هذا https://linkedin.com/in/sam"
        );
        assert_eq!(
            expand(&s, "حدثت لينكدإن الخاص بي امس", Mode::Values),
            "حدثت لينكدإن الخاص بي امس"
        );
    }

    #[test]
    fn default_cues_read_naturally() {
        assert_eq!(
            default_cues(PersonalKind::Link, "LinkedIn"),
            vec!["my LinkedIn", "my LinkedIn link", "my LinkedIn profile"]
        );
        assert_eq!(
            default_cues(PersonalKind::Email, "email address"),
            vec!["my email address"]
        );
        assert_eq!(
            default_cues(PersonalKind::Phone, "Phone"),
            vec!["my phone", "my phone number"]
        );
        assert_eq!(
            default_cues(PersonalKind::Email, "Work email"),
            vec!["my work email", "my work email address"]
        );
    }

    #[test]
    fn context_and_sign_off_only_when_marked() {
        let mut s = settings();
        s.post_process_provider_id = crate::settings::APPLE_INTELLIGENCE_PROVIDER_ID.into();
        assert_eq!(context_line(&s), None);
        s.personal_items.push(PersonalItem {
            use_as_context: true,
            ..item(PersonalKind::Name, "Name", "Sam Carter")
        });
        assert!(context_line(&s).unwrap().contains("Name: Sam Carter"));
        s.personal_info_enabled = false;
        assert_eq!(context_line(&s), None);
    }

    #[test]
    fn emails_are_signed_only_when_me_allows_it() {
        // On this device and with a cloud model alike: the name is added here.
        for provider in [crate::settings::APPLE_INTELLIGENCE_PROVIDER_ID, "groq"] {
            let mut s = settings();
            s.post_process_provider_id = provider.into();
            assert_eq!(sign_off(&s), Writer::Account);
            s.personal_items
                .push(item(PersonalKind::Name, "Name", "Sam Carter"));
            assert_eq!(sign_off(&s), Writer::Nobody, "not marked for styles");
            s.personal_items.last_mut().unwrap().use_as_context = true;
            assert_eq!(sign_off(&s), Writer::Named("Sam".into()));
            s.personal_items.last_mut().unwrap().enabled = false;
            assert_eq!(sign_off(&s), Writer::Nobody, "switched off");
            s.personal_items.last_mut().unwrap().enabled = true;
            s.personal_info_enabled = false;
            assert_eq!(sign_off(&s), Writer::Nobody, "Me is off");
        }
    }

    #[test]
    fn details_never_go_to_an_off_device_model() {
        let mut s = settings();
        s.personal_items.push(PersonalItem {
            use_as_context: true,
            ..item(PersonalKind::Name, "Name", "Sam Carter")
        });
        s.post_process_provider_id = "groq".into();
        assert!(!tidy_is_on_device(&s));
        assert_eq!(context_line(&s), None);
        s.post_process_provider_id = "custom".into();
        for (url, local) in [
            ("http://localhost:11434/v1", true),
            ("http://127.0.0.1:8080/v1", true),
            ("http://[::1]:8080/v1", true),
            ("https://localhost.evil.example/v1", false),
            ("https://user@api.example.com/v1", false),
        ] {
            if let Some(p) = s
                .post_process_providers
                .iter_mut()
                .find(|p| p.id == "custom")
            {
                p.base_url = url.into();
            }
            assert_eq!(tidy_is_on_device(&s), local, "{url}");
            assert_eq!(crate::screen_context::on_device(&s), local, "{url}");
        }
        // Asked for here, answered on Ollama's servers.
        if let Some(p) = s
            .post_process_providers
            .iter_mut()
            .find(|p| p.id == "custom")
        {
            p.base_url = "http://localhost:11434/v1".into();
        }
        for (model, local) in [("gpt-oss:120b-cloud", false), ("qwen2.5:3b", true)] {
            s.post_process_models.insert("custom".into(), model.into());
            assert_eq!(tidy_is_on_device(&s), local, "{model}");
            assert_eq!(crate::screen_context::on_device(&s), local, "{model}");
            let tidy = crate::home::Tidy::from_settings(&s).expect("a provider");
            assert_eq!(tidy.cloud, !local, "{model}");
        }
    }

    #[test]
    fn clean_items_trims_and_dedupes_ids() {
        let items = clean_items(vec![
            item(PersonalKind::Email, "  email ", " a@b.c "),
            item(PersonalKind::Email, "", "x"),
            item(PersonalKind::Email, "email", "d@e.f"),
        ]);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].label, "email");
        assert_eq!(items[0].value, "a@b.c");
        assert_ne!(items[0].id, items[1].id);
    }

    #[test]
    fn address_default_cues_add_address_when_missing() {
        assert_eq!(
            default_cues(PersonalKind::Address, "Home"),
            vec!["my home", "my home address"]
        );
        assert_eq!(
            default_cues(PersonalKind::Address, "Address"),
            vec!["my address"]
        );
    }
}
