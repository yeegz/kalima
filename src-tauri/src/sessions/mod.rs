//! Sessions: the mic stays open for a meeting, a lecture or a note to self,
//! the words come in as it runs, and at the end they become notes: a summary,
//! key points, action items, decisions, open questions and a timeline.
//!
//! Capture runs on its own thread with its own streams (the same capture as
//! the system audio test), never through the dictation recorder, so a
//! dictation can happen during a session. In a meeting, the microphone is
//! "You" and the computer's sound is "Others": who said what without a
//! speaker model. Audio is cut at pauses into chunks of 12 to 28 seconds and
//! each goes through the dictation engine (language routing included). A
//! chunk waits while a dictation holds the engine.
//!
//! Everything stays in `sessions/<id>.json` in Kalima's data folder.

pub mod notes;
pub mod voices;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use log::{debug, info, warn};
use rodio::cpal::{self, traits::HostTrait};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Emitter, Manager};

use crate::managers::audio::AudioRecordingManager;
use crate::managers::transcription::{ModelHold, TranscriptionManager};
use crate::permissions::{self, Access};
use crate::system_audio_test::Capture;

const RATE: usize = 16_000;
/// A chunk is cut at the quietest moment once it is this long...
const CHUNK_MIN: usize = 12 * RATE;
/// ...looking this far back for the pause...
const CUT_LOOKBACK: usize = 4 * RATE;
/// ...and never runs longer than this.
const CHUNK_MAX: usize = 28 * RATE;
/// The window the quietest moment is measured over.
const PAUSE_WINDOW: usize = RATE * 32 / 100;
/// Less than this at the end isn't worth a run.
const TAIL_MIN: usize = RATE * 6 / 10;
/// A microphone silent as a file (no samples at all) this long is gone.
const MIC_GONE: Duration = Duration::from_secs(3);
/// How often to look whether the computer's sound was allowed after all.
const ASK_AGAIN: Duration = Duration::from_secs(2);
/// Nothing but dead silence this long after opening: it is blocked or muted.
const MIC_SILENT: Duration = Duration::from_secs(8);
/// The capture loop runs five times a second. A gap this long is the computer
/// asleep, which Windows counts as time passing: the session was paused, and
/// isn't owed hours of silence.
const ASLEEP: Duration = Duration::from_secs(60);
/// How far a stream may fall behind the session's clock.
const BEHIND: usize = 3 * RATE;
/// Seconds something may play without Kalima hearing it before it says so.
const UNHEARD: u32 = 12;

#[derive(Serialize, Deserialize, Type, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SessionKind {
    Meeting,
    Lecture,
    Note,
}

/// Where the people are, so what is recorded and whose voices to tell apart.
#[derive(Serialize, Deserialize, Type, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    /// All on a call: they are in the computer's sound, the microphone is
    /// yours alone.
    Online,
    /// All in a room with the microphone.
    Room,
    /// Some in the room, some on the call.
    Hybrid,
}

#[derive(Serialize, Deserialize, Type, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Speaker {
    Me,
    Others,
}

#[derive(Serialize, Deserialize, Type, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    Recording,
    Paused,
    /// Capture stopped; the last chunks are still being transcribed.
    Transcribing,
    /// Every word is in; the voices are being told apart.
    Voices,
    Summarising,
    Done,
}

#[derive(Serialize, Deserialize, Type, Clone, Debug, PartialEq)]
pub struct Segment {
    pub start_ms: u64,
    pub end_ms: u64,
    pub speaker: Speaker,
    pub text: String,
    #[serde(default)]
    pub language: Option<String>,
    /// Which of the voices on this recording, from 1, once they have been
    /// told apart.
    #[serde(default)]
    pub voice: Option<u8>,
    /// The person said who said this: nothing else decides it again.
    #[serde(default)]
    pub who_fixed: bool,
    /// The person corrected the words: they are never heard again.
    #[serde(default)]
    pub text_fixed: bool,
}

impl Segment {
    fn corrected(&self) -> bool {
        self.who_fixed || self.text_fixed
    }
}

/// What the person corrects in one line of the transcript.
#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LineChange {
    /// Someone known said it: a voice, or a side of the call. `all` when they
    /// also said everything else the line's voice is given, now and later.
    Who {
        speaker: Speaker,
        voice: Option<u8>,
        all: bool,
    },
    /// Someone who isn't in the session yet: they get the next number.
    SomeoneNew,
    Words {
        text: String,
    },
    /// Two people in one line: `first` stays, `second` is a line of its own.
    Split {
        first: String,
        second: String,
    },
    Delete,
    /// Takes a deletion back.
    Restore,
}

#[derive(Serialize, Deserialize, Type, Clone, Debug, PartialEq)]
pub struct Session {
    pub id: String,
    pub kind: SessionKind,
    pub title: String,
    /// Unix time in milliseconds.
    pub started_at: i64,
    pub duration_ms: u64,
    pub status: SessionStatus,
    pub system_audio: bool,
    /// Whether a call's microphone hears more people than the one whose
    /// computer it is.
    #[serde(default)]
    pub room: bool,
    #[serde(default)]
    pub segments: Vec<Segment>,
    #[serde(default)]
    pub notes: Option<notes::SessionNotes>,
    /// What there is of the notes before they are finished.
    #[serde(default)]
    pub so_far: Option<notes::SessionNotes>,
    /// Moments the person marked while it ran, with a word on why (or none).
    #[serde(default)]
    pub marks: Vec<notes::Point>,
    /// Why the computer's sound, or anything else, couldn't be recorded.
    #[serde(default)]
    pub warning: Option<String>,
    /// Whether the person named it (the notes don't rename it then).
    #[serde(default)]
    pub named: bool,
    /// Whether to tell the voices apart, while it runs and when it ends.
    #[serde(default)]
    pub tell_voices: bool,
    /// Whether its sound is kept to listen back to. It is deleted otherwise.
    #[serde(default)]
    pub keep_sound: bool,
    /// What the person calls each voice, by number; empty until they do.
    #[serde(default)]
    pub voice_names: Vec<String>,
    /// What the person calls the two sides of a call, where a side is one
    /// voice; empty for "You" and "Others".
    #[serde(default)]
    pub my_name: String,
    #[serde(default)]
    pub others_name: String,
    /// The folder it is kept in; empty for none.
    #[serde(default)]
    pub folder: String,
    /// Voices the person said are really another one, from and to.
    #[serde(default)]
    pub same: Vec<(u8, u8)>,
    /// When the lines start that were corrected since the notes were written.
    #[serde(default)]
    pub corrected: Vec<u64>,
    /// Where lines were deleted and whose they were, without their words, so
    /// Undo puts each back once and with its person.
    #[serde(default)]
    pub removed: Vec<Segment>,
}

/// One row of the Sessions list.
#[derive(Serialize, Type, Clone, Debug)]
pub struct SessionListItem {
    pub id: String,
    pub kind: SessionKind,
    pub title: String,
    pub started_at: i64,
    pub duration_ms: u64,
    pub status: SessionStatus,
    pub overview: Option<String>,
    pub languages: Vec<String>,
    pub folder: String,
    /// What a card says it was about: the first sentence of the summary.
    pub takeaway: Option<String>,
    /// The first thing that was settled.
    pub decided: Option<String>,
    /// The first day or time named, in its sentence.
    pub due: Option<String>,
    pub tasks: Vec<ListedTask>,
    /// Questions nobody answered.
    pub open_questions: u32,
    /// Questions and terms to revise from.
    pub to_revise: u32,
}

/// A task as the list shows it, with its place in the notes to tick it by.
#[derive(Serialize, Type, Clone, Debug)]
pub struct ListedTask {
    pub index: u32,
    pub text: String,
    pub owner: Option<String>,
    pub done: bool,
}

impl Session {
    /// The channels with more than one person to tell apart. Your own
    /// microphone on a call is only you.
    fn shared_channels(&self) -> Vec<Speaker> {
        match (self.system_audio, self.room) {
            (true, true) => vec![Speaker::Others, Speaker::Me],
            (true, false) => vec![Speaker::Others],
            (false, _) => vec![Speaker::Me],
        }
    }

    fn list_item(&self) -> SessionListItem {
        let notes = self.notes.as_ref();
        let first = |points: fn(&notes::SessionNotes) -> &Vec<notes::Point>| {
            notes
                .and_then(|n| points(n).first())
                .map(|p| p.text.clone())
        };
        SessionListItem {
            id: self.id.clone(),
            kind: self.kind,
            title: self.title.clone(),
            started_at: self.started_at,
            duration_ms: self.duration_ms,
            status: self.status,
            overview: notes.map(|n| n.overview.clone()),
            languages: self.languages(),
            folder: self.folder.clone(),
            takeaway: notes.and_then(|n| {
                crate::prompt_style::sentences(&n.overview)
                    .first()
                    .map(|s| s.trim().to_string())
            }),
            decided: first(|n| &n.decisions),
            due: first(|n| &n.dates),
            tasks: notes.map_or_else(Vec::new, |n| {
                n.action_items
                    .iter()
                    .enumerate()
                    .map(|(i, p)| ListedTask {
                        index: i as u32,
                        text: p.text.clone(),
                        owner: p.owner.clone(),
                        done: p.done,
                    })
                    .collect()
            }),
            open_questions: notes.map_or(0, |n| n.questions.len() as u32),
            to_revise: notes.map_or(0, |n| (n.cards.len() + n.terms.len()) as u32),
        }
    }

    /// The languages heard, most first.
    pub fn languages(&self) -> Vec<String> {
        let mut counts: Vec<(String, usize)> = Vec::new();
        for seg in &self.segments {
            let Some(lang) = seg.language.as_ref() else {
                continue;
            };
            match counts.iter_mut().find(|(l, _)| l == lang) {
                Some((_, n)) => *n += seg.text.len(),
                None => counts.push((lang.clone(), seg.text.len())),
            }
        }
        counts.sort_by(|a, b| b.1.cmp(&a.1));
        counts.into_iter().map(|(l, _)| l).collect()
    }
}

/// The session being recorded.
struct Live {
    id: String,
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
}

static LIVE: Mutex<Option<Live>> = Mutex::new(None);
/// The live session's record, kept current as words come in.
static CURRENT: Mutex<Option<Session>> = Mutex::new(None);

