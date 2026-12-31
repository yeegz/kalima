//! The script reader: a script at the top of the screen (in the MacBook's
//! notch, where there is one) that follows the voice reading it, and answers
//! in the person's own words when someone asks them something.
//!
//! Following works with every speech model: the last few seconds of the
//! microphone are transcribed again and again, and `matcher` finds where in
//! the script they are. The window is left out of recordings and shared
//! screens, except while it shows an answer written for what somebody just
//! asked: that is never hidden from the people in the conversation.

mod library;
mod matcher;
mod organize;
mod remote;
mod voice;
pub(crate) mod window;
mod writer;

pub use library::*;
pub use remote::{RemoteAddress, RemoteLabels};
pub use window::moved;

use crate::managers::audio::AudioRecordingManager;
use crate::managers::transcription::{ModelHold, TranscriptionManager};
use crate::settings::ShortcutBinding;
use crate::system_audio_test::Capture;
use log::{debug, info, warn};
use matcher::{Follower, Script};
use remote::{Remote, RemoteCommand, RemoteState, RemoteStatus};
use rodio::cpal;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use voice::{Suggestion, VoiceProfile};
use writer::Writer;

/// Starts the script last opened, or ends the one running.
pub const READ_BINDING: &str = "read_script";
/// Writes an answer to what was just asked.
pub const ANSWER_BINDING: &str = "answer_question";
/// Prefix of the keys that work only while the reader is open.
pub const KEY_PREFIX: &str = "kalima_reader_";

/// How fast people talk to an audience, in words a minute.
const TALKING: f32 = 140.0;

const RATE: usize = 16_000;
/// How much of the last speech is read at a time: enough words to find a
/// place, short enough to be read in a third of a second.
const WINDOW: usize = RATE * 32 / 10;
/// New sound before it is worth reading again.
const FRESH: usize = RATE * 2 / 10;
/// How far back a question is looked for.
const QUESTION: usize = RATE * 28;
/// Quiet this long and the words before it are done with.
const PAUSE: Duration = Duration::from_millis(1400);
/// A microphone sends nothing for this long only when it is gone.
const MIC_GONE: Duration = Duration::from_secs(3);
/// Talking this long without a match reads as an aside.
const ASIDE: Duration = Duration::from_millis(2600);
/// Seconds counted down before the words begin to move.
const COUNTDOWN: u32 = 3;
/// The closing animation, with room to spare if the window never answers.
const CLOSING: Duration = Duration::from_millis(900);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    GettingReady,
    Listening,
    /// Moving on by itself, without listening.
    Steady,
    /// Heard, but not in the script: waiting for them to come back to it.
    Aside,
    Paused,
    Finished,
    NoMicrophone,
    NoModel,
}

/// Why there is no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum AnswerTrouble {
    HeardNothing,
    /// No model on this computer to write one.
    NoWriter,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ReaderCommand {
    Next,
    Previous,
    Restart,
    Pause,
    View,
    Lines,
    Sentence,
    Word,
    Dock,
    Answer,
    /// Back from an answer to the script.
    Back,
    Hide,
    Close,
}

/// All the reader window needs besides the words (`reader_script`, fetched
/// again when `version` changes).
#[derive(Clone, Debug, Serialize, Type)]
pub struct ReaderState {
    pub open: bool,
    pub closing: bool,
    pub tucked: bool,
    pub version: u32,
    /// The script being read; nothing when it only waits for questions.
    pub id: Option<String>,
    pub title: String,
    pub place: u32,
    /// Seconds until the words begin to move, when they count down.
    pub count: u32,
    pub phase: Phase,
    pub options: ReaderOptions,
    pub docked: bool,
    /// The notch to grow from, in points; nothing on other screens.
    pub notch: Option<(f64, f64)>,
    pub answer: Option<Suggestion>,
    pub answering: bool,
    pub trouble: Option<AnswerTrouble>,
    /// The language the script is written in, while nothing is followed
    /// because no speech model in use hears it.
    pub unheard: Option<String>,
    /// About how many seconds of talking are left.
    pub left: u32,
    /// Whether recordings and shared screens leave the window out right now.
    pub private: bool,
}

struct Session {
    id: Option<String>,
    title: String,
    /// Seconds left of the countdown.
    count: u32,
    script: Follower,
    answer: Option<(Follower, Suggestion)>,
    answering: bool,
    trouble: Option<AnswerTrouble>,
    /// What the script is written in, if no speech model in use hears it.
    unheard: Option<&'static str>,
    phase: Phase,
    paused: bool,
    /// Tucked away for a moment, still running.
    tucked: bool,
    closing: bool,
    version: u32,
    /// Counts moves made by hand: what was heard before one is not used.
    moves: u32,
    /// The version the window says it is showing (`reader_shown`).
    shown: u32,
    /// Sentences of an answer already counted as said.
    said: u32,
    /// Words followed and the seconds they took: how fast this person talks.
    spoke: (f32, f32),
    moved_on: Option<Instant>,
    sound: Arc<Mutex<Heard>>,
    stop: Arc<AtomicBool>,
}

/// The last half minute: the microphone, and the other side of a call.
#[derive(Default)]
struct Heard {
    mic: Vec<f32>,
    call: Vec<f32>,
    /// Up to when.
    until: Option<Instant>,
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

impl Session {
    /// An answer is what the window shows, and nothing of the script is left
    /// in it: until then it stays out of recordings.
    fn shows_answer(&self) -> bool {
        self.answer.is_some() && self.shown == self.version
    }

    /// The sentence being said, counting on past the last.
    fn sentence(&mut self) -> u32 {
        let follower = self.follower();
        let words = &follower.script().words;
        words.get(follower.place()).map_or_else(
            || words.last().map_or(0, |w| w.sentence + 1),
            |w| w.sentence,
        )
    }

    fn follower(&mut self) -> &mut Follower {
        match &mut self.answer {
            Some((follower, _)) => follower,
            None => &mut self.script,
        }
    }

    fn by_hand(&mut self) {
        self.moves = self.moves.wrapping_add(1);
        // Skipped is not said.
        self.said = self.sentence();
        if matches!(self.phase, Phase::Finished | Phase::Aside) {
            self.phase = Phase::Listening;
        }
    }

