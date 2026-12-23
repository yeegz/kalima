//! "Remove the bell, no actually keep it": what someone settled on, out of
//! what they said on the way there.
//!
//! Plain rules do what they can be sure of. What is left is offered to a
//! model as a small job of its own, and its answer only counts when all it
//! did was take words out (`only_took_back`). A correction nobody can settle
//! stays as it was said, for the reader to see: never a guess.

use crate::clauses::{self, bare};
use crate::spoken_fixes;

/// How sure the words are that something is being taken back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sure {
    /// "No wait": what comes next replaces what came before.
    Yes,
    /// "Scratch that": the whole of what came before goes.
    Whole,
    /// "Actually", "wait": only if the two are about the same thing.
    Maybe,
}

/// Words that take something back. The longest that fits is meant.
const MARKERS: &[(&str, Sure)] = &[
    ("no actually", Sure::Yes),
    ("actually no", Sure::Yes),
    ("no wait", Sure::Yes),
    ("wait no", Sure::Yes),
    ("no no", Sure::Yes),
    ("no sorry", Sure::Yes),
    ("sorry no", Sure::Yes),
    ("wait sorry", Sure::Yes),
    ("well no", Sure::Yes),
    ("well actually", Sure::Yes),
    ("no hold on", Sure::Yes),
    ("hold on no", Sure::Yes),
    ("no i mean", Sure::Yes),
    ("no i meant", Sure::Yes),
    ("sorry i mean", Sure::Yes),
    ("sorry i meant", Sure::Yes),
    ("i meant to say", Sure::Yes),
    ("i meant", Sure::Yes),
    ("what i meant was", Sure::Yes),
    ("what i meant is", Sure::Yes),
    ("what i mean is", Sure::Maybe),
    ("i mean", Sure::Maybe),
    ("or rather", Sure::Yes),
    ("wait instead", Sure::Yes),
    ("wait actually", Sure::Yes),
    ("actually wait", Sure::Yes),
    ("actually instead", Sure::Yes),
    ("rather than doing that", Sure::Yes),
    ("rather than that", Sure::Yes),
    ("instead of doing that", Sure::Yes),
    ("instead of that", Sure::Yes),
    ("on second thought", Sure::Yes),
    ("on second thoughts", Sure::Yes),
    ("changed my mind", Sure::Yes),
    ("i changed my mind", Sure::Yes),
    ("ive changed my mind", Sure::Yes),
    ("let me rephrase", Sure::Yes),
    ("let me rephrase that", Sure::Yes),
    ("correction", Sure::Maybe),
    ("scratch that", Sure::Whole),
    ("strike that", Sure::Whole),
    ("forget that", Sure::Whole),
    ("forget it", Sure::Whole),
    ("forget what i said", Sure::Whole),
    ("ignore that", Sure::Whole),
    ("never mind that", Sure::Whole),
    ("no", Sure::Maybe),
    ("actually", Sure::Maybe),
    ("wait", Sure::Maybe),
    ("sorry", Sure::Maybe),
    // Arabic, as `spoken_fixes::plain` writes it.
    ("لا قصدي", Sure::Yes),
    ("لا اقصد", Sure::Yes),
    ("لا اسف", Sure::Yes),
    ("لا استني", Sure::Yes),
    ("لا لا قصدي", Sure::Yes),
    ("لا لا", Sure::Yes),
    ("لا بل", Sure::Yes),
    ("يعني لا", Sure::Yes),
    ("اقصد", Sure::Yes),
    ("قصدي", Sure::Yes),
    // Spanish, Portuguese, French, Italian, German, Dutch.
    ("no espera", Sure::Yes),
    ("espera no", Sure::Yes),
    ("no perdón", Sure::Yes),
    ("no perdona", Sure::Yes),
    ("no hang on", Sure::Yes),
    ("hang on no", Sure::Yes),
    ("hang on", Sure::Maybe),
    ("hold on", Sure::Maybe),
    ("no perdone", Sure::Yes),
    ("no lo siento", Sure::Yes),
    ("لا لحظة", Sure::Yes),
    ("لا لا لحظة", Sure::Yes),
    ("لا استنى", Sure::Yes),
    ("لا آسف", Sure::Yes),
    ("perdón", Sure::Maybe),
    ("mejor dicho", Sure::Yes),
    ("quiero decir", Sure::Yes),
    ("não espera", Sure::Yes),
    ("espera não", Sure::Yes),
    ("quer dizer", Sure::Yes),
    ("ou melhor", Sure::Yes),
    ("non attends", Sure::Yes),
    ("attends non", Sure::Yes),
    ("enfin non", Sure::Yes),
    ("non pardon", Sure::Yes),
    ("je veux dire", Sure::Yes),
    ("ou plutôt", Sure::Yes),
    ("no aspetta", Sure::Yes),
    ("aspetta no", Sure::Yes),
    ("anzi no", Sure::Yes),
    ("anzi", Sure::Yes),
    ("volevo dire", Sure::Yes),
    ("nein warte", Sure::Yes),
    ("warte nein", Sure::Yes),
    ("ach nein", Sure::Yes),
    ("nein doch", Sure::Yes),
    ("ich meine", Sure::Yes),
    ("ich meinte", Sure::Yes),
    ("nee wacht", Sure::Yes),
    ("wacht nee", Sure::Yes),
    ("ik bedoel", Sure::Yes),
    // Russian, Turkish, Indonesian and Malay, Hindi (either script).
    ("нет подожди", Sure::Yes),
    ("нет подождите", Sure::Yes),
    ("нет извини", Sure::Yes),
    ("нет извините", Sure::Yes),
    ("нет стой", Sure::Yes),
    ("ой нет", Sure::Yes),
    ("точнее", Sure::Yes),
    ("вернее", Sure::Yes),
    ("yok hayır", Sure::Yes),
    ("hayır dur", Sure::Yes),
    ("pardon", Sure::Maybe),
    ("eh bukan", Sure::Yes),
    ("maksud saya", Sure::Yes),
    ("maksudnya", Sure::Maybe),
    ("nahi nahi", Sure::Yes),
    ("nahi ruko", Sure::Yes),
    ("mera matlab", Sure::Yes),
    ("नहीं नहीं", Sure::Yes),
    ("नहीं रुको", Sure::Yes),
    ("मेरा मतलब", Sure::Yes),
];

/// Said along with a marker, and part of it.
const FILLS: &[&str] = &[
    "no", "wait", "actually", "sorry", "instead", "oh", "um", "uh", "mejor",
];

/// What someone in the text says or presses: the words after it are quoted,
/// they take nothing back.
const SPOKEN: &[&str] = &[
    "say", "says", "said", "saying", "reads", "reply", "replies", "replied", "respond", "responds",
    "answer", "answers", "answered", "shout", "shouts", "type", "types", "typed", "click",
    "clicks", "clicked", "press", "presses", "pressed", "tap", "taps", "tapped", "word", "words",
    "phrase", "called", "labelled", "labeled", "titled",
];

/// How long something takes, which one waits for.
const TIMES: &[&str] = &[
    "second",
    "seconds",
    "minute",
    "minutes",
    "hour",
    "hours",
    "day",
    "days",
    "week",
    "weeks",
    "month",
    "months",
    "year",
    "years",
    "ms",
    "milliseconds",
];

fn ends_clause(token: &str) -> bool {
    token.ends_with([',', '.', ';', ':', '?', '!'])
}

/// What was said, settled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settled {
    pub text: String,
    /// Something was taken back in a way no rule could settle.
    pub open: bool,
}

pub fn settle(said: &str) -> Settled {
    let mut open = false;
    let lines: Vec<String> = said
        .lines()
        .map(|line| {
            let as_said = line;
            let mut line = Line::new(line);
            line.start_over();
            again(|| line.is_fine());
            line.late();
            open |= line.settle();
            // Nothing left is no way to settle anything.
            if line.words.iter().all(|w| w.is_empty()) && !as_said.trim().is_empty() {
                open = true;
                return as_said.to_string();
            }
            line.tokens.join(" ")
        })
        .collect();
    Settled {
        text: spoken_fixes::settle_corrections(&lines.join("\n")),
        open,
    }
}

/// "I'd like to cancel my subscription, no, just pause it": without what came
/// before, "it" is nothing.
fn left_hanging(said: &[String], at: usize, to: usize, kept: &[String]) -> bool {
    let says = |i: usize| said.get(i).map(String::as_str).unwrap_or_default();
    // Right after the verb: "just pause it", not "the design before it goes".
    let verb = (to..said.len()).find(|&i| !clauses::is_lead(&said[i]) && says(i) != "just");
    let it = verb
        .map(|v| v + 1)
        .filter(|&i| matches!(says(i), "it" | "them"));
    // "…the contrast on the light one."
    let one = (to + 2..to + 10).find(|&i| {
        matches!(says(i), "one" | "ones") && says(i - 2) == "the" && says(i - 1) != "other"
    });
    let Some(i) = it.or(one) else { return false };
    let still = kept.windows(2).any(|w| w == &said[i - 1..=i]);
    // Something they were talking about is still there.
    let there = content(kept);
    let before = content(&said[at.saturating_sub(10)..at]);
    still && !before.is_empty() && !before.iter().any(|w| there.contains(w))
}

/// Whether settling the marker between `at` and `to` only cost what the new
/// words are in the place of. "Use a dropdown for the country, no, use a
/// search box" isn't done with the country.
fn only_changed(said: &[String], at: usize, to: usize, kept: &[String]) -> bool {
    let says = |i: usize| said.get(i).map(String::as_str).unwrap_or_default();
    let there = content(kept);
    let gone = |w: &String| {
        content(std::slice::from_ref(w))
            .first()
            .is_some_and(|w| !there.contains(w))
    };
    let new = content(&said[to..]);
    // "Not Priya", "forget the printer": they name what goes.
    let names = (to..to + 5).any(|i| {
        matches!(
            says(i),
            "forget" | "skip" | "drop" | "never" | "nevermind" | "not" | "only" | "just"
        ) || says(i) == "dont" && says(i + 1) == "need"
    }) || said[to..].windows(2).any(|w| {
        matches!(
            (w[0].as_str(), w[1].as_str()),
            ("instead", "of") | ("rather", "than")
        )
    });
    if names {
        return true;
    }
    // Whatever they say after it is never what they take back. ("Staying at
    // the campsite… stay at the hotel": the first word may be said already.)
    let sets = matches!(says(to), "make" | "change" | "call" | "name");
    if !sets && said.iter().skip(to + 1).any(gone) {
        return false;
    }
    let lost: Vec<usize> = (0..at).filter(|&i| gone(&said[i])).collect();
    if lost.is_empty() {
        return true;
    }
    // "Don't log the email" is no reason to forget about the user ID.
    if matches!(says(to), "dont" | "never") || says(to) == "do" && says(to + 1) == "not" {
        return false;
    }
    // Something else has to be in its place.
    let before = content(&said[..at]);
    if new.iter().all(|w| before.contains(w)) {
        return false;
    }
    // What each lost word hangs on: "for", "on", "and", or the start.
    let joins =
        |w: &str| PREPOSITIONS.contains(&w) || matches!(w, "and" | "or" | "with" | "without");
    let place = |w: &str| {
        matches!(
            w,
            "in" | "into"
                | "on"
                | "onto"
                | "at"
                | "from"
                | "to"
                | "under"
                | "above"
                | "below"
                | "near"
                | "by"
        )
    };
    let mut hooks: Vec<Option<usize>> = lost
        .iter()
        .map(|&i| (0..i).rev().find(|&k| joins(says(k))))
        .collect();
    hooks.dedup();
    // "Use a string" takes the place of the request, not of "for the price".
    let request = !sets && clauses::commands(said, to);
    let free = hooks
        .iter()
        .filter(|hook| !(request && hook.is_none()))
        .filter(|hook| {
            // One place for another: "into the profile page", "from the top".
            hook.is_none_or(|k| {
                !said[to..].contains(&said[k])
                    && !(place(says(k)) && said[to..].iter().any(|w| place(w)))
            })
        })
        .count();
    free <= usize::from(!request)
}

/// Does something as often as there is something to do. No text takes this
/// many back: only a loop would.
fn again(mut step: impl FnMut() -> bool) {
    for _ in 0..40 {
        if !step() {
            return;
        }
    }
}

/// The words markers start with: most words aren't one, and needn't be looked
/// up in the whole list.
fn may_start(word: &str) -> bool {
    static FIRST: std::sync::LazyLock<std::collections::HashSet<&str>> =
        std::sync::LazyLock::new(|| {
            MARKERS
                .iter()
                .filter_map(|(m, _)| m.split(' ').next())
                .collect()
        });
    FIRST.contains(word)
}

