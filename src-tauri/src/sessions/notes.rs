//! A session's notes, search across sessions, and answers to questions
//! about them.
//!
//! Notes come from the tidy-up model (Apple Intelligence, a model on this
//! computer, or the person's cloud provider), asked for JSON in small pieces
//! so the on-device model's short context is enough. With no model at hand,
//! a simple reader still gives cards: the opening as the summary, questions
//! by their question marks, tasks by the words people use for them.
//!
//! Every point carries the time it was said, so a card leads back to the
//! moment in the transcript. Nothing is invented: points that don't come
//! from the transcript are what the prompt forbids, and lists stay empty
//! rather than padded.

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::AppHandle;

use super::{load, Segment, Session, SessionKind, Speaker};
use crate::settings::{AppSettings, APPLE_INTELLIGENCE_PROVIDER_ID};

#[derive(Serialize, Deserialize, Type, Clone, Debug, PartialEq, Default)]
pub struct Point {
    pub text: String,
    /// When it was said, from the session's start.
    #[serde(default)]
    pub at_ms: Option<u64>,
    /// Who it falls to (action items), when someone was named.
    #[serde(default)]
    pub owner: Option<String>,
}

#[derive(Serialize, Deserialize, Type, Clone, Debug, PartialEq, Default)]
pub struct Term {
    pub term: String,
    pub meaning: String,
}

#[derive(Serialize, Deserialize, Type, Clone, Debug, PartialEq, Default)]
pub struct Chapter {
    pub title: String,
    #[serde(default)]
    pub at_ms: Option<u64>,
}

#[derive(Serialize, Deserialize, Type, Clone, Debug, PartialEq, Default)]
pub struct SessionNotes {
    #[serde(default)]
    pub title: Option<String>,
    pub overview: String,
    #[serde(default)]
    pub key_points: Vec<Point>,
    #[serde(default)]
    pub action_items: Vec<Point>,
    #[serde(default)]
    pub decisions: Vec<Point>,
    #[serde(default)]
    pub questions: Vec<Point>,
    /// Words a lecture defined.
    #[serde(default)]
    pub terms: Vec<Term>,
    #[serde(default)]
    pub chapters: Vec<Chapter>,
    /// Questions worth asking about it, for the Ask box.
    #[serde(default)]
    pub suggested_questions: Vec<String>,
    /// Who wrote them: "Apple Intelligence", the provider's name, or empty
    /// for Kalima's simple reader.
    #[serde(default)]
    pub made_by: String,
    #[serde(default)]
    pub on_device: bool,
}

// --- The transcript as the model reads it ---

fn clock(ms: u64) -> String {
    let s = ms / 1000;
    let (h, m, s) = (s / 3600, (s / 60) % 60, s % 60);
    let two = |n: u64| {
        if n < 10 {
            ["0", &n.to_string()].concat()
        } else {
            n.to_string()
        }
    };
    if h > 0 {
        [h.to_string(), ":".into(), two(m), ":".into(), two(s)].concat()
    } else {
        [two(m), ":".into(), two(s)].concat()
    }
}

/// `"12:34"` or `"1:02:03"` (or a bare number of seconds) as milliseconds.
fn parse_clock(text: &str) -> Option<u64> {
    let parts: Vec<u64> = text
        .trim()
        .trim_matches(|c| c == '[' || c == ']')
        .split(':')
        .map(|p| p.trim().parse::<u64>())
        .collect::<Result<_, _>>()
        .ok()?;
    let seconds = match parts.as_slice() {
        [s] => *s,
        [m, s] if *s < 60 => m * 60 + s,
        [h, m, s] if *m < 60 && *s < 60 => h * 3600 + m * 60 + s,
        _ => return None,
    };
    Some(seconds * 1000)
}

fn speaker_name(kind: SessionKind, speaker: Speaker) -> &'static str {
    match (kind, speaker) {
        (SessionKind::Meeting, Speaker::Me) => "You: ",
        (SessionKind::Meeting, Speaker::Others) => "Others: ",
        _ => "",
    }
}

fn line(kind: SessionKind, seg: &Segment) -> String {
    [
        "[",
        &clock(seg.start_ms),
        "] ",
        speaker_name(kind, seg.speaker),
        seg.text.trim(),
    ]
    .concat()
}

/// The transcript in pieces of at most `words` words each.
fn pieces(session: &Session, words: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut count = 0;
    for seg in &session.segments {
        let l = line(session.kind, seg);
        let n = l.split_whitespace().count();
        if count + n > words && !current.is_empty() {
            out.push(std::mem::take(&mut current));
            count = 0;
        }
        current.push_str(&l);
        current.push('\n');
        count += n;
    }
    if !current.trim().is_empty() {
        out.push(current);
    }
    out
}

// --- The model ---

struct Writer {
    name: String,
    on_device: bool,
    /// Words of transcript per request.
    piece_words: usize,
}