    fn show(&mut self, answer: Option<(Follower, Suggestion)>) {
        self.answer = answer;
        self.said = 0;
        self.trouble = None;
        self.version = self.version.wrapping_add(1);
        self.by_hand();
    }
}

static SESSION: Mutex<Option<Session>> = Mutex::new(None);
/// Grows for every script shown, so a window never keeps the last one's.
static VERSION: Mutex<u32> = Mutex::new(0);
static KEYS: Mutex<Vec<ShortcutBinding>> = Mutex::new(Vec::new());

fn session() -> MutexGuard<'static, Option<Session>> {
    SESSION.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether the reader has the microphone. Dictation waits: a talk key pressed
/// by accident would write the talk into whatever app is in front.
/// With nothing to read out, or at its end, there is no talk to protect.
pub fn listening() -> bool {
    session().as_ref().is_some_and(|s| {
        let reading = s.answer.is_some() || !s.script.script().words.is_empty();
        let idle = matches!(
            s.phase,
            // At a steady pace the microphone is free.
            Phase::NoMicrophone | Phase::NoModel | Phase::Finished | Phase::Steady
        );
        reading && !s.paused && !s.closing && !idle
    })
}

/// Whether recordings leave the window out, for what it shows right now.
/// Applies to the main window and dictation bar even while the separate
/// reader window is sharing a live suggestion.
pub(crate) fn hide_from_capture(app: &AppHandle) -> bool {
    window::CAN_HIDE && library::options(app).private
}

fn private(app: &AppHandle) -> bool {
    let wanted = library::options(app).private;
    let answer = session().as_ref().is_some_and(Session::shows_answer);
    window::CAN_HIDE && wanted && !answer
}

fn state(app: &AppHandle) -> ReaderState {
    let options = library::options(app);
    let place = window::place();
    let private = private(app);
    let guard = session();
    let base = ReaderState {
        open: false,
        closing: false,
        tucked: false,
        version: 0,
        id: None,
        title: String::new(),
        place: 0,
        count: 0,
        phase: Phase::GettingReady,
        docked: options.floating.is_none(),
        notch: place.notch,
        answer: None,
        answering: false,
        trouble: None,
        unheard: None,
        left: 0,
        private,
        options,
    };
    let Some(s) = guard.as_ref() else { return base };
    let follower = s.answer.as_ref().map_or(&s.script, |(f, _)| f);
    let words = &follower.script().words;
    let rest = weight(&words[follower.place().min(words.len())..]);
    ReaderState {
        left: (rest * 60.0 / rate(s, &base.options)).round() as u32,
        open: true,
        closing: s.closing,
        tucked: s.tucked,
        version: s.version,
        id: s.id.clone(),
        title: s.title.clone(),
        place: follower.place() as u32,
        count: s.count,
        phase: if s.paused { Phase::Paused } else { s.phase },
        answer: s.answer.as_ref().map(|(_, a)| a.clone()),
        answering: s.answering,
        trouble: s.trouble,
        unheard: s
            .unheard
            .filter(|_| {
                let waits = matches!(s.phase, Phase::Listening | Phase::Aside);
                waits && !s.paused && s.answer.is_none() && follower.place() == 0
            })
            .map(str::to_owned),
        ..base
    }
}

/// The language of a text whose letters belong to one language alone.
fn written_in(text: &str) -> Option<&'static str> {
    const LETTERS: [(&str, char, char); 12] = [
        ("he", '\u{0590}', '\u{05FF}'),
        ("th", '\u{0E00}', '\u{0E7F}'),
        ("lo", '\u{0E80}', '\u{0EFF}'),
        ("my", '\u{1000}', '\u{109F}'),
        ("km", '\u{1780}', '\u{17FF}'),
        ("ka", '\u{10A0}', '\u{10FF}'),
        ("hy", '\u{0530}', '\u{058F}'),
        ("el", '\u{0370}', '\u{03FF}'),
        ("ta", '\u{0B80}', '\u{0BFF}'),
        ("te", '\u{0C00}', '\u{0C7F}'),
        ("ko", '\u{AC00}', '\u{D7A3}'),
        ("ja", '\u{3040}', '\u{30FF}'),
    ];
    let letters = || text.chars().filter(|c| c.is_alphabetic());
    let all = letters().count();
    LETTERS.into_iter().find_map(|(language, first, last)| {
        let own = letters().filter(|c| (first..=last).contains(c)).count();
        // Chinese characters make up much of Japanese.
        let enough = if language == "ja" { own * 4 } else { own * 2 };
        (own > 0 && enough > all).then_some(language)
    })
}

/// The words as they were written: with no space between them where the
/// language has none.
fn written<'a>(words: impl Iterator<Item = &'a matcher::ScriptWord>) -> String {
    words.fold(String::new(), |mut text, word| {
        if word.spaced && !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&word.text);
        text
    })
}

/// How many words these are to say.
fn weight(words: &[matcher::ScriptWord]) -> f32 {
    words
        .iter()
        .filter(|w| !w.silent)
        .map(|w| in_characters(&w.text).unwrap_or(1.0))
        .sum()
}

/// What a Chinese or Japanese word counts for: by its characters, as words
/// there are cut in many ways. Nothing for other words.
fn in_characters(text: &str) -> Option<f32> {
    let count = |low: u32, high: u32| {
        text.chars()
            .filter(|c| (low..=high).contains(&(*c as u32)))
            .count() as f32
    };
    let kana = count(0x3040, 0x30FF);
    let han = count(0x3400, 0x4DBF) + count(0x4E00, 0x9FFF) + count(0xF900, 0xFAFF);
    // "2026年", "AIは".
    let latin = text.chars().any(|c| c.is_ascii_alphanumeric());
    (kana + han > 0.0).then_some(kana * 0.4 + han * 0.6 + if latin { 1.0 } else { 0.0 })
}

/// Words a minute: as set, or as heard so far, which counts for more the
/// longer they have talked.
fn rate(s: &Session, options: &ReaderOptions) -> f32 {
    if options.pace == ReaderPace::Steady {
        return options.speed as f32;
    }
    let (words, seconds) = s.spoke;
    ((words + TALKING * 0.5) * 60.0 / (seconds + 30.0)).clamp(60.0, 260.0)
}

/// How long a word takes at a steady pace, with a breath after a sentence.
fn beat(words: &[matcher::ScriptWord], at: usize, speed: u32) -> Duration {
    let Some(word) = words.get(at) else {
        return Duration::ZERO;
    };
    let one = 60.0 / speed.max(1) as f32;
    let long = in_characters(&word.text).map_or_else(
        // The average word has five letters.
        || 0.55 + 0.06 * word.text.chars().count().min(16) as f32,
        |characters| characters * 0.8,
    );
    let ends = words
        .get(at + 1)
        .is_some_and(|n| n.sentence != word.sentence);
    Duration::from_secs_f32(one * (long + if ends { 1.6 } else { 0.0 }))
}

/// Tells every window, after the reader's own is hidden from recordings or
/// not to match.
fn tell(app: &AppHandle) {
    // Protection and the corresponding state are applied in order, even
    // when an inference thread and a shortcut finish at the same time.
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let state = state(&handle);
        if window::update_private(&handle, state.private) {
            let _ = handle.emit("reader-state", state);
        }
    });
}

