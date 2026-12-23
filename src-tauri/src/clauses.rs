//! Spoken text in its clauses: where one ends and the next begins, when
//! nobody says "full stop".
//!
//! English only. Other languages are cut at their sentence marks.

/// Letters and digits in small, with the marks a word carries inside
/// ("don't" is "dont", "auth.ts" is "authts"). "We'll" isn't "well".
pub fn bare(word: &str) -> String {
    let bare: String = word
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    if word.contains(['\'', '’']) {
        match bare.as_str() {
            "well" => return "wewill".into(),
            "hell" => return "hewill".into(),
            "shell" => return "shewill".into(),
            _ => {}
        }
    }
    bare
}

/// Verbs people start a request with, and hardly ever use as a noun.
const VERBS: &[&str] = &[
    "add",
    "allow",
    "analyse",
    "analyze",
    "arrange",
    "ask",
    "assume",
    "attach",
    "avoid",
    "bring",
    "bump",
    "calculate",
    "choose",
    "clean",
    "combine",
    "compare",
    "confirm",
    "convert",
    "create",
    "delete",
    "describe",
    "disable",
    "do",
    "dont",
    "draw",
    "email",
    "enable",
    "ensure",
    "exclude",
    "explain",
    "extract",
    "figure",
    "find",
    "finish",
    "fix",
    "follow",
    "generate",
    "get",
    "give",
    "go",
    "help",
    "hide",
    "ignore",
    "implement",
    "improve",
    "include",
    "increase",
    "install",
    "investigate",
    "keep",
    "leave",
    "let",
    "lets",
    "limit",
    "make",
    "merge",
    "migrate",
    "move",
    "never",
    "organise",
    "organize",
    "prepare",
    "preserve",
    "print",
    "provide",
    "put",
    "read",
    "recommend",
    "redesign",
    "redo",
    "reduce",
    "refactor",
    "remember",
    "remove",
    "rename",
    "replace",
    "reply",
    "respect",
    "respond",
    "rewrite",
    "run",
    "say",
    "send",
    "set",
    "shorten",
    "simplify",
    "sort",
    "split",
    "start",
    "stop",
    "suggest",
    "summarise",
    "summarize",
    "swap",
    "take",
    "tell",
    "translate",
    "treat",
    "try",
    "turn",
    "use",
    "verify",
    "wait",
    "write",
];

/// These are as often a noun ("the test", "a list"), so what follows decides.
const EITHER: &[&str] = &[
    "answer",
    "balance",
    "book",
    "build",
    "call",
    "change",
    "check",
    "code",
    "copy",
    "cover",
    "cut",
    "debug",
    "deploy",
    "design",
    "document",
    "drop",
    "edit",
    "estimate",
    "focus",
    "format",
    "group",
    "highlight",
    "house",
    "link",
    "list",
    "log",
    "look",
    "mark",
    "match",
    "mention",
    "note",
    "open",
    "order",
    "paint",
    "pick",
    "plan",
    "point",
    "post",
    "propose",
    "review",
    "search",
    "schedule",
    "show",
    "skip",
    "store",
    "study",
    "test",
    "update",
    "work",
];