/// Whether anything in `text` reads like a correction.
pub fn has_marker(text: &str) -> bool {
    let line = Line::new(text);
    (1..line.tokens.len()).any(|at| line.marker(at).is_some_and(|(_, sure)| sure != Sure::Maybe))
}

struct Line {
    tokens: Vec<String>,
    /// Small letters and digits only.
    words: Vec<String>,
    /// As `spoken_fixes` compares them: Arabic letters in one form.
    plains: Vec<String>,
}

enum Outcome {
    Settled,
    /// Not a correction at all.
    Fine,
    Unsure,
}

fn content(words: &[String]) -> Vec<String> {
    words
        .iter()
        .filter(|w| w.chars().count() >= 3 && !SMALL.contains(&w.as_str()))
        .map(|w| w.chars().take(5).collect())
        .collect()
}

/// Words that don't say what a clause is about.
const SMALL: &[&str] = &[
    "the", "and", "but", "for", "with", "that", "this", "them", "they", "then", "from", "into",
    "make", "keep", "have", "has", "just", "only", "when", "what", "there", "their", "your", "you",
    "are", "not", "dont", "can", "should", "would", "could", "actually", "wait", "sorry",
    "instead", "also", "really", "want", "need", "please", "all", "any", "some", "its", "our",
    "add", "use", "put", "set", "get", "let", "about", "like", "maybe", "off", "out", "show",
    "one", "new", "lets",
];

const PREPOSITIONS: &[&str] = &[
    "to", "for", "in", "on", "with", "by", "from", "into", "about", "at", "of", "under", "over",
];

const COLOURS: &[&str] = &[
    "red", "blue", "green", "yellow", "orange", "purple", "pink", "black", "white", "grey", "gray",
    "brown", "navy", "teal", "beige", "gold", "silver",
];

/// A name, file or function: not a word anyone would say.
fn is_code(token: &str) -> bool {
    let core = token.trim_matches(|c: char| !c.is_alphanumeric());
    core.contains(['_', '/', '.', '@'])
        || core
            .chars()
            .zip(core.chars().skip(1))
            .any(|(a, b)| a.is_lowercase() && b.is_uppercase())
}

fn same_kind(a: &str, b: &str) -> bool {
    if spoken_fixes::same_value_kind(a, b) {
        return true;
    }
    let (x, y) = (bare(a), bare(b));
    COLOURS.contains(&x.as_str()) && COLOURS.contains(&y.as_str()) || is_code(a) && is_code(b)
}

/// `new` with the marks that stood around `old`.
fn in_place_of(old: &str, new: &str) -> String {
    let mark = |c: char| !c.is_alphanumeric();
    let core = new.trim_matches(mark);
    let end = old.trim_end_matches(mark).len();
    let start = old.len() - old.trim_start_matches(mark).len();
    [&old[..start.min(end)], core, &old[end..]].concat()
}

impl Line {
    fn new(line: &str) -> Self {
        Self::of(line.split_whitespace().map(str::to_string).collect())
    }

    fn of(tokens: Vec<String>) -> Self {
        Self {
            words: tokens.iter().map(|t| bare(t)).collect(),
            plains: tokens
                .iter()
                .map(|t| crate::kalima_styles::plain(t))
                .collect(),
            tokens,
        }
    }

    fn put(&mut self, parts: &[&[String]]) {
        let doubled = |tokens: &[String]| {
            (1..tokens.len())
                .filter(|&i| bare(&tokens[i]).chars().count() > 3)
                .find(|&i| bare(&tokens[i]) == bare(&tokens[i - 1]))
        };
        let mut tokens = parts.concat();
        // "For six people people": where two parts met.
        if doubled(&self.tokens).is_none() {
            if let Some(i) = doubled(&tokens) {
                tokens.remove(i - 1);
            }
        }
        *self = Self::of(tokens);
    }

    /// The same words, meaning what they say: "wait for the reply", "the
    /// user clicks no", "answer yes or no", "don't forget that…".
    fn means_it(&self, at: usize) -> bool {
        if at == 0 {
            return false;
        }
        let says = |i: usize| self.words.get(i).map(String::as_str).unwrap_or_default();
        let before = |n: usize| at.checked_sub(n).map_or("", |i| says(i));
        let (last, next) = (before(1), says(at + 1));
        let apart = ends_clause(&self.tokens[at - 1]);
        let paused = ends_clause(&self.tokens[at]);
        if self.tokens[at].starts_with(['"', '“', '«', '‘'])
            || SPOKEN.contains(&last) && !apart && before(2) != "i"
        {
            return true;
        }
        match says(at) {
            // "Yes or no", "if no", "if the answer is no".
            "no" => {
                self.none_of(at)
                    || !apart
                        && !paused
                        && clauses::commands(&self.words, at - 1)
                        && !clauses::opens(&self.words, at + 1)
                        && !clauses::starts_object(next)
                        && !same_kind(&self.tokens[(at + 1).min(self.tokens.len() - 1)], "7")
                        && MARKERS
                            .iter()
                            .all(|(m, _)| m.split(' ').next() != Some(next))
                        && !PREPOSITIONS.contains(&next)
                    || matches!(last, "yes" | "if")
                    || matches!(last, "or" | "and") && matches!(before(2), "yes" | "say" | "says")
                    || matches!(last, "is" | "was")
                        && matches!(before(2), "answer" | "reply" | "response" | "result" | "it")
                        && before(3) != ""
                        && self.words[at.saturating_sub(5)..at]
                            .iter()
                            .any(|w| w == "if")
            }
            "wait" => {
                let number = self.tokens.get(at + 1).is_some_and(|t| same_kind(t, "7"));
                number && TIMES.contains(&says(at + 2)) && !paused && last != "no"
                    || !paused
                        && matches!(
                            next,
                            "for"
                                | "until"
                                | "till"
                                | "to"
                                | "a"
                                | "an"
                                | "before"
                                | "after"
                                | "on"
                                | "then"
                                | "another"
                                | "at"
                                | "time"
                                | "times"
                                | "list"
                                | "between"
                                | "while"
                                | "longer"
                        )
                    || !paused && next == "and" && says(at + 2) == "try"
                    || !apart
                        && matches!(
                            last,
                            "the"
                                | "a"
                                | "an"
                                | "to"
                                | "please"
                                | "should"
                                | "must"
                                | "can"
                                | "will"
                                | "then"
                                | "dont"
                                | "not"
                                | "never"
                                | "long"
                                | "short"
                                | "average"
                                | "could"
                                | "would"
                                | "cant"
                                | "just"
                        )
            }
            "sorry" => {
                matches!(last, "im" | "so" | "am" | "feel" | "be" | "very" | "a") && !apart
                    || !paused
                        && (matches!(next, "for" | "that" | "about" | "page" | "message")
                            || next == "to" && matches!(says(at + 2), "hear" | "bother" | "say"))
            }
            "actually" => {
                !apart
                    && matches!(
                        last,
                        "is" | "are"
                            | "does"
                            | "do"
                            | "did"
                            | "was"
                            | "were"
                            | "it"
                            | "they"
                            | "can"
                            | "we"
                            | "you"
                            | "i"
                            | "who"
                            | "what"
                            | "not"
                            | "should"
                            | "will"
                            | "that"
                            | "people"
                            | "users"
                            | "to"
                            | "this"
                    )
                    && !matches!(next, "no" | "wait" | "instead")
            }
            "correction" => {
                !apart
                    && matches!(
                        last,
                        "the"
                            | "a"
                            | "an"
                            | "my"
                            | "this"
                            | "each"
                            | "every"
                            | "for"
                            | "of"
                            | "auto"
                            | "colour"
                            | "color"
                            | "spelling"
                            | "error"
                            | "to"
                            | "with"
                    )
            }
            "i" | "changed" => {
                matches!(
                    last,
                    "what" | "when" | "if" | "because" | "that" | "why" | "like" | "how"
                ) || says(at) == "changed"
                    && (last != "ive" && last != "i" && !last.is_empty() && !apart
                        || last == "i" && self.means_it(at - 1))
            }
            // "Don't forget that…", "ignore that warning".
            "forget" | "ignore" | "scratch" | "strike" => {
                !apart
                    && matches!(
                        last,
                        "dont"
                            | "not"
                            | "never"
                            | "to"
                            | "i"
                            | "you"
                            | "we"
                            | "they"
                            | "cant"
                            | "can"
                            | "will"
                            | "please"
                            | "then"
                    )
                    || next == "that"
                        && !self.tokens.get(at + 1).is_some_and(|t| ends_clause(t))
                        && !clauses::is_lead(says(at + 2))
                        && !clauses::opens(&self.words, at + 2)
                        && !FILLS.contains(&says(at + 2))
                        && !matches!(
                            says(at + 2),
                            "" | "the" | "a" | "an" | "my" | "its" | "lets" | "just" | "only"
                        )
            }
            _ => false,
        }
    }

    /// "Pick a date or no date", "a border, actually no border": none of what
    /// was said before, and nothing instead of it.
    fn none_of(&self, no: usize) -> bool {
        let Some(next) = self.words.get(no + 1) else {
            return false;
        };
        !ends_clause(&self.tokens[no])
            && !content(std::slice::from_ref(next)).is_empty()
            && !is_number(next)
            // "Friday, no, Friday evening", "port 80 no port 81".
            && !same_kind(&self.tokens[no + 1], &self.tokens[no + 1])
            && !self.tokens.get(no + 2).is_some_and(|t| is_number(&bare(t)) || same_kind(t, "7"))
            && !clauses::opens(&self.words, no + 1)
            && self.words[..no].contains(next)
            && no.checked_sub(1).is_none_or(|i| self.words[i] != *next)
    }

    /// The marker at `at`: how many words, and how sure.
    fn marker(&self, at: usize) -> Option<(usize, Sure)> {
        if !may_start(&self.words[at]) && !may_start(&self.plains[at]) || self.means_it(at) {
            return None;
        }
        let fits = |list: &[String], marker: &str| {
            let words: Vec<&str> = marker.split(' ').collect();
            (list.len() >= at + words.len() && words.iter().zip(&list[at..]).all(|(m, w)| m == w))
                .then_some(words.len())
        };
        // "There is no wait time": not a "no".
        if self.words[at] == "no"
            && !self.tokens[at].ends_with([',', '.'])
            && at > 0
            && !self.tokens[at - 1].ends_with([',', '.', ';'])
            && !matches!(
                self.words.get(at + 1).map(String::as_str),
                Some("actually" | "sorry" | "i" | "no")
            )
            && matches!(
                self.words[at - 1].as_str(),
                "is" | "are"
                    | "was"
                    | "were"
                    | "be"
                    | "has"
                    | "have"
                    | "with"
                    | "theres"
                    | "and"
                    | "of"
                    | "had"
                    | "or"
                    | "say"
                    | "says"
            )
        {
            return None;
        }
        let (mut len, mut sure) = MARKERS
            .iter()
            .filter_map(|(m, sure)| {
                fits(&self.words, m)
                    .or_else(|| fits(&self.plains, m))
                    .map(|n| (n, *sure))
            })
            .max_by_key(|(n, _)| *n)?;
        // "A border, actually no border": none.
        if len > 1 && self.words[at + len - 1] == "no" && self.none_of(at + len - 1) {
            return None;
        }
        // "Oh wait, no, actually…" is one marker.
        while let Some((n, next)) =
            MARKERS
                .iter()
                .filter(|(_, s)| *s != Sure::Maybe)
                .find_map(|(m, s)| {
                    let words: Vec<&str> = m.split(' ').collect();
                    (self.words.len() >= at + len + words.len()
                        && words
                            .iter()
                            .zip(&self.words[at + len..])
                            .all(|(m, w)| m == w))
                    .then_some((words.len(), *s))
                })
        {
            len += n;
            sure = if next == Sure::Whole { next } else { Sure::Yes };
        }
        while self
            .words
            .get(at + len)
            .is_some_and(|w| FILLS.contains(&w.as_str()))
            && sure != Sure::Maybe
        {
            len += 1;
        }
        Some((len, sure))
    }

    fn starts(&self, to: usize) -> Vec<usize> {
        let tokens: Vec<&str> = self.tokens[..to].iter().map(String::as_str).collect();
        clauses::starts(&tokens, &self.words[..to])
    }

    /// The end of the clause that starts at `from`.
    fn clause_end(&self, from: usize) -> usize {
        let tokens: Vec<&str> = self.tokens[from..].iter().map(String::as_str).collect();
        clauses::starts(&tokens, &self.words[from..])
            .get(1)
            .map_or(self.tokens.len(), |n| from + n)
    }