fn folder(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = crate::portable::app_data_dir(app)
        .map_err(|e| e.to_string())?
        .join("sessions");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn path_for(app: &AppHandle, id: &str) -> Result<PathBuf, String> {
    if !valid_id(id) {
        return Err("Unknown session".to_string());
    }
    Ok(folder(app)?.join([id, ".json"].concat()))
}

fn save(app: &AppHandle, session: &Session) -> Result<(), String> {
    let path = path_for(app, &session.id)?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_vec_pretty(session).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

fn load(app: &AppHandle, id: &str) -> Result<Session, String> {
    if let Some(live) = CURRENT.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        if live.id == id {
            return Ok(live.clone());
        }
    }
    let bytes = std::fs::read(path_for(app, id)?).map_err(|_| "Unknown session".to_string())?;
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}

/// Changes a session, live or saved, writes it and tells the window. One at
/// a time, on what it is now: a rename made while the notes are written
/// isn't lost, and an older copy never lands on a newer one.
fn edit<T>(
    app: &AppHandle,
    id: &str,
    change: impl FnOnce(&mut Session) -> Result<T, String>,
) -> Result<(Session, T), String> {
    static EDITING: Mutex<()> = Mutex::new(());
    let _one = EDITING.lock().unwrap_or_else(|e| e.into_inner());
    let live = {
        let mut current = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
        match current.as_mut().filter(|s| s.id == id) {
            Some(session) => {
                let out = change(session)?;
                Ok((session.clone(), out))
            }
            None => Err(change),
        }
    };
    let (session, out) = match live {
        Ok(done) => done,
        Err(change) => {
            let mut session = load(app, id)?;
            let out = change(&mut session)?;
            (session, out)
        }
    };
    let saved = save(app, &session);
    let _ = app.emit("session-updated", &session);
    saved.map(|()| (session, out))
}

/// [`edit`] for a change that can't fail; one that can't be saved is logged.
fn update(app: &AppHandle, id: &str, change: impl FnOnce(&mut Session)) -> Option<Session> {
    edit(app, id, |s| {
        change(s);
        Ok(())
    })
    .inspect_err(|e| warn!("Couldn't save session {id}: {e}"))
    .ok()
    .map(|(session, ())| session)
}

/// Where a session's audio waits to be transcribed.
fn audio_folder(app: &AppHandle, id: &str) -> Result<PathBuf, String> {
    Ok(path_for(app, id)?.with_extension(""))
}

/// Audio not transcribed yet, in order.
fn waiting_audio(app: &AppHandle, id: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = audio_folder(app, id)
        .ok()
        .and_then(|dir| std::fs::read_dir(dir).ok())
        .map(|entries| entries.filter_map(|e| Some(e.ok()?.path())).collect())
        .unwrap_or_default();
    files.retain(|p| chunk_name(p).is_some());
    files.sort();
    files
}

/// Finishes the sessions a crash or a quit cut short: transcribes the audio
/// still waiting on disk, then writes their notes.
pub fn recover(app: &AppHandle) {
    let Ok(entries) = folder(app).and_then(|d| std::fs::read_dir(d).map_err(|e| e.to_string()))
    else {
        return;
    };
    let unfinished: Vec<Session> = entries
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .filter_map(|path| serde_json::from_slice(&std::fs::read(path).ok()?).ok())
        .filter(|s: &Session| s.status != SessionStatus::Done)
        .collect();
    // One started since then is running, not cut short. `LIVE` is held while
    // one starts.
    let running = {
        let _starting = LIVE.lock().unwrap_or_else(|e| e.into_inner());
        live_session().map(|live| live.id)
    };
    let unfinished: Vec<Session> = unfinished
        .into_iter()
        .filter(|s| running.as_ref() != Some(&s.id))
        .collect();
    if unfinished.is_empty() {
        return;
    }
    // All of them before the first is worked on, which can take long: until
    // then a page would show it as recording, with buttons that do nothing.
    for session in &unfinished {
        info!("Session {} was cut short", session.id);
        update(app, &session.id, |s| {
            s.status = SessionStatus::Transcribing;
            finish_cut_short(s);
        });
    }
    // The engine is set up after this starts.
    while app.try_state::<Arc<TranscriptionManager>>().is_none()
        || app.try_state::<Arc<AudioRecordingManager>>().is_none()
    {
        std::thread::sleep(Duration::from_millis(500));
    }
    for session in unfinished {
        info!("Finishing session {}", session.id);
        let held = Held::new(app);
        transcribe_left_over(app, &session.id);
        write_up(app, &session.id, None, held);
    }
}

/// Its clock stopped being saved some time before the end.
fn finish_cut_short(session: &mut Session) {
    session.duration_ms = session
        .segments
        .iter()
        .map(|s| s.end_ms)
        .max()
        .unwrap_or(0)
        .max(session.duration_ms);
}

/// What went wrong, as a word the window has a translated sentence for
/// (`sessions.trouble.*`). The details go to the log.
mod trouble {
    pub const NO_MODEL: &str = "no_model";
    pub const NO_MICROPHONE: &str = "no_microphone";
    /// The one chosen in Settings isn't there, or has another name here (on
    /// Linux, dictation asks PulseAudio for it and this asks ALSA).
    pub const OTHER_MICROPHONE: &str = "other_microphone";
    pub const CALL_SILENT: &str = "call_silent";
    pub const NO_CALL_SOUND: &str = "no_call_sound";
    pub const BUSY: &str = "busy";
    pub const EMPTY_FILE: &str = "empty_file";
    pub const BAD_FILE: &str = "bad_file";
    pub const DISK: &str = "disk";
    pub const PART_FAILED: &str = "part_failed";
    /// The tidy-up model was asked for the notes and gave none.
    pub const NO_NOTES: &str = "no_notes";

    /// There is room for one. Words that are missing matter most, then a
    /// microphone that hears nothing.
    pub fn weight(trouble: &str) -> u8 {
        match trouble {
            DISK | PART_FAILED => 3,
            NO_MICROPHONE => 2,
            OTHER_MICROPHONE => 0,
            _ => 1,
        }
    }
}

/// Says what went wrong, unless the session says something already that
/// matters as much.
fn say(s: &mut Session, trouble: &str) {
    let now = s.warning.as_deref().map(trouble::weight);
    if now < Some(trouble::weight(trouble)) {
        s.warning = Some(trouble.to_string());
    }
}

/// This is over. Anything else the session says stays.
fn unsay(s: &mut Session, over: &[&str]) {
    s.warning.take_if(|w| over.contains(&w.as_str()));
}

/// Local time as `pattern` (strftime).
fn local_time(at: &chrono::DateTime<chrono::Local>, pattern: &str) -> String {
    at.format_with_items(chrono::format::StrftimeItems::new(pattern))
        .to_string()
}

fn default_title(kind: SessionKind, at: &chrono::DateTime<chrono::Local>) -> String {
    let when = local_time(at, "%a %-d %b, %H:%M");
    let kind = match kind {
        SessionKind::Meeting => "Meeting, ",
        SessionKind::Lecture => "Lecture, ",
        SessionKind::Note => "Note, ",
    };
    [kind, &when].concat()
}

/// The speech model a session will use, or what to do when there is none.
fn needs_model(app: &AppHandle) -> Result<String, String> {
    let model = app.state::<Arc<TranscriptionManager>>().recording_model();
    let ready = app
        .state::<Arc<crate::managers::model::ModelManager>>()
        .get_model_info(&model)
        .is_some_and(|m| m.is_downloaded);
    if ready {
        Ok(model)
    } else {
        Err(trouble::NO_MODEL.to_string())
    }
}

// --- Commands ---

/// Starts a session. With people on a call it records the computer's sound
/// too, when the system allows it.
#[tauri::command(async)]
#[specta::specta]
pub fn start_session(
    app: AppHandle,
    kind: SessionKind,
    place: Place,
    tell_voices: bool,
    keep_sound: bool,
) -> Result<Session, String> {
    // A session just stopped hands over its last seconds first. Waited for
    // without `LIVE`, which its thread needs to finish.
    let waited = Instant::now();
    while live_session().is_some_and(|s| s.status == SessionStatus::Transcribing) {
        if waited.elapsed() > Duration::from_secs(3) {
            return Err(trouble::BUSY.to_string());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let mut live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    if live.is_some() || live_session().is_some() {
        return Err(trouble::BUSY.to_string());
    }
    let model = needs_model(&app)?;
    let now = chrono::Local::now();
    let session = Session {
        id: local_time(&now, "%Y%m%d-%H%M%S-%3f"),
        kind,
        title: default_title(kind, &now),
        started_at: now.timestamp_millis(),
        duration_ms: 0,
        status: SessionStatus::Recording,
        system_audio: place != Place::Room && kind != SessionKind::Note,
        room: place == Place::Hybrid,
        segments: Vec::new(),
        notes: None,
        so_far: None,
        marks: Vec::new(),
        warning: None,
        named: false,
        tell_voices: tell_voices && kind != SessionKind::Note,
        keep_sound,
        voice_names: Vec::new(),
        my_name: String::new(),
        others_name: String::new(),
        folder: String::new(),
        same: Vec::new(),
        corrected: Vec::new(),
        removed: Vec::new(),
    };
    let forget = |app: &AppHandle| {
        *CURRENT.lock().unwrap_or_else(|e| e.into_inner()) = None;
        if let Ok(path) = path_for(app, &session.id) {
            let _ = std::fs::remove_file(path);
        }
    };
    save(&app, &session)?;
    *CURRENT.lock().unwrap_or_else(|e| e.into_inner()) = Some(session.clone());

    // Load the speech model while the first chunk fills.
    app.state::<Arc<TranscriptionManager>>()
        .initiate_model_load(model, false);

    let ears = Arc::new(Ears::open(&app, &session));
    let stop = Arc::new(AtomicBool::new(false));
    let paused = Arc::new(AtomicBool::new(false));
    let (chunks_tx, chunks_rx) = mpsc::channel::<PathBuf>();
    let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();
    let capturing = {
        let app = app.clone();
        let (stop, paused) = (stop.clone(), paused.clone());
        let with_system = session.system_audio;
        let ears = ears.clone();
        let id = session.id.clone();
        std::thread::Builder::new()
            .name("session-capture".into())
            .spawn(move || {
                let _cleared = ClearWhenOver {
                    app: app.clone(),
                    id: id.clone(),
                };
                capture(
                    app,
                    &id,
                    with_system,
                    &ears,
                    stop,
                    paused,
                    chunks_tx,
                    ready_tx,
                )
            })
    };
    // Nothing to record is an error now, not an empty session an hour later.
    let opened = match capturing {
        Ok(_) => ready_rx
            .recv_timeout(Duration::from_secs(5))
            .unwrap_or(Ok(())),
        Err(e) => Err(e.to_string()),
    };
    if let Err(e) = opened {
        warn!("Session not started: {e}");
        forget(&app);
        return Err(e);
    }
    let words = {
        let app = app.clone();
        let id = session.id.clone();
        std::thread::Builder::new()
            .name("session-words".into())
            .spawn(move || {
                let held = Held::new(&app);
                let reader = Reader::start(&app, &id);
                for path in chunks_rx {
                    transcribe_chunk(&app, &id, &path, Some(&ears));
                }
                drop(ears);
                write_up(&app, &id, reader, held);
            })
    };
    if let Err(e) = words {
        stop.store(true, Ordering::SeqCst);
        forget(&app);
        return Err(e.to_string());
    }
    *live = Some(Live {
        id: session.id.clone(),
        stop,
        paused,
    });
    // The menu asks the main thread for the theme, and the main thread may be
    // waiting for this to stop, pause or quit.
    drop(live);
    info!("Session {} started ({kind:?})", session.id);
    // With what opening the microphone found out (a warning, say).
    let session = live_session().unwrap_or(session);
    let _ = app.emit("session-updated", &session);
    crate::tray::update_tray_menu(&app);
    Ok(session)
}

/// None outside capture. Avoid cloning the full transcript for a tray update.
pub(crate) fn recording_paused() -> Option<bool> {
    let current = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
    match current.as_ref()?.status {
        SessionStatus::Recording => Some(false),
        SessionStatus::Paused => Some(true),
        _ => None,
    }
}

/// From the menu bar or a shortcut: the window, which knows the choices last
/// made, starts a session of this kind. Without one it stops what runs, or
/// starts the kind last used. It comes to the front, so what happened shows.
pub fn ask_to_record(app: &AppHandle, kind: Option<&str>) {
    crate::show_main_window(app);
    let _ = app.emit("record-session", kind);
}

/// Whatever ends the recording, a panic included, the session is on disk as
/// it is and another one can start.
struct ClearWhenOver {
    app: AppHandle,
    id: String,
}

impl Drop for ClearWhenOver {
    fn drop(&mut self) {
        {
            let mut live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
            if live.as_ref().is_some_and(|l| l.id == self.id) {
                *live = None;
            }
        }
        if live_session().is_some_and(|s| s.id == self.id) {
            update(&self.app, &self.id, |s| {
                s.status = SessionStatus::Transcribing
            });
            *CURRENT.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        crate::tray::update_tray_menu(&self.app);
    }
}

/// Stops a running session as the app quits, so its last seconds reach the
/// disk. The rest is done at the next start. One stopped just before may
/// still be handing them over.
pub fn before_exit() {
    if let Some(live) = LIVE.lock().unwrap_or_else(|e| e.into_inner()).take() {
        live.stop.store(true, Ordering::SeqCst);
    }
    let waited = Instant::now();
    while live_session().is_some() && waited.elapsed() < Duration::from_secs(2) {
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Stops the live session. Its last words and notes follow as
/// `session-updated` events.
#[tauri::command]
#[specta::specta]
pub fn stop_session(app: AppHandle) -> Result<String, String> {
    let live = LIVE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
        .ok_or_else(|| "No session is running".to_string())?;
    live.stop.store(true, Ordering::SeqCst);
    update(&app, &live.id, |s| s.status = SessionStatus::Transcribing);
    crate::tray::update_tray_menu(&app);
    info!("Session {} stopping", live.id);
    Ok(live.id)
}

#[tauri::command]
#[specta::specta]
pub fn pause_session(app: AppHandle, paused: bool) -> Result<(), String> {
    let live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let live = live
        .as_ref()
        .ok_or_else(|| "No session is running".to_string())?;
    live.paused.store(paused, Ordering::SeqCst);
    update(&app, &live.id, |s| {
        s.status = if paused {
            SessionStatus::Paused
        } else {
            SessionStatus::Recording
        }
    });
    crate::tray::update_tray_menu(&app);
    Ok(())
}

/// Marks this moment of the live session, with an optional note. The notes
/// make sure to cover it.
#[tauri::command]
#[specta::specta]
pub fn mark_session(app: AppHandle, text: String) -> Result<Session, String> {
    let id = LIVE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|live| live.id.clone())
        .ok_or_else(|| "No session is running".to_string())?;
    edit(&app, &id, |s| {
        let at_ms = Some(s.duration_ms);
        s.marks.push(notes::Point {
            text: text.trim().to_string(),
            at_ms,
            ..Default::default()
        });
        Ok(())
    })
    .map(|(session, ())| session)
}

/// The session being recorded, if any.
#[tauri::command]
#[specta::specta]
pub fn live_session() -> Option<Session> {
    CURRENT.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

#[tauri::command(async)]
#[specta::specta]
pub fn list_sessions(app: AppHandle) -> Result<Vec<SessionListItem>, String> {
    let dir = folder(&app)?;
    let live = live_session();
    let mut items: Vec<SessionListItem> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension()? == "json").then_some(path)
        })
        .filter_map(|path| {
            let session: Session = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
            match &live {
                Some(live) if live.id == session.id => Some(live.list_item()),
                _ => Some(session.list_item()),
            }
        })
        .collect();
    items.sort_by(|a, b| b.started_at.cmp(&a.started_at));
    Ok(items)
}

#[tauri::command(async)]
#[specta::specta]
pub fn get_session(app: AppHandle, id: String) -> Result<Session, String> {
    load(&app, &id)
}

#[tauri::command]
#[specta::specta]
pub fn delete_session(app: AppHandle, id: String) -> Result<(), String> {
    if live_session().is_some_and(|s| s.id == id) {
        return Err("Stop the session before deleting it".to_string());
    }
    std::fs::remove_file(path_for(&app, &id)?).map_err(|e| e.to_string())?;
    if let Ok(dir) = audio_folder(&app, &id) {
        let _ = std::fs::remove_dir_all(dir);
    }
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn rename_session(app: AppHandle, id: String, title: String) -> Result<(), String> {
    let title = title.trim().to_string();
    if title.is_empty() {
        return Err("A session needs a name".to_string());
    }
    edit(&app, &id, |s| {
        s.title = title;
        s.named = true;
        Ok(())
    })
    .map(|_| ())
}

/// Puts a session in a folder, or in none. Folders exist while something is
/// in them.
#[tauri::command]
#[specta::specta]
pub fn file_session(app: AppHandle, id: String, folder: String) -> Result<(), String> {
    let folder: String = folder.trim().chars().take(60).collect();
    edit(&app, &id, |s| {
        s.folder = folder;
        Ok(())
    })
    .map(|_| ())
}

/// Says it was a lecture, not a meeting. Its notes are written again after.
#[tauri::command]
#[specta::specta]
pub fn set_session_kind(app: AppHandle, id: String, kind: SessionKind) -> Result<(), String> {
    edit(&app, &id, |s| {
        s.kind = kind;
        Ok(())
    })
    .map(|_| ())
}

/// What the notes and copies call a voice that hasn't been named.
pub(crate) fn voice_label(session: &Session, voice: u8) -> String {
    session
        .voice_names
        .get(voice.saturating_sub(1) as usize)
        .filter(|n| !n.is_empty())
        .cloned()
        .unwrap_or_else(|| ["Speaker ", &voice.to_string()].concat())
}

/// The same for a side of a call that is one voice, or not told apart.
pub(crate) fn side_label(session: &Session, side: Speaker) -> String {
    let (name, unnamed) = match side {
        Speaker::Me => (&session.my_name, "You"),
        Speaker::Others => (&session.others_name, "Others"),
    };
    if name.is_empty() { unnamed } else { name }.to_string()
}

/// Names whoever says a line: a voice, or a whole side of a call when it has
/// no number. While it is being recorded too, and in the notes already
/// written. Two voices given one name are one person from then on.
#[tauri::command]
#[specta::specta]
pub fn name_session_voice(
    app: AppHandle,
    id: String,
    speaker: Speaker,
    voice: Option<u8>,
    name: String,
) -> Result<Session, String> {
    let name: String = name.trim().chars().take(40).collect();
    edit(&app, &id, |s| {
        let was = s.clone();
        name_voice(s, speaker, voice, name)?;
        let named = s.clone();
        for notes in [&mut s.notes, &mut s.so_far].into_iter().flatten() {
            notes::follow_names(notes, &was, &named);
        }
        Ok(())
    })
    .map(|(session, ())| session)
}

fn name_voice(
    s: &mut Session,
    speaker: Speaker,
    voice: Option<u8>,
    name: String,
) -> Result<(), String> {
    let Some(voice) = voice else {
        match speaker {
            Speaker::Me => s.my_name = name,
            Speaker::Others => s.others_name = name,
        }
        return Ok(());
    };
    let was = (voice as usize)
        .checked_sub(1)
        .and_then(|v| s.voice_names.get(v))
        .ok_or("That voice isn't in this session")?
        .clone();
    for (i, called) in s.voice_names.iter_mut().enumerate() {
        // One person heard as two voices keeps one name.
        if i + 1 == voice as usize || (!was.is_empty() && *called == was) {
            *called = name.clone();
        }
    }
    Ok(())
}

/// Corrects one line, while it is being recorded too. What the person says
/// about a line stands: telling the voices apart at the end leaves it alone.
#[tauri::command]
#[specta::specta]
pub fn correct_session_line(
    app: AppHandle,
    id: String,
    line: Segment,
    change: LineChange,
) -> Result<Session, String> {
    edit(&app, &id, |s| correct_line(s, &line, change)).map(|(session, ())| session)
}

/// The most words one line can be corrected to.
const LINE_MAX: usize = 20_000;

fn correct_line(s: &mut Session, line: &Segment, change: LineChange) -> Result<(), String> {
    let words = |text: String| {
        let text: String = text.trim().chars().take(LINE_MAX).collect();
        Some(text)
            .filter(|t| !t.is_empty())
            .ok_or("A line needs words")
    };
    if matches!(change, LineChange::Restore) {
        let place = |x: &Segment| (x.start_ms, x.end_ms, x.speaker);
        let Some(i) = s.removed.iter().position(|x| place(x) == place(line)) else {
            // Back already.
            return Ok(());
        };
        let voice = s.removed.remove(i).voice.map(|v| really(s, v));
        let at = s.segments.partition_point(|x| x.start_ms <= line.start_ms);
        s.segments.insert(
            at,
            Segment {
                voice,
                ..line.clone()
            },
        );
        s.corrected.push(line.start_ms);
        return Ok(());
    }
    if matches!(change, LineChange::Words { .. } | LineChange::Split { .. }) {
        join_again(s, line);
    }
    // Who said it can have become known since the window showed the line.
    let i = s
        .segments
        .iter()
        .position(|x| x == line)
        .or_else(|| {
            s.segments.iter().position(|x| {
                (x.start_ms, x.end_ms, &x.text) == (line.start_ms, line.end_ms, &line.text)
            })
        })
        .ok_or("That line isn't here any more")?;
    match change {
        LineChange::Who {
            speaker,
            voice,
            all,
        } => {
            if voice.is_some_and(|v| v == 0 || v as usize > s.voice_names.len()) {
                return Err("That voice isn't in this session".to_string());
            }
            let was = s.segments[i].voice.filter(|_| all);
            for (n, seg) in s.segments.iter_mut().enumerate() {
                if n == i || (was.is_some() && seg.voice == was) {
                    // A side has no number: whose microphone it was says who.
                    if voice.is_none() {
                        seg.speaker = speaker;
                    }
                    seg.voice = voice;
                    seg.who_fixed = true;
                    s.corrected.push(seg.start_ms);
                }
            }
            if let (Some(was), Some(now)) = (was, voice) {
                if was != now {
                    s.same.retain(|(from, _)| *from != was && *from != now);
                    s.same
                        .iter_mut()
                        .filter(|(_, to)| *to == was)
                        .for_each(|(_, to)| *to = now);
                    s.same.push((was, now));
                }
            }
        }
        LineChange::SomeoneNew => {
            // In a room where nobody was told apart, everyone else is one
            // person so far.
            if !s.system_audio && s.segments.iter().all(|x| x.voice.is_none()) {
                s.segments.iter_mut().for_each(|x| x.voice = Some(1));
                make_room(s, 1);
            }
            let number = next_voice(s)?;
            s.segments[i].voice = Some(number);
            s.segments[i].who_fixed = true;
        }
        LineChange::Words { text } => {
            s.segments[i].text = words(text)?;
            s.segments[i].text_fixed = true;
        }
        LineChange::Split { first, second } => {
            let (first, second) = (words(first)?, words(second)?);
            let seg = &mut s.segments[i];
            // About when the second starts: as far in as its words are.
            let (a, b) = (first.chars().count() as u64, second.chars().count() as u64);
            let long = seg.end_ms.saturating_sub(seg.start_ms);
            let cut = seg.start_ms + (long * a / (a + b)).max(1);
            seg.text_fixed = true;
            let rest = Segment {
                start_ms: cut,
                end_ms: seg.end_ms.max(cut),
                text: second,
                ..seg.clone()
            };
            (seg.end_ms, seg.text) = (cut, first);
            s.segments.insert(i + 1, rest);
            // The other side of a call may have a line in between.
            s.segments.sort_by_key(|x| x.start_ms);
        }
        LineChange::Delete => {
            let gone = s.segments.remove(i);
            s.removed.push(Segment {
                text: String::new(),
                ..gone
            });
        }
        LineChange::Restore => {}
    }
    if s.corrected.last() != Some(&line.start_ms) {
        s.corrected.push(line.start_ms);
    }
    Ok(())
}

/// Makes one line again of the parts `line` was told apart into while its
/// words were being corrected: what the person typed is for all of it.
fn join_again(s: &mut Session, line: &Segment) {
    let part = |x: &Segment| {
        x.speaker == line.speaker && x.start_ms >= line.start_ms && x.end_ms <= line.end_ms
    };
    let parts: Vec<&Segment> = s.segments.iter().filter(|x| part(x)).collect();
    let longest = parts.iter().max_by_key(|x| x.end_ms - x.start_ms);
    let (true, Some(longest)) = (parts.len() > 1, longest) else {
        return;
    };
    let whole = Segment {
        voice: longest.voice,
        who_fixed: longest.who_fixed,
        ..line.clone()
    };
    s.segments.retain(|x| !part(x));
    let at = s.segments.partition_point(|x| x.start_ms < line.start_ms);
    s.segments.insert(at, whole);
}

/// A number nobody in the session has yet.
fn next_voice(s: &mut Session) -> Result<u8, String> {
    let next = u8::try_from(s.voice_names.len() + 1).map_err(|_| "Too many people")?;
    make_room(s, next);
    Ok(next)
}

/// Who a voice really is, when the person said so.
fn really(s: &Session, voice: u8) -> u8 {
    let same = s.same.iter().find(|(from, _)| *from == voice);
    same.map_or(voice, |(_, to)| *to)
}

/// Writes the notes again (after a model change, say).
#[tauri::command]
#[specta::specta]
pub async fn summarise_session(app: AppHandle, id: String) -> Result<Session, String> {
    if live_session().is_some_and(|s| s.id == id) {
        return Err("The session is still running".to_string());
    }
    let session = load(&app, &id)?;
    if matches!(
        session.status,
        SessionStatus::Transcribing | SessionStatus::Voices | SessionStatus::Summarising
    ) {
        return Err("The notes are already being written".to_string());
    }
    let worker = {
        let (app, id) = (app.clone(), id.clone());
        tauri::async_runtime::spawn_blocking(move || {
            // Audio that failed before gets another go.
            update(&app, &id, |s| {
                s.status = SessionStatus::Transcribing;
                s.warning = None;
            });
            let held = Held::new(&app);
            transcribe_left_over(&app, &id);
            write_up(&app, &id, None, held);
        })
    };
    worker.await.map_err(|e| e.to_string())?;
    load(&app, &id)
}

/// Ticks an action item off, or back on.
#[tauri::command]
#[specta::specta]
pub fn tick_session_action(
    app: AppHandle,
    id: String,
    index: u32,
    done: bool,
) -> Result<(), String> {
    edit(&app, &id, |s| {
        s.notes
            .as_mut()
            .and_then(|n| n.action_items.get_mut(index as usize))
            .ok_or_else(|| "That item isn't here any more".to_string())?
            .done = done;
        Ok(())
    })
    .map(|_| ())
}

/// Notes from a recording made elsewhere (a voice memo, a saved call). The
/// audio is cut and stored as a live session's is, then written up in the
/// background.
#[tauri::command(async)]
#[specta::specta]
pub fn import_session(
    app: AppHandle,
    kind: SessionKind,
    path: String,
    tell_voices: bool,
    keep_sound: bool,
) -> Result<Session, String> {
    let path = PathBuf::from(path);
    needs_model(&app)?;
    let samples = crate::audio_toolkit::decode_audio_file(&path).map_err(|e| {
        warn!("Couldn't read the chosen file: {e:#}");
        trouble::BAD_FILE.to_string()
    })?;
    if samples.len() < TAIL_MIN {
        return Err(trouble::EMPTY_FILE.to_string());
    }
    let now = chrono::Local::now();
    let name = path
        .file_stem()
        .map(|n| n.to_string_lossy().trim().to_string())
        .filter(|n| !n.is_empty());
    let session = Session {
        // To the millisecond: two files picked in a row are two sessions.
        id: [&local_time(&now, "%Y%m%d-%H%M%S-%3f"), "-file"].concat(),
        kind,
        title: name.unwrap_or_else(|| default_title(kind, &now)),
        started_at: now.timestamp_millis(),
        duration_ms: (samples.len() * 1000 / RATE) as u64,
        status: SessionStatus::Transcribing,
        system_audio: false,
        room: false,
        segments: Vec::new(),
        notes: None,
        so_far: None,
        marks: Vec::new(),
        warning: None,
        named: false,
        tell_voices: tell_voices && kind != SessionKind::Note,
        keep_sound,
        voice_names: Vec::new(),
        my_name: String::new(),
        others_name: String::new(),
        folder: String::new(),
        same: Vec::new(),
        corrected: Vec::new(),
        removed: Vec::new(),
    };
    save(&app, &session)?;
    let mut channel = Channel::new(Speaker::Me);
    let mut rest = samples.as_slice();
    let mut waiting = Vec::new();
    let stored: Result<(), String> = loop {
        let last = channel.take_from(&mut rest);
        let Some(chunk) = channel.next_chunk(last) else {
            break Ok(());
        };
        match chunk.store(&app, &session.id) {
            Ok(path) => waiting.push(path),
            Err(e) => break Err(e),
        }
    };
    if let Err(e) = stored {
        let _ = delete_session(app, session.id);
        return Err(e);
    }
    info!("Session {} imported: {} parts", session.id, waiting.len());
    let _ = app.emit("session-updated", &session);
    let id = session.id.clone();
    std::thread::Builder::new()
        .name("session-words".into())
        .spawn(move || {
            let held = Held::new(&app);
            let reader = Reader::start(&app, &id);
            transcribe_all(&app, &id, &waiting);
            write_up(&app, &id, reader, held);
        })
        .map_err(|e| e.to_string())?;
    Ok(session)
}

/// The notes and transcript as Markdown, for copying elsewhere.
#[tauri::command(async)]
#[specta::specta]
pub fn session_markdown(app: AppHandle, id: String) -> Result<String, String> {
    Ok(notes::markdown(&load(&app, &id)?))
}

// --- Capture ---

/// Audio for one run: who, from when, at 16 kHz.
struct Chunk {
    speaker: Speaker,
    start_ms: u64,
    samples: Vec<f32>,
}

impl Chunk {
    /// Writes it to the session's audio folder. The name says who and when,
    /// and sorts by time.
    fn store(&self, app: &AppHandle, id: &str) -> Result<PathBuf, String> {
        let dir = audio_folder(app, id)?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let ms = self.start_ms.to_string();
        let who = match self.speaker {
            Speaker::Me => "-me.wav",
            Speaker::Others => "-others.wav",
        };
        let path =
            dir.join(["0".repeat(10usize.saturating_sub(ms.len())), ms, who.into()].concat());
        let partial = path.with_extension("part");
        crate::audio_toolkit::save_wav_file(&partial, &self.samples).map_err(|e| e.to_string())?;
        std::fs::rename(&partial, &path).map_err(|e| e.to_string())?;
        Ok(path)
    }
}

/// Who and when, from a stored chunk's name.
fn chunk_name(path: &std::path::Path) -> Option<(Speaker, u64)> {
    if path.extension()? != "wav" {
        return None;
    }
    let (ms, who) = path.file_stem()?.to_str()?.split_once('-')?;
    let speaker = match who {
        "me" => Speaker::Me,
        "others" => Speaker::Others,
        _ => return None,
    };
    Some((speaker, ms.parse().ok()?))
}

/// One input: its stream's raw samples, and its audio at 16 kHz.
struct Channel {
    speaker: Speaker,
    raw: Arc<Mutex<Capture>>,
    resampler: Option<crate::audio_toolkit::audio::decode::Resampled>,
    pending: Vec<f32>,
    /// 16 kHz samples already sent on, as time into the session.
    sent: usize,
    /// How far into the session its listener has heard.
    heard: usize,
}

impl Channel {
    fn new(speaker: Speaker) -> Self {
        Self {
            speaker,
            raw: Arc::new(Mutex::new(Capture::default())),
            resampler: None,
            pending: Vec::new(),
            sent: 0,
            heard: 0,
        }
    }

    /// A new stream is about to feed this channel, maybe at another rate.
    fn reopen(&mut self) {
        self.raw = Arc::new(Mutex::new(Capture::default()));
        self.resampler = None;
    }

    /// Takes in what the stream caught. While paused it is dropped, and the
    /// session's clock doesn't run.
    fn pull(&mut self, paused: bool) -> f32 {
        let (samples, rate, channels) = {
            let mut raw = self.raw.lock().unwrap_or_else(|e| e.into_inner());
            (
                std::mem::take(&mut raw.samples),
                raw.sample_rate,
                raw.channels.max(1) as usize,
            )
        };
        if paused || samples.is_empty() || rate == 0 {
            return 0.0;
        }
        let mono: Vec<f32> = samples
            .chunks(channels)
            .map(|frame| frame.iter().sum::<f32>() / frame.len() as f32)
            .collect();
        let level = rms(&mono);
        if self.resampler.is_none() {
            self.resampler = crate::audio_toolkit::audio::decode::Resampled::new(rate).ok();
        }
        if let Some(resampler) = self.resampler.as_mut() {
            if resampler.push(mono.into_iter()).is_ok() {
                self.pending.extend(resampler.take_output());
            }
        }
        level
    }

    /// Fills in silence when the stream has fallen behind the session's clock
    /// (nothing playing, a microphone unplugged), so later lines keep their
    /// real times.
    fn keep_time(&mut self, clock: usize) {
        let have = self.sent + self.pending.len();
        if have + BEHIND < clock {
            self.pending.resize(self.pending.len() + clock - have, 0.0);
        }
    }

    /// Lets `ear` hear what came in since the last time.
    fn play_to(&mut self, ear: Option<&voices::Ear>) {
        let new = self.heard.saturating_sub(self.sent).min(self.pending.len());
        if let Some(ear) = ear {
            ear.hear(&self.pending[new..]);
        }
        self.heard = self.sent + self.pending.len();
    }

    /// Tops up from a file, no further than the next chunk can reach: moving
    /// the rest of hours of audio for every chunk is slow. Whether that was
    /// the end of it.
    fn take_from(&mut self, file: &mut &[f32]) -> bool {
        let room = CHUNK_MAX.saturating_sub(self.pending.len());
        let (now, later) = file.split_at(room.min(file.len()));
        self.pending.extend_from_slice(now);
        *file = later;
        self.pending.len() < CHUNK_MAX
    }

    /// The next chunk, if one is ready (or `flush`: whatever is left).
    fn next_chunk(&mut self, flush: bool) -> Option<Chunk> {
        let cut = if flush {
            (self.pending.len() >= TAIL_MIN).then_some(self.pending.len())
        } else {
            cut_point(&self.pending)
        };
        let Some(cut) = cut else {
            if flush {
                self.pending.clear();
            }
            return None;
        };
        let samples: Vec<f32> = self.pending.drain(..cut).collect();
        let start_ms = (self.sent * 1000 / RATE) as u64;
        self.sent += samples.len();
        Some(Chunk {
            speaker: self.speaker,
            start_ms,
            samples,
        })
    }
}

/// Where to end the next chunk: the quietest moment in the last few seconds
/// once it's long enough, or wherever it is when it's too long.
fn cut_point(audio: &[f32]) -> Option<usize> {
    if audio.len() < CHUNK_MIN {
        return None;
    }
    if audio.len() >= CHUNK_MAX {
        return Some(quietest(audio, CHUNK_MAX - CUT_LOOKBACK, CHUNK_MAX));
    }
    let from = audio.len().saturating_sub(CUT_LOOKBACK);
    let cut = quietest(audio, from.max(CHUNK_MIN - CUT_LOOKBACK), audio.len());
    // Speech right up to the end: wait for a pause, up to the longest chunk.
    let around =
        &audio[cut.saturating_sub(PAUSE_WINDOW / 2)..(cut + PAUSE_WINDOW / 2).min(audio.len())];
    (rms(around) < 0.02).then_some(cut)
}

/// The middle of the quietest window between `from` and `to`.
fn quietest(audio: &[f32], from: usize, to: usize) -> usize {
    let to = to.min(audio.len());
    let step = PAUSE_WINDOW / 4;
    let mut best = (f32::MAX, to);
    let mut start = from;
    while start + PAUSE_WINDOW <= to {
        let level = rms(&audio[start..start + PAUSE_WINDOW]);
        if level < best.0 {
            best = (level, start + PAUSE_WINDOW / 2);
        }
        start += step;
    }
    best.1
}

fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

/// Opens the same microphone as dictation, and says whether it is another one
/// than `wanted`. On Linux cpal has other names than Settings, so there it is
/// opened the way dictation does.
pub(crate) fn open_microphone(
    wanted: Option<&str>,
    raw: &Arc<Mutex<Capture>>,
) -> Result<(crate::system_audio_test::Recording, bool), String> {
    let stream = if cfg!(target_os = "linux") {
        crate::system_audio_test::open_listed(wanted, raw.clone())?
    } else {
        let device = microphone(&crate::audio_toolkit::get_cpal_host(), wanted)
            .ok_or("No microphone found.")?;
        crate::system_audio_test::open(&device, false, raw.clone())?
    };
    let opened = raw.lock().unwrap_or_else(|e| e.into_inner()).device.clone();
    let other = is_another(wanted, opened.as_deref());
    if other {
        warn!("Session capture: {wanted:?} wasn't found; recording {opened:?}");
    }
    Ok((stream, other))
}

fn microphone(host: &cpal::Host, wanted: Option<&str>) -> Option<cpal::Device> {
    if let Some(name) = wanted {
        if let Ok(mut devices) = host.input_devices() {
            if let Some(device) = devices.find(|d| {
                crate::audio_toolkit::audio::output_device_name(d).as_deref() == Some(name)
            }) {
                return Some(device);
            }
        }
    }
    host.default_input_device()
}

/// Whether the microphone that was opened isn't the one `wanted`.
fn is_another(wanted: Option<&str>, opened: Option<&str>) -> bool {
    wanted.is_some() && wanted != opened
}

/// Opens the streams and cuts their audio into chunks until stopped. The
/// streams live on this one thread: cpal streams aren't `Send` everywhere.
#[allow(clippy::too_many_arguments)]
fn capture(
    app: AppHandle,
    id: &str,
    with_system: bool,
    ears: &Ears,
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    chunks: mpsc::Sender<PathBuf>,
    ready: mpsc::Sender<Result<(), String>>,
) {
    let host = crate::audio_toolkit::get_cpal_host();
    let settings = crate::settings::get_settings(&app);
    let mut me = Channel::new(Speaker::Me);
    let mut others = Channel::new(Speaker::Others);
    let mut warnings: Vec<&str> = Vec::new();

    // The same one as dictation, and whether it is another one than chosen.
    let open_mic = |raw: &Arc<Mutex<Capture>>| -> Result<_, String> {
        let wanted = AudioRecordingManager::microphone_wanted(&settings);
        open_microphone(wanted.as_deref(), raw)
    };
    let mut mic_stream = open_mic(&me.raw);
    let mut other_mic = matches!(mic_stream, Ok((_, true)));
    if let Err(e) = &mic_stream {
        warn!("Session capture: no microphone ({e})");
        warnings.push(trouble::NO_MICROPHONE);
    } else if other_mic {
        warnings.push(trouble::OTHER_MICROPHONE);
    }
    // The tap belongs to one output device: headphones put on mid-call are
    // another one, and the tap has to follow.
    let output_name = || {
        host.default_output_device()
            .and_then(|d| crate::audio_toolkit::audio::output_device_name(&d))
    };
    let open_sys = |raw: &Arc<Mutex<Capture>>| {
        let os = crate::system_audio_test::os_version();
        if !crate::system_audio_test::system_audio_supported(os.as_deref()) {
            return Err("Recording the computer's sound needs macOS 14.2 or later.".to_string());
        }
        host.default_output_device()
            .ok_or_else(|| "No sound output device found.".to_string())
            .and_then(|device| crate::system_audio_test::open(&device, true, raw.clone()))
    };
    let mut output = output_name();
    // Never asked: macOS does now, over a recording that has begun. The call
    // joins it with their yes.
    let ask = || {
        let (tx, rx) = mpsc::channel::<Access>();
        std::thread::spawn(move || {
            let _ = tx.send(permissions::ask_computer_sound());
        });
        rx
    };
    let mut access = if with_system {
        permissions::computer_sound()
    } else {
        Access::Unknown
    };
    let mut asking = (access == Access::NotAsked).then(ask);
    let mut last_asked = Instant::now();
    let mut sys_stream = if with_system && asking.is_none() {
        open_sys(&others.raw)
    } else {
        Err(String::new())
    };
    if access == Access::Refused {
        warnings.push(trouble::CALL_SILENT);
    }
    if let Err(e) = &sys_stream {
        if !e.is_empty() {
            warn!("Session capture: no system audio ({e})");
            warnings.push(trouble::NO_CALL_SOUND);
        }
    }
    if mic_stream.is_err() && sys_stream.is_err() && asking.is_none() {
        let _ = ready.send(Err(warnings[0].to_string()));
        return;
    }
    let _ = ready.send(Ok(()));
    if !warnings.is_empty() {
        update(&app, id, |s| warnings.iter().for_each(|w| say(s, w)));
    }

    let started = Instant::now();
    let mut paused_for = Duration::ZERO;
    let mut last_tick = Instant::now();
    let mut last_clock = Instant::now();
    let mut last_heard = Instant::now();
    let mut last_opened = Instant::now();
    // Whether it has given anything but dead silence: what macOS sends for a
    // microphone an app may not use.
    let mut mic_sounded = false;
    let mut mic_trouble = mic_stream.is_err();
    let mut last_output = Instant::now();
    // The computer's sound is nothing but silence, though something plays:
    // what macOS gives an app that may not record it.
    let mut call_sounded = false;
    let mut unheard = 0;
    let mut last_playing = Instant::now();
    loop {
        std::thread::sleep(Duration::from_millis(200));
        let is_paused = paused.load(Ordering::SeqCst);
        if is_paused || last_tick.elapsed() > ASLEEP {
            paused_for += last_tick.elapsed();
        }
        last_tick = Instant::now();
        let stopping = stop.load(Ordering::SeqCst);
        let arrived = !me
            .raw
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .samples
            .is_empty();
        if arrived {
            last_heard = Instant::now();
        }
        // The microphone went away (unplugged, AirPods back in their case):
        // carry on with whichever one the computer has now.
        if last_heard.elapsed() > MIC_GONE && last_opened.elapsed() > MIC_GONE && !stopping {
            drop(std::mem::replace(&mut mic_stream, Err(String::new())));
            me.reopen();
            mic_stream = open_mic(&me.raw);
            // From here: on Linux opening can wait for seconds.
            last_opened = Instant::now();
            mic_sounded = false;
            match &mic_stream {
                Ok(_) => info!("Session capture: the microphone stopped; opened it again"),
                Err(e) if !mic_trouble => warn!("Session capture: no microphone ({e})"),
                Err(_) => {}
            }
            let other = matches!(mic_stream, Ok((_, true)));
            if other != other_mic {
                other_mic = other;
                update(&app, id, |s| {
                    unsay(s, &[trouble::OTHER_MICROPHONE]);
                    if other_mic {
                        say(s, trouble::OTHER_MICROPHONE);
                    }
                });
            }
        }
        // Their answer, or a change of mind in System Settings meanwhile.
        let answer = match &asking {
            Some(rx) => rx.try_recv().ok(),
            None if access == Access::Refused && last_asked.elapsed() > ASK_AGAIN => {
                last_asked = Instant::now();
                Some(permissions::computer_sound()).filter(|a| *a != Access::Refused)
            }
            None => None,
        };
        if let Some(answer) = answer.filter(|_| !stopping) {
            info!("Session capture: the computer's sound: {answer:?}");
            asking = None;
            access = answer;
            last_output = Instant::now();
            output = output_name();
            drop(std::mem::replace(&mut sys_stream, Err(String::new())));
            others.reopen();
            sys_stream = open_sys(&others.raw);
            let warning = match (access, &sys_stream) {
                (Access::Refused, _) => Some(trouble::CALL_SILENT),
                (_, Err(_)) => Some(trouble::NO_CALL_SOUND),
                _ => None,
            };
            update(&app, id, |s| {
                unsay(s, &[trouble::CALL_SILENT, trouble::NO_CALL_SOUND]);
                if let Some(warning) = warning {
                    say(s, warning);
                }
            });
        }
        if with_system
            && asking.is_none()
            && last_output.elapsed() > Duration::from_secs(2)
            && !stopping
        {
            last_output = Instant::now();
            let now = output_name();
            let failed = others
                .raw
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .error
                .is_some();
            if now != output || (failed && sys_stream.is_ok()) {
                output = now;
                // The old one goes before a new one opens.
                drop(std::mem::replace(&mut sys_stream, Err(String::new())));
                others.reopen();
                sys_stream = open_sys(&others.raw);
                let error = sys_stream.as_ref().err();
                info!("Session capture: the sound output changed; {error:?}");
                let failed = error.is_some();
                update(&app, id, |s| {
                    unsay(s, &[trouble::NO_CALL_SOUND]);
                    if failed {
                        say(s, trouble::NO_CALL_SOUND);
                    }
                });
            }
        }
        let me_level = me.pull(is_paused);
        mic_sounded |= me_level > 0.0;
        if is_paused && !mic_sounded {
            last_opened = Instant::now();
        }
        let trouble_now = mic_stream.is_err()
            || (!mic_sounded && (mic_trouble || last_opened.elapsed() > MIC_SILENT));
        if trouble_now != mic_trouble && !stopping {
            mic_trouble = trouble_now;
            warn!(
                "Session capture: the microphone gives sound: {}",
                !mic_trouble
            );
            update(&app, id, |s| {
                unsay(s, &[trouble::NO_MICROPHONE]);
                if mic_trouble {
                    say(s, trouble::NO_MICROPHONE);
                } else if other_mic {
                    say(s, trouble::OTHER_MICROPHONE);
                }
            });
        }
        let others_level = others.pull(is_paused);
        if with_system && sys_stream.is_ok() && !call_sounded && !is_paused {
            if others_level > 0.0 {
                call_sounded = true;
                if unheard >= UNHEARD {
                    update(&app, id, |s| unsay(s, &[trouble::CALL_SILENT]));
                }
            } else if unheard < UNHEARD && last_playing.elapsed() > Duration::from_secs(1) {
                last_playing = Instant::now();
                unheard += u32::from(crate::system_audio_test::something_plays());
                if unheard == UNHEARD {
                    warn!("Session capture: something plays, but its sound is silent here");
                    update(&app, id, |s| say(s, trouble::CALL_SILENT));
                }
            }
        }
        let _ = app.emit(
            "session-level",
            serde_json::json!({ "me": me_level, "others": others_level }),
        );
        let clock = started.elapsed().saturating_sub(paused_for);
        let clock = (clock.as_secs_f64() * RATE as f64) as usize;
        for channel in [&mut me, &mut others] {
            channel.keep_time(clock);
            let ear = ears.of(channel.speaker);
            channel.play_to(ear);
            if let Some(ear) = ear.filter(|_| stopping) {
                ear.finish();
            }
            while let Some(chunk) = channel.next_chunk(stopping) {
                match chunk.store(&app, id) {
                    Ok(path) => {
                        let _ = chunks.send(path);
                    }
                    Err(e) => {
                        warn!("Session capture: couldn't store audio: {e}");
                        update(&app, id, |s| s.warning = Some(trouble::DISK.to_string()));
                    }
                }
            }
        }
        if last_clock.elapsed() >= Duration::from_secs(1) || stopping {
            last_clock = Instant::now();
            let duration = started.elapsed().saturating_sub(paused_for);
            if let Some(s) = CURRENT.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                s.duration_ms = duration.as_millis() as u64;
            }
            let _ = app.emit("session-clock", duration.as_millis() as u64);
        }
        if stopping {
            break;
        }
    }
    drop(mic_stream);
    drop(sys_stream);
    debug!("Session capture stopped");
}

// --- Words ---

/// Keeps the speech model loaded while a session's words and voices are worked
/// on, also with "Unload model" on Immediately: a dictation meanwhile would put
/// it away before the next stretch, and that stretch under the dictation.
struct Held<'a>(&'a AppHandle, Option<ModelHold>);

impl<'a> Held<'a> {
    fn new(app: &'a AppHandle) -> Self {
        let tm = app.state::<Arc<TranscriptionManager>>();
        Self(app, Some(tm.hold_model()))
    }
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        self.1 = None;
        // A dictation still needs it, and puts it away itself.
        if !crate::tray::dictation_in_progress(self.0) {
            self.0
                .state::<Arc<TranscriptionManager>>()
                .maybe_unload_immediately("a recording");
        }
    }
}

/// Starts loading the speech model if it isn't there.
fn load_the_model(tm: &TranscriptionManager) {
    if !tm.is_model_loaded() {
        let model = tm.recording_model();
        if !model.is_empty() {
            tm.initiate_model_load(model, false);
        }
    }
}

/// Whether a dictation (or a file job) holds the engine right now.
fn engine_busy(app: &AppHandle) -> bool {
    let tm = app.state::<Arc<TranscriptionManager>>();
    let recording = app
        .try_state::<Arc<AudioRecordingManager>>()
        .is_some_and(|rm| rm.is_recording());
    recording || tm.is_streaming() || tm.job_active()
}

/// Who listens to the channels of a session while it is recorded, and which
/// number each voice they hear has in it.
struct Ears {
    ears: Vec<(Speaker, voices::Ear)>,
    numbers: Mutex<Vec<(Speaker, u8, u8)>>,
}

impl Ears {
    /// None listen when the voices aren't wanted, or can't be told apart
    /// here; the words come all the same.
    fn open(app: &AppHandle, session: &Session) -> Self {
        let model = session
            .tell_voices
            .then(|| speaker_model(app))
            .flatten()
            .map(|model| (model, on_the_gpu(app)));
        let ears = model.map_or_else(Vec::new, |(model, gpu)| {
            session
                .shared_channels()
                .into_iter()
                .filter_map(|who| match voices::Ear::open(&model, gpu) {
                    Ok(ear) => Some((who, ear)),
                    Err(e) => {
                        warn!("Session voices: nobody listens along: {e}");
                        None
                    }
                })
                .collect()
        });
        Self {
            ears,
            numbers: Mutex::default(),
        }
    }

    fn of(&self, speaker: Speaker) -> Option<&voices::Ear> {
        let ear = self.ears.iter().find(|(who, _)| *who == speaker)?;
        Some(&ear.1)
    }

    /// The number a voice on this channel has in the session: the next one
    /// the first time it says something, unless the person said it is
    /// someone else's.
    fn number(&self, s: &mut Session, speaker: Speaker, voice: u8) -> Option<u8> {
        let mut numbers = self.numbers.lock().unwrap_or_else(|e| e.into_inner());
        let known = numbers
            .iter()
            .find(|(who, v, _)| (*who, *v) == (speaker, voice))
            .map(|(.., number)| *number);
        let number = match known {
            Some(number) => number,
            None => {
                let next = next_voice(s).ok()?;
                numbers.push((speaker, voice, next));
                next
            }
        };
        Some(really(s, number))
    }
}

fn speaker_model(app: &AppHandle) -> Option<PathBuf> {
    app.state::<Arc<crate::managers::model::ModelManager>>()
        .speaker_model_path()
}

fn on_the_gpu(app: &AppHandle) -> bool {
    crate::settings::get_settings(app).transcribe_accelerator
        != crate::settings::TranscribeAcceleratorSetting::Cpu
}

/// How long a line waits to be told who said it. After that it shows without,
/// and gets its name once that is known.
const WHO_WAITS: Duration = Duration::from_secs(3);
/// With more parts than this waiting, the words come first.
const PARTS_BEHIND: usize = 3;

/// What each of `stretches` says, one line for each. None when the parts
/// lose words of the `whole`: a cut fell in the middle of them.
fn say_in_parts(
    app: &AppHandle,
    whole: &Segment,
    stretches: &[voices::Turn],
    audio: impl Fn(std::ops::Range<usize>) -> Vec<f32>,
) -> Result<Option<Vec<Segment>>, String> {
    let tm = app.state::<Arc<TranscriptionManager>>();
    load_the_model(&tm);
    let mut parts = Vec::new();
    for t in stretches {
        let samples = audio(t.range.clone());
        let run = || tm.transcribe_session_audio(samples.clone(), || engine_busy(app));
        let heard = run().or_else(|_| run()).map_err(|e| e.to_string())?;
        let text = heard.text.trim().to_string();
        if text.is_empty() || is_credit(&text) {
            continue;
        }
        parts.push(Segment {
            start_ms: (t.range.start * 1000 / RATE) as u64,
            end_ms: (t.range.end * 1000 / RATE) as u64,
            speaker: whole.speaker,
            text,
            language: heard.language.and_then(|l| l.language),
            voice: Some(t.voice),
            who_fixed: false,
            text_fixed: false,
        });
    }
    let texts: Vec<String> = parts.iter().map(|s| s.text.clone()).collect();
    Ok(voices::keeps_the_words(&whole.text, &texts).then_some(parts))
}

/// Gives their voice to the lines on this channel that came in before it was
/// known: the one heard most. Gives back those with several people in them.
fn name_late_lines(
    s: &mut Session,
    speaker: Speaker,
    turns: &[voices::Turn],
    upto: usize,
    ears: &Ears,
) -> Vec<(Segment, Vec<voices::Turn>)> {
    let mut shared = Vec::new();
    for i in 0..s.segments.len() {
        let seg = &s.segments[i];
        let range = samples_of(seg);
        if seg.speaker != speaker || seg.voice.is_some() || seg.who_fixed || range.end > upto {
            continue;
        }
        let stretches = voices::within(turns, range);
        if let Some(most) = stretches.iter().max_by_key(|t| t.range.len()) {
            s.segments[i].voice = ears.number(s, speaker, most.voice);
            if stretches.len() > 1 && !s.segments[i].text_fixed {
                shared.push((s.segments[i].clone(), stretches));
            }
        }
    }
    shared
}

/// How many late lines are gone through again for each new one.
const LATE_AT_ONCE: usize = 4;

/// Gives everyone in these lines their own part. Only while no new words wait
/// to be written.
fn split_late_lines(
    app: &AppHandle,
    id: &str,
    speaker: Speaker,
    late: Vec<(Segment, Vec<voices::Turn>)>,
    ears: &Ears,
) {
    let kept: Vec<PathBuf> = match audio_folder(app, id).map(|dir| dir.join(HEARD).read_dir()) {
        Ok(Ok(files)) if !late.is_empty() => files.filter_map(|f| Some(f.ok()?.path())).collect(),
        _ => return,
    };
    for (line, stretches) in late.into_iter().take(LATE_AT_ONCE) {
        // The one just written is still there.
        if waiting_audio(app, id).len() > 1 {
            return;
        }
        let file = kept
            .iter()
            .find(|f| chunk_name(f) == Some((speaker, line.start_ms)));
        let Some(samples) = file.and_then(|f| crate::audio_toolkit::read_wav_samples(f).ok())
        else {
            continue;
        };
        let start = samples_of(&line).start;
        let audio = |r: std::ops::Range<usize>| {
            let at = |i: usize| i.saturating_sub(start).min(samples.len());
            samples[at(r.start)..at(r.end)].to_vec()
        };
        let Ok(Some(parts)) = say_in_parts(app, &line, &stretches, audio) else {
            continue;
        };
        let _ = edit(app, id, |s| {
            // Unless it was corrected by hand in the meantime.
            if let Some(at) = s.segments.iter().position(|x| *x == line) {
                let mut parts = parts;
                for part in &mut parts {
                    part.voice = part.voice.and_then(|v| ears.number(s, speaker, v));
                }
                s.segments.splice(at..=at, parts);
                // The other side of a call may have a line in between.
                s.segments.sort_by_key(|x| x.start_ms);
            }
            Ok(())
        });
    }
}

fn samples_of(seg: &Segment) -> std::ops::Range<usize> {
    seg.start_ms as usize * RATE / 1000..seg.end_ms as usize * RATE / 1000
}

/// There is a name, empty so far, for every voice up to `number`.
fn make_room(s: &mut Session, number: u8) {
    if s.voice_names.len() < number as usize {
        s.voice_names.resize(number as usize, String::new());
    }
}

/// Whether the lines of a chunk are in the session already. Chunks of one
/// channel never overlap, so a line that starts within it came from it. One
/// the person gave to someone else may be the other channel's.
fn is_written(s: &Session, speaker: Speaker, chunk_ms: std::ops::Range<u64>) -> bool {
    let mut lines = s.segments.iter().chain(&s.removed);
    lines.any(|x| x.speaker == speaker && !x.who_fixed && chunk_ms.contains(&x.start_ms))
}

/// Turns stored audio into lines, one for each person talking in it when
/// `ears` know, and deletes it. When it can't be transcribed it stays on
/// disk, to try again.
fn transcribe_chunk(app: &AppHandle, id: &str, path: &std::path::Path, ears: Option<&Ears>) {
    let Some((speaker, start_ms)) = chunk_name(path) else {
        return;
    };
    let work = std::panic::AssertUnwindSafe(|| -> Result<(), String> {
        let samples = crate::audio_toolkit::read_wav_samples(path).map_err(|e| e.to_string())?;
        let end_ms = start_ms + (samples.len() * 1000 / RATE) as u64;
        // The app quit, or the disk was full, before its file was put away.
        if load(app, id).is_ok_and(|s| is_written(&s, speaker, start_ms..end_ms)) {
            return Ok(());
        }
        let tm = app.state::<Arc<TranscriptionManager>>();
        load_the_model(&tm);
        // Esc cancels whatever the engine runs: when that was this stretch
        // and not the dictation, it runs again.
        let run = || tm.transcribe_session_audio(samples.clone(), || engine_busy(app));
        let transcription = run()
            .or_else(|_| run())
            .or_else(|_| run())
            .map_err(|e| e.to_string())?;
        let text = transcription.text.trim().to_string();
        if text.is_empty() || is_credit(&text) {
            return Ok(());
        }
        let segment = Segment {
            start_ms,
            end_ms,
            speaker,
            text,
            language: transcription.language.and_then(|l| l.language),
            voice: None,
            who_fixed: false,
            text_fixed: false,
        };
        let start = start_ms as usize * RATE / 1000;
        let range = start..start + samples.len();
        let heard = ears.and_then(|ears| {
            let (turns, upto) = ears.of(speaker)?.turns(range.end, WHO_WAITS)?;
            Some((ears, turns, upto))
        });
        let mut lines = vec![segment];
        if let Some((_, turns, _)) = heard.as_ref().filter(|(_, _, upto)| *upto >= range.end) {
            let stretches = voices::within(turns, range.clone());
            let most = stretches.iter().max_by_key(|t| t.range.len());
            lines[0].voice = most.map(|t| t.voice);
            // Several people in it: each says their own part.
            let several = stretches.len() > 1
                && waiting_audio(app, id).len() <= PARTS_BEHIND
                && !load(app, id).is_ok_and(|s| echoed(&s.segments, &lines[0]));
            if several {
                let audio = |r: std::ops::Range<usize>| {
                    let at = |i: usize| i.saturating_sub(start).min(samples.len());
                    samples[at(r.start)..at(r.end)].to_vec()
                };
                if let Ok(Some(parts)) = say_in_parts(app, &lines[0], &stretches, audio) {
                    lines = parts;
                }
            }
        }
        let (_, late) = edit(app, id, |s| {
            for mut line in lines {
                // Nobody gets a number for the call's echo.
                if echoed(&s.segments, &line) {
                    continue;
                }
                line.voice = match (line.voice, &heard) {
                    (Some(v), Some((ears, ..))) => ears.number(s, speaker, v),
                    // Told apart by hand alone: the first one goes on.
                    (_, None) if !s.tell_voices && !s.system_audio && !s.voice_names.is_empty() => {
                        Some(1)
                    }
                    _ => None,
                };
                add_segment(&mut s.segments, line);
            }
            Ok(match &heard {
                Some((ears, turns, upto)) => name_late_lines(s, speaker, turns, *upto, ears),
                None => Vec::new(),
            })
        })?;
        if let Some((ears, ..)) = heard {
            split_late_lines(app, id, speaker, late, ears);
        }
        Ok(())
    });
    let result = std::panic::catch_unwind(work).unwrap_or_else(|_| Err("it crashed".to_string()));
    match result {
        Ok(()) => {
            // Kept to tell the voices apart, or to listen back to.
            let kept = load(app, id).is_ok_and(|s| s.tell_voices || s.keep_sound)
                && keep_heard(path).is_ok();
            if !kept {
                let _ = std::fs::remove_file(path);
            }
        }
        // Deleted while it was being written up.
        Err(_) if load(app, id).is_err() => {}
        Err(e) => {
            warn!("Session audio at {start_ms} ms failed: {e}");
            update(app, id, |s| {
                s.warning = Some(trouble::PART_FAILED.to_string())
            });
        }
    }
}

/// Transcribed audio waits beside the rest until the session is over.
const HEARD: &str = "heard";

fn keep_heard(path: &std::path::Path) -> std::io::Result<()> {
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(std::io::ErrorKind::NotFound.into());
    };
    let heard = dir.join(HEARD);
    std::fs::create_dir_all(&heard)?;
    std::fs::rename(path, heard.join(name))
}