/// Changes the session, then tells the windows.
fn change(app: &AppHandle, f: impl FnOnce(&mut Session)) {
    if let Some(s) = session().as_mut() {
        f(s);
    }
    tell(app);
}

// --- Commands ---

#[tauri::command]
#[specta::specta]
pub fn reader_state(app: AppHandle) -> ReaderState {
    state(&app)
}

#[tauri::command]
#[specta::specta]
pub fn reader_script(version: u32) -> Script {
    session()
        .as_ref()
        .filter(|s| s.version == version)
        .map_or_else(Script::default, |s| {
            s.answer
                .as_ref()
                .map_or(&s.script, |(f, _)| f)
                .script()
                .clone()
        })
}

/// Opens a script at the top of the screen. Without one (`id` empty) it only
/// listens, for answers.
#[tauri::command(async)]
#[specta::specta]
pub fn reader_open(app: AppHandle, id: Option<String>) -> Result<(), String> {
    let script = id.as_deref().and_then(|id| library::opened(&app, id));
    if id.is_some() && script.is_none() {
        return Err("no_script".into());
    }
    let (title, text) = script.map_or_else(Default::default, |s| (s.title, s.text));
    let script = Script::parse(&text);
    let asked = script.words.is_empty();
    let unheard = written_in(&text)
        .filter(|language| !app.state::<Arc<TranscriptionManager>>().hears(language));
    let count = if asked || !library::options(&app).countdown {
        0
    } else {
        COUNTDOWN
    };
    let version = {
        let mut v = VERSION.lock().unwrap_or_else(PoisonError::into_inner);
        *v = v.wrapping_add(1000);
        *v
    };
    let stop = Arc::new(AtomicBool::new(false));
    let sound = Arc::new(Mutex::new(Heard::default()));
    // A phone is let in for one reading.
    stop_remote();
    // The one before, if any, stops as it is dropped.
    let before = session().replace(Session {
        id,
        title,
        count,
        script: Follower::new(script),
        unheard,
        answer: None,
        answering: false,
        trouble: None,
        phase: Phase::GettingReady,
        paused: false,
        tucked: false,
        closing: false,
        version,
        moves: 0,
        shown: 0,
        said: 0,
        spoke: (0.0, 0.0),
        moved_on: None,
        sound: sound.clone(),
        stop: stop.clone(),
    });
    drop(before);
    window::show(&app);
    tell(&app);
    set_keys(&app);
    #[cfg(target_os = "macos")]
    follow_pointer(&app, stop.clone());
    if asked {
        // Here for questions: whoever writes the answers gets ready too.
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            if let Some(writer) = Writer::find(&handle).await {
                writer.warm().await;
            }
        });
    }
    if count > 0 {
        let (handle, stop) = (app.clone(), stop.clone());
        std::thread::spawn(move || count_down(&handle, &stop));
    }
    let handle = app.clone();
    std::thread::Builder::new()
        .name("script-reader".into())
        .spawn(move || run(&handle, &stop, &sound))
        .map_err(|e| e.to_string())?;
    info!("Script reader opened");
    Ok(())
}

/// Ends the reading: the window folds itself away, then says it has
/// (`reader_closed`).
#[tauri::command]
#[specta::specta]
pub fn reader_close(app: AppHandle) {
    let stop = {
        let mut guard = session();
        let Some(s) = guard.as_mut().filter(|s| !s.closing) else {
            return;
        };
        s.closing = true;
        s.stop.store(true, Ordering::SeqCst);
        s.stop.clone()
    };
    stop_remote();
    set_keys(&app);
    tell(&app);
    std::thread::spawn(move || {
        std::thread::sleep(CLOSING);
        end(&app, |s| Arc::ptr_eq(&s.stop, &stop));
    });
}

/// The window has finished folding away.
#[tauri::command]
#[specta::specta]
pub fn reader_closed(app: AppHandle) {
    end(&app, |s| s.closing);
}

/// The window has drawn this version, and nothing of the one before is left.
#[tauri::command]
#[specta::specta]
pub fn reader_shown(app: AppHandle, version: u32) {
    change(&app, |s| {
        if version == s.version {
            s.shown = version;
        }
    });
}

fn end(app: &AppHandle, this: impl Fn(&Session) -> bool) {
    {
        let mut guard = session();
        if !guard.as_ref().is_some_and(this) {
            return;
        }
        *guard = None;
    }
    stop_remote();
    window::hide(app);
    tell(app);
    info!("Script reader closed");
}

#[tauri::command(async)]
#[specta::specta]
pub fn reader_do(app: AppHandle, command: ReaderCommand) {
    match command {
        ReaderCommand::Next => change(&app, |s| {
            s.follower().step_sentence(1);
            s.by_hand();
        }),
        ReaderCommand::Previous => change(&app, |s| {
            s.follower().step_sentence(-1);
            s.by_hand();
        }),
        ReaderCommand::Restart => change(&app, |s| {
            s.follower().go_to(0);
            s.by_hand();
        }),
        ReaderCommand::Pause => change(&app, |s| {
            s.paused = !s.paused;
            s.by_hand();
        }),
        ReaderCommand::View
        | ReaderCommand::Lines
        | ReaderCommand::Sentence
        | ReaderCommand::Word => {
            library::change_options(&app, |o| {
                o.view = match command {
                    ReaderCommand::Lines => ReaderView::Words,
                    ReaderCommand::Sentence => ReaderView::Sentence,
                    ReaderCommand::Word => ReaderView::Word,
                    _ => o.view.next(),
                }
            });
            tell(&app);
        }
        ReaderCommand::Dock => {
            window::toggle_dock(&app);
            tell(&app);
        }
        ReaderCommand::Hide => {
            change(&app, |s| s.tucked = !s.tucked);
        }
        ReaderCommand::Back => change(&app, |s| {
            if s.answer.is_some() {
                s.show(None);
            }
        }),
        ReaderCommand::Answer => answer(&app),
        ReaderCommand::Close => reader_close(app),
    }
}

/// Goes on from a word that was clicked.
#[tauri::command]
#[specta::specta]
pub fn reader_go_to(app: AppHandle, place: u32) {
    change(&app, |s| {
        s.follower().go_to(place as usize);
        s.by_hand();
    });
}

/// The window is as tall as what it shows, so clicks beside it reach the app
/// behind.
#[tauri::command]
#[specta::specta]
pub fn reader_fit(app: AppHandle, width: f64, height: f64, reduced: bool) {
    window::set_reduced(reduced);
    window::fit(&app, width, height);
}