    /// Settles what it can; true when something is left open.
    fn settle(&mut self) -> bool {
        let mut open = false;
        let mut at = 1;
        // No text takes this many back: only a loop would.
        let mut left = 60;
        while at < self.tokens.len() && left > 0 {
            let Some((len, sure)) = self.marker(at) else {
                // "Never mind the dark mode", with nothing said before it.
                let says = |i: usize| self.words.get(i).map(String::as_str).unwrap_or_default();
                let quoted = SPOKEN.contains(&says(at - 1));
                let drops = (says(at) == "never" && says(at + 1) == "mind"
                    || says(at) == "nevermind")
                    && !quoted
                    || says(at) == "forget" && self.lets_go(at);
                if !(drops && matches!(self.forget(at, at, Sure::Maybe), Some(Outcome::Settled))) {
                    at += 1;
                }
                continue;
            };
            let (tokens, words) = (self.tokens.clone(), self.words.clone());
            let mut outcome = self.settle_at(at, len, sure);
            if matches!(outcome, Outcome::Settled)
                && (sure != Sure::Whole && !only_changed(&words, at, at + len, &self.words)
                    || left_hanging(&words, at, at + len, &self.words))
            {
                // More went than what they changed: as it was said, then.
                self.put(&[&tokens]);
                outcome = Outcome::Unsure;
            }
            match outcome {
                Outcome::Settled => {
                    left -= 1;
                    at = 1.max(at.saturating_sub(12));
                }
                Outcome::Fine => at += len,
                Outcome::Unsure => {
                    open = true;
                    at += len;
                }
            }
        }
        open
    }

    /// "Forget the printer", said of something asked for before. "Then forget
    /// the draft id" and "if no, forget it" are requests like any other.
    fn lets_go(&self, at: usize) -> bool {
        let before = self.words[at - 1].as_str();
        let from = self.starts(at).last().copied().unwrap_or(0);
        let conditional = self.words[from..at]
            .iter()
            .any(|w| clauses::is_condition(w));
        !conditional
            && before != "then"
            && (clauses::is_lead(before)
                || FILLS.contains(&before)
                || ends_clause(&self.tokens[at - 1]) && !SPOKEN.contains(&before))
    }

    /// Whether a value at `i` is all they say: "…, actually 16 and…", not
    /// "actually green is fine for…". Or it counts the same thing again.
    fn stands_alone(&self, i: usize, old: usize) -> bool {
        let next = self
            .words
            .get(i + 1)
            .map(String::as_str)
            .unwrap_or_default();
        next.is_empty()
            || ends_clause(&self.tokens[i])
            || matches!(
                next,
                "and"
                    | "but"
                    | "so"
                    | "because"
                    | "then"
                    | "instead"
                    | "no"
                    | "actually"
                    | "wait"
                    | "sorry"
                    | "please"
                    | "y"
                    | "et"
                    | "und"
                    | "e"
            )
            || self.words.get(old + 1).is_some_and(|w| w == next)
    }

    fn settle_at(&mut self, at: usize, len: usize, sure: Sure) -> Outcome {
        let mut to = at + len;
        // "Green, or no, actually blue": the "or" goes with it.
        let mut at = at;
        while at > 1 && matches!(self.words[at - 1].as_str(), "or" | "oh" | "um" | "uh" | "") {
            at -= 1;
        }
        if to >= self.tokens.len() {
            return if sure == Sure::Maybe {
                Outcome::Fine
            } else {
                Outcome::Unsure
            };
        }
        // "The other way round" is for whoever reads it to work out.
        let round = &self.words[to..(to + 4).min(self.words.len())];
        if round
            .windows(2)
            .any(|w| w[0] == "other" && w[1] == "way" || w[0] == "vice")
        {
            return if sure == Sure::Maybe {
                Outcome::Fine
            } else {
                Outcome::Unsure
            };
        }
        if let Some(outcome) = self.not_but(at, to) {
            return outcome;
        }
        if let Some(outcome) = self.forget(at, to, sure) {
            return outcome;
        }
        let after = |i: usize| self.words.get(i).map(String::as_str).unwrap_or_default();
        // "Wait, also translate…" adds, it takes nothing back.
        let adds = matches!(after(to), "also" | "and" | "plus" | "there")
            || after(to) == "one" && matches!(after(to + 1), "more" | "last" | "other");
        if adds && sure != Sure::Whole {
            if sure == Sure::Yes || after(at) == "wait" {
                let tokens = self.tokens.clone();
                self.put(&[&tokens[..at], &tokens[to..]]);
                return Outcome::Settled;
            }
            return Outcome::Fine;
        }
        // "Mr Okafor…, no, it's Mrs Okafor."
        if after(to) == "its" && to + 2 < self.words.len() && sure != Sure::Maybe {
            let (title, name) = (after(to + 1), after(to + 2));
            let old = (1..at).rev().find(|&i| self.words[i] == name);
            let small = |w: &str| SMALL.contains(&w) || w.chars().count() < 2;
            if let Some(old) = old.filter(|&i| {
                name.chars().count() > 2 && !small(title) && !small(after(i - 1)) && !small(name)
            }) {
                let tokens = self.tokens.clone();
                let last = in_place_of(&tokens[old], &tokens[to + 2]);
                self.put(&[
                    &tokens[..old - 1],
                    &[tokens[to + 1].clone(), last],
                    &tokens[old + 1..at],
                    &tokens[to + 3..],
                ]);
                return Outcome::Settled;
            }
        }
        // "Make it 20", "make that Saturday": only the value is new.
        let mut only_value = false;
        if matches!(after(to), "make" | "change")
            && matches!(after(to + 1), "it" | "that")
            && self.tokens.len() > to + 2
        {
            only_value = true;
            to += if after(to + 2) == "to" { 3 } else { 2 };
        }
        let starts = self.starts(at);
        let from = starts.last().copied().unwrap_or(0);
        let from = (from..at)
            .find(|&i| !clauses::is_lead(&self.words[i]))
            .unwrap_or(from);
        let tokens = self.tokens.clone();
        let words = self.words.clone();
        let after = |i: usize| words.get(i).map(String::as_str).unwrap_or_default();

        let end = self.clause_end(to);
        let stop = (to..end)
            .find(|&i| {
                i > to
                    && (matches!(
                        after(i),
                        "and" | "but" | "so" | "because" | "then" | "y" | "et" | "und" | "e"
                    ) || only_value && tokens[i - 1].ends_with(','))
            })
            .unwrap_or(end);

        let loose = sure == Sure::Maybe && !only_value;
        // "Click login, wait, click login again" are steps; "actually email
        // Ben too" is one more.
        let more = words[to..end]
            .iter()
            .any(|w| matches!(w.as_str(), "again" | "too" | "also" | "another"));
        if loose && more {
            return Outcome::Fine;
        }
        // "Email it to finance, actually wait, send it to me first": finance
        // still gets it.
        if sure != Sure::Whole && !only_value && end > to + 1 && after(end - 1) == "first" {
            return Outcome::Unsure;
        }
        // "Give them write access, actually read access": the one word.
        let word = |i: usize| content(&words[i..i + 1]).len() == 1;
        if sure != Sure::Whole
            && !only_value
            && at > from + 3
            && to + 1 < end
            && words[to + 1] == words[at - 1]
            && word(at - 1)
            && word(at - 2)
            && word(to)
        {
            self.put(&[&tokens[..at - 2], &tokens[to..]]);
            return Outcome::Settled;
        }
        // "The large image on the home page, I mean the medium one": of what?
        let the = words[from..at].iter().filter(|w| *w == "the").count();
        if !only_value && the > 1 && matches!(after(stop - 1), "one" | "ones") {
            return if loose {
                Outcome::Fine
            } else {
                Outcome::Unsure
            };
        }
        if let Some(outcome) = self.said_the_same_way(at, to, stop, from, loose) {
            return outcome;
        }

        // "By month instead of region": they name what it replaces.
        if let Some(outcome) = self.instead_of(at, to, end) {
            return outcome;
        }

        // The same kind of value, nearest first.
        let near = if sure == Sure::Maybe && !only_value {
            0
        } else {
            2
        };
        for new in to..(to + 1 + near).min(tokens.len()) {
            let old = (from.max(at.saturating_sub(if only_value || sure != Sure::Maybe {
                20
            } else {
                4
            }))..at)
                .rev()
                .find(|&i| {
                    same_kind(&tokens[i], &tokens[new]) || self.spelled(i) && self.spelled(new)
                });
            let Some(old) = old else { continue };
            // "One for this and one for that, make it three": which one?
            if only_value
                && same_kind(&tokens[new], "7")
                && (from..old).any(|i| same_kind(&tokens[i], "7") && words[i] == words[old])
            {
                return Outcome::Unsure;
            }
            // "Two hundred and fifty" is one value.
            let (whole, whole_new) = (self.whole_number(old, at), self.whole_number(new, end));
            if whole.len() > 1 || whole_new.len() > 1 {
                let last = whole_new.end - 1;
                // "Two fifty gram bags, no, three": three of them?
                let part = whole.len() > 1 && whole_new.len() == 1 && whole.end < at;
                if part || loose && !self.stands_alone(last, whole.end - 1) {
                    return if loose {
                        Outcome::Fine
                    } else {
                        Outcome::Unsure
                    };
                }
                let mut value = tokens[whole_new.clone()].to_vec();
                value[last - whole_new.start] = in_place_of(&tokens[whole.end - 1], &tokens[last]);
                let twice = whole.end < at && after(whole_new.end) == after(whole.end);
                self.put(&[
                    &tokens[..whole.start],
                    &value,
                    &tokens[whole.end..at],
                    &tokens[whole_new.end + usize::from(twice)..],
                ]);
                return Outcome::Settled;
            }
            if loose {
                // "White, no grey please" may as well mean none of it.
                let none_of_it = after(at) == "no"
                    && !ends_clause(&tokens[at])
                    && (ends_clause(&tokens[at - 1]) || after(new + 1) == "please")
                    && !same_kind(&tokens[new], "7");
                if none_of_it || !self.stands_alone(new, old) {
                    break;
                }
            }
            // "Three, no wait, the four of us": what leads the value must
            // only be small words.
            if !(to..new).all(|i| {
                matches!(
                    after(i),
                    "the" | "a" | "an" | "on" | "at" | "to" | "for" | "by" | "in" | "its" | "say"
                )
            }) {
                break;
            }
            // "Three short stories about X, no, one long story about X": the
            // whole thing was said again.
            let again = content(&words[new + 1..stop.max(new + 1)]);
            let only_unit = new + 2 == stop && after(new + 1) == after(old + 1);
            if !only_unit
                && content(&words[old + 1..at])
                    .iter()
                    .any(|w| again.contains(w))
                && !only_value
            {
                self.put(&[&tokens[..old], &tokens[new..]]);
                return Outcome::Settled;
            }
            let mut value = in_place_of(tokens[old].as_str(), &tokens[new]);
            if tokens[new].ends_with(['.', '?', '!']) && new + 1 == tokens.len() && old + 1 == at {
                value = tokens[new].clone();
            }
            // "50 megabytes" for "20 megabytes": the unit was said twice.
            let mut rest = new + 1;
            if old + 1 < at && after(rest) == words[old + 1] {
                rest += 1;
            }
            self.put(&[
                &tokens[..old],
                &[value],
                &tokens[old + 1..at],
                &tokens[rest..],
            ]);
            return Outcome::Settled;
        }

        let commands = clauses::commands(&words, to);
        let clause = commands || clauses::opens(&words, to);
        let earlier = content(&words[from..at]);
        let now = content(&words[to..end]);
        let related = now.iter().any(|w| earlier.contains(w))
            || matches!(after(to + 1), "it" | "them" | "that") && !only_value;

        // Started again from a word already said: "to Daniel, no, to Danielle".
        if (!commands || only_value)
            && !matches!(after(to), "i" | "it" | "" | "if")
            && sure != Sure::Whole
        {
            // "Slash api slash users, no, slash api slash members": where the
            // most of it was said before.
            let alike = |i: usize| {
                words[i..at]
                    .iter()
                    .zip(&words[to..])
                    .take_while(|(a, b)| a == b)
                    .count()
            };
            let again = (from.max(at.saturating_sub(10))..at)
                .filter(|&i| alike(i) > 0)
                .max_by_key(|&i| (alike(i), i));
            // "Slash users slash me, sorry, slash account slash me": from the
            // first of them.
            let times = words[to..stop].iter().filter(|w| **w == words[to]).count();
            if times > 1
                && !SMALL.contains(&after(to))
                && !PREPOSITIONS.contains(&after(to))
                && again.is_some_and(|i| alike(i) == 1)
            {
                return if sure == Sure::Maybe {
                    Outcome::Fine
                } else {
                    Outcome::Unsure
                };
            }
            // "…by region… make that by month": the only "by" there is.
            let again = again.or_else(|| {
                let all: Vec<usize> = (1..at).filter(|&i| words[i] == words[to]).collect();
                (only_value && all.len() == 1 && PREPOSITIONS.contains(&after(to))).then(|| all[0])
            });
            if let Some(again) = again {
                // "To the left, I mean the right"; "actually the…" starts
                // something new as often as not.
                let straight = at - again <= 3 && !clause && after(at) != "actually";
                // "Groups by region and writes totals… make that by month":
                // what came after it wasn't taken back.
                let size = stop - to;
                if only_value && content(&words[(again + size).min(at)..at]).len() >= 2 {
                    let mut new = tokens[to..stop].to_vec();
                    new[size - 1] = in_place_of(&tokens[again + size - 1], &new[size - 1]);
                    self.put(&[
                        &tokens[..again],
                        &new,
                        &tokens[again + size..at],
                        &tokens[stop..],
                    ]);
                    return Outcome::Settled;
                }
                // "…to Omar about the brakes, no, to Lena": about what stays.
                let size = stop - to;
                let rest = (again + 1..at).find(|&i| {
                    PREPOSITIONS.contains(&after(i)) && after(i) != after(to) && i >= again + 2
                });
                if let Some(rest) = rest.filter(|_| {
                    sure == Sure::Yes
                        && PREPOSITIONS.contains(&after(to))
                        && size <= 4
                        && !words[to + 1..stop]
                            .iter()
                            .any(|w| PREPOSITIONS.contains(&w.as_str()))
                }) {
                    let mut new = tokens[to..stop].to_vec();
                    new[size - 1] = in_place_of(&tokens[rest - 1], &new[size - 1]);
                    self.put(&[&tokens[..again], &new, &tokens[rest..at], &tokens[stop..]]);
                    return Outcome::Settled;
                }
                if sure == Sure::Yes || only_value || straight {
                    // The same word, so written the same way.
                    let first = in_place_of(&tokens[to], &tokens[again]);
                    self.put(&[&tokens[..again], &[first], &tokens[to + 1..]]);
                    return Outcome::Settled;
                }
            }
        }

        // "Google and Apple. No, only Google."
        if matches!(after(to), "only" | "just") && sure != Sure::Maybe && !commands {
            let same = |i: usize| words[i] == after(to + 1) && !SMALL.contains(&after(i));
            if let Some(again) = (from + 1..at).rev().find(|&i| same(i)) {
                self.put(&[&tokens[..again], &tokens[to..]]);
                return Outcome::Settled;
            }
        }
        // Arabic writes "to" and "for" onto the name: "لأحمد، قصدي لمحمد".
        let joined = |i: usize| {
            words[i]
                .chars()
                .next()
                .filter(|c| matches!(c, 'ل' | 'ب') && words[i].chars().count() > 2)
        };
        if let (Some(c), Sure::Yes) = (joined(to), sure) {
            if let Some(old) = (from.max(at.saturating_sub(5))..at)
                .rev()
                .find(|&i| joined(i) == Some(c))
            {
                // "For four people, no, for six people."
                let said_twice = old + 1 < at && after(old + 1) == after(to + 1);
                let value = in_place_of(&tokens[old], &tokens[to]);
                self.put(&[
                    &tokens[..old],
                    &[value],
                    &tokens[old + 1..at],
                    &tokens[to + 1 + usize::from(said_twice)..],
                ]);
                return Outcome::Settled;
            }
        }

        // "German, or rather Swiss German."
        if sure == Sure::Yes && !clause {
            let last = (to + 1..(to + 4).min(end)).find(|&i| words[i] == words[at - 1]);
            let plain = |last: usize| {
                !words[to..last]
                    .iter()
                    .any(|w| PREPOSITIONS.contains(&w.as_str()))
            };
            if let Some(last) = last.filter(|&l| words[at - 1].len() > 2 && plain(l)) {
                let mut new = tokens[to..=last].to_vec();
                new[last - to] = in_place_of(&tokens[at - 1], &tokens[last]);
                self.put(&[&tokens[..at - 1], &new, &tokens[last + 1..]]);
                return Outcome::Settled;
            }
        }

        if clause && !only_value {
            return self.replace_clause(at, to, end, from, sure, related, &starts);
        }
        if sure == Sure::Maybe && !only_value {
            return Outcome::Fine;
        }

        // A thing instead of a thing.
        let determined = matches!(
            after(to),
            "a" | "an" | "the" | "my" | "your" | "our" | "just" | "their" | "his" | "her"
        );
        if sure == Sure::Whole {
            // "Create a table… scratch that, just a list": still create.
            if !determined {
                return Outcome::Unsure;
            }
            // "Scratch that, the owners don't want it, just write…": why
            // comes first, then what they want instead.
            let instead = (to + 3..(to + 16).min(words.len().saturating_sub(1)))
                .any(|i| after(i) == "just" && clauses::commands(&words, i + 1));
            if instead && clauses::commands(&words, from) {
                self.put(&[&tokens[..from], &tokens[to..]]);
                return Outcome::Settled;
            }
            // "…with a dark forest, scratch that, a bright garden."
            if let Some(again) = (from + 2..at)
                .rev()
                .find(|&i| words[i] == words[to] && at - i <= 4)
            {
                self.put(&[&tokens[..again], &tokens[to..]]);
                return Outcome::Settled;
            }
            if after(to) == "just" && clauses::commands(&words, from) && from + 1 < at {
                self.put(&[&tokens[..from + 1], &tokens[to..]]);
                return Outcome::Settled;
            }
            return Outcome::Unsure;
        }
        if !only_value && stop == to + 1 {
            let a_thing = words[at - 1].chars().count() > 2 && !SMALL.contains(&after(at - 1));
            if a_thing && !clauses::is_lead(after(at - 1)) && at > from + 1 {
                let value = in_place_of(&tokens[at - 1], &tokens[to]);
                let value = if tokens[to].ends_with(['.', '?', '!']) {
                    tokens[to].clone()
                } else {
                    value
                };
                self.put(&[&tokens[..at - 1], &[value], &tokens[to + 1..]]);
                return Outcome::Settled;
            }
        }
        if determined && !only_value {
            let object = (from + 1..at).rev().find(|&i| {
                PREPOSITIONS.contains(&words[i].as_str())
                    || clauses::commands(&words, i) && i == from
            });
            if let Some(object) = object {
                self.put(&[&tokens[..object + 1], &tokens[to..]]);
                return Outcome::Settled;
            }
        }
        Outcome::Unsure
    }