fn writer(settings: &AppSettings) -> Option<Writer> {
    let provider = settings.active_post_process_provider()?;
    if provider.id == APPLE_INTELLIGENCE_PROVIDER_ID {
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        {
            if !crate::apple_intelligence::check_apple_intelligence_availability() {
                return None;
            }
            return Some(Writer {
                name: "Apple Intelligence".to_string(),
                on_device: true,
                piece_words: 1_100,
            });
        }
        #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
        return None;
    }
    let model = settings.post_process_models.get(&provider.id)?;
    if model.trim().is_empty() {
        return None;
    }
    let on_device = crate::personal_info::tidy_is_on_device(settings);
    Some(Writer {
        name: provider.label.clone(),
        on_device,
        // A model on this computer may have a short context too.
        piece_words: if on_device { 2_500 } else { 8_000 },
    })
}

/// One request to the tidy-up model.
async fn ask_model(settings: &AppSettings, system: &str, user: &str) -> Result<String, String> {
    let provider = settings
        .active_post_process_provider()
        .cloned()
        .ok_or_else(|| "No AI model is set up".to_string())?;
    let model = settings
        .post_process_models
        .get(&provider.id)
        .cloned()
        .unwrap_or_default();
    let raw = if provider.id == APPLE_INTELLIGENCE_PROVIDER_ID {
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        {
            let _permit = crate::actions::APPLE_INTELLIGENCE_LIMIT
                .acquire()
                .await
                .map_err(|_| "Apple Intelligence is busy".to_string())?;
            let (system, user) = (system.to_string(), user.to_string());
            tokio::task::spawn_blocking(move || {
                crate::apple_intelligence::process_text(&system, &user, 0, false)
            })
            .await
            .map_err(|e| e.to_string())??
        }
        #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
        {
            return Err("Apple Intelligence needs a Mac with Apple silicon".to_string());
        }
    } else {
        let api_key = settings
            .post_process_api_keys
            .get(&provider.id)
            .cloned()
            .unwrap_or_default();
        let disable_reasoning = matches!(provider.id.as_str(), "custom" | "openrouter");
        let content = crate::llm_client::send_chat_completion(
            &provider,
            api_key,
            &model,
            [system, "\n\n", user].concat(),
            disable_reasoning,
        )
        .await?
        .ok_or_else(|| "The model gave no answer".to_string())?;
        crate::actions::strip_think_block(&content).to_string()
    };
    Ok(crate::actions::strip_invisible_chars(&raw)
        .trim()
        .to_string())
}

/// The JSON object in a model's answer (models like to wrap it in prose or
/// code fences).
fn json_object(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    (end > start).then(|| &text[start..=end])
}

/// A point as the model writes it: text, and "at" as "mm:ss" or seconds.
#[derive(Deserialize, Default)]
struct RawPoint {
    #[serde(
        default,
        alias = "point",
        alias = "item",
        alias = "question",
        alias = "decision"
    )]
    text: String,
    #[serde(default, alias = "time", alias = "timestamp")]
    at: Option<serde_json::Value>,
    #[serde(default, alias = "who", alias = "assignee")]
    owner: Option<String>,
}

#[derive(Deserialize, Default)]
struct RawTerm {
    #[serde(default)]
    term: String,
    #[serde(default, alias = "definition")]
    meaning: String,
}

#[derive(Deserialize, Default)]
struct RawChapter {
    #[serde(default, alias = "text")]
    title: String,
    #[serde(default, alias = "time", alias = "timestamp")]
    at: Option<serde_json::Value>,
}

#[derive(Deserialize, Default)]
struct RawNotes {
    #[serde(default)]
    title: Option<String>,
    #[serde(default, alias = "summary")]
    overview: String,
    #[serde(default)]
    key_points: Vec<RawPoint>,
    #[serde(default, alias = "actions", alias = "tasks")]
    action_items: Vec<RawPoint>,
    #[serde(default)]
    decisions: Vec<RawPoint>,
    #[serde(default, alias = "open_questions")]
    questions: Vec<RawPoint>,
    #[serde(default)]
    terms: Vec<RawTerm>,
    #[serde(default, alias = "timeline")]
    chapters: Vec<RawChapter>,
    #[serde(default, alias = "suggested")]
    suggested_questions: Vec<String>,
}

fn at_ms(value: &Option<serde_json::Value>, duration_ms: u64) -> Option<u64> {
    let ms = match value.as_ref()? {
        serde_json::Value::String(s) => parse_clock(s)?,
        serde_json::Value::Number(n) => n.as_f64().filter(|s| *s >= 0.0)? as u64 * 1000,
        _ => return None,
    };
    (duration_ms == 0 || ms <= duration_ms + 30_000).then_some(ms)
}

fn points(raw: Vec<RawPoint>, duration_ms: u64, cap: usize) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    for p in raw {
        let text = p.text.trim().to_string();
        if text.is_empty() || out.iter().any(|o| o.text.eq_ignore_ascii_case(&text)) {
            continue;
        }
        let owner = p.owner.map(|o| o.trim().to_string()).filter(|o| {
            !o.is_empty()
                && !matches!(
                    o.to_lowercase().as_str(),
                    "none" | "null" | "unknown" | "n/a"
                )
        });
        out.push(Point {
            text,
            at_ms: at_ms(&p.at, duration_ms),
            owner,
        });
        if out.len() == cap {
            break;
        }
    }
    out
}