#[tauri::command]
#[specta::specta]
pub fn reader_set_options(app: AppHandle, options: ReaderOptions) {
    let privacy_changed = window::CAN_HIDE && options.private != library::options(&app).private;
    library::change_options(&app, |o| {
        *o = ReaderOptions {
            floating: o.floating,
            ..options
        }
    });
    if privacy_changed {
        // Not lost by quitting right after.
        library::save_now(&app);
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            let private = hide_from_capture(&handle);
            for label in ["main", "recording_overlay"] {
                if let Some(window) = handle.get_webview_window(label) {
                    if let Err(error) = window.set_content_protected(private) {
                        warn!("Could not update recording protection for {label}: {error}");
                        if private {
                            let _ = window.hide();
                        }
                    }
                }
            }
        });
    }
    tell(&app);
}

/// The global shortcuts, on key-down.
pub fn on_shortcut(app: &AppHandle, binding: &str) {
    let open = session().as_ref().is_some_and(|s| !s.closing);
    if binding == ANSWER_BINDING && open {
        answer(app);
    } else if open && cfg!(target_os = "linux") {
        // The keys of `KEY_LIST`, with the one that ends it, aren't there.
        reader_close(app.clone());
    } else if open {
        // It only ever starts: pressed once too often, it must not end a talk.
        change(app, |s| {
            if s.paused || s.tucked {
                s.paused = false;
                s.tucked = false;
                s.by_hand();
            }
        });
    } else {
        let latest = library::latest(app);
        if binding == READ_BINDING && latest.is_none() {
            // Nothing to read yet: the page is where to put something.
            crate::show_main_window(app);
            let _ = app.emit("open-reader", ());
            return;
        }
        if let Err(e) = reader_open(app.clone(), latest) {
            warn!("Script reader not opened: {e}");
        }
    }
}

// --- A phone as a remote ---

/// The phone remote of the open reader. A lock of its own, never waited for
/// while SESSION is held: ending it waits for calls that take SESSION.
static REMOTE: Mutex<Option<Remote>> = Mutex::new(None);

// No Debug: the url holds the secret, and must not end up in a log.
#[derive(Clone, Serialize, Type)]
pub struct RemoteInfo {
    pub url: String,
    /// An <svg> made by Kalima.
    pub qr: String,
    pub connected: bool,
    /// Still listening, and still at that address.
    pub running: bool,
}

fn remote_info(remote: &Remote) -> RemoteInfo {
    RemoteInfo {
        url: remote.url().into(),
        qr: remote.qr_svg(),
        connected: remote.connected(),
        running: remote.running() && remote.reachable(),
    }
}

fn stop_remote() {
    let remote = REMOTE.lock().unwrap_or_else(PoisonError::into_inner).take();
    drop(remote);
}

impl From<Phase> for RemoteStatus {
    fn from(phase: Phase) -> Self {
        match phase {
            Phase::GettingReady => Self::GettingReady,
            Phase::Listening => Self::Listening,
            Phase::Steady => Self::Steady,
            Phase::Aside => Self::Aside,
            Phase::Paused => Self::Paused,
            Phase::Finished => Self::Finished,
            Phase::NoMicrophone => Self::NoMicrophone,
            Phase::NoModel => Self::NoModel,
        }
    }
}

fn remote_do(app: &AppHandle, command: RemoteCommand) {
    let pause = |want: bool| {
        change(app, |s| {
            if s.paused != want {
                s.paused = want;
                s.by_hand();
            }
        });
    };
    match command {
        RemoteCommand::Pause => pause(true),
        RemoteCommand::GoOn => pause(false),
        RemoteCommand::Back => reader_do(app.clone(), ReaderCommand::Previous),
        RemoteCommand::On => reader_do(app.clone(), ReaderCommand::Next),
        RemoteCommand::Top => reader_do(app.clone(), ReaderCommand::Restart),
    }
}

/// Where a phone may find this computer, the likeliest first.
#[tauri::command(async)]
#[specta::specta]
pub fn reader_remote_addresses() -> Vec<RemoteAddress> {
    remote::addresses()
}

/// Lets a phone move the open script. `address` is one of
/// `reader_remote_addresses`, or nothing for the likeliest.
#[tauri::command(async)]
#[specta::specta]
pub fn reader_remote_start(
    app: AppHandle,
    address: Option<String>,
    labels: RemoteLabels,
) -> Result<RemoteInfo, String> {
    // The reading it is for: another one opened meanwhile doesn't get it.
    let reading = || {
        session()
            .as_ref()
            .filter(|s| !s.closing)
            .map(|s| s.stop.clone())
    };
    let this = reading().ok_or("no_script")?;
    let address = address
        .or_else(|| remote::addresses().into_iter().next().map(|a| a.address))
        .and_then(|a| a.parse().ok())
        .ok_or("no_network")?;
    stop_remote();
    let (doing, telling) = (app.clone(), app);
    let remote = remote::start(
        address,
        labels,
        move |command| remote_do(&doing, command),
        move || {
            let now = state(&telling);
            RemoteState {
                status: now.phase.into(),
                left: (now.left > 0).then_some(now.left),
            }
        },
    )?;
    let info = remote_info(&remote);
    let before = REMOTE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .replace(remote);
    drop(before);
    if !reading().is_some_and(|now| Arc::ptr_eq(&now, &this)) {
        stop_remote();
        return Err("no_script".into());
    }
    Ok(info)
}

#[tauri::command(async)]
#[specta::specta]
pub fn reader_remote_stop() {
    stop_remote();
}

/// For the page with the code: ask about once a second while it is open.
#[tauri::command(async)]
#[specta::specta]
pub fn reader_remote_state() -> Option<RemoteInfo> {
    REMOTE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map(remote_info)
}

// --- Keys that work while it is open ---

const KEY_LIST: [(&str, ReaderCommand); 12] = [
    ("right", ReaderCommand::Next),
    ("left", ReaderCommand::Previous),
    ("up", ReaderCommand::Restart),
    ("p", ReaderCommand::Pause),
    ("w", ReaderCommand::View),
    ("d", ReaderCommand::Dock),
    ("b", ReaderCommand::Back),
    ("h", ReaderCommand::Hide),
    ("x", ReaderCommand::Close),
    ("1", ReaderCommand::Lines),
    ("2", ReaderCommand::Sentence),
    ("3", ReaderCommand::Word),
];