/// A word that can only stand before a noun, or before a verb that isn't a
/// request ("to fix", "you keep").
const NOT_BEFORE_VERB: &[&str] = &[
    "a",
    "an",
    "the",
    "my",
    "your",
    "our",
    "their",
    "his",
    "her",
    "its",
    "this",
    "that",
    "these",
    "those",
    "them",
    "me",
    "us",
    "of",
    "to",
    "for",
    "in",
    "on",
    "with",
    "by",
    "from",
    "at",
    "about",
    "into",
    "is",
    "are",
    "was",
    "were",
    "be",
    "i",
    "you",
    "we",
    "they",
    "it",
    "he",
    "she",
    "who",
    "people",
    "users",
    "can",
    "cant",
    "cannot",
    "could",
    "couldnt",
    "wouldnt",
    "mustnt",
    "havent",
    "hasnt",
    "hadnt",
    "isnt",
    "arent",
    "wasnt",
    "werent",
    "ill",
    "wewill",
    "hewill",
    "shewill",
    "youll",
    "theyll",
    "itll",
    "id",
    "youd",
    "theyd",
    // What comes next is what is said, not a request.
    "say",
    "says",
    "said",
    "saying",
    "reads",
    "called",
    "should",
    "shouldnt",
    "would",
    "must",
    "will",
    "wont",
    "might",
    "may",
    "not",
    "dont",
    "doesnt",
    "didnt",
    "never",
    "just",
    "only",
    "actually",
    "or",
    "and",
    "no",
    "any",
    "some",
    "every",
    "each",
    "really",
    "even",
    "still",
    "always",
    "first",
    "second",
    "third",
    "rather",
    "last",
    "new",
    "old",
    "same",
    "more",
    "less",
    "how",
    "what",
    "when",
    "where",
    "why",
    "which",
    "if",
    "than",
    "as",
    "like",
    "does",
    "did",
    "one",
    "two",
    "also",
    "then",
    "lets",
    "let",
    "make",
    "help",
    "have",
    "has",
    "had",
    "been",
    "being",
    "want",
    "need",
    "please",
    "everyone",
    "everything",
    "anyone",
    "somebody",
    "someone",
    "whether",
    "maybe",
    "possibly",
    "probably",
    "ideally",
];

/// Whether a verb right after `word` is no request.
pub fn not_before_verb(word: &str) -> bool {
    NOT_BEFORE_VERB.contains(&word)
}

/// Words an object starts with, after a verb.
pub fn starts_object(word: &str) -> bool {
    matches!(
        word,
        "a" | "an"
            | "the"
            | "my"
            | "your"
            | "our"
            | "their"
            | "his"
            | "her"
            | "its"
            | "this"
            | "that"
            | "these"
            | "those"
            | "it"
            | "them"
            | "me"
            | "us"
            | "all"
            | "any"
            | "every"
            | "each"
            | "some"
            | "for"
            | "whether"
            | "if"
            | "how"
            | "what"
            | "why"
            | "where"
            | "out"
            | "into"
            | "at"
            | "on"
            | "that's"
            | "everything"
            | "anything"
            | "only"
            | "just"
            | "people"
            | "up"
    ) || word.starts_with(|c: char| c.is_ascii_digit())
}

/// Whether the word at `at` tells someone to do something.
pub fn commands(words: &[String], at: usize) -> bool {
    let Some(word) = words.get(at).map(String::as_str) else {
        return false;
    };
    let next = words.get(at + 1).map(String::as_str).unwrap_or_default();
    if names_something(words, at) || word == "lets" && matches!(next, "say" | "see") {
        return false;
    }
    // "The owners don't want it": nobody is told not to want.
    if word == "dont" && matches!(next, "want" | "need" | "have" | "know" | "like" | "think") {
        return false;
    }
    if VERBS.contains(&word) {
        return true;
    }
    EITHER.contains(&word) && (starts_object(next) || next.is_empty())
        || word == "do" && next == "not"
}

/// Verbs that are as often the thing: "an email", "the list".
const NOUNS: &[&str] = &[
    "link", "email", "list", "log", "copy", "post", "note", "call", "review", "test", "check",
    "search", "order", "book", "plan", "design", "reply",
];