    /// They start again from words they used before: only what differs is new,
    /// and whatever they had said after it stays.
    fn said_the_same_way(
        &mut self,
        at: usize,
        to: usize,
        stop: usize,
        from: usize,
        loose: bool,
    ) -> Option<Outcome> {
        let words = &self.words;
        let tokens = self.tokens.clone();
        let says = |i: usize| words.get(i).map(String::as_str).unwrap_or_default();
        let number = |i: usize| i < tokens.len() && same_kind(&tokens[i], "7");
        // "Section 4 for mistakes. What I meant was section 7."
        if !number(to) && number(to + 1) && says(to).len() > 2 && !PREPOSITIONS.contains(&says(to))
        {
            let old = (from..at.saturating_sub(1))
                .rev()
                .find(|&i| says(i) == says(to) && number(i + 1))?;
            // "Test 1 passes, actually test 2 fails": two things.
            if loose && !self.stands_alone(to + 1, old + 1) {
                return Some(Outcome::Fine);
            }
            let value = in_place_of(&tokens[old + 1], &tokens[to + 1]);
            self.put(&[
                &tokens[..old + 1],
                &[value],
                &tokens[old + 2..at],
                &tokens[to + 2..],
            ]);
            return Some(Outcome::Settled);
        }
        if loose {
            return None;
        }
        // "A bash script that renames my photos. Make it a Python script."
        if matches!(says(to), "a" | "an" | "the" | "my") && stop >= to + 3 && stop - to <= 5 {
            let head = says(stop - 1);
            let last = (from + 1..at).find(|&i| says(i) == head)?;
            let first = (last.saturating_sub(4)..last)
                .rev()
                .find(|&i| matches!(says(i), "a" | "an" | "the" | "my"))?;
            // "The price already includes VAT", "a const, not a let": more
            // than a new name for it.
            let more = words[to..stop - 1]
                .iter()
                .any(|w| w == "not" || w == "no" || clauses::commands(std::slice::from_ref(w), 0))
                || content(&words[to..stop - 1]).iter().any(|w| {
                    content(&words[from..first]).contains(w)
                        || content(&words[last + 1..at]).contains(w)
                });
            if more {
                return Some(Outcome::Unsure);
            }
            if last + 1 < at && head.len() > 2 {
                let mut new = tokens[to..stop].to_vec();
                let end = new.len() - 1;
                new[end] = in_place_of(&tokens[last], &new[end]);
                // What they gave as a reason goes on its own.
                self.put(&[
                    &tokens[..first],
                    &new,
                    &tokens[last + 1..at],
                    &tokens[stop..],
                ]);
                return Some(Outcome::Settled);
            }
        }
        // "…starting at the museum. On second thought, start at the aquarium."
        if says(to).len() > 1 && PREPOSITIONS.contains(&says(to + 1)) {
            let root = |w: &str| -> String {
                let w = w.strip_suffix("ing").or(w.strip_suffix("ed")).unwrap_or(w);
                w.trim_end_matches('e').to_string()
            };
            let turned = |i: usize| {
                matches!(
                    (says(i), says(to)),
                    ("on", "off") | ("off", "on") | ("with", "without") | ("without", "with")
                )
            };
            let old = (0..at.saturating_sub(2)).rev().find(|&i| {
                says(i) != says(to)
                    && (root(says(i)) == root(says(to)) || turned(i))
                    && says(i + 1) == says(to + 1)
            })?;
            // "On for some users", "off for everyone": that word too.
            let kept = if turned(old) { 0 } else { 2 };
            let end = (old + 2..at)
                .find(|&i| {
                    tokens[i - 1].ends_with([',', '.', ';'])
                        || matches!(says(i), "and" | "but" | "so" | "because" | "then")
                })
                .unwrap_or(at);
            let new_end = (to + 2..tokens.len())
                .find(|&i| {
                    tokens[i - 1].ends_with([',', '.', ';'])
                        || matches!(says(i), "and" | "but" | "so" | "because" | "then")
                })
                .unwrap_or(tokens.len());
            let mut value = tokens[to + kept..new_end].to_vec();
            let last = value.len().checked_sub(1)?;
            if end < at {
                value[last] = in_place_of(&tokens[end - 1], &value[last]);
            }
            self.put(&[
                &tokens[..old + kept],
                &value,
                &tokens[end..at],
                &tokens[new_end..],
            ]);
            return Some(Outcome::Settled);
        }
        None
    }

    /// "Not yellow, do pale blue", "not Priya, she left, it should go to
    /// Daniela": they name both, so the one takes the other's place.
    fn not_but(&mut self, at: usize, to: usize) -> Option<Outcome> {
        let words = &self.words;
        let says = |i: usize| words.get(i).map(String::as_str).unwrap_or_default();
        let not = to + usize::from(says(to) == "no");
        if says(not) != "not" {
            return None;
        }
        let first = not + 1 + usize::from(matches!(says(not + 1), "the" | "a" | "an" | "to"));
        let old = words.get(first).filter(|w| w.chars().count() > 2)?;
        let found = (0..at).rev().find(|&i| words[i] == *old)?;
        // What leads up to the other one.
        let lead = (first + 1..(first + 9).min(words.len())).find_map(|i| {
            let long = match (says(i), says(i + 1), says(i + 2), says(i + 3)) {
                ("it", "should", "go", "to") => 4,
                ("it", "should", "be", _) => 3,
                ("make", "it", ..) | ("go", "with", ..) | ("send", "it", "to", _) => 2,
                ("do" | "use" | "try" | "pick" | "choose" | "its", ..) => 1,
                _ => return None,
            };
            Some(i + long + usize::from(says(i) == "send"))
        })?;
        let lead = lead + usize::from(matches!(says(lead), "the" | "a" | "an"));
        let stop = (lead..self.tokens.len())
            .find(|&i| self.tokens[i].ends_with([',', '.', '?', '!', ';']))
            .map_or(self.tokens.len(), |i| i + 1);
        let stop = (lead..stop)
            .find(|&i| {
                matches!(
                    says(i),
                    "and" | "but" | "so" | "because" | "then" | "instead"
                )
            })
            .unwrap_or(stop);
        if stop == lead || stop - lead > 4 {
            return None;
        }
        let tokens = self.tokens.clone();
        let mut value = tokens[lead..stop].to_vec();
        let last = value.len() - 1;
        value[last] = in_place_of(&tokens[found], &value[last]);
        let rest = stop + usize::from(says(stop) == "instead");
        self.put(&[
            &tokens[..found],
            &value,
            &tokens[found + 1..at],
            &tokens[rest..],
        ]);
        Some(Outcome::Settled)
    }