/// The longest session whose voices are told apart: its audio is all in
/// memory while they are.
const VOICES_MAX: usize = 2 * 3600 * RATE;

/// Works out who said what, from the audio kept for it. Whatever goes wrong,
/// the words stay as they were. Gives when the lines start that someone else
/// turned out to have said.
fn tell_voices_apart(app: &AppHandle, id: &str) -> Vec<u64> {
    let Ok(dir) = audio_folder(app, id).map(|d| d.join(HEARD)) else {
        return Vec::new();
    };
    let mut changed = Vec::new();
    let work = std::panic::AssertUnwindSafe(|| name_the_voices(app, id, &dir, &mut changed));
    match std::panic::catch_unwind(work) {
        Ok(Ok(voices)) => info!("Session {id}: {voices} voices"),
        Ok(Err(e)) => warn!("Session {id}: couldn't tell the voices apart: {e}"),
        Err(_) => warn!("Session {id}: telling the voices apart crashed"),
    }
    if !load(app, id).is_ok_and(|s| s.keep_sound) {
        let _ = std::fs::remove_dir_all(&dir);
    }
    changed
}

/// The whole session's sound, in its audio folder.
const SOUND: &str = "sound";

/// Joins the audio kept for listening back into one file, once every part of
/// it has been transcribed.
fn keep_the_sound(app: &AppHandle, id: &str) {
    let Ok(dir) = audio_folder(app, id) else {
        return;
    };
    let heard = dir.join(HEARD);
    if !heard.is_dir() || !waiting_audio(app, id).is_empty() {
        return;
    }
    let mut parts: Vec<(u64, PathBuf)> = std::fs::read_dir(&heard)
        .map(|entries| {
            entries
                .filter_map(|e| Some(e.ok()?.path()))
                .filter_map(|p| chunk_name(&p).map(|(_, at)| (at, p)))
                .collect()
        })
        .unwrap_or_default();
    parts.sort();
    if parts.is_empty() {
        return;
    }
    let wav = dir.join(SOUND).with_extension("wav");
    match stitch(&parts, &wav) {
        Ok(()) => {
            shrink(&wav);
            let _ = std::fs::remove_dir_all(&heard);
        }
        Err(e) => {
            warn!("Session {id}: its sound couldn't be kept: {e}");
            let _ = std::fs::remove_file(&wav);
        }
    }
}