/// "A planting plan for…", "the running order": the noun after "a …ing".
fn names_something(words: &[String], at: usize) -> bool {
    let word = |i: usize| words.get(i).map(String::as_str).unwrap_or_default();
    // "A forgot password link on the page", "an apology email to the client".
    if at >= 2
        && NOUNS.contains(&word(at))
        && matches!(
            word(at + 1),
            "to" | "on"
                | "for"
                | "from"
                | "in"
                | "with"
                | "about"
                | "at"
                | "of"
                | "that"
                | "and"
                | ""
        )
        && !NOT_BEFORE_VERB.contains(&word(at - 1))
        && words[at.saturating_sub(4)..at - 1]
            .iter()
            .rev()
            .take_while(|w| !matches!(w.as_str(), "and" | "but" | "so" | "then"))
            .any(|w| matches!(w.as_str(), "a" | "an"))
    {
        return true;
    }
    at >= 2
        && (word(at - 1).ends_with("ing")
            || matches!(
                word(at - 1),
                "short"
                    | "quick"
                    | "long"
                    | "new"
                    | "simple"
                    | "small"
                    | "little"
                    | "brief"
                    | "final"
                    | "nice"
                    | "good"
                    | "better"
                    | "formal"
                    | "rough"
                    | "detailed"
                    | "full"
                    | "weekly"
                    | "daily"
                    | "monthly"
            ))
        && (EITHER.contains(&word(at)) || NOUNS.contains(&word(at)))
        && words[at.saturating_sub(4)..at - 1].iter().any(|w| {
            matches!(
                w.as_str(),
                "a" | "an" | "the" | "my" | "our" | "your" | "their"
            )
        })
}

/// "…so leave those alone": says little without what came before.
pub fn depends_on_reason(words: &[String], at: usize) -> bool {
    commands(words, at)
        && words[at..(at + 3).min(words.len())]
            .iter()
            .any(|w| matches!(w.as_str(), "those" | "them" | "these"))
}

/// Small words said before a clause really starts.
pub fn is_lead(word: &str) -> bool {
    matches!(
        word,
        "um" | "uh"
            | "er"
            | "erm"
            | "okay"
            | "ok"
            | "so"
            | "and"
            | "but"
            | "then"
            | "basically"
            | "oh"
            | "well"
            | "yeah"
            | "like"
            | "please"
            | "also"
            | "plus"
            | "hey"
            | "alright"
    )
}

fn is_subject(word: &str) -> bool {
    matches!(
        word,
        "i" | "im"
            | "ive"
            | "id"
            | "ill"
            | "wewill"
            | "hewill"
            | "shewill"
            | "theyll"
            | "youll"
            | "itll"
            | "you"
            | "youre"
            | "we"
            | "were"
            | "weve"
            | "it"
            | "its"
            | "they"
            | "theyre"
            | "he"
            | "she"
            | "there"
            | "theres"
            | "thats"
            | "nobody"
            | "everyone"
            | "somebody"
            | "someone"
    )
}

pub fn is_condition(word: &str) -> bool {
    matches!(
        word,
        "if" | "when" | "whenever" | "while" | "once" | "unless" | "until" | "because" | "since"
    )
}

/// "Only when it succeeds…", "only after…".
fn only_on_condition(words: &[String], at: usize) -> bool {
    let word = |i: usize| words.get(i).map(String::as_str).unwrap_or_default();
    word(at) == "only" && (is_condition(word(at + 1)) || matches!(word(at + 1), "after" | "before"))
}

/// "On public holidays send it…", "for HTTP 429 respect…": where or when
/// comes first, then the request it belongs to.
pub fn fronted(words: &[String], at: usize) -> bool {
    let word = |i: usize| words.get(i).map(String::as_str).unwrap_or_default();
    matches!(
        word(at),
        "on" | "in" | "for" | "at" | "during" | "after" | "before" | "with"
    ) && (at + 2..at + 7).any(|i| {
        commands(words, i)
            && !NOT_BEFORE_VERB.contains(&word(i - 1))
            && !words[at..i]
                .iter()
                .any(|w| matches!(w.as_str(), "and" | "but" | "so"))
    })
}