fn parse_notes(answer: &str, duration_ms: u64) -> Option<SessionNotes> {
    let raw: RawNotes = serde_json::from_str(json_object(answer)?).ok()?;
    let notes = SessionNotes {
        title: raw
            .title
            .map(|t| t.trim().trim_matches('"').to_string())
            .filter(|t| !t.is_empty()),
        overview: raw.overview.trim().to_string(),
        key_points: points(raw.key_points, duration_ms, 12),
        action_items: points(raw.action_items, duration_ms, 15),
        decisions: points(raw.decisions, duration_ms, 10),
        questions: points(raw.questions, duration_ms, 10),
        terms: raw
            .terms
            .into_iter()
            .filter(|t| !t.term.trim().is_empty() && !t.meaning.trim().is_empty())
            .take(15)
            .map(|t| Term {
                term: t.term.trim().to_string(),
                meaning: t.meaning.trim().to_string(),
            })
            .collect(),
        chapters: raw
            .chapters
            .into_iter()
            .filter(|c| !c.title.trim().is_empty())
            .take(12)
            .map(|c| Chapter {
                title: c.title.trim().to_string(),
                at_ms: at_ms(&c.at, duration_ms),
            })
            .collect(),
        suggested_questions: raw
            .suggested_questions
            .into_iter()
            .map(|q| q.trim().to_string())
            .filter(|q| !q.is_empty())
            .take(3)
            .collect(),
        made_by: String::new(),
        on_device: false,
    };
    (!notes.overview.is_empty() || !notes.key_points.is_empty()).then_some(notes)
}

fn notes_prompt(kind: SessionKind) -> String {
    let what = match kind {
        SessionKind::Meeting => {
            "This is a meeting. \"You\" is the person keeping the notes; \"Others\" is everyone on the call.\n\
             - key_points: what was discussed and learnt.\n\
             - action_items: tasks someone agreed to do, with owner when a person is named (\"You\" when it's the note keeper).\n\
             - decisions: what was agreed.\n\
             - questions: questions left open.\n\
             - terms: leave empty."
        }
        SessionKind::Lecture => {
            "This is a lecture or class, for a student's revision notes.\n\
             - key_points: the main ideas, in the order taught, each a full sentence a student could revise from.\n\
             - terms: words or concepts the speaker defined or explained, with a short meaning in their words.\n\
             - action_items: homework, readings, deadlines and exam hints that were mentioned.\n\
             - questions: things the speaker said to review, or questions raised and not answered.\n\
             - decisions: leave empty."
        }
        SessionKind::Note => {
            "This is someone thinking aloud or keeping a voice note.\n\
             - key_points: the ideas, tidied into clear points.\n\
             - action_items: things they said they need to do.\n\
             - questions: things they are unsure about.\n\
             - decisions: what they decided.\n\
             - terms: leave empty."
        }
    };
    [
        "You turn a transcript into organised notes. Answer with one JSON object only, no prose and no code fences, in this shape:\n\
         {\"title\":\"\",\"overview\":\"\",\"key_points\":[{\"text\":\"\",\"at\":\"mm:ss\"}],\"action_items\":[{\"text\":\"\",\"owner\":\"\",\"at\":\"mm:ss\"}],\"decisions\":[{\"text\":\"\",\"at\":\"mm:ss\"}],\"questions\":[{\"text\":\"\",\"at\":\"mm:ss\"}],\"terms\":[{\"term\":\"\",\"meaning\":\"\"}],\"chapters\":[{\"title\":\"\",\"at\":\"mm:ss\"}],\"suggested_questions\":[\"\"]}\n\n",
        what,
        "\n\nRules:\n\
         - Use only what the transcript says. Never invent names, numbers, dates, tasks or facts.\n\
         - \"at\" is the [mm:ss] time of the line where the point is said.\n\
         - title: at most 7 words naming the topic. overview: 2 to 3 sentences.\n\
         - chapters: where the topic changes, each with a short title.\n\
         - suggested_questions: three short questions someone would ask about this later, answerable from it.\n\
         - Keep each point under 25 words. An empty list is right when nothing fits.\n\
         - Write in the language most of the transcript is in. Keep names, numbers and technical words as said.",
    ]
    .concat()
}