/// Writes the parts into one file, each at its own time. Two people talking at
/// once, on two channels, are heard at once.
fn stitch(parts: &[(u64, PathBuf)], to: &std::path::Path) -> Result<(), String> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: RATE as u32,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut out = hound::WavWriter::create(to, spec).map_err(|e| e.to_string())?;
    let mut write = |samples: std::vec::Drain<f32>| -> Result<(), String> {
        for s in samples {
            out.write_sample((s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    };
    // What later parts may still add to, from sample `written` on.
    let mut open: Vec<f32> = Vec::new();
    let mut written = 0usize;
    for (at, path) in parts {
        let start = (*at as usize * RATE / 1000).max(written);
        let done = start - written;
        if done > open.len() {
            open.resize(done, 0.0);
        }
        write(open.drain(..done))?;
        written = start;
        let samples = crate::audio_toolkit::read_wav_samples(path).map_err(|e| e.to_string())?;
        if samples.len() > open.len() {
            open.resize(samples.len(), 0.0);
        }
        for (sum, s) in open.iter_mut().zip(&samples) {
            *sum += s;
        }
    }
    write(open.drain(..))?;
    out.finalize().map_err(|e| e.to_string())
}

/// An hour is 115 MB as it was recorded, and 14 MB as speech needs it. The
/// Mac's own converter does it; elsewhere, or if it fails, the file stays.
fn shrink(wav: &std::path::Path) {
    if !cfg!(target_os = "macos") {
        return;
    }
    let small = wav.with_extension("m4a");
    let done = std::process::Command::new("/usr/bin/afconvert")
        .args(["-f", "m4af", "-d", "aac", "-b", "32000"])
        .arg(wav)
        .arg(&small)
        .output()
        .is_ok_and(|o| o.status.success());
    let _ = std::fs::remove_file(if done { wav } else { &small });
}

fn sound_of(app: &AppHandle, id: &str) -> Option<PathBuf> {
    let sound = audio_folder(app, id).ok()?.join(SOUND);
    ["m4a", "wav"]
        .map(|kind| sound.with_extension(kind))
        .into_iter()
        .find(|p| p.is_file())
}

/// Where a session's sound is, when it was kept.
#[tauri::command(async)]
#[specta::specta]
pub fn session_sound(app: AppHandle, id: String) -> Option<String> {
    Some(sound_of(&app, &id)?.display().to_string())
}

/// Deletes the sound and keeps the notes and the transcript.
#[tauri::command(async)]
#[specta::specta]
pub fn delete_session_sound(app: AppHandle, id: String) -> Result<(), String> {
    if let Some(path) = sound_of(&app, &id) {
        std::fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    edit(&app, &id, |s| {
        s.keep_sound = false;
        Ok(())
    })
    .map(|_| ())
}

fn name_the_voices(
    app: &AppHandle,
    id: &str,
    dir: &std::path::Path,
    changed: &mut Vec<u64>,
) -> Result<usize, String> {
    let session = load(app, id)?;
    if !session.tell_voices || !dir.is_dir() {
        return Ok(0);
    }
    let model = speaker_model(app).ok_or("no speaker model")?;
    let mut problem = Ok(());
    for who in session.shared_channels() {
        // One channel's trouble leaves the other's voices alone.
        match name_a_channel(app, id, dir, &model, who) {
            Ok(starts) => changed.extend(starts),
            Err(e) => problem = Err(e),
        }
    }
    let (session, ()) = edit(app, id, |s| {
        forget_a_lone_voice(s);
        Ok(())
    })?;
    problem?;
    let mut voices: Vec<u8> = session.segments.iter().filter_map(|s| s.voice).collect();
    voices.sort_unstable();
    voices.dedup();
    Ok(voices.len())
}

/// Nobody to tell one person in a room from: their lines need no name above
/// them, unless they were given one.
fn forget_a_lone_voice(s: &mut Session) {
    let first = s.segments.iter().find_map(|seg| seg.voice);
    let alone = !s.system_audio && s.segments.iter().all(|seg| seg.voice == first);
    if alone && s.voice_names.iter().all(|n| n.is_empty()) {
        s.segments.iter_mut().for_each(|seg| seg.voice = None);
        s.voice_names.clear();
    }
}

/// Tells the voices on one channel apart once more, now that all of it can be
/// heard. The people known already keep their numbers, and so their names.
fn name_a_channel(
    app: &AppHandle,
    id: &str,
    dir: &std::path::Path,
    model: &std::path::Path,
    who: Speaker,
) -> Result<Vec<u64>, String> {
    let mut parts: Vec<(u64, PathBuf)> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| Some(e.ok()?.path()))
        .filter_map(|p| {
            chunk_name(&p)
                .filter(|(s, _)| *s == who)
                .map(|(_, at)| (at, p))
        })
        .collect();
    parts.sort();
    let mut audio: Vec<f32> = Vec::new();
    for (at, path) in &parts {
        let samples = crate::audio_toolkit::read_wav_samples(path).map_err(|e| e.to_string())?;
        let start = *at as usize * RATE / 1000;
        if start + samples.len() > VOICES_MAX {
            return Err("too long".to_string());
        }
        audio.resize(start.max(audio.len()), 0.0);
        audio.truncate(start);
        audio.extend(samples);
    }
    let session = load(app, id)?;
    let lines: Vec<&Segment> = session
        .segments
        .iter()
        .filter(|s| s.speaker == who)
        .collect();
    if lines.is_empty() || audio.is_empty() {
        return Ok(Vec::new());
    }
    let started = Instant::now();
    let turns = voices::settle(voices::listen(model, &audio, on_the_gpu(app))?);
    let count = turns.iter().map(|t| t.voice).max().unwrap_or(0) as usize;
    info!(
        "Voices: {count} in {:.0} s of audio, heard in {:.1} s",
        audio.len() as f32 / RATE as f32,
        started.elapsed().as_secs_f32()
    );
    let mut told: Vec<(Segment, Vec<Segment>)> = Vec::new();
    for seg in lines {
        if seg.who_fixed {
            continue;
        }
        let range = samples_of(seg);
        let stretches = voices::within(&turns, range.start..range.end.min(audio.len()));
        let Some(most) = stretches.iter().max_by_key(|t| t.range.len()) else {
            continue;
        };
        let whole = Segment {
            voice: Some(most.voice),
            ..seg.clone()
        };
        // One that can't be heard again stays in one piece: there is no
        // second go for the others.
        let parts = if stretches.len() > 1 && !seg.text_fixed {
            say_in_parts(app, seg, &stretches, |r| audio[r].to_vec()).unwrap_or(None)
        } else {
            None
        };
        told.push((seg.clone(), parts.unwrap_or_else(|| vec![whole])));
    }
    let (_, changed) = edit(app, id, |s| Ok(told_apart(s, who, &turns, told)))?;
    Ok(changed)
}

/// Puts in who says each line, from the voices in `turns` to the people of
/// the session as it is by now: names and corrections go on while the
/// recording is listened to. Gives where the lines that changed start.
fn told_apart(
    s: &mut Session,
    who: Speaker,
    turns: &[voices::Turn],
    told: Vec<(Segment, Vec<Segment>)>,
) -> Vec<u64> {
    let known: Vec<(std::ops::Range<usize>, u8)> = s
        .segments
        .iter()
        .filter(|seg| seg.speaker == who)
        .filter_map(|seg| Some((samples_of(seg), seg.voice?)))
        .collect();
    // One person the model hears as two, the person said: both are them.
    let several: Vec<u8> = s.same.iter().map(|(_, to)| *to).collect();
    let kept = voices::numbers(turns, &known, &several);
    let mut next = s.voice_names.len() as u8;
    let mut numbers = kept;
    let mut changed = Vec::new();
    for (was, mut now) in told {
        let Some(at) = s.segments.iter().position(|x| *x == was) else {
            continue;
        };
        // Two people given two names, heard as one this time: trust the names.
        let trusted = |v: u8| {
            let name = s.voice_names.get(v as usize - 1);
            name.is_some_and(|n| !n.is_empty()) && !kept.contains(&Some(v))
        };
        if was.voice.is_some_and(trusted) {
            continue;
        }
        for line in &mut now {
            // A number for everyone who says something, and for nobody else.
            line.voice = line.voice.map(|v| {
                *numbers[v as usize].get_or_insert_with(|| {
                    next += 1;
                    next
                })
            });
        }
        if now != [was.clone()] {
            changed.push(was.start_ms);
            s.segments.splice(at..=at, now);
        }
    }
    s.segments.sort_by_key(|x| x.start_ms);
    make_room(s, next);
    changed
}

/// Numbers the voices without gaps: one whose lines all went to someone else
/// has none left. Gives the numbers that moved, from and to.
fn close_gaps(s: &mut Session) -> Vec<(u8, u8)> {
    let mut left: Vec<u8> = s.segments.iter().filter_map(|seg| seg.voice).collect();
    left.sort_unstable();
    left.dedup();
    let now = |v: u8| left.iter().position(|l| *l == v).map(|i| i as u8 + 1);
    for seg in s.segments.iter_mut().chain(&mut s.removed) {
        seg.voice = seg.voice.and_then(now);
    }
    s.voice_names = left
        .iter()
        .map(|v| s.voice_names.get(*v as usize - 1).cloned())
        .map(Option::unwrap_or_default)
        .collect();
    // Nobody is told apart after this.
    s.same.clear();
    let moved = left.iter().map(|v| (*v, now(*v).unwrap_or(*v)));
    moved.filter(|(was, now)| was != now).collect()
}

/// Transcribes what waits, telling the window how much of it is done.
fn transcribe_all(app: &AppHandle, id: &str, paths: &[PathBuf]) {
    for (n, path) in paths.iter().enumerate() {
        progress(app, id, n as f32 / paths.len() as f32);
        transcribe_chunk(app, id, path, None);
    }
}

/// How far the step a session is at has come, from 0 to 1.
fn progress(app: &AppHandle, id: &str, done: f32) {
    let _ = app.emit(
        "session-progress",
        serde_json::json!({ "id": id, "done": done }),
    );
}

/// What the notes have read of a session, beside its audio.
fn reading_file(app: &AppHandle, id: &str) -> Option<PathBuf> {
    Some(audio_folder(app, id).ok()?.join("read.json"))
}

fn load_reading(app: &AppHandle, id: &str) -> notes::Reading {
    reading_file(app, id)
        .and_then(|path| serde_json::from_slice(&std::fs::read(path).ok()?).ok())
        .unwrap_or_default()
}

/// Kept so a crash costs one piece at most, and shown as far as it goes.
fn save_reading(app: &AppHandle, id: &str, reading: &notes::Reading) {
    let Some(path) = reading_file(app, id) else {
        return;
    };
    let Ok(session) = load(app, id) else { return };
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let partial = path.with_extension("part");
    let saved = serde_json::to_vec(reading)
        .map_err(|e| e.to_string())
        .and_then(|json| std::fs::write(&partial, json).map_err(|e| e.to_string()))
        .and_then(|()| std::fs::rename(&partial, &path).map_err(|e| e.to_string()));
    if let Err(e) = saved {
        debug!("Session {id}: what was read isn't kept: {e}");
    }
    // The page shows the live words until it is over.
    if matches!(
        session.status,
        SessionStatus::Recording | SessionStatus::Paused
    ) {
        return;
    }
    let so_far = notes::so_far(&session, reading);
    if so_far != session.so_far {
        update(app, id, |s| s.so_far = so_far);
    }
}

/// Reads a session for its notes while it is still being recorded or
/// transcribed, so little is left to do once it is over.
struct Reader {
    over: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

/// How long to leave a model alone that gives no answers.
const NO_ANSWER_REST: Duration = Duration::from_secs(120);

impl Reader {
    fn start(app: &AppHandle, id: &str) -> Option<Self> {
        if !notes::reads_along(&crate::settings::get_settings(app)) {
            return None;
        }
        let over = Arc::new(AtomicBool::new(false));
        let (app, id, stop) = (app.clone(), id.to_string(), over.clone());
        let thread = std::thread::Builder::new()
            .name("session-notes".into())
            .spawn(move || {
                let mut reading = load_reading(&app, &id);
                let mut rest = Duration::ZERO;
                while !stop.load(Ordering::SeqCst) {
                    if rest > Duration::ZERO {
                        std::thread::sleep(Duration::from_secs(1));
                        rest = rest.saturating_sub(Duration::from_secs(1));
                        continue;
                    }
                    // Deleted, or thrown away.
                    let Ok(session) = load(&app, &id) else { return };
                    let settings = crate::settings::get_settings(&app);
                    reading.follow_names(&session);
                    let next = notes::read_along(&settings, &session, &mut reading);
                    match tauri::async_runtime::block_on(next) {
                        notes::Along::Read => save_reading(&app, &id, &reading),
                        notes::Along::NothingYet => rest = Duration::from_secs(1),
                        notes::Along::NoAnswer => {
                            save_reading(&app, &id, &reading);
                            rest = NO_ANSWER_REST;
                        }
                    }
                }
            })
            .ok()?;
        Some(Self {
            over,
            thread: Some(thread),
        })
    }

    /// Lets it finish the piece it is on: that one is needed anyway.
    fn finish(mut self) {
        self.over.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        self.over.store(true, Ordering::SeqCst);
    }
}

/// Transcribes what a crash or a failure left behind. Notes read before that
/// didn't have these words, so they are read again from there.
fn transcribe_left_over(app: &AppHandle, id: &str) {
    let starts = |s: Session| -> Vec<(u64, Speaker)> {
        let segments = s.segments.iter();
        segments.map(|s| (s.start_ms, s.speaker)).collect()
    };
    let before = load(app, id).map(starts).unwrap_or_default();
    transcribe_all(app, id, &waiting_audio(app, id));
    let after = load(app, id).map(starts).unwrap_or_default();
    let new = after.iter().filter(|s| !before.contains(s));
    if let Some(at_ms) = new.map(|s| s.0).min() {
        let mut reading = load_reading(app, id);
        reading.changed_at(at_ms);
        save_reading(app, id, &reading);
    }
}

/// Every word is in: who said them, the notes, and the session is done. The
/// speech model is `held` until the voices are told apart, not beside the
/// model that writes the notes.
fn write_up(app: &AppHandle, id: &str, reader: Option<Reader>, held: Held) {
    let mut changed = Vec::new();
    if load(app, id).is_ok_and(|s| s.tell_voices) {
        update(app, id, |s| s.status = SessionStatus::Voices);
        changed = tell_voices_apart(app, id);
        // Its audio is gone, so there is no second go.
        update(app, id, |s| s.tell_voices = false);
    }
    drop(held);
    if load(app, id).is_ok_and(|s| s.keep_sound) {
        keep_the_sound(app, id);
    }
    let Some(mut session) = update(app, id, |s| s.status = SessionStatus::Summarising) else {
        if let Some(reader) = reader {
            reader.finish();
        }
        return;
    };
    if let Some(reader) = reader {
        reader.finish();
    }
    let settings = crate::settings::get_settings(app);
    let mut reading = load_reading(app, id);
    reading.follow_names(&session);
    reading.said_by_others(&changed);
    let mut moved = Vec::new();
    if let Some(now) = update(app, id, |s| moved = close_gaps(s)) {
        session = now;
        reading.renumber(&moved, &session);
    }
    let heard = |reading: &notes::Reading, done: f32| {
        save_reading(app, id, reading);
        progress(app, id, done);
    };
    let writing = notes::write(&settings, &session, &mut reading, heard);
    let mut written = tauri::async_runtime::block_on(writing);
    if let Some(path) = reading_file(app, id) {
        let _ = std::fs::remove_file(path);
    }
    let unanswered =
        written.made_by.is_empty() && !session.segments.is_empty() && notes::has_writer(&settings);
    let part_failed = !waiting_audio(app, id).is_empty();
    update(app, id, |s| {
        s.so_far = None;
        if part_failed {
            say(s, trouble::PART_FAILED);
        }
        if unanswered {
            say(s, trouble::NO_NOTES);
            // Notes a model wrote before are better than none from it now.
            if s.notes.as_ref().is_some_and(|n| !n.made_by.is_empty()) {
                s.status = SessionStatus::Done;
                return;
            }
        }
        if !s.named {
            if let Some(title) = written.title.as_ref().filter(|t| !t.trim().is_empty()) {
                s.title = title.trim().to_string();
            }
        }
        // Named while they were being written.
        notes::follow_names(&mut written, &session, s);
        notes::carry_ticks(s.notes.as_ref(), &mut written);
        s.notes = Some(written);
        // Those made while it was writing aren't in them.
        s.corrected
            .drain(..session.corrected.len().min(s.corrected.len()));
        s.status = SessionStatus::Done;
    });
    // Empty once everything in it was transcribed.
    if let Ok(dir) = audio_folder(app, id) {
        let _ = std::fs::remove_dir(dir);
    }
    info!("Session {id} done: {} segments", session.segments.len());
}

/// Subtitle credits: what a speech model trained on videos writes when it
/// hears music or a room. Nobody says them in a meeting.
fn is_credit(text: &str) -> bool {
    let t: String = notes::fold(text)
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect();
    // Written as `notes::fold` leaves them (ة as ه).
    const CREDITS: &[&str] = &[
        "thanks for watching",
        "thank you for watching",
        "subtitles by the amaraorg community",
        "شكرا للمشاهده",
        "اشتركوا في القناه",
        "ترجمه نانسي قنقر",
    ];
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    CREDITS.contains(&t.as_str())
}

/// Whether a line of the microphone's is the call, heard again through the
/// speakers: it says what the others said around the same time.
fn echoed(segments: &[Segment], line: &Segment) -> bool {
    if line.speaker != Speaker::Me {
        return false;
    }
    // In one piece: the two sides aren't cut at the same moments.
    let around: Vec<&str> = segments
        .iter()
        .filter(|s| {
            s.speaker == Speaker::Others
                && line.start_ms < s.end_ms + 8_000
                && s.start_ms < line.end_ms + 8_000
        })
        .map(|s| s.text.as_str())
        .collect();
    if around.is_empty() {
        return false;
    }
    let same_moment = |s: &&Segment| {
        s.speaker == Speaker::Others && line.start_ms < s.end_ms && s.start_ms < line.end_ms
    };
    repeats(&line.text, &around.join(" "))
        || segments
            .iter()
            .filter(same_moment)
            .any(|s| within_it(&line.text, &s.text))
}

/// Whether `a`, three words or more, is in `b` word for word.
fn within_it(a: &str, b: &str) -> bool {
    let (a, b) = (folded_words(a), folded_words(b));
    a.len() >= 3 && b.windows(a.len()).any(|w| w == a)
}

fn folded_words(s: &str) -> Vec<String> {
    notes::fold(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// Adds a segment in time order. Without headphones the microphone hears
/// the meeting too, and that echo goes, whichever comes in first.
fn add_segment(segments: &mut Vec<Segment>, segment: Segment) {
    if echoed(segments, &segment) {
        debug!("Dropped a microphone line that echoed the meeting");
        return;
    }
    let call = segment.speaker == Speaker::Others;
    let at = segments
        .iter()
        .position(|s| s.start_ms > segment.start_ms)
        .unwrap_or(segments.len());
    segments.insert(at, segment);
    if call {
        let all = segments.clone();
        segments.retain(|s| s.corrected() || !echoed(&all, s));
    }
}

/// Whether `a` says again what `b` said: most of its words, in the same
/// order. An answer ("No, move it to Friday.") uses their words too, so a
/// short line is never an echo, and single shared words don't count.
fn repeats(a: &str, b: &str) -> bool {
    let (a, b) = (folded_words(a), folded_words(b));
    if a.len() < 6 {
        return false;
    }
    let pairs = a.windows(2).count();
    let shared = a
        .windows(2)
        .filter(|p| b.windows(2).any(|q| q == *p))
        .count();
    shared * 10 >= pairs * 6
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(speaker: Speaker, voice: Option<u8>, start_s: u64, text: &str) -> Segment {
        Segment {
            start_ms: start_s * 1000,
            end_ms: start_s * 1000 + 5000,
            speaker,
            text: text.to_string(),
            language: None,
            voice,
            who_fixed: false,
            text_fixed: false,
        }
    }

    fn a_session(segments: Vec<Segment>) -> Session {
        Session {
            id: "20261223-100000-000".into(),
            kind: SessionKind::Meeting,
            title: String::new(),
            started_at: 0,
            duration_ms: 60_000,
            status: SessionStatus::Recording,
            system_audio: true,
            room: true,
            segments,
            notes: None,
            so_far: None,
            marks: Vec::new(),
            warning: None,
            named: false,
            tell_voices: true,
            keep_sound: false,
            voice_names: Vec::new(),
            my_name: String::new(),
            others_name: String::new(),
            folder: String::new(),
            same: Vec::new(),
            corrected: Vec::new(),
            removed: Vec::new(),
        }
    }

    #[test]
    fn missing_words_stay_told_whatever_the_devices_do() {
        let mut s = a_session(Vec::new());
        let said = |s: &Session| s.warning.clone().unwrap_or_default();
        say(&mut s, trouble::OTHER_MICROPHONE);
        say(&mut s, trouble::CALL_SILENT);
        assert_eq!(said(&s), trouble::CALL_SILENT);
        say(&mut s, trouble::NO_NOTES);
        assert_eq!(said(&s), trouble::CALL_SILENT);
        for missing in [trouble::DISK, trouble::PART_FAILED] {
            s.warning = Some(missing.to_string());
            // Headphones plugged in, a microphone gone and back.
            say(&mut s, trouble::NO_CALL_SOUND);
            say(&mut s, trouble::NO_MICROPHONE);
            unsay(&mut s, &[trouble::NO_CALL_SOUND, trouble::NO_MICROPHONE]);
            assert_eq!(said(&s), missing);
        }
        s.warning = None;
        say(&mut s, trouble::NO_MICROPHONE);
        unsay(&mut s, &[trouble::NO_MICROPHONE]);
        assert_eq!(s.warning, None);
    }

    #[test]
    fn a_stretch_is_written_once() {
        let mut s = a_session(vec![
            said(Speaker::Others, None, 0, "We ship on Friday."),
            said(Speaker::Others, None, 20, "Good."),
        ]);
        assert!(is_written(&s, Speaker::Others, 0..20_000));
        assert!(is_written(&s, Speaker::Others, 20_000..40_000));
        assert!(!is_written(&s, Speaker::Others, 40_000..60_000));
        // The other channel at the same time is another chunk.
        assert!(!is_written(&s, Speaker::Me, 0..20_000));
        // Its line was deleted by hand: it doesn't come back.
        let gone = s.segments.remove(0);
        s.removed.push(gone);
        assert!(is_written(&s, Speaker::Others, 0..20_000));
        // A line given to the other side isn't that side's own chunk.
        s.segments = vec![Segment {
            who_fixed: true,
            ..said(Speaker::Me, None, 5, "That was me.")
        }];
        assert!(!is_written(&s, Speaker::Me, 0..20_000));
    }

    #[test]
    fn another_microphone_than_chosen_is_noticed() {
        assert!(!is_another(None, Some("MacBook Pro Microphone")));
        assert!(!is_another(Some("Yeti"), Some("Yeti")));
        assert!(is_another(Some("Yeti"), Some("MacBook Pro Microphone")));
        assert!(is_another(Some("Yeti"), None));
    }

    /// Stop, and Quit right after it: the capture still has its last seconds.
    #[test]
    fn quitting_waits_for_a_session_just_stopped() {
        let current = |s| *CURRENT.lock().unwrap_or_else(|e| e.into_inner()) = s;
        current(Some(a_session(Vec::new())));
        let stored = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            current(None);
        });
        before_exit();
        let over = live_session().is_none();
        stored.join().unwrap();
        assert!(over);
    }

    #[test]
    fn a_name_is_for_a_person_not_for_one_voice() {
        let mut s = a_session(Vec::new());
        s.voice_names = vec![String::new(); 3];
        let name = |s: &mut Session, voice, name: &str| {
            name_voice(s, Speaker::Me, voice, name.to_string())
        };
        name(&mut s, Some(1), "Anna").unwrap();
        name(&mut s, Some(3), "Anna").unwrap();
        assert_eq!(s.voice_names, ["Anna", "", "Anna"]);
        // Both voices are Anna: a better name is hers in both.
        name(&mut s, Some(3), "Anna Lee").unwrap();
        assert_eq!(s.voice_names, ["Anna Lee", "", "Anna Lee"]);
        name(&mut s, None, "Sam").unwrap();
        assert_eq!(side_label(&s, Speaker::Me), "Sam");
        assert_eq!(side_label(&s, Speaker::Others), "Others");
        assert!(name(&mut s, Some(4), "Nobody").is_err());
        assert!(name(&mut s, Some(0), "Nobody").is_err());
    }

    #[test]
    fn nobody_is_listed_who_said_nothing() {
        let mut s = a_session(vec![
            said(Speaker::Me, Some(1), 0, "One."),
            said(Speaker::Me, Some(4), 5, "Two."),
            said(Speaker::Others, None, 9, "Three."),
        ]);
        s.voice_names = ["Anna", "Cough", "", "Ben"].map(String::from).to_vec();
        assert_eq!(close_gaps(&mut s), [(4, 2)]);
        assert_eq!(s.voice_names, ["Anna", "Ben"]);
        let voices: Vec<_> = s.segments.iter().map(|x| x.voice).collect();
        assert_eq!(voices, [Some(1), Some(2), None]);
        assert!(close_gaps(&mut s).is_empty());
    }

    #[test]
    fn one_person_in_a_room_needs_no_number() {
        let one = vec![
            said(Speaker::Me, Some(1), 0, "One."),
            said(Speaker::Me, Some(1), 5, "Two."),
        ];
        let mut s = a_session(one);
        s.system_audio = false;
        s.voice_names = vec!["Dr Lee".to_string()];
        forget_a_lone_voice(&mut s);
        assert_eq!(s.segments[0].voice, Some(1));
        s.voice_names = vec![String::new()];
        forget_a_lone_voice(&mut s);
        assert!(s.segments.iter().all(|x| x.voice.is_none()) && s.voice_names.is_empty());
    }

    #[test]
    fn a_corrected_line_stays_corrected() {
        let mut s = a_session(vec![
            said(Speaker::Others, Some(1), 0, "Shall we ship it on Friday?"),
            said(Speaker::Others, Some(2), 10, "Yes. And who tests it?"),
            said(Speaker::Others, Some(3), 20, "I will."),
            said(Speaker::Others, Some(3), 30, "By noon."),
        ]);
        s.voice_names = vec![String::new(); 3];
        let line = |s: &Session, i: usize| s.segments[i].clone();
        let who = |voice, all| LineChange::Who {
            speaker: Speaker::Others,
            voice,
            all,
        };
        let voices = |s: &Session| s.segments.iter().map(|x| x.voice).collect::<Vec<_>>();

        // One line is someone else's; then all of that voice is.
        let l = line(&s, 2);
        correct_line(&mut s, &l, who(Some(1), false)).unwrap();
        assert_eq!(voices(&s), [Some(1), Some(2), Some(1), Some(3)]);
        let l = line(&s, 3);
        correct_line(&mut s, &l, who(Some(2), true)).unwrap();
        assert_eq!((really(&s, 3), really(&s, 1)), (2, 1));
        // And that one is really the first: so is everyone who was that one.
        let l = line(&s, 1);
        correct_line(&mut s, &l, who(Some(1), true)).unwrap();
        assert_eq!((really(&s, 3), really(&s, 2)), (1, 1));
        assert_eq!(voices(&s), [Some(1); 4]);
        assert!(correct_line(&mut s, &l, who(Some(9), false)).is_err());

        // Two people in one line, the second one new.
        let l = line(&s, 1);
        let split = LineChange::Split {
            first: "Yes.".into(),
            second: " And who tests it? ".into(),
        };
        correct_line(&mut s, &l, split).unwrap();
        let l = line(&s, 2);
        assert_eq!(l.text, "And who tests it?");
        assert!(l.start_ms > 10_000 && l.end_ms == 15_000);
        correct_line(&mut s, &l, LineChange::SomeoneNew).unwrap();
        assert_eq!((s.segments[2].voice, s.voice_names.len()), (Some(4), 4));

        // It was you, and the words were wrong.
        let l = line(&s, 0);
        let me = LineChange::Who {
            speaker: Speaker::Me,
            voice: None,
            all: false,
        };
        correct_line(&mut s, &l, me).unwrap();
        // The window still has the line as it was.
        let text = "Shall we ship it on Monday?".to_string();
        correct_line(&mut s, &l, LineChange::Words { text }).unwrap();
        let now = line(&s, 0);
        assert_eq!((now.speaker, now.voice), (Speaker::Me, None));
        assert_eq!(now.text, "Shall we ship it on Monday?");
        assert!(now.who_fixed && now.text_fixed);
        let none = LineChange::Words { text: "  ".into() };
        assert!(correct_line(&mut s, &now, none).is_err());

        // Deleted, and taken back to its place.
        let (before, l) = (s.segments.clone(), line(&s, 2));
        correct_line(&mut s, &l, LineChange::Delete).unwrap();
        assert_eq!(s.segments.len(), 4);
        assert!(correct_line(&mut s, &l, LineChange::Delete).is_err());
        correct_line(&mut s, &l, LineChange::Restore).unwrap();
        assert_eq!(s.segments, before);
        // Undo pressed twice puts it back once.
        correct_line(&mut s, &l, LineChange::Restore).unwrap();
        assert_eq!(s.segments, before);
        // The call's own words never take a corrected line for an echo.
        let echo = said(
            Speaker::Others,
            None,
            1,
            "Shall we ship it on Monday? Let me check.",
        );
        add_segment(&mut s.segments, echo);
        assert_eq!(s.segments.len(), 6);
    }

    #[test]
    fn a_second_person_can_be_added_where_nobody_was_told_apart() {
        let mut s = a_session(vec![
            said(Speaker::Me, None, 0, "Today we do cells."),
            said(Speaker::Me, None, 10, "Is that in the exam?"),
        ]);
        s.system_audio = false;
        let l = s.segments[1].clone();
        correct_line(&mut s, &l, LineChange::SomeoneNew).unwrap();
        assert_eq!(s.segments[0].voice, Some(1));
        assert_eq!(s.segments[1].voice, Some(2));
        assert_eq!(s.voice_names.len(), 2);
    }

    #[test]
    fn who_is_told_apart_depends_on_where_they_are() {
        let mut s = a_session(Vec::new());
        assert_eq!(s.shared_channels(), [Speaker::Others, Speaker::Me]);
        s.room = false;
        assert_eq!(s.shared_channels(), [Speaker::Others]);
        s.system_audio = false;
        assert_eq!(s.shared_channels(), [Speaker::Me]);
    }

    #[test]
    fn a_short_echo_goes_and_an_answer_stays() {
        let mut lines = Vec::new();
        add_segment(
            &mut lines,
            said(
                Speaker::Others,
                Some(1),
                0,
                "So, shall we move it to Friday then?",
            ),
        );
        add_segment(
            &mut lines,
            said(Speaker::Me, Some(2), 1, "move it to Friday"),
        );
        assert_eq!(lines.len(), 1);
        add_segment(
            &mut lines,
            said(Speaker::Me, Some(2), 2, "Friday works for me."),
        );
        assert_eq!(lines.len(), 2);
    }

    fn speech(len: usize) -> Vec<f32> {
        (0..len).map(|i| ((i as f32) * 0.05).sin() * 0.3).collect()
    }

    #[test]
    fn kept_sound_has_every_part_at_its_time() {
        let dir =
            std::env::temp_dir().join(["kalima-stitch-", &std::process::id().to_string()].concat());
        std::fs::create_dir_all(&dir).unwrap();
        let part = |name: &str, ms: u64, level: f32, len_ms: usize| {
            let path = dir.join(name);
            let samples = vec![level; len_ms * RATE / 1000];
            crate::audio_toolkit::save_wav_file(&path, &samples).unwrap();
            (ms, path)
        };
        // Two people at once from 500 ms, then a gap, then one more word.
        let parts = [
            part("a.wav", 0, 0.2, 1000),
            part("b.wav", 500, 0.3, 1000),
            part("c.wav", 2000, 0.4, 500),
        ];
        let out = dir.join("sound.wav");
        stitch(&parts, &out).unwrap();
        let sound = crate::audio_toolkit::read_wav_samples(&out).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(sound.len(), 2500 * RATE / 1000);
        let level = |ms: usize| sound[ms * RATE / 1000];
        for (ms, want) in [
            (250, 0.2),
            (750, 0.5),
            (1250, 0.3),
            (1750, 0.0),
            (2250, 0.4),
        ] {
            assert!((level(ms) - want).abs() < 0.01, "{ms} ms: {}", level(ms));
        }
    }

    /// Someone corrects things while the finished recording is listened to
    /// once more: that was heard from an older copy of the session.
    #[test]
    fn what_is_corrected_during_the_last_listen_stands() {
        let line = |start: u64, voice: u8| Segment {
            voice: Some(voice),
            ..seg(
                start,
                Speaker::Me,
                &["Line at ", &start.to_string()].concat(),
            )
        };
        let mut s = a_session(vec![
            line(0, 1),
            line(10_000, 2),
            line(20_000, 2),
            line(30_000, 3),
        ]);
        s.voice_names = vec!["Anna".into(), String::new(), String::new()];
        let turn = |voice: u8, from: usize, to: usize| voices::Turn {
            voice,
            range: from * RATE..to * RATE,
        };
        // Heard this time: the line at 20 is someone else, and nobody hears a
        // third person at 30, only the second.
        let turns = [
            turn(1, 0, 10),
            turn(2, 10, 20),
            turn(3, 20, 30),
            turn(2, 30, 40),
        ];
        let told: Vec<(Segment, Vec<Segment>)> = s
            .segments
            .iter()
            .zip([1, 2, 3, 2])
            .map(|(l, v)| {
                let now = Segment {
                    voice: Some(v),
                    ..l.clone()
                };
                (l.clone(), vec![now])
            })
            .collect();
        // Meanwhile: the first line is a new person, who gets number 4, and
        // the third voice is given a name.
        let first = s.segments[0].clone();
        correct_line(&mut s, &first, LineChange::SomeoneNew).unwrap();
        name_voice(&mut s, Speaker::Me, Some(3), "Ben".into()).unwrap();
        let changed = told_apart(&mut s, Speaker::Me, &turns, told);
        let voices: Vec<Option<u8>> = s.segments.iter().map(|x| x.voice).collect();
        // The new voice isn't number 4 as well, and Ben keeps his line.
        assert_eq!(voices, [Some(4), Some(2), Some(5), Some(3)]);
        assert_eq!(s.voice_names[2], "Ben");
        assert_eq!(s.voice_names.len(), 5);
        assert_eq!(changed, [20_000]);
    }

    #[test]
    fn words_typed_for_a_line_that_was_split_meanwhile_are_kept() {
        let whole = seg(0, Speaker::Me, "Shall we start yes lets start");
        let part = |start: u64, end: u64, voice: u8, text: &str| Segment {
            start_ms: start,
            end_ms: end,
            voice: Some(voice),
            ..seg(start, Speaker::Me, text)
        };
        let mut s = a_session(vec![
            part(0, 4_000, 1, "Shall we start"),
            part(4_000, 10_000, 2, "Yes, let's start"),
            seg(10_000, Speaker::Me, "Good"),
        ]);
        let text = "Shall we start? Yes, let's.".to_string();
        correct_line(&mut s, &whole, LineChange::Words { text: text.clone() }).unwrap();
        assert_eq!(s.segments.len(), 2);
        assert_eq!((&s.segments[0].text, s.segments[0].voice), (&text, Some(2)));
        assert_eq!(s.segments[0].end_ms, 10_000);
    }

    #[test]
    fn a_line_put_back_after_the_numbers_moved_is_still_theirs() {
        let line = |start: u64, voice: u8| Segment {
            voice: Some(voice),
            ..seg(
                start,
                Speaker::Me,
                &["Line at ", &start.to_string()].concat(),
            )
        };
        let mut s = a_session(vec![line(0, 1), line(10_000, 3), line(20_000, 3)]);
        s.voice_names = vec!["Anna".into(), String::new(), "Ben".into()];
        let gone = s.segments[2].clone();
        correct_line(&mut s, &gone, LineChange::Delete).unwrap();
        assert!(s.removed.iter().all(|x| x.text.is_empty()));
        close_gaps(&mut s);
        correct_line(&mut s, &gone, LineChange::Restore).unwrap();
        assert_eq!(s.voice_names, ["Anna", "Ben"]);
        assert_eq!(s.segments[2].voice, Some(2));
        assert_eq!(s.segments[2].text, gone.text);
    }

    #[test]
    fn a_session_from_before_folders_still_opens() {
        let old = serde_json::json!({
            "id": "20261201-090000", "kind": "lecture", "title": "Cells",
            "started_at": 0, "duration_ms": 1000, "status": "done", "system_audio": false,
        });
        let session: Session = serde_json::from_value(old).unwrap();
        assert_eq!(session.folder, "");
        assert!(!session.keep_sound);
        assert_eq!(session.list_item().folder, "");
    }

    #[test]
    fn chunks_end_at_a_pause() {
        assert_eq!(cut_point(&speech(CHUNK_MIN - 1)), None);
        // 13 s of speech with a pause at 12.5 s.
        let mut audio = speech(13 * RATE);
        let pause = RATE * 25 / 2;
        for s in &mut audio[pause - RATE / 4..pause + RATE / 4] {
            *s = 0.0;
        }
        let cut = cut_point(&audio).expect("a pause to cut at");
        assert!(cut.abs_diff(pause) < RATE / 4, "cut at {cut}");
        // Speech to the end with no pause: wait.
        assert_eq!(cut_point(&speech(13 * RATE)), None);
        // But never past the longest chunk.
        assert!(cut_point(&speech(CHUNK_MAX)).is_some_and(|c| c <= CHUNK_MAX));
    }

    #[test]
    fn a_flush_sends_the_rest_unless_it_is_tiny() {
        let mut channel = Channel::new(Speaker::Me);
        channel.pending = speech(RATE * 3);
        let chunk = channel.next_chunk(true).expect("the rest");
        assert_eq!(chunk.start_ms, 0);
        assert_eq!(chunk.samples.len(), RATE * 3);
        channel.pending = speech(RATE / 4);
        assert!(channel.next_chunk(true).is_none());
        assert!(channel.pending.is_empty());
        // The clock carries on from what was sent.
        channel.pending = speech(RATE);
        assert_eq!(channel.next_chunk(true).unwrap().start_ms, 3_000);
    }

    fn seg(start: u64, speaker: Speaker, text: &str) -> Segment {
        Segment {
            start_ms: start,
            end_ms: start + 10_000,
            speaker,
            text: text.to_string(),
            language: Some("en".to_string()),
            voice: None,
            who_fixed: false,
            text_fixed: false,
        }
    }

    #[test]
    fn the_microphone_echoing_the_meeting_is_dropped() {
        let mut segments = Vec::new();
        add_segment(
            &mut segments,
            seg(0, Speaker::Others, "Let's ship the beta on Thursday"),
        );
        add_segment(
            &mut segments,
            seg(1_000, Speaker::Me, "let's ship the beta on Thursday"),
        );
        assert_eq!(segments.len(), 1);
        // The echo arriving first goes when the real line comes in.
        add_segment(
            &mut segments,
            seg(40_000, Speaker::Me, "Can we move the review to"),
        );
        add_segment(
            &mut segments,
            seg(39_000, Speaker::Others, "can we move the review to Friday"),
        );
        assert_eq!(segments.len(), 2);
        assert!(segments.iter().all(|s| s.speaker == Speaker::Others));
        // A real answer stays, in time order.
        add_segment(
            &mut segments,
            seg(20_000, Speaker::Me, "Thursday works for me"),
        );
        assert_eq!(segments.len(), 3);
        assert_eq!(segments[1].speaker, Speaker::Me);
    }

    #[test]
    fn credits_are_dropped_and_thanks_are_kept() {
        assert!(is_credit("Thanks for watching!"));
        assert!(is_credit("ترجمة نانسي قنقر"));
        assert!(!is_credit("Thank you."));
        assert!(!is_credit("شكراً لكم"));
    }

    #[test]
    fn stored_audio_says_who_and_when() {
        let name = |n: &str| chunk_name(std::path::Path::new(n));
        assert_eq!(name("a/0000012500-me.wav"), Some((Speaker::Me, 12_500)));
        assert_eq!(
            name("0010800000-others.wav"),
            Some((Speaker::Others, 10_800_000))
        );
        assert_eq!(name("0000012500-me.part"), None);
        assert_eq!(name("notes.wav"), None);
    }

    #[test]
    fn a_stream_that_stops_does_not_shift_the_times() {
        let mut channel = Channel::new(Speaker::Others);
        channel.pending = speech(RATE * 10);
        channel.keep_time(RATE * 11);
        assert_eq!(
            channel.pending.len(),
            RATE * 10,
            "a little behind is normal"
        );
        channel.keep_time(RATE * 60);
        assert_eq!(channel.pending.len(), RATE * 60);
        while channel.next_chunk(false).is_some() {}
        channel.pending.clear();
        channel.sent = 60 * RATE;
        channel.pending = speech(RATE);
        assert_eq!(channel.next_chunk(true).unwrap().start_ms, 60_000);
    }

    /// Talk with a breath every few seconds and a longer stop now and then.
    /// Every sample is told apart from its neighbours, to find any lost one.
    fn hours_of_talk(hours: usize) -> Vec<f32> {
        (0..hours * 3600 * RATE)
            .map(|i| {
                let second = i / RATE;
                let quiet = second % 7 == 6 || second % 95 > 90;
                let mark = (i % 997) as f32 / 997.0;
                if quiet {
                    mark * 0.001
                } else {
                    0.1 + mark * 0.2
                }
            })
            .collect()
    }

    #[test]
    #[ignore = "a four-hour recording: run in release, on its own"]
    fn four_hours_lose_nothing() {
        let talk = hours_of_talk(4);
        let check = |chunks: &[Chunk], name: &str| {
            let mut at = 0;
            for chunk in chunks {
                assert_eq!(chunk.start_ms, (at * 1000 / RATE) as u64, "{name}");
                assert!(chunk.samples.len() <= CHUNK_MAX, "{name}");
                assert_eq!(chunk.samples, talk[at..at + chunk.samples.len()], "{name}");
                at += chunk.samples.len();
            }
            assert_eq!(at, talk.len(), "{name}");
        };

        // As it is recorded: a fifth of a second at a time.
        let started = Instant::now();
        let mut live = Channel::new(Speaker::Me);
        let (mut chunks, mut most) = (Vec::new(), 0);
        for (i, heard) in talk.chunks(RATE / 5).enumerate() {
            live.pending.extend_from_slice(heard);
            live.keep_time((i + 1) * RATE / 5);
            most = most.max(live.pending.len());
            while let Some(chunk) = live.next_chunk(false) {
                chunks.push(chunk);
            }
        }
        while let Some(chunk) = live.next_chunk(true) {
            chunks.push(chunk);
        }
        println!(
            "live: {} parts, at most {} s waiting, {:.2} s of work",
            chunks.len(),
            most / RATE,
            started.elapsed().as_secs_f32()
        );
        check(&chunks, "live");
        assert!(most <= CHUNK_MAX + RATE);

        // As a file: all of it at once.
        let mut file = Channel::new(Speaker::Me);
        let mut rest = talk.as_slice();
        let started = Instant::now();
        let mut chunks = Vec::new();
        loop {
            let last = file.take_from(&mut rest);
            let Some(chunk) = file.next_chunk(last) else {
                break;
            };
            chunks.push(chunk);
        }
        println!(
            "file: {} parts, {:.2} s of work",
            chunks.len(),
            started.elapsed().as_secs_f32()
        );
        check(&chunks, "file");
    }

    #[test]
    fn answers_that_use_their_words_are_not_echoes() {
        let others =
            "Yes, so I agree that is good, shall we move it to Friday or is that no good for you";
        for answer in [
            "Yes, I agree.",
            "No, that is no good.",
            "No, move it to Friday.",
            "Friday is good for me, I will tell the others",
        ] {
            let mut segments = vec![seg(0, Speaker::Others, others)];
            add_segment(&mut segments, seg(2_000, Speaker::Me, answer));
            assert_eq!(segments.len(), 2, "{answer}");
        }
    }

    #[test]
    fn a_session_cut_short_lasts_as_long_as_its_words() {
        let mut session = Session {
            segments: vec![seg(0, Speaker::Me, "We need to call the bank")],
            ..serde_json::from_str(
                r#"{"id":"20261222-104501","kind":"note","title":"Note","started_at":0,
                "duration_ms":0,"status":"recording","system_audio":false}"#,
            )
            .unwrap()
        };
        finish_cut_short(&mut session);
        assert_eq!(session.duration_ms, 10_000);
    }

    #[test]
    fn ids_cannot_leave_the_folder() {
        assert!(valid_id("20261222-104501"));
        assert!(!valid_id("../settings"));
        assert!(!valid_id(""));
    }
}