/// What a verb can be sure to act on, when nothing but the words says that a
/// new request starts here: "soft delete for users" isn't one.
fn acts_on(tokens: &[&str], words: &[String], at: usize) -> bool {
    let Some((word, token)) = words.get(at + 1).zip(tokens.get(at + 1)) else {
        return true;
    };
    starts_object(word)
        && !matches!(
            word.as_str(),
            "for" | "on" | "at" | "into" | "out" | "if" | "how" | "what" | "why" | "where"
        )
        || matches!(word.as_str(), "both" | "no" | "one" | "two" | "three" | "not")
        || token.contains(['.', '_', '/', '`', '"'])
        || token.chars().any(|c| c.is_uppercase() || c.is_ascii_digit())
        // "Don't change the design", "never delete it".
        || matches!(words[at].as_str(), "dont" | "do" | "explain" | "tell" | "ask" | "check" | "remember" | "keep" | "focus")
}

/// "Let editors change…": the verb is theirs, not a request of its own.
fn let_someone(words: &[String], from: usize, at: usize) -> bool {
    // "Make the forget me button delete the cookies": what it should do. Not
    // "make the header blue add a footer".
    let done = words[at - 1].ends_with("er")
        || matches!(
            words[at - 1].as_str(),
            "it" | "them"
                | "blue"
                | "red"
                | "green"
                | "white"
                | "black"
                | "bold"
                | "shorter"
                | "clear"
                | "simple"
        );
    if matches!(words[from].as_str(), "make" | "let" | "have" | "help") && !done {
        return true;
    }
    words[at.saturating_sub(4)..at].iter().any(|w| {
        matches!(
            w.as_str(),
            "let" | "lets" | "help" | "helps" | "have" | "make" | "makes"
        )
    }) && !words[at.saturating_sub(4)..at]
        .iter()
        .any(|w| matches!(w.as_str(), "and" | "but" | "so"))
}

/// "The cards should…", "my manager wants…": a noun with its own verb soon.
fn noun_with_verb(words: &[String], at: usize) -> bool {
    let first = words.get(at).map(String::as_str).unwrap_or_default();
    if !matches!(
        first,
        "the"
            | "my"
            | "our"
            | "your"
            | "this"
            | "that"
            | "these"
            | "those"
            | "every"
            | "each"
            | "a"
    ) {
        return false;
    }
    words
        .iter()
        .skip(at + 1)
        .take(5)
        .take_while(|w| !matches!(w.as_str(), "and" | "but" | "or"))
        .any(|w| {
            matches!(
                w.as_str(),
                "should"
                    | "must"
                    | "needs"
                    | "need"
                    | "has"
                    | "have"
                    | "is"
                    | "are"
                    | "was"
                    | "were"
                    | "can"
                    | "cant"
                    | "will"
                    | "wont"
                    | "doesnt"
                    | "dont"
                    | "isnt"
                    | "arent"
                    | "shouldnt"
                    | "wants"
                    | "keeps"
            )
        })
}

/// Whether a clause of its own could start at `at`.
pub fn opens(words: &[String], at: usize) -> bool {
    let Some(word) = words.get(at).map(String::as_str) else {
        return false;
    };
    commands(words, at)
        || only_on_condition(words, at)
        || word == "otherwise"
        || is_subject(word)
        || word == "what"
            && words.get(at + 1).is_some_and(|w| w == "i" || w == "id")
            && words
                .get(at + 2)
                .is_some_and(|w| matches!(w.as_str(), "want" | "need" | "like"))
        || is_condition(word)
        || noun_with_verb(words, at)
        || matches!(
            word,
            "maybe" | "please" | "just" | "only" | "ideally" | "mainly" | "other" | "sometimes"
        ) && words.len() > at + 1
            && (matches!(word, "maybe" | "please" | "ideally" | "mainly")
                || opens(words, at + 1)
                || word == "other")
}

fn ends_sentence(token: &str) -> bool {
    token
        .trim_end_matches(['"', '”', '\'', '’', ')'])
        .ends_with(['.', '?', '!', ';', '…'])
        && !is_short_form(token)
}

fn is_short_form(token: &str) -> bool {
    matches!(
        token.to_lowercase().as_str(),
        "e.g." | "i.e." | "etc." | "mr." | "mrs." | "ms." | "dr." | "vs." | "no." | "p.m." | "a.m."
    )
}