    /// "Make that by month instead of region": swaps the one for the other,
    /// where it was said, and leaves the rest alone.
    fn instead_of(&mut self, at: usize, to: usize, end: usize) -> Option<Outcome> {
        let words = &self.words;
        let says = |i: usize| words.get(i).map(String::as_str).unwrap_or_default();
        let cut = (to + 1..end).find(|&i| {
            matches!(
                (says(i), says(i + 1)),
                ("instead", "of") | ("rather", "than")
            ) || says(i) == "not"
        })?;
        let mut old = if says(cut) == "not" { cut + 1 } else { cut + 2 };
        let stop = (old..end)
            .find(|&i| matches!(says(i), "and" | "but" | "so" | "because" | "then"))
            .unwrap_or(end);
        let mut new = to;
        while old < stop && matches!(says(old), "the" | "a" | "an") {
            old += 1;
        }
        let size = stop.checked_sub(old).filter(|n| (1..=4).contains(n))?;
        let found = (0..=at.checked_sub(size)?)
            .rev()
            .find(|&i| words[i..i + size] == words[old..stop] && i + size <= at)?;
        // "By region" becomes "by month", not "by by month".
        if new + 1 < cut && found > 0 && says(new) == says(found - 1) {
            new += 1;
        }
        if cut - new > 5 || clauses::commands(words, new) {
            return None;
        }
        let tokens = self.tokens.clone();
        let mut swapped = tokens[new..cut].to_vec();
        let last = swapped.len() - 1;
        swapped[last] = in_place_of(&tokens[found + size - 1], &swapped[last]);
        self.put(&[
            &tokens[..found],
            &swapped,
            &tokens[found + size..at],
            &tokens[stop..],
        ]);
        Some(Outcome::Settled)
    }

    /// "Do this. No, do that instead."
    #[allow(clippy::too_many_arguments)]
    fn replace_clause(
        &mut self,
        at: usize,
        to: usize,
        end: usize,
        from: usize,
        sure: Sure,
        related: bool,
        starts: &[usize],
    ) -> Outcome {
        let tokens = self.tokens.clone();
        let words = self.words.clone();
        let now = content(&words[to..end]);
        // "The button is blue… actually make the button red": the clause it
        // is about may be further back.
        let mut gone = from..at;
        // "Turn it on, wait, turn it off": steps.
        if sure == Sure::Maybe && at + 1 == to && words[at] == "wait" {
            return Outcome::Fine;
        }
        if !related {
            let back = starts
                .iter()
                .enumerate()
                .rev()
                .skip(1)
                .find(|(n, &s)| {
                    let e = starts.get(n + 1).copied().unwrap_or(at);
                    content(&words[s..e]).iter().any(|w| now.contains(w))
                })
                .map(|(n, &s)| s..starts.get(n + 1).copied().unwrap_or(at));
            match (back, sure) {
                (Some(back), Sure::Yes) if clauses::commands(&words, to) => {
                    let first = back
                        .clone()
                        .find(|&i| !clauses::is_lead(&words[i]))
                        .unwrap_or(back.start);
                    gone = first..back.end;
                }
                // "Actually the form is broken": news, not a correction.
                (_, Sure::Maybe) => return Outcome::Fine,
                _ => {}
            }
        } else if sure == Sure::Maybe {
            let about_it = now.iter().any(|w| content(&words[from..at]).contains(w));
            let both = clauses::commands(&words, to) && clauses::commands(&words, from);
            // "…actually swap them" goes on from what was said.
            if !about_it || !both {
                return Outcome::Fine;
            }
        }
        // "If it's missing create it, no wait, throw an error": still only if.
        if clauses::is_condition(&words[gone.start]) && !clauses::is_condition(&words[to]) {
            return Outcome::Unsure;
        }
        // "Add a button that says submit, no, it should say send": they tell
        // how it should be, and what they asked for still stands.
        let tells = matches!(
            words[to].as_str(),
            "it" | "its" | "they" | "theyre" | "he" | "hes" | "she" | "shes" | "itll" | "theyll"
        );
        if tells && clauses::commands(&words, gone.start) {
            return Outcome::Unsure;
        }
        // "Write a long email. No, keep it short": one thing about it.
        if matches!(words[to].as_str(), "keep" | "leave")
            && words.get(to + 1).is_some_and(|w| w == "it" || w == "them")
        {
            return Outcome::Unsure;
        }
        // "Find the cause and fix it. No, don't fix it yet": only the fixing.
        if matches!(words[to].as_str(), "dont" | "do" | "never") {
            let verb = &words[(to + 1 + usize::from(words[to] == "do")).min(words.len() - 1)];
            let part = (from + 2..at)
                .rev()
                .find(|&i| words[i] == *verb && words[i - 1] == "and");
            if let Some(part) = part {
                self.put(&[&tokens[..part - 1], &tokens[to..]]);
                return Outcome::Settled;
            }
        }
        // "Rename it to A. Scratch that, call it B": only the name is new.
        let says = |i: usize| words.get(i).map(String::as_str).unwrap_or_default();
        if matches!(says(to), "call" | "name") && matches!(says(to + 1), "it" | "them") {
            let named = gone
                .clone()
                .find(|&i| matches!(says(i), "rename" | "call" | "name"));
            let old = named.and_then(|named| {
                let last = gone.clone().rev().find(|&i| says(i) == "to" && i > named);
                last.map(|i| i + 1).filter(|&i| i < at)
            });
            if let Some(old) = old.filter(|_| to + 2 < tokens.len()) {
                self.put(&[&tokens[..old], &tokens[to + 2..]]);
                return Outcome::Settled;
            }
        }
        // "Take the customers who… and delete them. Rather than that just
        // move them": who "them" are is in the part that stays.
        if words[to..end].iter().any(|w| w == "them" || w == "it") {
            let part = (from + 3..at).rev().find(|&i| {
                words[i - 1] == "and"
                    && clauses::commands(&words, i)
                    && matches!(says(i + 1), "it" | "them")
            });
            if let Some(part) = part.filter(|&p| gone.contains(&p) && gone.end == at) {
                self.put(&[&tokens[..part], &tokens[to..]]);
                return Outcome::Settled;
            }
        }
        // A long request with one part of it changed: throwing the whole
        // request out would lose the rest.
        let kept = content(&words[gone.clone()])
            .iter()
            .filter(|w| !now.contains(w))
            .count();
        let changes_part = matches!(words[to].as_str(), "make" | "change" | "set");
        let next = content(&words[to..self.clause_end(end.min(words.len() - 1)).max(end)]);
        let shared = content(&words[gone.clone()])
            .iter()
            .filter(|w| next.contains(w))
            .count();
        let whole = sure == Sure::Whole || words[at..to].iter().any(|w| w == "that");
        let part_of_more = !whole && kept >= 5 && now.len() < kept;
        if kept >= 4
            && shared < 2
            && (changes_part || part_of_more || !clauses::commands(&words, gone.start))
        {
            return Outcome::Unsure;
        }
        let mut new = tokens[to..end].to_vec();
        // "Use a dropdown for the country, no, use a search box": still for
        // the country.
        let place = |w: &String| PREPOSITIONS.contains(&w.as_str());
        if sure != Sure::Whole
            && gone.end == at
            && words[to] == words[gone.start]
            && clauses::commands(&words, to)
            && !words[to..end].iter().any(place)
        {
            let tail = (gone.start + 2..at).find(|&i| place(&words[i]));
            if let Some(tail) = tail.filter(|&t| at - t <= 6) {
                let mark = |t: &str| -> String {
                    t[t.trim_end_matches([',', '.', '!', '?', ';']).len()..].to_string()
                };
                let last = new.len() - 1;
                let ends = mark(&new[last]);
                new[last] = new[last][..new[last].len() - ends.len()].to_string();
                new.extend_from_slice(&tokens[tail..at]);
                let last = new.len() - 1;
                let old = mark(&new[last]).len();
                new[last] = [&new[last][..new[last].len() - old], &ends].concat();
            }
        }
        if !self.name_pronoun(&mut new, &words[to..end], gone.clone()) {
            return Outcome::Unsure;
        }
        if tokens[gone.start].starts_with(char::is_uppercase) {
            if let Some(first) = new.first_mut() {
                let mut chars = first.chars();
                if let Some(c) = chars.next() {
                    *first = c.to_uppercase().chain(chars).collect();
                }
            }
        }
        if gone.end == at {
            self.put(&[&tokens[..gone.start], &new, &tokens[end..]]);
        } else {
            self.put(&[
                &tokens[..gone.start],
                &tokens[gone.end..at],
                &new,
                &tokens[end..],
            ]);
        }
        Outcome::Settled
    }

    /// Whether the word at `i` is a number, or a part of one.
    fn spelled(&self, i: usize) -> bool {
        self.words.get(i).is_some_and(|w| {
            matches!(w.as_str(), "one" | "zero" | "oh")
                || is_number(w) && w.chars().all(char::is_alphabetic)
        })
    }

    /// All the words of the number at `i`, up to `end`: "two hundred and
    /// fifty", "nine fifteen", "a hundred", "two and a half".
    fn whole_number(&self, i: usize, end: usize) -> std::ops::Range<usize> {
        let says = |i: usize| self.words.get(i).map(String::as_str).unwrap_or_default();
        let large = |i: usize| matches!(says(i), "hundred" | "thousand" | "million");
        if !self.spelled(i) {
            return i..i + 1;
        }
        let (mut from, mut to) = (i, i + 1);
        let pause = |i: usize| ends_clause(&self.tokens[i]);
        while from > 0 && !pause(from - 1) {
            if self.spelled(from - 1) {
                from -= 1;
            } else if says(from - 1) == "and" && from > 1 && large(from - 2) {
                from -= 2;
            } else {
                break;
            }
        }
        if large(from) && from > 0 && says(from - 1) == "a" {
            from -= 1;
        }
        while to < end && !pause(to - 1) {
            if self.spelled(to) {
                to += 1;
            } else if says(to) == "and" && large(to - 1) && to + 1 < end && self.spelled(to + 1) {
                to += 2;
            } else if says(to) == "and"
                && says(to + 1) == "a"
                && matches!(says(to + 2), "half" | "quarter")
                && to + 2 < end
            {
                to += 3;
                break;
            } else {
                break;
            }
        }
        from..to
    }

    /// "Send it to finance" after "send the report…" went: the report. Says
    /// whether what they mean is still clear.
    fn name_pronoun(
        &self,
        new: &mut Vec<String>,
        words: &[String],
        gone: std::ops::Range<usize>,
    ) -> bool {
        let old = &self.words[gone.clone()];
        let is_pronoun = |w: &str| matches!(w, "it" | "them");
        let dont = usize::from(words.first().is_some_and(|w| w == "dont"))
            + 2 * usize::from(words.starts_with(&["do".into(), "not".into()]));
        let stops = |w: &str| {
            PREPOSITIONS.contains(&w)
                || matches!(w, "and" | "but" | "so" | "because" | "if" | "when" | "that")
        };
        let thing = |start: usize| -> Vec<String> {
            // "Remove the banner on the home page. No, don't remove it": which
            // banner that was.
            let mut out: Vec<String> = self.tokens[gone.clone()][start..]
                .iter()
                .zip(&old[start..])
                .take_while(|(_, w)| !stops(w) || dont > 0 && PREPOSITIONS.contains(&w.as_str()))
                .map(|(t, _)| t.clone())
                .collect();
            if let Some(last) = out.last_mut() {
                *last = last.trim_end_matches([',', '.', ';', '!', '?']).to_string();
            }
            out
        };
        let mut place = None;
        if words.get(1 + dont).is_some_and(|w| is_pronoun(w)) {
            if clauses::commands(old, 0) || dont > 0 && old.first() == words.get(dont) {
                let mut name = thing(1);
                // "Call the variable count": the variable, not its name.
                if old[0] == "call" || old[0] == "name" {
                    name.truncate(2);
                }
                place = Some((1 + dont, name));
            } else if let Some(verb) = old.iter().position(|w| {
                matches!(
                    w.as_str(),
                    "has" | "have" | "must" | "should" | "can" | "needs" | "need"
                )
            }) {
                place = Some((1, self.tokens[gone.clone()][..verb].to_vec()));
            }
            // "Cancel my order. No, don't touch it": touch what?
            let there = old.iter().any(|w| is_pronoun(w));
            if place.is_none() && !there {
                return false;
            }
        } else if let Some(i) = (2..words.len())
            .find(|&i| is_pronoun(&words[i]) && PREPOSITIONS.contains(&words[i - 1].as_str()))
        {
            if let Some(p) = old.iter().rposition(|w| *w == words[i - 1]) {
                place = Some((i, thing(p + 1)));
            }
        }
        let Some((i, name)) = place else { return true };
        if name.iter().any(|t| is_pronoun(&bare(t))) {
            return true;
        }
        if name.is_empty() || name.len() > if dont > 0 { 9 } else { 6 } {
            return false;
        }
        let mut name = name;
        let mark: String = new[i].chars().skip_while(|c| c.is_alphanumeric()).collect();
        if let Some(last) = name.last_mut() {
            last.push_str(&mark);
        }
        new.splice(i..=i, name);
        true
    }