fn keys() -> Vec<ShortcutBinding> {
    let held = if cfg!(target_os = "macos") {
        "ctrl+option"
    } else {
        "ctrl+alt"
    };
    let mut out = Vec::new();
    for (i, (key, _)) in KEY_LIST.iter().enumerate() {
        let mut combos = vec![format!("{held}+{key}")];
        // macOS flags every arrow key as fn.
        if cfg!(target_os = "macos") && matches!(*key, "right" | "left" | "up") {
            combos.push(format!("fn+{held}+{key}"));
        }
        for (n, combo) in combos.into_iter().enumerate() {
            out.push(ShortcutBinding {
                id: format!("{KEY_PREFIX}{i}_{n}"),
                name: "Script reader".into(),
                description: String::new(),
                default_binding: combo.clone(),
                current_binding: combo,
            });
        }
    }
    out
}

/// A key registered by `set_keys` was pressed.
pub fn on_key(app: &AppHandle, rest: &str) {
    let command = rest
        .split('_')
        .next()
        .and_then(|i| i.parse::<usize>().ok())
        .and_then(|i| KEY_LIST.get(i));
    let open = session().as_ref().is_some_and(|s| !s.closing);
    if let Some((_, command)) = command.filter(|_| open) {
        // Off the key handler's thread, which must not wait for a window.
        let (app, command) = (app.clone(), *command);
        std::thread::spawn(move || reader_do(app, command));
    }
}

/// Registers or frees the keys, off the shortcut handler's thread. It goes by whether the reader is open now, so passes may run in any order.
fn set_keys(app: &AppHandle) {
    // As with the cancel key: registering while running is unstable there.
    if cfg!(target_os = "linux") {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut held = KEYS.lock().unwrap_or_else(PoisonError::into_inner);
        let wanted = session().as_ref().is_some_and(|s| !s.closing);
        if wanted && held.is_empty() {
            for key in keys() {
                match crate::shortcut::register_shortcut(&app, key.clone()) {
                    Ok(()) => held.push(key),
                    Err(e) => debug!("Reader key {} not registered: {e}", key.current_binding),
                }
            }
        } else if !wanted {
            for key in held.drain(..) {
                if let Err(e) = crate::shortcut::unregister_shortcut(&app, key.clone()) {
                    warn!("Reader key {} not freed: {e}", key.current_binding);
                }
            }
        }
    });
}

/// Frees the keys through the keyboard handling that has them, which is about
/// to change, and registers them again with the new one when dropped.
pub fn lend_keys(app: &AppHandle) -> LentKeys {
    for key in KEYS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .drain(..)
    {
        if let Err(e) = crate::shortcut::unregister_shortcut(app, key.clone()) {
            warn!("Reader key {} not freed: {e}", key.current_binding);
        }
    }
    LentKeys(app.clone())
}

pub struct LentKeys(AppHandle);

impl Drop for LentKeys {
    fn drop(&mut self) {
        set_keys(&self.0);
    }
}

/// What is still to be written, before the app ends.
pub fn before_exit(app: &AppHandle) {
    stop_remote();
    library::save_waiting(app);
}

/// Tells the page where the pointer is over it. The window never takes the
/// focus, and WebKit follows the pointer only in one that has it.
#[cfg(target_os = "macos")]
fn follow_pointer(app: &AppHandle, stop: Arc<AtomicBool>) {
    let app = app.clone();
    std::thread::spawn(move || {
        let mut last = None;
        while !stop.load(Ordering::SeqCst) {
            let at = window::pointer();
            if at != last {
                let _ = app.emit_to(window::LABEL, "reader-pointer", at);
                last = at;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    });
}

// --- Listening ---

/// One sound source, read as 16 kHz mono.
#[derive(Default)]
struct Ear {
    raw: Arc<Mutex<Capture>>,
    resampler: Option<crate::audio_toolkit::audio::decode::Resampled>,
    _recording: Option<crate::system_audio_test::Recording>,
    #[cfg(debug_assertions)]
    file: Option<(Vec<f32>, usize, Instant)>,
}

impl Ear {
    fn open(device: Option<cpal::Device>, loopback: bool) -> Result<Self, String> {
        let device = device.ok_or("no device")?;
        let raw = Arc::new(Mutex::new(Capture::default()));
        Ok(Self {
            _recording: Some(crate::system_audio_test::open(
                &device,
                loopback,
                raw.clone(),
            )?),
            raw,
            ..Default::default()
        })
    }

    /// Development only: a WAV instead of the microphone, at its own pace.
    #[cfg(debug_assertions)]
    fn from_file(variable: &str) -> Option<Self> {
        let path = std::env::var_os(variable)?;
        let samples = crate::audio_toolkit::read_wav_samples(&path).ok()?;
        Some(Self {
            file: Some((samples, 0, Instant::now())),
            ..Default::default()
        })
    }

    fn pull(&mut self) -> Vec<f32> {
        #[cfg(debug_assertions)]
        if let Some((samples, at, began)) = &mut self.file {
            let upto = (began.elapsed().as_millis() as usize * RATE / 1000).min(samples.len());
            let new = samples[*at..upto].to_vec();
            *at = upto;
            return new;
        }
        let (samples, rate, channels) = {
            let mut raw = self.raw.lock().unwrap_or_else(PoisonError::into_inner);
            (
                std::mem::take(&mut raw.samples),
                raw.sample_rate,
                raw.channels.max(1) as usize,
            )
        };
        if samples.is_empty() || rate == 0 {
            return Vec::new();
        }
        if self.resampler.is_none() {
            self.resampler = crate::audio_toolkit::audio::decode::Resampled::new(rate).ok();
        }
        let mono = samples
            .chunks(channels)
            .map(|frame| frame.iter().sum::<f32>() / frame.len() as f32);
        let Some(resampler) = self.resampler.as_mut() else {
            return Vec::new();
        };
        match resampler.push(mono) {
            Ok(()) => resampler.take_output(),
            Err(_) => Vec::new(),
        }
    }
}

fn keep_last(buffer: &mut Vec<f32>, new: &[f32], most: usize) {
    buffer.extend_from_slice(new);
    let over = buffer.len().saturating_sub(most);
    buffer.drain(..over);
}

fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

fn microphone(app: &AppHandle) -> Result<Ear, String> {
    #[cfg(debug_assertions)]
    if let Some(ear) = Ear::from_file("KALIMA_READER_MIC") {
        return Ok(ear);
    }
    let settings = crate::settings::get_settings(app);
    // Another one may be chosen for a closed lid.
    let wanted = crate::managers::audio::AudioRecordingManager::microphone_wanted(&settings);
    let raw = Arc::default();
    let (recording, _) = crate::sessions::open_microphone(wanted.as_deref(), &raw)?;
    Ok(Ear {
        _recording: Some(recording),
        raw,
        ..Default::default()
    })
}

/// The other side of a call, where the person allowed it before.
fn may_hear_call(app: &AppHandle) -> bool {
    use crate::permissions::Access;
    library::options(app).hear_call
        && !matches!(
            crate::permissions::computer_sound(),
            Access::Refused | Access::NotAsked
        )
}

fn call_sound(app: &AppHandle) -> Option<Ear> {
    #[cfg(debug_assertions)]
    if let Some(ear) = Ear::from_file("KALIMA_READER_CALL") {
        return Some(ear);
    }
    use rodio::cpal::traits::HostTrait;
    if !may_hear_call(app) {
        return None;
    }
    let host = crate::audio_toolkit::get_cpal_host();
    Ear::open(host.default_output_device(), true)
        .map_err(|e| warn!("Script reader: no call sound ({e})"))
        .ok()
}

fn dictating(app: &AppHandle) -> bool {
    app.try_state::<Arc<AudioRecordingManager>>()
        .is_some_and(|rm| rm.is_recording())
}

/// Loads the speech model if it isn't. Whether there is one to load.
fn ready_model(app: &AppHandle) -> bool {
    let tm = app.state::<Arc<TranscriptionManager>>();
    if tm.is_model_loaded() {
        return true;
    }
    let model = tm.recording_model();
    let there = app
        .state::<Arc<crate::managers::model::ModelManager>>()
        .get_model_info(&model)
        .is_some_and(|m| m.is_downloaded);
    if there {
        tm.initiate_model_load(model, false);
        tm.wait_for_load();
    }
    there && tm.is_model_loaded()
}

/// Keeps the speech model loaded, and lets go of it as the settings say.
struct Held<'a>(&'a AppHandle, Option<ModelHold>);

impl<'a> Held<'a> {
    fn new(app: &'a AppHandle) -> Self {
        Self(
            app,
            Some(app.state::<Arc<TranscriptionManager>>().hold_model()),
        )
    }
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        self.1 = None;
        if !crate::tray::dictation_in_progress(self.0) {
            self.0
                .state::<Arc<TranscriptionManager>>()
                .maybe_unload_immediately("the script reader");
        }
    }
}