/// The notes for a finished session.
pub async fn write(settings: &AppSettings, session: &Session) -> SessionNotes {
    if session.segments.is_empty() {
        return SessionNotes {
            overview: String::new(),
            ..Default::default()
        };
    }
    let Some(writer) = writer(settings) else {
        return simple(session);
    };
    let system = notes_prompt(session.kind);
    let mut parts: Vec<SessionNotes> = Vec::new();
    for piece in pieces(session, writer.piece_words) {
        let user = ["<transcript>\n", &piece, "</transcript>"].concat();
        let mut answer = ask_model(settings, &system, &user).await;
        if answer
            .as_ref()
            .map_or(true, |a| parse_notes(a, session.duration_ms).is_none())
        {
            // One more try: small models sometimes break their JSON once.
            answer = ask_model(settings, &system, &user).await;
        }
        match answer
            .ok()
            .and_then(|a| parse_notes(&a, session.duration_ms))
        {
            Some(notes) => parts.push(notes),
            None => {
                log::warn!(
                    "Session notes: the model's answer wasn't usable; using the simple reader"
                );
                return simple(session);
            }
        }
    }
    let mut notes = merge(parts);
    if notes.overview.split_whitespace().count() > 120 {
        // Several pieces: one overview for the whole session.
        let system = "You write the overview of a session from the overviews of its parts. Answer with one JSON object only: {\"title\":\"\",\"overview\":\"\"}. title: at most 7 words. overview: 2 to 4 sentences. Use only what the parts say. Write in their language.";
        if let Ok(answer) = ask_model(settings, system, &notes.overview).await {
            if let Some(joined) = parse_notes(&answer, 0).or_else(|| {
                let raw: RawNotes = serde_json::from_str(json_object(&answer)?).ok()?;
                (!raw.overview.trim().is_empty()).then(|| SessionNotes {
                    title: raw.title,
                    overview: raw.overview.trim().to_string(),
                    ..Default::default()
                })
            }) {
                notes.overview = joined.overview;
                notes.title = joined.title.or(notes.title);
            }
        }
    }
    notes.made_by = writer.name;
    notes.on_device = writer.on_device;
    notes
}

fn merge(parts: Vec<SessionNotes>) -> SessionNotes {
    let mut iter = parts.into_iter();
    let Some(mut all) = iter.next() else {
        return SessionNotes::default();
    };
    for part in iter {
        all.overview = [all.overview.as_str(), " ", &part.overview].concat();
        all.key_points.extend(part.key_points);
        all.action_items.extend(part.action_items);
        all.decisions.extend(part.decisions);
        all.questions.extend(part.questions);
        all.terms.extend(part.terms);
        all.chapters.extend(part.chapters);
        for q in part.suggested_questions {
            if all.suggested_questions.len() < 3 {
                all.suggested_questions.push(q);
            }
        }
    }
    all
}

// --- The simple reader (no model) ---

fn sentences(session: &Session) -> Vec<(String, u64)> {
    let mut out = Vec::new();
    for seg in &session.segments {
        let mut current = String::new();
        for c in seg.text.chars() {
            current.push(c);
            if matches!(c, '.' | '?' | '!' | '؟' | '\n') {
                let s = current.trim().to_string();
                if s.split_whitespace().count() >= 3 {
                    out.push((s, seg.start_ms));
                }
                current.clear();
            }
        }
        let s = current.trim().to_string();
        if s.split_whitespace().count() >= 3 {
            out.push((s, seg.start_ms));
        }
    }
    out
}

const TASK_WORDS: &[&str] = &[
    "i'll ",
    "i will ",
    "we'll ",
    "we will ",
    "we need to",
    "i need to",
    "need to ",
    "have to ",
    "remember to",
    "don't forget",
    "make sure",
    "let's ",
    "deadline",
    "due ",
    "homework",
    "assignment",
    "by monday",
    "by tuesday",
    "by wednesday",
    "by thursday",
    "by friday",
    "tomorrow",
    "لازم",
    "سوف",
    "رح ",
    "راح ",
    "خلينا",
    "يجب",
    "لا تنسى",
    "الواجب",
    "بكرة",
    "غدا",
];