    /// "Actually forget the printer", "never mind the dark mode".
    fn forget(&mut self, at: usize, to: usize, sure: Sure) -> Option<Outcome> {
        let words = &self.words;
        let mut i = to;
        while let Some(w) = words.get(i) {
            if FILLS.contains(&w.as_str()) || w == "and" {
                i += 1;
            } else if words[i..].starts_with(&["you", "know", "what"].map(String::from)) {
                i += 3;
            } else {
                break;
            }
        }
        let says = |i: usize| words.get(i).map(String::as_str).unwrap_or_default();
        let mut thing = match (says(i), says(i + 1)) {
            ("never", "mind") => i + 2,
            ("nevermind" | "forget" | "skip" | "drop", _) => i + 1,
            ("not", _) if i > at => i + 1,
            // "Wait, we don't need age."
            ("we" | "i" | "you", "dont") if says(i + 2) == "need" => i + 3,
            _ => return None,
        };
        if says(thing) == "about" {
            thing += 1;
        }
        // "I always forget what to ask."
        if says(thing) == "what" {
            return None;
        }
        let end = self.clause_end(i);
        let end = (thing..end)
            .find(|&k| {
                matches!(
                    says(k),
                    "just"
                        | "nobody"
                        | "its"
                        | "instead"
                        | "because"
                        | "we"
                        | "and"
                        | "ive"
                        | "what"
                        | "i"
                )
            })
            .unwrap_or(end);
        let not = says(i) == "not";
        let end = if not { (thing + 1).min(end) } else { end };
        let pronoun = matches!(says(thing), "that" | "it" | "this");
        let end = if pronoun && clauses::commands(words, thing + 1) {
            thing + 1
        } else {
            end
        };
        let mut named: Vec<String> = words.get(thing..end)?.to_vec();
        // "Forget the region part": the region.
        if named.len() > 1
            && matches!(
                named[named.len() - 1].as_str(),
                "part" | "bit" | "thing" | "idea" | "one"
            )
        {
            named.pop();
        }
        let tokens = self.tokens.clone();
        if named.is_empty()
            || matches!(named[0].as_str(), "that" | "it" | "this") && named.len() < 3
        {
            // Nothing named: the last thing asked for.
            let rest = end.max(thing);
            if rest >= tokens.len() {
                return Some(if sure == Sure::Maybe {
                    Outcome::Fine
                } else {
                    Outcome::Unsure
                });
            }
            // "Never mind, leave it as it is": leave what?
            if matches!(says(rest + 1), "it" | "them") {
                return Some(Outcome::Unsure);
            }
            let from = self.starts(at).last().copied().unwrap_or(0);
            self.put(&[&tokens[..from], &tokens[rest..]]);
            return Some(Outcome::Settled);
        }
        let about = content(&named);
        let find = |named: &[String]| {
            (0..at.saturating_sub(named.len().max(1) - 1))
                .rev()
                .find(|&k| !named.is_empty() && words[k..k + named.len()] == *named)
        };
        let mut found = find(&named);
        if found.is_none() && matches!(named[0].as_str(), "the" | "a" | "my" | "that") {
            named.remove(0);
            found = find(&named);
        }
        // "Tom and Pete, sorry, not Pete, Paul": Paul in his place.
        if let Some(k) = found.filter(|_| not && end < tokens.len()) {
            let next = matches!(
                says(end),
                "and" | "but" | "just" | "only" | "because" | "its" | "we" | "i" | "nobody" | "so"
            );
            if !next && !clauses::opens(words, end) {
                let stop = (end + 1..self.clause_end(end))
                    .find(|&i| matches!(says(i), "and" | "but" | "so" | "because" | "then"))
                    .unwrap_or(self.clause_end(end));
                if stop - end > 3 {
                    return Some(Outcome::Unsure);
                }
                let mut value = tokens[end..stop].to_vec();
                let last = value.len() - 1;
                value[last] = in_place_of(&tokens[k + named.len() - 1], &value[last]);
                self.put(&[
                    &tokens[..k],
                    &value,
                    &tokens[k + named.len()..at],
                    &tokens[stop..],
                ]);
                return Some(Outcome::Settled);
            }
        }
        let gone = match found {
            // One of several: "…and the printer".
            Some(k) if k > 0 && (says(k - 1) == "and" || tokens[k - 1].ends_with(',')) => {
                let start = if says(k - 1) == "and" { k - 1 } else { k };
                Some(start..k + named.len())
            }
            // "…by month and by region".
            Some(k)
                if k > 1
                    && says(k - 2) == "and"
                    && (PREPOSITIONS.contains(&says(k - 1))
                        || matches!(says(k - 1), "the" | "a" | "my")) =>
            {
                Some(k - 2..k + named.len())
            }
            _ if not => None,
            _ => {
                let starts = self.starts(at);
                starts
                    .iter()
                    .enumerate()
                    .rev()
                    .map(|(n, &s)| s..starts.get(n + 1).copied().unwrap_or(at))
                    .find(|r| {
                        let there = content(&words[r.clone()]);
                        !about.is_empty() && about.iter().all(|w| there.contains(w))
                    })
            }
        };
        let gone = gone?;
        // "…nobody uses it": the reason goes with it.
        let mut rest = end;
        if says(rest) == "ive" && says(rest + 1) == "got" && says(rest + 2) == "one" {
            rest += 3;
        }
        while matches!(says(rest), "nobody" | "its" | "we" | "because" | "thats")
            || says(rest) == "that" && says(rest + 1) == "one"
        {
            rest = self.clause_end(rest);
        }
        self.put(&[
            &tokens[..gone.start],
            &tokens[gone.end..at],
            &tokens[rest..],
        ]);
        Some(Outcome::Settled)
    }

    /// "Can you, the, I mean what I want is a list": the start they gave up
    /// on.
    fn start_over(&mut self) {
        const AGAIN: [&str; 4] = ["i", "mean", "what", "i"];
        let Some(at) = (1..self.words.len().saturating_sub(5)).find(|&at| {
            AGAIN
                .iter()
                .enumerate()
                .all(|(n, w)| self.words[at + n] == *w)
        }) else {
            return;
        };
        let from = clauses::starts(
            &self.tokens[..at]
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            &self.words[..at],
        )
        .pop()
        .unwrap_or(0);
        if at - from <= 6 {
            let kept: Vec<String> = [&self.tokens[..from], &self.tokens[at + 2..]].concat();
            *self = Line::of(kept);
        }
    }

    /// Corrections made long after: "…and the number of people is 45, not
    /// 30", "I said green but make it dark blue".
    fn late(&mut self) {
        again(|| self.not_that());
        again(|| self.the_other_ones());
        again(|| self.i_said());
        again(|| self.i_said_a_number());
        again(|| self.the_number_of_it());
        again(|| self.said_again());
    }

    /// "The discount is 10 percent… wait, the discount should be 15 percent".
    fn said_again(&mut self) -> bool {
        for at in 3..self.tokens.len().saturating_sub(3) {
            let Some((len, _)) = self.marker(at) else {
                continue;
            };
            let to = at + len;
            let says = |i: usize| self.words.get(i).map(String::as_str).unwrap_or_default();
            let sets = matches!(says(to), "make" | "change") && says(to + 1) == "it";
            if to >= self.tokens.len() || clauses::commands(&self.words, to) && !sets {
                continue;
            }
            let end = self.clause_end(to);
            let clause = &self.words[to..end];
            if clause.len() > 12
                || clause.iter().any(|w| {
                    matches!(
                        w.as_str(),
                        "if" | "when" | "unless" | "for" | "only" | "except"
                    )
                })
            {
                continue;
            }
            let is_number = |i: usize| same_kind(&self.tokens[i], "7");
            let unit = |i: usize| says(i + 1);
            let Some(new) = (to + 2..end).find(|&i| is_number(i)) else {
                continue;
            };
            let mut about = content(&self.words[to..new]);
            about.retain(|w| !self::is_number(w));
            // "The new price" isn't "the old price".
            let which = |w: &&String| {
                matches!(
                    w.as_str(),
                    "new"
                        | "old"
                        | "previous"
                        | "current"
                        | "next"
                        | "first"
                        | "second"
                        | "last"
                        | "other"
                )
            };
            let which_one = self.words[to..new].iter().find(which);
            let Some(old) = (1..at).rev().find(|&i| {
                is_number(i)
                    && unit(i) == unit(new)
                    && unit(i).len() > 1
                    && self.words[i.saturating_sub(6)..i].iter().rev().find(which) == which_one
                    && (sets && says(i + 2).len() > 1 && says(i + 2) == says(new + 2) || {
                        // About all the same: "the new price" isn't "the
                        // old price".
                        let there = content(&self.words[i.saturating_sub(6)..i]);
                        !about.is_empty() && about.iter().all(|w| there.contains(w))
                    })
            }) else {
                continue;
            };
            let tokens = self.tokens.clone();
            let value = in_place_of(&tokens[old], &tokens[new]);
            let mut from = at;
            while from > old + 2 && clauses::is_lead(&self.words[from - 1]) {
                from -= 1;
            }
            // "…the first five items in the sidebar": that's new too.
            let tail = (new + 2).min(end);
            let more = !sets && !content(&self.words[tail..end]).is_empty();
            self.put(&[
                &tokens[..old],
                &[value],
                &tokens[old + 1..from],
                &tokens[if more { tail } else { end }..],
            ]);
            return true;
        }
        false
    }

    fn not_that(&mut self) -> bool {
        for i in 2..self.tokens.len().saturating_sub(1) {
            if self.words[i] != "not" {
                continue;
            }
            let says = |i: usize| self.words.get(i).map(String::as_str).unwrap_or_default();
            // "45, not 30", "twelve slides not fifteen".
            let Some(new) = [i - 1, i - 2]
                .into_iter()
                .find(|&n| same_kind(&self.tokens[n], &self.tokens[i + 1]))
            else {
                continue;
            };
            let starts = self.starts(self.tokens.len());
            let from = starts.iter().rev().find(|&&s| s < i).copied().unwrap_or(0);
            let wrong = &self.words[i + 1];
            let Some(old) = (0..from.min(new)).rev().find(|&k| self.words[k] == *wrong) else {
                continue;
            };
            // "The page shows 5, not 3" says what is wrong, and changes no
            // 3 said about something else.
            let near = content(&self.words[old.saturating_sub(8)..(old + 9).min(from)]);
            let about_it = content(&self.words[from..i])
                .iter()
                .filter(|w| {
                    !matches!(
                        w.as_str(),
                        "numbe"
                            | "total"
                            | "amoun"
                            | "date"
                            | "time"
                            | "said"
                            | "meant"
                            | "mean"
                            | "thing"
                    )
                })
                .all(|w| {
                    near.contains(w) || self.words[new].starts_with(w.as_str()) || number_word(w)
                });
            if !about_it {
                continue;
            }
            // "Half past nine", "a quarter to ten": all of it is the time.
            let half = new >= 2
                && matches!(says(new - 1), "past" | "to")
                && matches!(says(new - 2), "half" | "quarter");
            let lead = if half {
                new - 2 - usize::from(new >= 3 && says(new - 3) == "a")
            } else {
                new
            };
            let right = self.tokens[lead..=new].join(" ");
            let mut tokens = self.tokens.clone();
            for k in 0..=old {
                // The same number of something else stays.
                if self.words[k] == *wrong && (k == old || self.words[k + 1] == self.words[old + 1])
                {
                    tokens[k] = in_place_of(&tokens[k], &right);
                }
            }
            // "Oh, one thing, doors open at…": all of it only says so.
            let sentence = (0..from)
                .rev()
                .find(|&k| self.tokens[k].ends_with(['.', '?', '!']))
                .map_or(0, |k| k + 1);
            let from = if from - sentence <= 5
                && matches!(says(sentence), "oh" | "sorry" | "wait")
                && sentence > old
            {
                sentence
            } else {
                from
            };
            // The clause only says so; anything longer stays without "not 30".
            // A reason needs what it is the reason for.
            let why = matches!(says(i + 2), "because" | "since" | "so");
            let (cut, end) = if i - from <= 12 && !why {
                (from, i + 2)
            } else {
                (i, i + 2)
            };
            let mut rest = tokens[end..].to_vec();
            if cut == from && rest.first().is_some_and(|t| bare(t) == "and") && from == 0 {
                rest.remove(0);
            }
            self.put(&[&tokens[..cut], &rest]);
            return true;
        }
        false
    }