fn transcribe(
    app: &AppHandle,
    samples: Vec<f32>,
    stopped: impl Fn() -> bool,
) -> Result<String, String> {
    app.state::<Arc<TranscriptionManager>>()
        .transcribe_as_spoken(samples, || dictating(app), stopped)
        .map(|t| t.text)
        .map_err(|e| e.to_string())
}

/// Whether it moves on by itself. Without a script it is there to hear
/// questions.
fn steady(app: &AppHandle) -> bool {
    let has_words = session()
        .as_ref()
        .is_some_and(|s| !s.script.script().words.is_empty());
    has_words && library::options(app).pace == ReaderPace::Steady
}

/// Moves the words until `stop`, one way and the other as the option changes.
fn run(app: &AppHandle, stop: &AtomicBool, sound: &Mutex<Heard>) {
    while !stop.load(Ordering::SeqCst) {
        if steady(app) {
            roll(app, stop);
        } else {
            listen(app, stop, sound);
        }
        // No model to listen with: there may be another way to go on.
        while !stop.load(Ordering::SeqCst) && !steady(app) && no_model() {
            std::thread::sleep(Duration::from_millis(200));
        }
    }
}

/// Counts to the start, once it is ready to go. A pause holds it, and a move
/// by hand means they have begun.
fn count_down(app: &AppHandle, stop: &AtomicBool) {
    const STEP: Duration = Duration::from_millis(25);
    let mut left = Duration::from_secs(u64::from(COUNTDOWN));
    let mut last = Instant::now();
    let (mut moves, mut held) = (0, false);
    while !stop.load(Ordering::SeqCst) {
        std::thread::sleep(STEP);
        let passed = last.elapsed();
        last = Instant::now();
        let changed = {
            let mut guard = session();
            let Some(s) = guard.as_mut().filter(|s| std::ptr::eq(&*s.stop, stop)) else {
                return;
            };
            if s.paused || s.answering || s.phase == Phase::GettingReady {
                held = true;
                continue;
            }
            if std::mem::take(&mut held) {
                // Going on after a pause is no move.
                moves = s.moves;
            }
            left = left.saturating_sub(passed);
            let going = s.moves == moves && matches!(s.phase, Phase::Listening | Phase::Steady);
            let count = if going {
                left.as_millis().div_ceil(1000) as u32
            } else {
                0
            };
            std::mem::replace(&mut s.count, count) != count
        };
        if changed {
            tell(app);
        }
        if session().as_ref().is_none_or(|s| s.count == 0) {
            return;
        }
    }
}

fn no_model() -> bool {
    session()
        .as_ref()
        .is_some_and(|s| s.phase == Phase::NoModel)
}

/// Moves on at a steady pace: no microphone, no model, any language.
fn roll(app: &AppHandle, stop: &AtomicBool) {
    const STEP: Duration = Duration::from_millis(30);
    change(app, |s| s.phase = Phase::Steady);
    let mut waited = Duration::ZERO;
    let mut last = Instant::now();
    let mut moves = 0;
    while !stop.load(Ordering::SeqCst) && steady(app) {
        std::thread::sleep(STEP);
        let speed = library::options(app).speed;
        let passed = last.elapsed();
        last = Instant::now();
        let moved = {
            let mut guard = session();
            let Some(s) = guard.as_mut() else { return };
            if s.paused || s.closing || s.count > 0 {
                waited = Duration::ZERO;
                continue;
            }
            if s.moves != moves {
                moves = s.moves;
                waited = Duration::ZERO;
            }
            let before = s.phase;
            let follower = s.follower();
            let place = follower.place();
            waited += passed;
            let due = beat(&follower.script().words, place, speed);
            let next = !follower.finished() && waited >= due;
            if next {
                waited -= due;
                follower.go_to(place + 1);
            }
            s.phase = if s.follower().finished() {
                Phase::Finished
            } else {
                Phase::Steady
            };
            next || before != s.phase
        };
        if moved {
            tell(app);
        }
    }
    if !stop.load(Ordering::SeqCst) {
        change(app, |s| s.phase = Phase::GettingReady);
    }
}