/// Where each clause of one breath of English starts. `words` are bare,
/// `tokens` as they were said.
pub fn starts(tokens: &[&str], words: &[String]) -> Vec<usize> {
    find_starts(tokens, words, true, false)
}

/// As `starts`; without `guess`, for text that has its marks, a clause only
/// starts after a mark or at a word that joins two requests. With `fronts`,
/// "on Windows" waits for the request it belongs to.
fn find_starts(tokens: &[&str], words: &[String], guess: bool, fronts: bool) -> Vec<usize> {
    let mut out = vec![0];
    if tokens.is_empty() {
        return Vec::new();
    }
    for at in 1..tokens.len() {
        let from = *out.last().unwrap_or(&0);
        if ends_sentence(tokens[at - 1]) {
            out.push(at);
            continue;
        }
        if at - from < 2 || at + 1 >= tokens.len() {
            continue;
        }
        let here = words[at].as_str();
        let before = words[at - 1].as_str();
        // What the clause so far says, without the words people start on.
        let first = (from..at).find(|&i| !is_lead(&words[i])).unwrap_or(from);
        let begins = words[first].as_str();
        // "Under no circumstances delete…", "instead of deleting it, hide…".
        let second = words.get(first + 1).map(String::as_str).unwrap_or_default();
        let leans = matches!(
            (begins, second),
            ("under", "no") | ("instead", "of") | ("rather", "than") | ("no", "matter")
        );
        let conditional = is_condition(begins) || only_on_condition(words, first) || leans;
        let depends = conditional || fronts && fronted(words, first);
        // "When you open it and you're offline, show…": still the condition.
        let told = !depends
            || (from + 2..at).any(|i| {
                commands(words, i) && !NOT_BEFORE_VERB.contains(&words[i - 1].as_str())
                    || matches!(
                        words[i].as_str(),
                        "should" | "must" | "shouldnt" | "then" | "dont" | "only"
                    )
                    || tokens[i - 1].ends_with(',') && is_subject(&words[i])
            });
        if !told {
            continue;
        }
        // "A four oh four" is a number.
        let digit = here == "oh" && crate::take_back::is_number(before);
        let joins =
            matches!(here, "and" | "but" | "so" | "then" | "also" | "plus" | "oh") && !digit;
        // "I also take ibuprofen."
        if here == "also" && is_subject(before) {
            continue;
        }
        if joins {
            let next = (at + 1..words.len()).find(|&i| !is_lead(&words[i]));
            let Some(next) = next else { continue };
            // "…but still update it inside the app" belongs to its condition,
            // and so does "and fix it": without it the "it" is lost.
            let pronoun = words[next..(next + 4).min(words.len())]
                .iter()
                .any(|w| matches!(w.as_str(), "it" | "them" | "that" | "those"));
            let still = matches!(words[next].as_str(), "still" | "not" | "no")
                || words[next] == "only" && !only_on_condition(words, next);
            // "Other pages use it, so leave those alone": the reason stays.
            if here == "so" && next == at + 1 && depends_on_reason(words, next) && at - from < 20 {
                continue;
            }
            // "Change the button so it says no": what it should be, not what
            // it is.
            if here == "so"
                && next == at + 1
                && (is_subject(&words[next]) || noun_with_verb(words, next))
                && !matches!(
                    words.get(next + 1).map(String::as_str),
                    Some("want" | "need" | "think" | "guess")
                )
            {
                continue;
            }
            // "Tell her it moved and that she needs the papers."
            if here == "and"
                && next == at + 1
                && words[next] == "that"
                && (words.get(next + 1).is_some_and(|w| is_subject(w))
                    || noun_with_verb(words, next + 1))
            {
                continue;
            }
            // "Tell her that it's ready and she can sign it": both are news
            // for her.
            if here == "and"
                && next == at + 1
                && is_subject(&words[next])
                && matches!(begins, "tell" | "remind" | "inform" | "explain" | "say")
                && words[first..at].iter().any(|w| w == "that")
                && !matches!(
                    words.get(next + 1).map(String::as_str),
                    Some("want" | "need" | "think" | "guess" | "dont")
                )
            {
                continue;
            }
            // "Only if it's empty and nobody has it open": both of them.
            if matches!(here, "and" | "but")
                && words[from..at].iter().any(|w| is_condition(w))
                && !commands(words, next)
                && (is_subject(&words[next]) || noun_with_verb(words, next))
                && !matches!(
                    words.get(next + 1).map(String::as_str),
                    Some("want" | "need" | "think" | "guess" | "dont")
                )
            {
                continue;
            }
            // "Who signed up but never created a project": told, not asked.
            if words[next] == "never"
                && words
                    .get(next + 1)
                    .is_some_and(|w| !VERBS.contains(&w.as_str()) && !EITHER.contains(&w.as_str()))
            {
                continue;
            }
            // "…and never at night" is still about when to send it.
            if words[next] == "never" && next + 2 >= words.len() {
                continue;
            }
            if words[next] == "never"
                && matches!(
                    words.get(next + 1).map(String::as_str),
                    Some("at" | "on" | "in" | "after" | "before" | "during" | "for")
                )
            {
                continue;
            }
            // "People sign up and then stop coming": told, not asked.
            if matches!(
                words[next].as_str(),
                "stop" | "go" | "start" | "leave" | "get"
            ) && words[at..next].iter().any(|w| w == "then")
                && !(first..at).any(|i| {
                    commands(words, i) && !NOT_BEFORE_VERB.contains(&words[i.max(1) - 1].as_str())
                })
            {
                continue;
            }
            if conditional
                && (pronoun || still)
                && !(fronts && fronted(words, next))
                && at - from < 26
            {
                continue;
            }
            // "Look into why and fix it": one request.
            if here == "and"
                && next == at + 1
                && commands(words, next)
                && matches!(words.get(next + 1).map(String::as_str), Some("it" | "them"))
                && at - from < 16
            {
                continue;
            }
            // "It opens and it crashes" and "I tried and I failed" are one
            // telling; "and I want…" is the next thing.
            let asks = |i: usize| {
                matches!(
                    words.get(i + 1).map(String::as_str),
                    Some("want" | "need" | "just" | "dont" | "think" | "cant" | "guess")
                )
            };
            if is_subject(&words[next]) && !asks(next) && is_subject(begins) && at - from < 12 {
                continue;
            }
            // "We land in Osaka and leave from Tokyo" is one telling: only a
            // request, or a pause, lets a new request start here.
            if !guess
                && !tokens[at - 1].ends_with(',')
                && !(first..(first + 2).min(at)).any(|i| commands(words, i))
                && !depends
                && !matches!(
                    begins,
                    "what" | "whats" | "why" | "how" | "who" | "where" | "when" | "which"
                )
            {
                continue;
            }
            // "Oh and about the cards" is always something else.
            if opens(words, next) || here == "oh" || fronts && fronted(words, next) {
                out.push(at);
            }
            continue;
        }
        if !guess {
            // "…at the top, don't add a menu": a pause, then a request.
            if tokens[at - 1].ends_with(',')
                && commands(words, at)
                && !depends
                && !matches!(before, "first" | "second" | "third" | "next" | "finally")
            {
                out.push(at);
            }
            continue;
        }
        // "npm run build" is one command, not two requests.
        if words[at.saturating_sub(3)..at].iter().any(|w| {
            matches!(
                w.as_str(),
                "npm" | "pnpm" | "yarn" | "bun" | "cargo" | "git" | "docker" | "make"
            )
        }) && tokens[at].chars().all(|c| c.is_lowercase())
            && commands(words, at)
            && !starts_object(words.get(at + 1).map(String::as_str).unwrap_or_default())
        {
            continue;
        }
        if matches!(
            before,
            "npm" | "pnpm" | "yarn" | "bun" | "cargo" | "git" | "docker"
        ) {
            continue;
        }
        // Never stopped for breath: "…redo the dashboard remove the bell".
        if is_lead(before) || NOT_BEFORE_VERB.contains(&before) {
            continue;
        }
        let then = |i: usize| words.get(at + i).map(String::as_str).unwrap_or_default();
        let own = commands(words, at)
            && !matches!(here, "do" | "get" | "go" | "start" | "stop")
            && !let_someone(words, first, at)
            && acts_on(tokens, words, at)
            && here != "never"
            // "Why does the app ask the user for…": all one question.
            && !matches!(begins, "why" | "does" | "did" | "do" | "is" | "are" | "when" | "where")
            // "Just tell me", "only point out": the word goes with its verb.
            || matches!(here, "just" | "only") && !depends && commands(words, at + 1)
            // "Check if it has one, if it does match it, otherwise send it."
            || here == "if" && matches!(then(1), "it" | "they" | "so" | "not")
                && (then(1) == "so" || then(1) == "not" || matches!(then(2), "does" | "is" | "do" | "are" | "doesnt" | "isnt"))
                && !matches!(before, "check" | "see" | "know" | "ask" | "tell")
                && at - from > 3
            || here == "otherwise"
            // "You can shorten it if you want."
            || here == "you" && !depends && matches!(then(1), "can" | "cant" | "may" | "absolutely")
                && matches!(then(3), "it" | "them" | "change" | "touch")
            || here == "do" && words[at + 1] == "not"
            || here == "please" && opens(words, at + 1)
            || here == "maybe" && !depends
            // "Let Sam know I can't come."
            || here == "i"
                && !matches!(begins, "tell" | "let" | "remind" | "warn")
                && matches!(
                    words[at + 1].as_str(),
                    "want" | "need" | "just" | "dont" | "think" | "cant"
                )
                && !matches!(begins, "what" | "all" | "how")
            || here == "if"
                && depends
                && at - from > 8
                && words[from..at].iter().any(|w| w == "should" || w == "dont");
        if own {
            out.push(at);
        }
    }
    out
}