    /// "…into the blue crates. Oh, and not blue crates, the grey ones."
    fn the_other_ones(&mut self) -> bool {
        let says = |i: usize| self.words.get(i).map(String::as_str).unwrap_or_default();
        for i in 3..self.tokens.len().saturating_sub(4) {
            let first = i + 1 + usize::from(says(i + 1) == "the");
            if says(i) != "not" || !clauses::is_lead(says(i - 1)) {
                continue;
            }
            let Some(the) = (first + 1..=first + 2)
                .find(|&k| says(k) == "the" && matches!(says(k + 2), "one" | "ones"))
            else {
                continue;
            };
            let wrong = &self.words[first..the];
            let Some(old) = (0..i - 1)
                .rev()
                .find(|&k| self.words[k..].starts_with(wrong))
            else {
                continue;
            };
            let mut from = i;
            while from > old + wrong.len() && clauses::is_lead(says(from - 1)) {
                from -= 1;
            }
            let mut tokens = self.tokens.clone();
            tokens[old] = in_place_of(&tokens[old], &tokens[the + 1]);
            self.put(&[&tokens[..from], &tokens[the + 3..]]);
            return true;
        }
        false
    }

    /// "…as JSON. Actually forget the JSON, plain text is fine."
    fn is_fine(&mut self) -> bool {
        let says = |i: usize| self.words.get(i).map(String::as_str).unwrap_or_default();
        for i in 3..self.tokens.len().saturating_sub(3) {
            if !matches!(says(i), "forget" | "skip" | "drop") || !self.lets_go(i) {
                continue;
            }
            let first = i + 1 + usize::from(says(i + 1) == "the");
            let Some(is) = (first + 2..first + 7).find(|&k| {
                says(k) == "is"
                    && matches!(says(k + 1), "fine" | "enough" | "ok" | "okay" | "better")
            }) else {
                continue;
            };
            let new = first + 1;
            let Some(old) = (1..i).rev().find(|&k| self.words[k] == self.words[first]) else {
                continue;
            };
            if says(first).len() < 3 || is - new > 3 {
                continue;
            }
            let mut from = i;
            while from > old + 1
                && (clauses::is_lead(says(from - 1)) || FILLS.contains(&says(from - 1)))
            {
                from -= 1;
            }
            let tokens = self.tokens.clone();
            let mut value = tokens[new..is].to_vec();
            let last = value.len() - 1;
            value[last] = in_place_of(&tokens[old], &value[last]);
            self.put(&[
                &tokens[..old],
                &value,
                &tokens[old + 1..from],
                &tokens[is + 2..],
            ]);
            return true;
        }
        false
    }

    /// "…and 20 percent off hats. Oh, the hats are 15 percent."
    fn the_number_of_it(&mut self) -> bool {
        let words = &self.words;
        let says = |i: usize| words.get(i).map(String::as_str).unwrap_or_default();
        for at in 3..self.tokens.len().saturating_sub(4) {
            if !matches!(says(at), "oh" | "sorry" | "wait" | "no") || says(at + 1) != "the" {
                continue;
            }
            let (thing, new) = (says(at + 2), at + 4);
            if !matches!(says(at + 3), "is" | "are" | "should")
                || !same_kind(&self.tokens[new], "7")
            {
                continue;
            }
            let Some(old) = (0..at).rev().find(|&i| {
                same_kind(&self.tokens[i], "7")
                    && says(i + 1) == says(new + 1)
                    && words[i + 1..(i + 5).min(at)].iter().any(|w| w == thing)
            }) else {
                continue;
            };
            let tokens = self.tokens.clone();
            let value = in_place_of(&tokens[old], &tokens[new]);
            self.put(&[
                &tokens[..old],
                &[value],
                &tokens[old + 1..at],
                &tokens[(new + 2).min(tokens.len())..],
            ]);
            return true;
        }
        false
    }

    /// "Sorry, I said eighty people, I checked and it's a hundred and
    /// twenty".
    fn i_said_a_number(&mut self) -> bool {
        let words = &self.words;
        let says = |i: usize| words.get(i).map(String::as_str).unwrap_or_default();
        for i in 2..words.len() {
            if says(i) != "said" || says(i - 1) != "i" || !is_number(says(i + 1)) {
                continue;
            }
            let Some(new) = (i + 3..(i + 16).min(words.len())).find(|&k| {
                matches!(says(k - 1), "its" | "is" | "be" | "it" | "actually")
                    && (is_number(says(k)) || says(k) == "a" && is_number(says(k + 1)))
            }) else {
                continue;
            };
            let mut stop = new + 1;
            while is_number(says(stop)) || says(stop) == "and" && is_number(says(stop + 1)) {
                stop += 1;
                if self.tokens[stop - 1].ends_with([',', '.']) {
                    break;
                }
            }
            // The same number of the same thing, said before.
            let thing = says(i + 2);
            let mut from = i - 1;
            let lead = |w: &str| {
                clauses::is_lead(w)
                    || matches!(
                        w,
                        "sorry"
                            | "wait"
                            | "at"
                            | "the"
                            | "beginning"
                            | "start"
                            | "earlier"
                            | "actually"
                    )
            };
            while from > 0
                && lead(says(from - 1))
                && !self.tokens[from - 1].ends_with(['.', '?', '!'])
            {
                from -= 1;
            }
            let Some(old) = (0..from)
                .rev()
                .find(|&k| says(k) == says(i + 1) && (says(k + 1) == thing || thing.is_empty()))
            else {
                continue;
            };
            let tokens = self.tokens.clone();
            let mut value = tokens[new..stop].to_vec();
            let last = value.len() - 1;
            value[last] = in_place_of(&tokens[old], &value[last]);
            self.put(&[
                &tokens[..old],
                &value,
                &tokens[old + 1..from],
                &tokens[stop..],
            ]);
            return true;
        }
        false
    }

    fn i_said(&mut self) -> bool {
        for i in 2..self.tokens.len() {
            if self.words[i] != "said" || self.words[i - 1] != "i" {
                continue;
            }
            let Some(but) =
                (i + 2..(i + 9).min(self.words.len())).find(|&k| self.words[k] == "but")
            else {
                continue;
            };
            let mut end = self.tokens.len();
            for k in but + 1..self.tokens.len() {
                if self.tokens[k].ends_with(['.', '?', '!', ';']) {
                    end = k + 1;
                    break;
                }
                if k > but + 3
                    && matches!(self.words[k].as_str(), "and" | "then" | "also")
                    && clauses::opens(&self.words, k + 1)
                {
                    end = k;
                    break;
                }
            }
            // "…but if the screen is small, only five" adds a case.
            if self.words[but..end].iter().any(|w| {
                matches!(
                    w.as_str(),
                    "if" | "when" | "unless" | "for" | "only" | "except"
                )
            }) {
                continue;
            }
            let new = (but + 1..end).find(|&k| {
                !matches!(
                    self.words[k].as_str(),
                    "actually"
                        | "make"
                        | "it"
                        | "that"
                        | "lets"
                        | "go"
                        | "with"
                        | "i"
                        | "meant"
                        | "mean"
                        | "change"
                        | "to"
                        | "want"
                        | "should"
                        | "be"
                        | "its"
                        | "now"
                        | "use"
                        | "really"
                        | "just"
                )
            });
            let Some(new) = new else { continue };
            let stop = (new..end)
                .find(|&k| self.words[k] == "instead")
                .unwrap_or(end);
            let said = self.words[i + 1..but].to_vec();
            if stop == new || stop - new > 6 || said.is_empty() {
                continue;
            }
            let mut from = i - 1;
            if let Some(about) = (from.saturating_sub(6)..from)
                .rev()
                .find(|&k| matches!(self.words[k].as_str(), "about" | "for" | "on"))
            {
                from = about;
            }
            while from > 0
                && (clauses::is_lead(&self.words[from - 1]) || self.words[from - 1] == "wait")
            {
                from -= 1;
            }
            if said.len() > from {
                continue;
            }
            let Some(old) = (0..=from - said.len())
                .rev()
                .find(|&k| self.words[k..k + said.len()] == said[..])
            else {
                continue;
            };
            let tokens = self.tokens.clone();
            let mut value: Vec<String> = tokens[new..stop].to_vec();
            let after: String = tokens[old + said.len() - 1]
                .chars()
                .rev()
                .take_while(|c| !c.is_alphanumeric())
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            if let Some(last) = value.last_mut() {
                *last = [
                    last.trim_end_matches(|c: char| !c.is_alphanumeric()),
                    &after,
                ]
                .concat();
            }
            self.put(&[
                &tokens[..old],
                &value,
                &tokens[old + said.len()..from],
                &tokens[end..],
            ]);
            return true;
        }
        false
    }
}

/// Whether `after` is `before` with only something taken back: the same
/// words in the same order, less one run that ends in a marker. Whatever was
/// said after the marker has to be there, since that is what they meant.
pub fn only_took_back(before: &str, after: &str) -> bool {
    let line = Line::new(before);
    let kept: Vec<String> = after
        .split_whitespace()
        .map(bare)
        .filter(|w| !w.is_empty())
        .collect();
    // Which words of `before` are left, matched from the end: a restart
    // repeats words, and the later ones are the ones that count.
    let mut left = vec![false; line.words.len()];
    let mut n = kept.len();
    for i in (0..line.words.len()).rev() {
        if line.words[i].is_empty() {
            left[i] = true;
        } else if n > 0 && kept[n - 1] == line.words[i] {
            left[i] = true;
            n -= 1;
        }
    }
    if n > 0 || kept.is_empty() {
        return false;
    }
    let mut runs: Vec<std::ops::Range<usize>> = Vec::new();
    for (i, _) in left.iter().enumerate().filter(|(_, left)| !**left) {
        match runs.last_mut() {
            Some(run) if run.end == i => run.end = i + 1,
            _ => runs.push(i..i + 1),
        }
    }
    !runs.is_empty()
        && runs.iter().all(|run| {
            // Something before the marker, the marker, and nothing after it.
            let kept = [&line.words[..run.start], &line.words[run.end..]].concat();
            (run.start + 1..run.end).any(|at| {
                line.marker(at).is_some_and(|(len, sure)| {
                    let end = at + len;
                    // A "don't" or an "if" that goes is more than a change
                    // of mind.
                    sure != Sure::Maybe
                        && (sure == Sure::Whole
                            || end >= line.words.len()
                            || only_changed(&line.words, at, end, &kept))
                        && !line.words[run.start..at].iter().any(|w| {
                            clauses::is_condition(w)
                                || matches!(
                                    w.as_str(),
                                    "not" | "dont" | "never" | "without" | "only" | "except" | "no"
                                )
                        })
                        && (end >= run.end
                            || line.words[end..run.end]
                                .iter()
                                .all(|w| clauses::is_lead(w) || FILLS.contains(&w.as_str())))
                }) && at - run.start <= 25
            })
        })
}

/// The start of a word that belongs to a time or a number: "half past nine".
fn number_word(stem: &str) -> bool {
    matches!(stem, "half" | "past" | "quart") || is_number(stem)
}