/// Notes without a model: the opening as the overview, the longest
/// sentences as points, tasks and questions by their words and marks, and a
/// chapter every five minutes.
pub fn simple(session: &Session) -> SessionNotes {
    let all = sentences(session);
    let overview = all
        .iter()
        .take(2)
        .map(|(s, _)| s.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let questions: Vec<Point> = all
        .iter()
        .filter(|(s, _)| s.ends_with('?') || s.ends_with('؟'))
        .take(8)
        .map(|(s, at)| Point {
            text: s.clone(),
            at_ms: Some(*at),
            owner: None,
        })
        .collect();
    let action_items: Vec<Point> = all
        .iter()
        .filter(|(s, _)| {
            let lower = [" ", &s.to_lowercase(), " "].concat();
            TASK_WORDS.iter().any(|w| lower.contains(w))
        })
        .take(10)
        .map(|(s, at)| Point {
            text: s.clone(),
            at_ms: Some(*at),
            owner: None,
        })
        .collect();
    let mut ranked: Vec<&(String, u64)> = all
        .iter()
        .filter(|(s, _)| s.split_whitespace().count() >= 8 && !s.ends_with('?'))
        .collect();
    ranked.sort_by(|a, b| {
        b.0.split_whitespace()
            .count()
            .cmp(&a.0.split_whitespace().count())
    });
    let mut key: Vec<&(String, u64)> = ranked.into_iter().take(6).collect();
    key.sort_by_key(|(_, at)| *at);
    let key_points = key
        .into_iter()
        .map(|(s, at)| Point {
            text: s.clone(),
            at_ms: Some(*at),
            owner: None,
        })
        .collect();
    let mut chapters = Vec::new();
    let mut next = 0u64;
    for seg in &session.segments {
        if seg.start_ms >= next {
            let title: String = seg
                .text
                .split_whitespace()
                .take(6)
                .collect::<Vec<_>>()
                .join(" ");
            chapters.push(Chapter {
                title,
                at_ms: Some(seg.start_ms),
            });
            next = seg.start_ms + 5 * 60_000;
        }
    }
    SessionNotes {
        title: None,
        overview,
        key_points,
        action_items,
        decisions: Vec::new(),
        questions,
        terms: Vec::new(),
        chapters,
        suggested_questions: Vec::new(),
        made_by: String::new(),
        on_device: true,
    }
}

// --- Markdown ---

pub fn markdown(session: &Session) -> String {
    let mut md = String::new();
    let push = |md: &mut String, parts: &[&str]| {
        md.push_str(&parts.concat());
        md.push('\n');
    };
    push(&mut md, &["# ", &session.title]);
    let minutes = (session.duration_ms / 60_000).max(1).to_string();
    push(&mut md, &[&minutes, " min"]);
    md.push('\n');
    if let Some(notes) = &session.notes {
        let at = |p: &Point| {
            p.at_ms
                .map(|ms| [" (", &clock(ms), ")"].concat())
                .unwrap_or_default()
        };
        if !notes.overview.is_empty() {
            push(&mut md, &["## Summary\n\n", &notes.overview, "\n"]);
        }
        let list = |md: &mut String, title: &str, items: &[Point], check: bool| {
            if items.is_empty() {
                return;
            }
            md.push_str(&["## ", title, "\n\n"].concat());
            for p in items {
                let owner = p
                    .owner
                    .as_ref()
                    .map(|o| [" (", o, ")"].concat())
                    .unwrap_or_default();
                let mark = if check { "- [ ] " } else { "- " };
                md.push_str(&[mark, &p.text, &owner, &at(p), "\n"].concat());
            }
            md.push('\n');
        };
        list(&mut md, "Key points", &notes.key_points, false);
        list(&mut md, "Action items", &notes.action_items, true);
        list(&mut md, "Decisions", &notes.decisions, false);
        list(&mut md, "Open questions", &notes.questions, false);
        if !notes.terms.is_empty() {
            md.push_str("## Terms\n\n");
            for t in &notes.terms {
                md.push_str(&["- **", &t.term, "**: ", &t.meaning, "\n"].concat());
            }
            md.push('\n');
        }
        if !notes.chapters.is_empty() {
            md.push_str("## Timeline\n\n");
            for c in &notes.chapters {
                let when = c.at_ms.map(clock).unwrap_or_default();
                md.push_str(&["- ", &when, " ", &c.title, "\n"].concat());
            }
            md.push('\n');
        }
    }
    md.push_str("## Transcript\n\n");
    for seg in &session.segments {
        md.push_str(&line(session.kind, seg));
        md.push('\n');
    }
    md
}

// --- Search ---

/// Text as search compares it: lower case, Arabic without its vowel marks
/// and with one form of alef, yeh and teh marbuta.
pub fn fold(text: &str) -> String {
    text.chars()
        .filter(|c| !('\u{064B}'..='\u{065F}').contains(c) && *c != '\u{0670}' && *c != 'ـ')
        .map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' => 'ي',
            'ة' => 'ه',
            'ؤ' => 'و',
            'ئ' => 'ي',
            c => c,
        })
        .flat_map(char::to_lowercase)
        .collect()
}

fn words(text: &str) -> Vec<String> {
    fold(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() > 1)
        .map(|w| {
            // "الطالب" finds "طالب": the article is part of the word in Arabic.
            let w = w
                .strip_prefix("ال")
                .filter(|r| r.chars().count() > 2)
                .unwrap_or(w);
            w.to_string()
        })
        .collect()
}

#[derive(Serialize, Type, Clone, Debug)]
pub struct SearchHit {
    pub session_id: String,
    pub title: String,
    pub started_at: i64,
    pub kind: SessionKind,
    /// Where in the session, for the transcript lines and timed points.
    pub at_ms: Option<u64>,
    pub snippet: String,
    /// "title", "notes" or "transcript".
    pub found_in: String,
}

fn all_sessions(app: &AppHandle) -> Vec<Session> {
    let Ok(dir) = super::folder(app) else {
        return Vec::new();
    };
    let mut sessions: Vec<Session> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|e| {
                    let path = e.ok()?.path();
                    (path.extension()? == "json").then_some(path)
                })
                .filter_map(|p| load(app, p.file_stem()?.to_str()?).ok())
                .collect()
        })
        .unwrap_or_default();
    sessions.sort_by(|a, b| b.started_at.cmp(&a.started_at));
    sessions
}