/// English text cut into its clauses, each as it was said.
#[cfg(test)]
pub fn split(text: &str) -> Vec<String> {
    cut(text, true)
}

/// English text in its clauses. `guess` where nobody put any marks in.
pub fn cut(text: &str, guess: bool) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let words: Vec<String> = tokens.iter().map(|t| bare(t)).collect();
        let starts = find_starts(&tokens, &words, guess, true);
        for (n, &from) in starts.iter().enumerate() {
            let to = starts.get(n + 1).copied().unwrap_or(tokens.len());
            out.push(tokens[from..to].join(" "));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_breathless_request_is_cut_where_its_clauses_start() {
        assert_eq!(
            split("okay so i want you to redo the dashboard remove the notification bell and move settings into the profile page and the cards should show the last ten"),
            [
                "okay so i want you to redo the dashboard",
                "remove the notification bell",
                "and move settings into the profile page",
                "and the cards should show the last ten",
            ]
        );
    }

    #[test]
    fn a_condition_keeps_what_hangs_on_it() {
        assert_eq!(
            split("if someone is currently looking at that exact expense don't send them a push notification but still update it inside the app"),
            ["if someone is currently looking at that exact expense don't send them a push notification but still update it inside the app"]
        );
        assert_eq!(
            split("when you open the app and you're offline show a banner"),
            ["when you open the app and you're offline show a banner"]
        );
    }

    #[test]
    fn marks_win_over_guesses() {
        assert_eq!(
            split("Fix it. Don't touch src/lib/auth.ts, please. What broke?"),
            [
                "Fix it.",
                "Don't touch src/lib/auth.ts, please.",
                "What broke?"
            ]
        );
    }

    #[test]
    fn nouns_that_look_like_verbs_start_nothing() {
        assert_eq!(
            split("write unit tests for the parser and the lexer and the printer"),
            ["write unit tests for the parser and the lexer and the printer"]
        );
        assert_eq!(
            split("summarise the test plan and the design review notes"),
            ["summarise the test plan and the design review notes"]
        );
    }
}