/// A number, in figures or in words.
pub fn is_number(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_digit())
        || matches!(
            word,
            "two"
                | "three"
                | "four"
                | "five"
                | "six"
                | "seven"
                | "eight"
                | "nine"
                | "ten"
                | "eleven"
                | "twelve"
                | "thirteen"
                | "fourteen"
                | "fifteen"
                | "sixteen"
                | "seventeen"
                | "eighteen"
                | "nineteen"
                | "twenty"
                | "thirty"
                | "forty"
                | "fifty"
                | "sixty"
                | "seventy"
                | "eighty"
                | "ninety"
                | "hundred"
                | "thousand"
                | "million"
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Found by a reader who set out to break the rules: all of these lost or
    /// turned round what was said.
    #[test]
    fn ordinary_words_take_nothing_back() {
        let mut wrong = 0;
        for said in [
            "take 2 tablets, wait 4 hours, take 2 more tablets",
            "retry 3 times, wait 5 seconds between tries",
            "bake it for 20 minutes, wait 10 minutes, then cut it",
            "the red one, no blue anywhere please",
            "paint the wall white, no grey please",
            "give me 3 ideas, no 5 star hotels in them",
            "use red for errors, actually green is fine for success",
            "show 3 items on mobile and 5 items on desktop, actually 4 on tablets",
            "answer with yes or no, no explanation",
            "reply with one word, yes or no, no punctuation",
            "allow yes or no, no other answers",
            "if the user clicks no, actually delete the draft",
            "if the test says no, wait and try again",
            "if the answer is no, wait for the user to pick something else",
            "the character says i changed my mind and leaves the room",
            "people say i changed my mind when they cancel, add this as a cancel reason",
            "turn the light on, wait, turn the light off",
            "click login, wait, click login again",
            "add a button that says forget this device and make it remove the device from the list",
            "save the draft, then forget the draft id",
            "ask if they want sugar, if no, skip the sugar",
            "the order has 3 items. the page shows 5, not 3",
            "invite 10 people to the dinner and set the table for 12, not 10",
            "the docs say the timeout is 30 seconds. the app uses 60, not 30",
            "the meeting is on monday. the calendar shows tuesday, not monday, so fix the calendar",
            "make sure the tests pass and dont forget that the api needs a key",
            "run the build and ignore that warning about fonts",
            "test 1 passes, actually test 2 fails",
            "the old price is 10 percent, actually the new price is 15 percent",
            "write to anna and say sorry for the delay",
            "check what the function actually returns and what it does",
            "add a spelling correction step and a correction log",
            "email anna the report, actually email ben the report too",
        ] {
            let done = settle(said).text;
            if done != said {
                println!("{said}\n  -> {done}");
                wrong += 1;
            }
        }
        assert_eq!(wrong, 0);
    }

    #[test]
    fn a_condition_stays_when_its_request_changes() {
        let said = "if the file is missing create it no wait throw an error";
        assert!(settle(said).text.contains("if the file is missing"));
        for (said, answer) in [
            (
                "if the answer is no, wait for the user to pick something else",
                "wait for the user to pick something else",
            ),
            (
                "don't delete the photos, and if the colour is teal or rather a greenish blue tell me",
                "a greenish blue tell me",
            ),
        ] {
            assert!(!only_took_back(said, answer), "{said}");
        }
    }

    fn settled(said: &str) -> String {
        let done = settle(said);
        assert!(!done.open, "left open: {}", done.text);
        done.text
    }

    #[test]
    fn a_request_is_replaced_by_the_one_that_follows() {
        for (said, meant) in [
            ("on the home page remove the notification bell no actually keep the bell but only make it light up when there are unread updates",
             "on the home page keep the bell but only make it light up when there are unread updates"),
            ("Move settings into the profile page, wait, actually keep settings accessible from the top right.",
             "Keep settings accessible from the top right."),
            ("send the report to marketing actually no send it to finance and attach the spreadsheet",
             "send the report to finance and attach the spreadsheet"),
            ("write a blog post about our launch wait instead write a short press release about it with a quote",
             "write a short press release about our launch with a quote"),
            ("summarise this article in five points what i meant was summarise it in one paragraph and keep the author's name",
             "summarise this article in one paragraph and keep the author's name"),
            ("delete the old backups wait no don't delete anything just list the backups that are older than a year",
             "don't delete anything just list the backups that are older than a year"),
            ("add a popup that asks for feedback rather than doing that put a small link in the footer that opens the feedback form",
             "put a small link in the footer that opens the feedback form"),
        ] {
            assert_eq!(settled(said), meant);
        }
    }

    #[test]
    fn a_word_or_a_value_is_replaced_in_its_place() {
        for (said, meant) in [
            ("rename the function getUser to fetchUser no wait loadUser and update every place that calls it",
             "rename the function getUser to loadUser and update every place that calls it"),
            ("write an email to daniel no sorry to danielle asking whether she can come",
             "write an email to danielle asking whether she can come"),
            ("book a table for four on friday at seven at an italian place no make that saturday but keep everything else",
             "book a table for four on saturday at seven at an italian place but keep everything else"),
            ("the button should be blue and say sign up free actually make it say start free trial and put it above the fold",
             "the button should be blue and say start free trial and put it above the fold"),
            ("create a table with name age and city scratch that just a list of names sorted by city",
             "create just a list of names sorted by city"),
            ("set the font size to 14 no 16 actually 15 and use the same size on mobile",
             "set the font size to 15 and use the same size on mobile"),
        ] {
            assert_eq!(settled(said), meant);
        }
    }

    #[test]
    fn what_was_corrected_much_later_is_corrected_where_it_was_said() {
        assert_eq!(
            settled("plan a workshop for 30 people in march with a projector and send me a list of rooms and wait the number of people is 45 not 30"),
            "plan a workshop for 45 people in march with a projector and send me a list of rooms"
        );
        assert_eq!(
            settled("use green as the main colour then add a map with our address oh and about the colour i said green but make it dark blue instead"),
            "use dark blue as the main colour then add a map with our address"
        );
        // A case of its own, not a correction.
        let said = "the cards should show the last ten and about the cards i said last ten but if the screen is small only show five";
        assert_eq!(settle(said).text, said);
    }

    #[test]
    fn something_named_can_be_dropped() {
        assert_eq!(
            settled("write unit tests for the parser and the lexer and the printer actually forget the printer nobody uses it"),
            "write unit tests for the parser and the lexer"
        );
        assert_eq!(
            settled("add dark mode to the site never mind the dark mode just fix the contrast of the grey text on white"),
            "just fix the contrast of the grey text on white"
        );
    }

    #[test]
    fn words_that_only_sound_like_a_correction_change_nothing() {
        for said in [
            "check whether the export button actually works on windows and explain what actually happens when the file is empty",
            "if there are no results show a friendly message and no spinner and make sure no data is lost",
            "wait for the upload to finish before you show the preview",
            "there should be no ads and no popups",
            "the page is slow actually the images are huge",
        ] {
            let done = settle(said);
            assert_eq!(done.text, said);
            assert!(!done.open);
        }
        assert_eq!(
            settled("translate the menu into french and wait also translate the allergy notes"),
            "translate the menu into french and also translate the allergy notes"
        );
    }

    #[test]
    fn a_part_of_a_long_request_never_takes_the_rest_with_it() {
        let said = "add a big banner at the top that links to the winter sale page with a countdown no wait make the banner small";
        let done = settle(said);
        assert!(done.text.contains("winter sale"), "{}", done.text);
    }

    #[test]
    fn a_thing_named_and_replaced_is_replaced_where_it_was_said() {
        for (said, meant) in [
            (
                "paint the hall in green with a white ceiling and new lamps, on second thought not green, do light grey, the rest stays",
                "paint the hall in light grey with a white ceiling and new lamps, the rest stays",
            ),
            (
                "write to Omar at the garage about the brakes, wait no not Omar he retired, it should go to Lena, and ask for a price",
                "write to Lena at the garage about the brakes, and ask for a price",
            ),
            (
                "rename getUser to loadUser, scratch that, call it fetchProfile, and update the callers",
                "rename getUser to fetchProfile, and update the callers",
            ),
            (
                "find the photos that are blurry and delete them, rather than doing that just move them to a folder called Review",
                "find the photos that are blurry and just move them to a folder called Review",
            ),
            (
                "plan a party for sixty guests with cake for all and music. Oh and sorry I said sixty guests, I counted again and it's eighty five, so order enough cake",
                "plan a party for eighty five guests with cake for all and music. so order enough cake",
            ),
        ] {
            assert_eq!(settled(said), meant);
        }
    }

    #[test]
    fn only_the_part_they_name_is_replaced() {
        for (said, meant) in [
            (
                "Plan a week by the sea with my parents, they're 70 and 75, staying at the campsite. On second thought, stay at the hotel, because the campsite has no lift. We leave on Friday.",
                "Plan a week by the sea with my parents, they're 70 and 75, staying at the hotel, because the campsite has no lift. We leave on Friday.",
            ),
            (
                "write a shell script that sorts my music by year, wait instead make it a Ruby script, and skip empty folders",
                "write a Ruby script that sorts my music by year, and skip empty folders",
            ),
            (
                "proofread chapter 3 for spelling, what i meant was chapter 5, and list what you change",
                "proofread chapter 5 for spelling, and list what you change",
            ),
            (
                "write to dr Lin about the scan, no hang on, it's prof Lin, and ask for a copy",
                "write to prof Lin about the scan, and ask for a copy",
            ),
            (
                "add a switch called beta that's on for 5 percent of people scratch that make it off for everyone and let me change it",
                "add a switch called beta that's off for everyone and let me change it",
            ),
            (
                "write me a poem for our shop window about six lines actually you know what forget the poem i've got one what i need is a short note to customers",
                "what i need is a short note to customers",
            ),
            (
                "print 40 copies for staff and 10 copies for guests. Oh, the guests is 12 copies.",
                "print 40 copies for staff and 12 copies for guests.",
            ),
            (
                "a sign saying 10 percent off shoes and 25 percent off coats. Oh, the coats are 30 percent. Use big letters.",
                "a sign saying 10 percent off shoes and 30 percent off coats. Use big letters.",
            ),
            (
                "reserva una mesa para 4 personas el viernes no perdona 6 personas y pregunta por el menú",
                "reserva una mesa para 6 personas el viernes y pregunta por el menú",
            ),
            (
                "احجز طاولة لأربعة أشخاص لا لحظة لستة أشخاص يوم الجمعة",
                "احجز طاولة لستة أشخاص يوم الجمعة",
            ),
        ] {
            assert_eq!(settled(said), meant);
        }
    }

    #[test]
    fn a_correction_at_the_end_reaches_back() {
        for (said, meant) in [
            (
                "a flyer for the concert, doors open at seven and it ends at ten. Oh, one thing, doors open at half past six, not seven.",
                "a flyer for the concert, doors open at half past six and it ends at ten.",
            ),
            (
                "a quiz with twenty questions about space for my class. oh and it should be ten questions not twenty because we only have an hour",
                "a quiz with ten questions about space for my class. oh and it should be ten questions because we only have an hour",
            ),
            (
                "tell them to put the files in the red folders and lock the door, oh and not red folders, the green ones, and thank them",
                "tell them to put the files in the green folders and lock the door, and thank them",
            ),
            (
                "Export the list as CSV and mail it to me. Actually skip the CSV, a spreadsheet is fine. Keep the order.",
                "Export the list as a spreadsheet and mail it to me. Keep the order.",
            ),
            (
                "make a poster for the garden party scratch that the neighbours don't want visitors just write a card for my aunt",
                "the neighbours don't want visitors just write a card for my aunt",
            ),
        ] {
            assert_eq!(settled(said), meant);
        }
    }

    #[test]
    fn what_was_not_taken_back_stays() {
        assert_eq!(
            settled("Write a script that reads sales.csv, groups by region, and writes totals to out.json. Actually, make that by month instead of region. Use only the standard library."),
            "Write a script that reads sales.csv, groups by month, and writes totals to out.json. Use only the standard library."
        );
        assert_eq!(
            settled("read the file group it by region and write the totals to out.json actually make that by month"),
            "read the file group it by month and write the totals to out.json"
        );
        assert_eq!(
            settled("create a user model with email name and age wait we don't need age and email has to be unique"),
            "create a user model with email name and email has to be unique"
        );
    }

    #[test]
    fn a_model_may_only_take_words_out() {
        let said = "reserva una mesa para dos el viernes no espera mejor el sábado a las nueve";
        assert!(only_took_back(
            said,
            "reserva una mesa para dos el sábado a las nueve"
        ));
        // It dropped what they settled on.
        assert!(!only_took_back(
            said,
            "reserva una mesa para dos el viernes"
        ));
        assert!(!only_took_back(
            said,
            "reserva una mesa para dos el domingo a las nueve"
        ));
        assert!(!only_took_back(
            "move settings into the profile page wait actually keep settings at the top right and make the page faster",
            "move settings into the profile page and make the page faster"
        ));
        // Nothing was taken back at all.
        assert!(!only_took_back(said, said));
    }

    #[test]
    fn other_languages_restart_the_same_way() {
        assert_eq!(
            settled("reserva una mesa para dos el viernes no espera mejor el sábado a las nueve"),
            "reserva una mesa para dos el sábado a las nueve"
        );
    }
}