/// Lines of a session's notes and transcript that hold every word asked for.
fn search_session(session: &Session, query: &[String]) -> Vec<SearchHit> {
    let holds = |text: &str| {
        let have = words(text);
        query
            .iter()
            .all(|q| have.iter().any(|w| w.starts_with(q.as_str())))
    };
    let hit = |at_ms: Option<u64>, snippet: &str, found_in: &str| SearchHit {
        session_id: session.id.clone(),
        title: session.title.clone(),
        started_at: session.started_at,
        kind: session.kind,
        at_ms,
        snippet: snippet.trim().to_string(),
        found_in: found_in.to_string(),
    };
    let mut hits = Vec::new();
    if holds(&session.title) {
        hits.push(hit(None, &session.title, "title"));
    }
    if let Some(notes) = &session.notes {
        if holds(&notes.overview) {
            hits.push(hit(None, &notes.overview, "notes"));
        }
        for p in notes
            .key_points
            .iter()
            .chain(&notes.action_items)
            .chain(&notes.decisions)
            .chain(&notes.questions)
        {
            if holds(&p.text) {
                hits.push(hit(p.at_ms, &p.text, "notes"));
            }
        }
        for t in &notes.terms {
            if holds(&[t.term.as_str(), " ", &t.meaning].concat()) {
                hits.push(hit(
                    None,
                    &[t.term.as_str(), ": ", &t.meaning].concat(),
                    "notes",
                ));
            }
        }
    }
    for seg in &session.segments {
        if holds(&seg.text) {
            hits.push(hit(Some(seg.start_ms), &seg.text, "transcript"));
        }
    }
    hits
}

/// Every session's title, notes and transcript lines that hold all the
/// words searched for (a word's start is enough: "deadl" finds "deadline").
#[tauri::command]
#[specta::specta]
pub fn search_sessions(app: AppHandle, query: String) -> Vec<SearchHit> {
    let query = words(&query);
    if query.is_empty() {
        return Vec::new();
    }
    all_sessions(&app)
        .iter()
        .flat_map(|s| search_session(s, &query))
        .take(200)
        .collect()
}

// --- Ask ---

#[derive(Serialize, Type, Clone, Debug)]
pub struct AnswerSource {
    pub session_id: String,
    pub title: String,
    pub at_ms: u64,
    pub quote: String,
}

#[derive(Serialize, Type, Clone, Debug)]
pub struct Answer {
    /// Empty when no model is set up: the sources are then the answer.
    pub text: String,
    /// The passages read, in order: `[n]` in the text is `sources[n - 1]`.
    pub sources: Vec<AnswerSource>,
    /// The numbers the answer cites, in the order it cites them.
    pub cited: Vec<u32>,
    pub made_by: String,
    pub on_device: bool,
}

/// A few transcript lines together, for the model to read and cite.
struct Passage {
    session: usize,
    at_ms: u64,
    text: String,
    words: Vec<String>,
}

fn passages(sessions: &[Session]) -> Vec<Passage> {
    let mut out = Vec::new();
    for (i, session) in sessions.iter().enumerate() {
        if let Some(notes) = &session.notes {
            if !notes.overview.is_empty() {
                out.push(Passage {
                    session: i,
                    at_ms: 0,
                    words: words(&notes.overview),
                    text: ["Summary: ", &notes.overview].concat(),
                });
            }
        }
        for group in session.segments.chunks(3) {
            let text = group
                .iter()
                .map(|s| line(session.kind, s))
                .collect::<Vec<_>>()
                .join("\n");
            out.push(Passage {
                session: i,
                at_ms: group[0].start_ms,
                words: words(&text),
                text,
            });
        }
    }
    out
}

/// How well a passage matches the question: shared words, rarer ones
/// counting more.
fn score(passage: &Passage, query: &[String], rarity: &dyn Fn(&str) -> f32) -> f32 {
    query
        .iter()
        .filter(|q| passage.words.iter().any(|w| w.starts_with(q.as_str())))
        .map(|q| rarity(q))
        .sum()
}

const STOP_WORDS: &[&str] = &[
    "the",
    "and",
    "what",
    "was",
    "were",
    "did",
    "does",
    "about",
    "for",
    "with",
    "that",
    "this",
    "how",
    "who",
    "when",
    "where",
    "why",
    "which",
    "are",
    "is",
    "it",
    "of",
    "to",
    "in",
    "on",
    "my",
    "me",
    "we",
    "us",
    "you",
    "do",
    "said",
    "say",
    "tell",
    "any",
    "there",
    "from",
    "ما",
    "ماذا",
    "متى",
    "من",
    "في",
    "على",
    "عن",
    "هل",
    "كيف",
    "لماذا",
    "شو",
    "ايش",
    "وين",
];

