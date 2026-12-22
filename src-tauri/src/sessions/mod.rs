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
use crate::managers::transcription::TranscriptionManager;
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
/// A chunk this quiet throughout holds no speech.
const SILENT_RMS: f32 = 0.004;
const SILENT_PEAK: f32 = 0.02;

#[derive(Serialize, Deserialize, Type, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SessionKind {
    Meeting,
    Lecture,
    Note,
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
    #[serde(default)]
    pub segments: Vec<Segment>,
    #[serde(default)]
    pub notes: Option<notes::SessionNotes>,
    /// Why the computer's sound, or anything else, couldn't be recorded.
    #[serde(default)]
    pub warning: Option<String>,
    /// Whether the person named it (the notes don't rename it then).
    #[serde(default)]
    pub named: bool,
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
    pub action_count: u32,
    pub languages: Vec<String>,
}

impl Session {
    fn list_item(&self) -> SessionListItem {
        SessionListItem {
            id: self.id.clone(),
            kind: self.kind,
            title: self.title.clone(),
            started_at: self.started_at,
            duration_ms: self.duration_ms,
            status: self.status,
            overview: self.notes.as_ref().map(|n| n.overview.clone()),
            action_count: self
                .notes
                .as_ref()
                .map_or(0, |n| n.action_items.len() as u32),
            languages: self.languages(),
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

/// Changes the live session, saves it and tells the window.
fn update_current(app: &AppHandle, change: impl FnOnce(&mut Session)) -> Option<Session> {
    let snapshot = {
        let mut current = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
        let session = current.as_mut()?;
        change(session);
        session.clone()
    };
    if let Err(e) = save(app, &snapshot) {
        warn!("Couldn't save session {}: {e}", snapshot.id);
    }
    let _ = app.emit("session-updated", &snapshot);
    Some(snapshot)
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

// --- Commands ---

/// Starts a session. A meeting also records the computer's sound when
/// `system_audio` is set and the system allows it.
#[tauri::command]
#[specta::specta]
pub fn start_session(
    app: AppHandle,
    kind: SessionKind,
    system_audio: bool,
) -> Result<Session, String> {
    let mut live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    if live.is_some() {
        return Err("A session is already running".to_string());
    }
    if CURRENT.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
        return Err("The last session is still being written up".to_string());
    }
    let now = chrono::Local::now();
    let session = Session {
        id: local_time(&now, "%Y%m%d-%H%M%S"),
        kind,
        title: default_title(kind, &now),
        started_at: now.timestamp_millis(),
        duration_ms: 0,
        status: SessionStatus::Recording,
        system_audio: system_audio && kind == SessionKind::Meeting,
        segments: Vec::new(),
        notes: None,
        warning: None,
        named: false,
    };
    save(&app, &session)?;
    *CURRENT.lock().unwrap_or_else(|e| e.into_inner()) = Some(session.clone());

    // Load the speech model while the first chunk fills.
    let tm = app.state::<Arc<TranscriptionManager>>();
    let model = tm.recording_model();
    if !model.is_empty() {
        tm.initiate_model_load(model, false);
    }

    let stop = Arc::new(AtomicBool::new(false));
    let paused = Arc::new(AtomicBool::new(false));
    let (chunks_tx, chunks_rx) = mpsc::channel::<Chunk>();
    {
        let app = app.clone();
        let (stop, paused) = (stop.clone(), paused.clone());
        let with_system = session.system_audio;
        std::thread::Builder::new()
            .name("session-capture".into())
            .spawn(move || capture(app, with_system, stop, paused, chunks_tx))
            .map_err(|e| e.to_string())?;
    }
    {
        let app = app.clone();
        std::thread::Builder::new()
            .name("session-words".into())
            .spawn(move || transcribe_chunks(app, chunks_rx))
            .map_err(|e| e.to_string())?;
    }
    *live = Some(Live {
        id: session.id.clone(),
        stop,
        paused,
    });
    info!("Session {} started ({kind:?})", session.id);
    let _ = app.emit("session-updated", &session);
    Ok(session)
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
    update_current(&app, |s| s.status = SessionStatus::Transcribing);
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
    update_current(&app, |s| {
        s.status = if paused {
            SessionStatus::Paused
        } else {
            SessionStatus::Recording
        }
    });
    Ok(())
}

/// The session being recorded or finished off, if any.
#[tauri::command]
#[specta::specta]
pub fn live_session() -> Option<Session> {
    CURRENT.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

#[tauri::command]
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

#[tauri::command]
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
    std::fs::remove_file(path_for(&app, &id)?).map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub fn rename_session(app: AppHandle, id: String, title: String) -> Result<(), String> {
    let title = title.trim().to_string();
    if title.is_empty() {
        return Err("A session needs a name".to_string());
    }
    let mut renamed_live = false;
    update_current(&app, |s| {
        if s.id == id {
            s.title = title.clone();
            s.named = true;
            renamed_live = true;
        }
    });
    if renamed_live {
        return Ok(());
    }
    let mut session = load(&app, &id)?;
    session.title = title;
    session.named = true;
    save(&app, &session)
}

/// Writes the notes again (after a model change, say).
#[tauri::command]
#[specta::specta]
pub async fn summarise_session(app: AppHandle, id: String) -> Result<Session, String> {
    if live_session().is_some_and(|s| s.id == id) {
        return Err("The session is still running".to_string());
    }
    let mut session = load(&app, &id)?;
    let settings = crate::settings::get_settings(&app);
    session.notes = Some(notes::write(&settings, &session).await);
    save(&app, &session)?;
    Ok(session)
}

/// The notes and transcript as Markdown, for copying elsewhere.
#[tauri::command]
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

/// One input: its stream's raw samples, and its audio at 16 kHz.
struct Channel {
    speaker: Speaker,
    raw: Arc<Mutex<Capture>>,
    resampler: Option<crate::audio_toolkit::audio::decode::Resampled>,
    pending: Vec<f32>,
    /// 16 kHz samples already sent on, as time into the session.
    sent: usize,
}

impl Channel {
    fn new(speaker: Speaker) -> Self {
        Self {
            speaker,
            raw: Arc::new(Mutex::new(Capture::default())),
            resampler: None,
            pending: Vec::new(),
            sent: 0,
        }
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

/// Opens the streams and cuts their audio into chunks until stopped. The
/// streams live on this one thread: cpal streams aren't `Send` everywhere.
fn capture(
    app: AppHandle,
    with_system: bool,
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    chunks: mpsc::Sender<Chunk>,
) {
    let host = crate::audio_toolkit::get_cpal_host();
    let settings = crate::settings::get_settings(&app);
    let mut me = Channel::new(Speaker::Me);
    let mut others = Channel::new(Speaker::Others);
    let mut warnings: Vec<String> = Vec::new();

    let mic_stream = match microphone(&host, settings.selected_microphone.as_deref()) {
        Some(device) => crate::system_audio_test::open(&device, false, me.raw.clone()),
        None => Err("No microphone found.".to_string()),
    };
    if let Err(e) = &mic_stream {
        warnings.push(e.clone());
    }
    let sys_stream = if with_system {
        let os = crate::system_audio_test::os_version();
        if crate::system_audio_test::system_audio_supported(os.as_deref()) {
            host.default_output_device()
                .ok_or_else(|| "No sound output device found.".to_string())
                .and_then(|device| {
                    crate::system_audio_test::open(&device, true, others.raw.clone())
                })
        } else {
            Err("Recording the computer's sound needs macOS 14.2 or later.".to_string())
        }
    } else {
        Err(String::new())
    };
    if let Err(e) = &sys_stream {
        if !e.is_empty() {
            warnings.push(e.clone());
        }
    }
    if !warnings.is_empty() {
        let warning = warnings.join(" ");
        warn!("Session capture: {warning}");
        update_current(&app, |s| s.warning = Some(warning));
    }

    let started = Instant::now();
    let mut paused_for = Duration::ZERO;
    let mut last_tick = Instant::now();
    let mut last_clock = Instant::now();
    loop {
        std::thread::sleep(Duration::from_millis(200));
        let is_paused = paused.load(Ordering::SeqCst);
        if is_paused {
            paused_for += last_tick.elapsed();
        }
        last_tick = Instant::now();
        let stopping = stop.load(Ordering::SeqCst);
        let me_level = me.pull(is_paused);
        let others_level = others.pull(is_paused);
        let _ = app.emit(
            "session-level",
            serde_json::json!({ "me": me_level, "others": others_level }),
        );
        for channel in [&mut me, &mut others] {
            while let Some(chunk) = channel.next_chunk(stopping) {
                let _ = chunks.send(chunk);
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

/// Whether a dictation (or a file job) holds the engine right now.
fn engine_busy(app: &AppHandle) -> bool {
    let tm = app.state::<Arc<TranscriptionManager>>();
    let rm = app.state::<Arc<AudioRecordingManager>>();
    rm.is_recording() || tm.is_streaming() || tm.job_active()
}

/// Turns each chunk into a segment, then writes the notes once capture ends.
fn transcribe_chunks(app: AppHandle, chunks: mpsc::Receiver<Chunk>) {
    for chunk in chunks {
        let peak = chunk.samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        if rms(&chunk.samples) < SILENT_RMS && peak < SILENT_PEAK {
            continue;
        }
        let waited = Instant::now();
        while engine_busy(&app) && waited.elapsed() < Duration::from_secs(120) {
            std::thread::sleep(Duration::from_millis(150));
        }
        let tm = app.state::<Arc<TranscriptionManager>>();
        if !tm.is_model_loaded() {
            let model = tm.recording_model();
            if !model.is_empty() {
                tm.initiate_model_load(model, false);
            }
        }
        let duration_ms = (chunk.samples.len() * 1000 / RATE) as u64;
        let started = Instant::now();
        let transcription = match tm.transcribe_recording(chunk.samples) {
            Ok(t) => t,
            Err(e) => {
                warn!("Session chunk at {} ms failed: {e}", chunk.start_ms);
                continue;
            }
        };
        let text = transcription.text.trim().to_string();
        if text.is_empty() || is_filler(&text) {
            continue;
        }
        debug!(
            "Session chunk of {} ms ({:?}) in {} ms",
            duration_ms,
            chunk.speaker,
            started.elapsed().as_millis()
        );
        let segment = Segment {
            start_ms: chunk.start_ms,
            end_ms: chunk.start_ms + duration_ms,
            speaker: chunk.speaker,
            text,
            language: transcription.language.and_then(|l| l.language),
        };
        update_current(&app, |s| add_segment(&mut s.segments, segment));
    }

    // Capture is over and every chunk is in: the notes.
    let Some(session) = update_current(&app, |s| s.status = SessionStatus::Summarising) else {
        return;
    };
    let settings = crate::settings::get_settings(&app);
    let notes = tauri::async_runtime::block_on(notes::write(&settings, &session));
    if let Some(done) = update_current(&app, |s| {
        if !s.named {
            if let Some(title) = notes.title.as_ref().filter(|t| !t.trim().is_empty()) {
                s.title = title.trim().to_string();
            }
        }
        s.notes = Some(notes);
        s.status = SessionStatus::Done;
    }) {
        info!(
            "Session {} done: {} segments, {} s",
            done.id,
            done.segments.len(),
            done.duration_ms / 1000
        );
    }
    *CURRENT.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// What speech models write for noise and silence.
fn is_filler(text: &str) -> bool {
    let t: String = notes::fold(text)
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect();
    // Written as `notes::fold` leaves them (ة as ه).
    const FILLER: &[&str] = &[
        "thank you",
        "thanks for watching",
        "thank you for watching",
        "you",
        "bye",
        "subtitles by the amaraorg community",
        "شكرا",
        "شكرا لكم",
        "شكرا للمشاهدة",
        "اشتركوا في القناه",
        "ترجمه نانسي قنقر",
    ];
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    t.is_empty() || FILLER.contains(&t.as_str())
}

/// Adds a segment in time order. Without headphones the microphone hears
/// the meeting too: a "You" line that repeats what "Others" said around the
/// same time is that echo, and goes.
fn add_segment(segments: &mut Vec<Segment>, segment: Segment) {
    let echoes = |me: &Segment, other: &Segment| {
        me.speaker == Speaker::Me
            && other.speaker == Speaker::Others
            && me.start_ms < other.end_ms + 8_000
            && other.start_ms < me.end_ms + 8_000
            && overlap(&me.text, &other.text) >= 0.6
    };
    if segments.iter().any(|s| echoes(&segment, s)) {
        debug!("Dropped a microphone line that echoed the meeting");
        return;
    }
    segments.retain(|s| !echoes(s, &segment));
    let at = segments
        .iter()
        .position(|s| s.start_ms > segment.start_ms)
        .unwrap_or(segments.len());
    segments.insert(at, segment);
}

/// The share of `a`'s words that are also in `b`.
fn overlap(a: &str, b: &str) -> f32 {
    let words = |s: &str| -> Vec<String> {
        s.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect()
    };
    let (a, b) = (words(a), words(b));
    if a.is_empty() {
        return 0.0;
    }
    a.iter().filter(|w| b.contains(w)).count() as f32 / a.len() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn speech(len: usize) -> Vec<f32> {
        (0..len).map(|i| ((i as f32) * 0.05).sin() * 0.3).collect()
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
            seg(40_000, Speaker::Me, "Can we move the review"),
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
    fn filler_from_silence_is_skipped() {
        assert!(is_filler("Thank you."));
        assert!(is_filler("شكراً لكم"));
        assert!(is_filler("ترجمة نانسي قنقر"));
        assert!(!is_filler(
            "Thank you for the notes, I'll read them tonight."
        ));
    }

    #[test]
    fn ids_cannot_leave_the_folder() {
        assert!(valid_id("20261222-104501"));
        assert!(!valid_id("../settings"));
        assert!(!valid_id(""));
    }
}