/// Follows the microphone until `stop`, or until it isn't wanted. The streams
/// live on this one thread: cpal streams aren't `Send` everywhere.
fn listen(app: &AppHandle, stop: &AtomicBool, sound: &Mutex<Heard>) {
    // Only this session's: another may have opened since.
    let set = |phase: Phase| {
        if !stop.load(Ordering::SeqCst) {
            change(app, |s| s.phase = phase);
        }
    };
    let _held = Held::new(app);
    if !ready_model(app) {
        set(Phase::NoModel);
        return;
    }
    let mut mic: Option<Ear> = None;
    let mut call: Option<Ear> = None;
    let mut hears_call = false;
    let mut asked = Instant::now();
    let mut opened: Option<Instant> = None;
    let mut last_sound = Instant::now();

    let mut window: Vec<f32> = Vec::new();
    let mut fresh = 0;
    let mut moves = 0;
    // The room's own level: speech is well above it.
    let mut room = 0.004f32;
    let mut last_voice = Instant::now();
    let mut last_match = Instant::now();
    while !stop.load(Ordering::SeqCst) && !steady(app) {
        let Some((paused, now, waits, counting)) = session().as_mut().map(|s| {
            // Nothing to follow, or the question comes first.
            let waits = s.answering || s.follower().script().words.is_empty();
            (s.paused, s.moves, waits, s.count > 0)
        }) else {
            return;
        };
        if paused {
            // Paused is not listening: the microphone goes, and what it heard.
            if mic.take().is_some() | call.take().is_some() {
                opened = None;
                window.clear();
                *sound.lock().unwrap_or_else(PoisonError::into_inner) = Heard::default();
            }
            std::thread::sleep(Duration::from_millis(60));
            continue;
        }
        // The first time, after a pause, or when the one it had went away
        // (AirPods back in their case).
        let silent = mic.is_none() || last_sound.elapsed() > MIC_GONE;
        if silent && opened.is_none_or(|at| at.elapsed() > MIC_GONE) {
            let first = opened.is_none();
            opened = Some(Instant::now());
            drop(mic.take());
            match microphone(app) {
                Ok(ear) => {
                    mic = Some(ear);
                    last_sound = Instant::now();
                    set(Phase::Listening);
                }
                Err(e) => {
                    warn!("Script reader: no microphone ({e})");
                    set(Phase::NoMicrophone);
                }
            }
            if first {
                hears_call = may_hear_call(app);
                call = call_sound(app);
                asked = Instant::now();
            }
            last_voice = Instant::now();
            last_match = Instant::now();
        }
        std::thread::sleep(Duration::from_millis(40));
        // Turned on or off, or allowed, while it listens.
        if asked.elapsed() > Duration::from_secs(1) {
            asked = Instant::now();
            let may = may_hear_call(app);
            if may != hears_call {
                hears_call = may;
                call = call_sound(app);
                if call.is_none() {
                    let mut heard = sound.lock().unwrap_or_else(PoisonError::into_inner);
                    heard.call.clear();
                }
            }
        }
        let new = mic.as_mut().map(Ear::pull).unwrap_or_default();
        let other = call.as_mut().map(Ear::pull).unwrap_or_default();
        if !new.is_empty() {
            last_sound = Instant::now();
        }
        {
            let mut heard = sound.lock().unwrap_or_else(PoisonError::into_inner);
            keep_last(&mut heard.mic, &new, QUESTION);
            keep_last(&mut heard.call, &other, QUESTION);
            heard.until = Some(Instant::now());
        }
        if now != moves {
            // What was said before the move belongs to the old place.
            moves = now;
            window.clear();
            fresh = 0;
            last_match = Instant::now();
            continue;
        }
        if !new.is_empty() {
            let level = rms(&new);
            room = if level < room {
                room * 0.7 + level * 0.3
            } else {
                room * 0.998 + level * 0.002
            }
            .clamp(0.0004, 0.012);
            if level > room * 2.5 {
                last_voice = Instant::now();
            }
        }
        if counting {
            // Not begun: "one second, everybody" is not the script.
            window.clear();
            fresh = 0;
            last_match = Instant::now();
            continue;
        }
        keep_last(&mut window, &new, WINDOW);
        fresh += new.len();
        if last_voice.elapsed() > PAUSE {
            window.clear();
            last_match = Instant::now();
            continue;
        }
        if dictating(app) {
            // Said to another app, not from the script.
            window.clear();
            fresh = 0;
            last_match = Instant::now();
            continue;
        }
        if waits || fresh < FRESH || window.len() < RATE / 2 {
            continue;
        }
        fresh = 0;
        let taken = Instant::now();
        let quiet = last_voice.elapsed();
        // Paused or ended: whatever it waits for, the microphone goes now.
        let over = || {
            stop.load(Ordering::SeqCst) || session().as_ref().is_none_or(|s| s.paused || s.closing)
        };
        let text = match transcribe(app, window.clone(), over) {
            Ok(text) => text,
            Err(_) if over() => continue,
            Err(e) => {
                debug!("Script reader: {e}");
                if !ready_model(app) {
                    set(Phase::NoModel);
                    return;
                }
                continue;
            }
        };
        if text.trim().is_empty() || stop.load(Ordering::SeqCst) {
            continue;
        }
        hear(app, &text, moves, &mut last_match, taken, quiet);
    }
}

/// Moves to what was heard, unless the person moved meanwhile.
fn hear(
    app: &AppHandle,
    text: &str,
    moves: u32,
    last_match: &mut Instant,
    taken: Instant,
    quiet: Duration,
) {
    let mut learned: Vec<String> = Vec::new();
    let changed = {
        let mut guard = session();
        let Some(s) = guard.as_mut().filter(|s| s.moves == moves) else {
            return;
        };
        let before = (s.phase, s.follower().place());
        let said = s.said;
        let follower = s.follower();
        let from = follower.place();
        let found = follower.hear_live(text, taken, Instant::now(), quiet);
        let to = follower.place();
        let gained = match to > from {
            true => weight(&follower.script().words[from..to]),
            false => 0.0,
        };
        let finished = follower.finished() && !follower.script().words.is_empty();
        let empty = follower.script().words.is_empty();
        if found {
            *last_match = Instant::now();
        }
        if gained > 0.0 {
            // A long silence is no measure of how fast they talk.
            let since = s.moved_on.replace(Instant::now()).map(|at| at.elapsed());
            if let Some(since) = since.filter(|t| *t < Duration::from_secs(4)) {
                s.spoke.0 += gained;
                s.spoke.1 += since.as_secs_f32();
            }
        }
        s.phase = if finished {
            Phase::Finished
        } else if empty || found {
            Phase::Listening
        } else if last_match.elapsed() > ASIDE {
            Phase::Aside
        } else {
            s.phase
        };
        // What they said of an answer sounded right to them: learn it.
        if s.answer.is_some() && found {
            let here = s.sentence();
            let words = &s.follower().script().words;
            for n in said..here {
                learned.push(written(words.iter().filter(|w| w.sentence == n)));
            }
            s.said = here.max(said);
        }
        before != (s.phase, s.follower().place())
    };
    if !learned.is_empty() {
        library::learn_said(app, learned);
    }
    if changed {
        tell(app);
    }
}

// --- Answers ---