/// Answers a question from one session (`id`) or all of them, citing the
/// moments the answer comes from.
#[tauri::command]
#[specta::specta]
pub async fn ask_sessions(
    app: AppHandle,
    id: Option<String>,
    question: String,
) -> Result<Answer, String> {
    let question = question.trim().to_string();
    if question.is_empty() {
        return Err("Ask something".to_string());
    }
    let sessions: Vec<Session> = match &id {
        Some(id) => vec![load(&app, id)?],
        None => all_sessions(&app),
    };
    let settings = crate::settings::get_settings(&app);
    let writer = writer(&settings);
    let budget = writer.as_ref().map_or(600, |w| w.piece_words);

    let all = passages(&sessions);
    let query: Vec<String> = words(&question)
        .into_iter()
        .filter(|w| !STOP_WORDS.contains(&w.as_str()))
        .collect();
    let total = all.len().max(1) as f32;
    let rarity = |q: &str| {
        let with = all
            .iter()
            .filter(|p| p.words.iter().any(|w| w.starts_with(q)))
            .count() as f32;
        (total / (1.0 + with)).ln().max(0.1)
    };
    let mut ranked: Vec<(f32, &Passage)> = all
        .iter()
        .map(|p| (score(p, &query, &rarity), p))
        .filter(|(s, _)| *s > 0.0 || query.is_empty())
        .collect();
    ranked.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    // One session and a broad question ("what were the main points?"): read
    // it from the start instead.
    if ranked.is_empty() && id.is_some() {
        ranked = all.iter().map(|p| (0.0, p)).collect();
    }
    let mut chosen: Vec<&Passage> = Vec::new();
    let mut used = 0;
    for (_, p) in ranked {
        let n = p.text.split_whitespace().count();
        if used + n > budget && !chosen.is_empty() {
            break;
        }
        used += n;
        chosen.push(p);
    }
    chosen.sort_by_key(|p| (p.session, p.at_ms));

    let source = |p: &Passage| AnswerSource {
        session_id: sessions[p.session].id.clone(),
        title: sessions[p.session].title.clone(),
        at_ms: p.at_ms,
        quote: p.text.lines().next().unwrap_or("").to_string(),
    };
    let Some(writer) = writer else {
        let sources: Vec<AnswerSource> = chosen.iter().take(6).map(|p| source(p)).collect();
        return Ok(Answer {
            text: String::new(),
            cited: (1..=sources.len() as u32).collect(),
            sources,
            made_by: String::new(),
            on_device: true,
        });
    };
    if chosen.is_empty() {
        return Ok(Answer {
            text: String::new(),
            sources: Vec::new(),
            cited: Vec::new(),
            made_by: writer.name,
            on_device: writer.on_device,
        });
    }
    let mut context = String::new();
    for (n, p) in chosen.iter().enumerate() {
        let s = &sessions[p.session];
        context.push_str(
            &[
                "[",
                &(n + 1).to_string(),
                "] ",
                &s.title,
                "\n",
                &p.text,
                "\n\n",
            ]
            .concat(),
        );
    }
    let system = "You answer questions about someone's own recorded meetings, lectures and notes, using only the numbered passages given. Cite the passages you use as [1], [2] after the sentence they support. If the passages don't answer the question, say so in one sentence and don't guess. Be brief: a few sentences or a short list. Answer in the language of the question.";
    let user = [
        "<passages>\n",
        &context,
        "</passages>\n\n<question>",
        &question,
        "</question>",
    ]
    .concat();
    let text = ask_model(&settings, system, &user).await?;
    let mut cited: Vec<usize> = Vec::new();
    let mut rest = text.as_str();
    while let Some(open) = rest.find('[') {
        rest = &rest[open + 1..];
        let Some(close) = rest.find(']') else { break };
        for n in rest[..close].split(',') {
            if let Ok(n) = n.trim().parse::<usize>() {
                if (1..=chosen.len()).contains(&n) && !cited.contains(&n) {
                    cited.push(n);
                }
            }
        }
        rest = &rest[close..];
    }
    Ok(Answer {
        sources: chosen.iter().map(|p| source(p)).collect(),
        cited: cited.iter().map(|n| *n as u32).collect(),
        text,
        made_by: writer.name,
        on_device: writer.on_device,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sessions::{SessionStatus, Speaker};

    fn session(kind: SessionKind, lines: &[(u64, Speaker, &str)]) -> Session {
        Session {
            id: "20261222-100000".to_string(),
            kind,
            title: "Lecture, Tue 22 Dec, 10:00".to_string(),
            started_at: 0,
            duration_ms: 3_600_000,
            status: SessionStatus::Done,
            system_audio: false,
            segments: lines
                .iter()
                .map(|(at, speaker, text)| Segment {
                    start_ms: *at,
                    end_ms: at + 10_000,
                    speaker: *speaker,
                    text: text.to_string(),
                    language: Some("en".to_string()),
                })
                .collect(),
            notes: None,
            warning: None,
            named: false,
        }
    }

    #[test]
    fn clocks_round_trip() {
        assert_eq!(clock(65_000), "01:05");
        assert_eq!(clock(3_723_000), "1:02:03");
        assert_eq!(parse_clock("01:05"), Some(65_000));
        assert_eq!(parse_clock("[1:02:03]"), Some(3_723_000));
        assert_eq!(parse_clock("90"), Some(90_000));
        assert_eq!(parse_clock("1:75"), None);
        assert_eq!(parse_clock("soon"), None);
    }

    #[test]
    fn model_answers_are_read_loosely_and_checked() {
        let answer = "Here are the notes:\n```json\n{\"title\":\"Cell biology\",\"summary\":\"Mitosis and its phases.\",\"key_points\":[{\"text\":\"Mitosis has four phases\",\"at\":\"02:10\"},{\"text\":\"mitosis has four phases\",\"at\":\"02:11\"},{\"text\":\"  \"}],\"tasks\":[{\"text\":\"Read chapter 4\",\"owner\":\"none\",\"at\":\"99:00:00\"}],\"terms\":[{\"term\":\"Prophase\",\"definition\":\"Chromosomes condense\"}],\"chapters\":[{\"title\":\"Phases\",\"at\":130}]}\n```";
        let notes = parse_notes(answer, 3_600_000).expect("usable notes");
        assert_eq!(notes.title.as_deref(), Some("Cell biology"));
        assert_eq!(notes.overview, "Mitosis and its phases.");
        assert_eq!(notes.key_points.len(), 1, "duplicates and blanks dropped");
        assert_eq!(notes.key_points[0].at_ms, Some(130_000));
        assert_eq!(notes.action_items[0].owner, None);
        assert_eq!(
            notes.action_items[0].at_ms, None,
            "a time past the end is dropped"
        );
        assert_eq!(notes.terms[0].meaning, "Chromosomes condense");
        assert_eq!(notes.chapters[0].at_ms, Some(130_000));
        assert!(parse_notes("Sorry, I can't help with that.", 0).is_none());
    }

    #[test]
    fn the_simple_reader_finds_tasks_questions_and_points() {
        let s = session(
            SessionKind::Lecture,
            &[
                (0, Speaker::Me, "Today we cover the causes of the French Revolution and why they mattered."),
                (60_000, Speaker::Me, "The financial crisis of the monarchy was the most immediate cause of the unrest in Paris."),
                (120_000, Speaker::Me, "Does anyone know when the Estates General met? Remember to read chapter five by Friday."),
                (420_000, Speaker::Me, "لازم تراجعوا الفصل الخامس قبل الامتحان."),
            ],
        );
        let notes = simple(&s);
        assert!(notes.overview.starts_with("Today we cover"));
        assert_eq!(notes.questions.len(), 1);
        assert_eq!(notes.questions[0].at_ms, Some(120_000));
        assert_eq!(notes.action_items.len(), 2, "{:?}", notes.action_items);
        assert!(!notes.key_points.is_empty());
        assert_eq!(notes.chapters.len(), 2, "one per five minutes");
    }

    #[test]
    fn search_folds_arabic_and_matches_word_starts() {
        assert_eq!(fold("أَهلاً"), "اهلا");
        let s = session(
            SessionKind::Lecture,
            &[
                (0, Speaker::Me, "The deadline for the essay is Friday."),
                (30_000, Speaker::Me, "موعد الامتحان النهائي يوم الأحد"),
            ],
        );
        let hits = search_session(&s, &words("deadl"));
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].at_ms, Some(0));
        // "امتحان" finds "الامتحان", and "الاحد" finds "الأحد".
        assert_eq!(search_session(&s, &words("امتحان الاحد")).len(), 1);
        assert!(search_session(&s, &words("deadline Monday")).is_empty());
    }

    #[test]
    fn markdown_has_the_cards_and_the_transcript() {
        let mut s = session(
            SessionKind::Meeting,
            &[(5_000, Speaker::Others, "Ship it Thursday.")],
        );
        s.notes = Some(SessionNotes {
            overview: "We agreed the date.".to_string(),
            action_items: vec![Point {
                text: "Send the release notes".to_string(),
                at_ms: Some(5_000),
                owner: Some("You".to_string()),
            }],
            ..Default::default()
        });
        let md = markdown(&s);
        assert!(md.contains("## Summary\n\nWe agreed the date."));
        assert!(md.contains("- [ ] Send the release notes (You) (00:05)"));
        assert!(md.contains("[00:05] Others: Ship it Thursday."));
    }

    #[test]
    fn passages_rank_rare_words_first() {
        let s = session(
            SessionKind::Lecture,
            &[
                (0, Speaker::Me, "The lecture is about cells."),
                (10_000, Speaker::Me, "Cells divide."),
                (20_000, Speaker::Me, "More on cells."),
                (30_000, Speaker::Me, "Cells again and again."),
                (40_000, Speaker::Me, "Mitochondria make energy for cells."),
                (50_000, Speaker::Me, "That is all on cells."),
            ],
        );
        let sessions = vec![s];
        let all = passages(&sessions);
        let query = words("mitochondria cells");
        let total = all.len() as f32;
        let rarity = |q: &str| {
            let with = all
                .iter()
                .filter(|p| p.words.iter().any(|w| w.starts_with(q)))
                .count() as f32;
            (total / (1.0 + with)).ln().max(0.1)
        };
        let best = all
            .iter()
            .max_by(|a, b| {
                score(a, &query, &rarity)
                    .partial_cmp(&score(b, &query, &rarity))
                    .unwrap()
            })
            .unwrap();
        assert!(best.text.contains("Mitochondria"));
    }
}