fn answer(app: &AppHandle) {
    let sound = {
        let mut guard = session();
        let Some(s) = guard.as_mut().filter(|s| !s.answering && !s.closing) else {
            return;
        };
        s.answering = true;
        s.trouble = None;
        s.sound.clone()
    };
    tell(app);
    let app = app.clone();
    std::thread::spawn(move || {
        let written = write_answer(&app, &sound);
        // Another reading may have begun: this answer isn't for it.
        change(&app, |s| {
            if !Arc::ptr_eq(&s.sound, &sound) || s.closing {
                return;
            }
            s.answering = false;
            match written {
                Ok(answer) => {
                    let mut text = answer.say.clone();
                    for point in &answer.points {
                        text.push('\n');
                        text.push_str(point);
                    }
                    s.show(Some((Follower::new(Script::parse(&text)), answer)));
                }
                Err(trouble) => s.trouble = Some(trouble),
            }
        });
    });
}

fn write_answer(app: &AppHandle, sound: &Mutex<Heard>) -> Result<Suggestion, AnswerTrouble> {
    const HEARD: f32 = 0.002;
    let started = Instant::now();
    let over = || {
        let guard = session();
        let ours = guard.as_ref().filter(|s| std::ptr::eq(&*s.sound, sound));
        ours.is_none_or(|s| s.closing)
    };
    // What was said while the words before it were being recognized comes in
    // only after that: without it, the end of the question is missing.
    let all_in = || {
        let heard = sound.lock().unwrap_or_else(PoisonError::into_inner);
        heard.until.is_none_or(|at| at >= started)
    };
    while !all_in() && !over() && started.elapsed() < Duration::from_secs(8) {
        std::thread::sleep(Duration::from_millis(15));
    }
    let audio = {
        let heard = sound.lock().unwrap_or_else(PoisonError::into_inner);
        if rms(&heard.call) > HEARD {
            heard.call.clone()
        } else {
            heard.mic.clone()
        }
    };
    if audio.len() < RATE {
        return Err(AnswerTrouble::HeardNothing);
    }
    let _held = Held::new(app);
    if !ready_model(app) {
        return Err(AnswerTrouble::Failed);
    }
    let heard = transcribe(app, audio, over).map_err(|_| AnswerTrouble::Failed)?;
    let notes = library::notes(app);
    if notes.trim().is_empty() {
        return Err(AnswerTrouble::Failed);
    }
    let writer =
        tauri::async_runtime::block_on(Writer::find(app)).ok_or(AnswerTrouble::NoWriter)?;
    let answer = voice::answer(&profile(app), &heard, &notes, |system, request, limit| {
        // Closed, or another reading began: nobody is waiting for it.
        if over() {
            return Err(AnswerTrouble::Failed);
        }
        writer.write(system, request, limit)
    })?;
    debug!("Script reader: an answer in {:?}", started.elapsed());
    // Nothing was asked.
    answer.ok_or(AnswerTrouble::HeardNothing)
}

/// Who would write an answer, by the name people know it as; nothing when
/// there is no model on this computer for it.
#[tauri::command]
#[specta::specta]
pub async fn reader_writer(app: AppHandle) -> Option<String> {
    Writer::find(&app).await.map(|w| w.name())
}

fn profile(app: &AppHandle) -> VoiceProfile {
    voice::learn(&library::samples(app))
}

/// Reads the history, which waits: not on the runtime's own threads.
async fn profile_later(app: AppHandle) -> VoiceProfile {
    tauri::async_runtime::spawn_blocking(move || profile(&app))
        .await
        .unwrap_or_default()
}

/// What Kalima has learned about how they talk.
#[tauri::command]
#[specta::specta]
pub async fn reader_voice(app: AppHandle) -> VoiceProfile {
    profile_later(app).await
}

/// Learn from something they wrote.
#[tauri::command]
#[specta::specta]
pub async fn reader_teach(app: AppHandle, text: String) -> Result<VoiceProfile, String> {
    library::teach(&app, text)?;
    Ok(profile_later(app).await)
}

#[tauri::command]
#[specta::specta]
pub async fn reader_forget_voice(app: AppHandle) -> VoiceProfile {
    library::forget(&app);
    profile_later(app).await
}

#[cfg(test)]
mod view_shortcuts {
    use super::*;

    #[test]
    fn a_script_tells_its_language_where_its_letters_do() {
        for (text, language) in [
            ("שלום לכולם, אני משתמשת ב-MacBook Pro.", Some("he")),
            ("今日はお越しいただきありがとうございます。", Some("ja")),
            ("สวัสดีทุกคน", Some("th")),
            ("오늘 와 주셔서 감사합니다.", Some("ko")),
            ("大家晚上好，我叫丹尼。", None),
            ("Good morning. In Hebrew, hello is שלום.", None),
            ("صباح الخير", None),
            ("", None),
        ] {
            assert_eq!(written_in(text), language, "{text}");
        }
    }

    #[test]
    fn what_was_said_is_learned_as_it_was_written() {
        for text in [
            "It waits for you.",
            "今日はお越しいただきありがとうございます。",
            "เราเริ่มโครงการนี้ เมื่อสองปีก่อน",
            "نحن أربعة أشخاص.",
        ] {
            assert_eq!(written(Script::parse(text).words.iter()), text);
        }
    }

    #[test]
    fn a_steady_pace_takes_the_time_it_says() {
        let line = "We asked four hundred people and the answer was a surprise to us all. ";
        for (text, words) in [
            (line.repeat(20), 280.0),
            ("今日はとても良い天気です。".repeat(20), 60.0),
        ] {
            let script = Script::parse(&text);
            let count = weight(&script.words);
            let took: f32 = (0..script.words.len())
                .map(|i| beat(&script.words, i, 140).as_secs_f32())
                .sum();
            assert!((script.words.len() as f32 - words).abs() < 1.0);
            let wanted = count * 60.0 / 140.0;
            assert!(
                (took / wanted - 1.0).abs() < 0.25,
                "{took} s for {wanted} s"
            );
        }
    }

    #[test]
    fn each_view_has_a_direct_key_alongside_the_cycle_key() {
        let bindings = keys();
        for (key, action) in [
            ("1", ReaderCommand::Lines),
            ("2", ReaderCommand::Sentence),
            ("3", ReaderCommand::Word),
            ("w", ReaderCommand::View),
        ] {
            let prefix = if cfg!(target_os = "macos") {
                "ctrl+option"
            } else {
                "ctrl+alt"
            };
            let index = KEY_LIST
                .iter()
                .position(|entry| entry == &(key, action))
                .unwrap();
            assert!(bindings
                .iter()
                .any(|b| b.current_binding == format!("{prefix}+{key}")
                    && b.id == format!("{KEY_PREFIX}{index}_0")));
        }
    }
}
