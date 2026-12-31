use crate::audio_toolkit::chunking;
use crate::audio_toolkit::{
    apply_custom_words, detect_output_language, normalize_transcription_output,
    remove_filler_words, OutputLanguageEvidence,
};
use crate::chinese_script::{chinese_variety_for_text, convert_chinese_script};
use crate::engine_supervisor::{
    CancelMark, DeviceInfo, DeviceSelector, EngineError, EngineSupervisor, LoadSpec, LoadedInfo,
    Unloading,
};
use crate::language_detection::speech::speech_head;
use crate::language_detection::{
    IdentifyError, LanguageDecision, LanguageDetector, LanguageSource, Plan,
};
use crate::managers::audio::{create_detector, create_smoothed_detector, AudioRecordingManager};
use crate::managers::model::ModelManager;
use crate::notices::{self, Notice, NoticeCode, NoticeSource};
use crate::overlay;
use crate::settings::{
    get_settings, AppSettings, ChineseScript, ModelUnloadTimeout, TranscribeAcceleratorSetting,
};
use anyhow::Result;
use chunked::{ChunkSetup, ChunkedDecode};
use live::LiveSession;
use log::{debug, error, info, warn};
use policy::{batch_decode, live_decode, BatchDecode, ModelTraits};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant, SystemTime};
use tauri::{AppHandle, Emitter, Manager};
use tauri_specta::Event;
use transcribe_cpp::{Backend, RunOptions, Task, Transcript};

mod by_ear;
mod chunked;
mod job;
mod live;
pub mod policy;

pub use job::ChunkControl;

const STREAM_PERF_LOG_INTERVAL: Duration = Duration::from_secs(5);

pub(crate) fn panic_payload_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_string()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "unknown panic".to_string()
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct ModelStateEvent {
    pub event_type: String,
    pub model_id: Option<String>,
    pub model_name: Option<String>,
    pub error: Option<String>,
}

/// Live transcription snapshot emitted to the overlay during a streaming run.
/// `committed` is the append-only, flicker-free prefix; `tentative` is the
/// volatile suffix the model may still rewrite.
#[derive(Clone, Debug, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct StreamTextEvent {
    pub committed: String,
    pub tentative: String,
}

/// Phase of the streaming overlay card, emitted to drive its UI state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum StreamPhase {
    /// Receiving audio / live text (or waiting for the stream to begin). Rust
    /// does not emit this today; the frontend starts in this phase and Rust only
    /// emits transitions away from it.
    Listening,
    /// Finalizing or post-processing — show a spinner.
    Working,
}

/// Semantic kind of "working" phase, used to localize the spinner label.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum StreamWorkKind {
    Transcribing,
    Polishing,
}

/// Emitted to switch the streaming overlay to a working spinner.
#[derive(Clone, Debug, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct StreamPhaseEvent {
    pub phase: StreamPhase,
    /// Present only when `phase` is `Working`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<StreamWorkKind>,
}

/// Commands sent to the streaming worker thread. Audio frames and the finalize
/// request travel the same channel so FIFO ordering guarantees every fed frame
/// is processed before finalize runs.
enum StreamCmd {
    Feed(Vec<f32>),
    /// Flush the live decode and reply with what it decoded, or `None` if
    /// there is no usable live result (caller should fall back to batch
    /// transcription). `Err(Cancelled)` if the finalize itself was cancelled.
    /// `samples` is the whole recording's length, for a chunked decode that
    /// checks it saw it all.
    Finalize {
        reply: mpsc::Sender<StreamFinalizeReply>,
        samples: usize,
    },
    Cancel,
}

type StreamFinalizeReply = Result<Option<RunOutcome>, EngineError>;

/// Routes real-time audio frames to the active streaming worker. Shared between
/// the [`TranscriptionManager`] (opens/closes the route) and the audio recorder's
/// per-frame callback (feeds frames). The recorder holds an `Arc<StreamRouter>`
/// directly, so a frame with no stream pending costs a single relaxed atomic
/// load — no Tauri state lookup, no mutex lock.
pub struct StreamRouter {
    /// The active streaming worker's route, present from `start_stream`
    /// until `finalize_live`/`cancel_stream`.
    route: Mutex<Option<Route>>,
    /// True while a stream is pending or active (channel is open). The audio
    /// callback checks this first to avoid the mutex lock when no stream runs.
    open: Arc<AtomicBool>,
}

/// One streaming worker's command channel.
struct Route {
    tx: mpsc::Sender<StreamCmd>,
    /// Set by `cancel_stream`, so the worker drops audio still queued ahead
    /// of the `Cancel` instead of decoding it.
    cancelled: Arc<AtomicBool>,
}

impl StreamRouter {
    fn new() -> Self {
        Self {
            route: Mutex::new(None),
            open: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Open a fresh command channel for a new streaming session, returning the
    /// receiver the worker should drain and its cancel flag. Caller must
    /// ensure no prior channel is still open.
    fn open(&self) -> (mpsc::Receiver<StreamCmd>, Arc<AtomicBool>) {
        let (tx, rx) = mpsc::channel::<StreamCmd>();
        let cancelled = Arc::new(AtomicBool::new(false));
        *self.route.lock().unwrap() = Some(Route {
            tx,
            cancelled: Arc::clone(&cancelled),
        });
        self.open.store(true, Ordering::Relaxed);
        (rx, cancelled)
    }

    /// Take the route out (closing the channel to new feeds), so the caller
    /// can send the final `Finalize`/`Cancel` command.
    fn take(&self) -> Option<Route> {
        self.open.store(false, Ordering::Relaxed);
        self.route.lock().unwrap().take()
    }

    /// Drop the channel and mark closed without sending a final command (used
    /// when the worker exits without a finalize/cancel handshake).
    fn clear(&self) {
        self.open.store(false, Ordering::Relaxed);
        *self.route.lock().unwrap() = None;
    }

    /// Forward a 16 kHz frame to the active streaming worker. Cheap no-op (a
    /// single relaxed atomic load) when no stream is pending.
    pub fn feed(&self, frame: &[f32]) {
        if !self.open.load(Ordering::Relaxed) {
            return;
        }
        if let Some(route) = self.route.lock().unwrap().as_ref() {
            let _ = route.tx.send(StreamCmd::Feed(frame.to_vec()));
        }
    }

    /// Whether a stream is pending or active.
    pub fn is_open(&self) -> bool {
        self.open.load(Ordering::Relaxed)
    }
}

/// RAII guard that clears the `is_loading` flag and notifies waiters on drop.
/// Ensures the loading flag is always reset, even on early returns or panics.
pub struct LoadingGuard {
    is_loading: Arc<Mutex<bool>>,
    loading_condvar: Arc<Condvar>,
}

impl Drop for LoadingGuard {
    fn drop(&mut self) {
        // Recover from a poisoned mutex instead of panicking —
        // a panic inside Drop calls abort().
        let mut is_loading = match self.is_loading.lock() {
            Ok(g) => g,
            Err(e) => {
                warn!("Recovered poisoned is_loading mutex during LoadingGuard drop — a panic occurred earlier this session");
                e.into_inner()
            }
        };
        *is_loading = false;
        self.loading_condvar.notify_all();
    }
}

/// RAII guard that clears the streaming worker flags on any worker exit -
/// normal return, early return, or a panic that unwinds the detached worker
/// thread. Tokens prevent an older worker from clearing a newer worker's
/// state if a start/finalize race ever slips through.
struct StreamWorkerGuard {
    worker_id: u64,
    active_stream_worker: Arc<AtomicU64>,
    stream_active: Arc<AtomicBool>,
}

impl Drop for StreamWorkerGuard {
    fn drop(&mut self) {
        if self.active_stream_worker.load(Ordering::Acquire) == self.worker_id {
            self.stream_active.store(false, Ordering::Release);
        }
        let _ = self.active_stream_worker.compare_exchange(
            self.worker_id,
            0,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
    }
}

/// How much is heard before a take's language is looked for while the person
/// still talks, and how much more before it is looked for again.
const EARLY_LANGUAGE_SAMPLES: usize = 5 * 16_000;
const EARLY_LANGUAGE_AGAIN: usize = 2 * 16_000;
/// Nothing is decoded live before this, so changing models loses no work.
const EARLY_LANGUAGE_DECODING: usize = 9 * 16_000;
const EARLY_LANGUAGE_GIVE_UP: usize = 20 * 16_000;

/// Finds out a take's language while the person still talks, so its model is
/// loaded by the time they stop. Without it the take ran on the last take's
/// model, which was then unloaded for the right one while they waited.
struct EarlyLanguage<'a> {
    tm: &'a TranscriptionManager,
    heard: Vec<f32>,
    look_at: usize,
    give_up: usize,
}

enum Listened {
    NotYet,
    /// There is no telling early.
    GivenUp,
    /// The language, the model for it, and all the audio so far.
    Found(String, String, Vec<f32>),
}

impl<'a> EarlyLanguage<'a> {
    fn new(tm: &'a TranscriptionManager, decoding: bool) -> Self {
        Self {
            tm,
            heard: Vec::new(),
            look_at: EARLY_LANGUAGE_SAMPLES,
            give_up: match decoding {
                true => EARLY_LANGUAGE_DECODING,
                false => EARLY_LANGUAGE_GIVE_UP,
            },
        }
    }

    fn hear(&mut self, pcm: &[f32]) -> Listened {
        self.heard.extend_from_slice(pcm);
        if self.heard.len() < self.look_at {
            return Listened::NotYet;
        }
        self.look_at += EARLY_LANGUAGE_AGAIN;
        let route = self.tm.route_by_language(&self.heard);
        match route {
            Some((
                LanguageDecision {
                    language: Some(language),
                    source: LanguageSource::Detected,
                },
                model,
            )) => {
                // A model that hears languages itself has the last word: to
                // the detector, English in an Arabic accent is Arabic.
                let elsewhere = self.tm.get_current_model().as_ref() != Some(&model);
                if elsewhere && self.tm.decodes_by_ear() && !self.heard_too(&model) {
                    return Listened::GivenUp;
                }
                info!("Heard {language} early, for {model}");
                Listened::Found(language, model, std::mem::take(&mut self.heard))
            }
            _ if self.look_at > self.give_up => Listened::GivenUp,
            _ => Listened::NotYet,
        }
    }

    /// Whether the loaded model hears a language `model` is the one for.
    fn heard_too(&self, model: &str) -> bool {
        let by_model = Some(LanguageDecision::by_model());
        self.tm
            .decode_batch(self.heard.clone(), by_model)
            .is_ok_and(|outcome| !outcome.mixed && self.tm.route_by_ear(&outcome).1 == model)
    }
}

/// Takes up to this long (16 kHz samples) decode on a guessed language while
/// detection runs; see [`TranscriptionManager::speculation`].
const SPECULATE_MAX_SAMPLES: usize = 20 * 16_000;
/// A model's warm-up run: long enough to touch the kernels a take uses.
const WARM_UP_SAMPLES: usize = 3 * 16_000 / 2;

thread_local! {
    /// Set while this thread runs `transcribe_as_spoken`.
    static AS_SPOKEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Set while this thread runs something nobody dictated, see [`NotDictated`].
    static NOT_DICTATED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// While it lives, this thread runs a meeting or a file: the Translate
/// shortcut was pressed for a dictation, and says nothing about these.
struct NotDictated(bool);

impl NotDictated {
    fn start() -> Self {
        Self(NOT_DICTATED.replace(true))
    }
}

impl Drop for NotDictated {
    fn drop(&mut self) {
        NOT_DICTATED.set(self.0);
    }
}

/// Whether this thread's run comes out in English: `always` by the setting,
/// or `this_time` by the shortcut the last dictation was started with.
fn into_english(always: bool, this_time: bool) -> bool {
    !AS_SPOKEN.get() && (always || (this_time && !NOT_DICTATED.get()))
}

/// See [`TranscriptionManager::hold_model`].
pub struct ModelHold(Arc<AtomicU64>);

impl Drop for ModelHold {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

#[derive(Clone)]
pub struct TranscriptionManager {
    /// The transcribe-cpp engine: owns the worker process, its model, and
    /// recovery from crashes and hangs.
    engine: EngineSupervisor,
    model_manager: Arc<ModelManager>,
    app_handle: AppHandle,
    current_model_id: Arc<Mutex<Option<String>>>,
    last_activity: Arc<AtomicU64>,
    shutdown_signal: Arc<AtomicBool>,
    watcher_handle: Arc<Mutex<Option<thread::JoinHandle<()>>>>,
    is_loading: Arc<Mutex<bool>>,
    loading_condvar: Arc<Condvar>,
    reload_model_on_next_use: Arc<AtomicBool>,
    /// Routes real-time audio frames to the active streaming worker; see
    /// [`StreamRouter`]. Shared with the audio recorder so per-frame feeds skip
    /// Tauri state and the manager lock.
    router: Arc<StreamRouter>,
    /// True only while a transcribe-cpp stream is actually in flight (set by
    /// the worker once the stream begins). Used for overlay/UI decisions.
    stream_active: Arc<AtomicBool>,
    /// Streaming uses three independent flags: router open = frames should
    /// route, worker active = no second worker may start, stream active = UI
    /// should show a live session.
    ///
    /// Monotonic id source for stream workers; zero means "no worker".
    next_stream_worker_id: Arc<AtomicU64>,
    /// Nonzero while a stream worker exists, even if it has not leased the engine
    /// yet. This prevents a second worker from starting after finalize/cancel
    /// closes the router but before the first worker has fully exited.
    active_stream_worker: Arc<AtomicU64>,
    /// True while a background job is queued or running. It holds the model,
    /// so one transcript is never written by two models.
    job_active: Arc<AtomicBool>,
    /// How many hold the model between reads (`hold_model`).
    held: Arc<AtomicU64>,
    /// Handy's spoken-language detector, loaded in this process on first
    /// use and unloaded with the model.
    language_detector: Arc<LanguageDetector>,
    /// The language the detector last picked with confidence. A take too
    /// short to detect is most likely in the language spoken just before,
    /// not in the first preferred language.
    last_detected_language: Arc<Mutex<Option<String>>>,
    /// The model and language the last routed take went to. The next take
    /// starts decoding on them while its language is still being detected.
    last_route: Arc<Mutex<Option<(String, String)>>>,
    /// Held for one whole recording: picking the model, switching to it and
    /// decoding on it. Without it, a session and a dictation running at once
    /// could each switch the model under the other.
    run_turn: Arc<Mutex<()>>,
    /// Dictations waiting for or holding the turn. A session gives way.
    dictations: Arc<AtomicU64>,
    /// What `last_detected_language` and `last_route` are for sessions, so
    /// an Arabic lecture doesn't bias the next short English dictation.
    session_memory: Arc<Mutex<LanguageMemory>>,
}

/// The language spoken last, and the model and language of the last route.
type LanguageMemory = (Option<String>, Option<(String, String)>);

impl TranscriptionManager {
    pub fn new(app_handle: &AppHandle, model_manager: Arc<ModelManager>) -> Result<Self> {
        let manager = Self {
            engine: EngineSupervisor::new(!transcribe_gpu_disabled_for_host()),
            model_manager,
            app_handle: app_handle.clone(),
            current_model_id: Arc::new(Mutex::new(None)),
            last_activity: Arc::new(AtomicU64::new(Self::now_ms())),
            shutdown_signal: Arc::new(AtomicBool::new(false)),
            watcher_handle: Arc::new(Mutex::new(None)),
            is_loading: Arc::new(Mutex::new(false)),
            loading_condvar: Arc::new(Condvar::new()),
            reload_model_on_next_use: Arc::new(AtomicBool::new(false)),
            router: Arc::new(StreamRouter::new()),
            stream_active: Arc::new(AtomicBool::new(false)),
            next_stream_worker_id: Arc::new(AtomicU64::new(1)),
            active_stream_worker: Arc::new(AtomicU64::new(0)),
            job_active: Arc::new(AtomicBool::new(false)),
            held: Arc::new(AtomicU64::new(0)),
            language_detector: Arc::new(LanguageDetector::default()),
            last_detected_language: Arc::new(Mutex::new(None)),
            last_route: Arc::new(Mutex::new(None)),
            run_turn: Arc::new(Mutex::new(())),
            dictations: Arc::new(AtomicU64::new(0)),
            session_memory: Arc::new(Mutex::new((None, None))),
        };

        // Start the idle watcher
        {
            let app_handle_cloned = app_handle.clone();
            let manager_cloned = manager.clone();
            let shutdown_signal = manager.shutdown_signal.clone();
            let handle = thread::spawn(move || {
                debug!("Idle watcher thread started");
                while !shutdown_signal.load(Ordering::Relaxed) {
                    thread::sleep(Duration::from_secs(10)); // Check every 10 seconds

                    // Check shutdown signal again after sleep
                    if shutdown_signal.load(Ordering::Relaxed) {
                        break;
                    }

                    let settings = get_settings(&app_handle_cloned);
                    let timeout = settings.model_unload_timeout;

                    // Skip Immediately — that variant is handled by
                    // maybe_unload_immediately() after each transcription.
                    // Treating it as 0s here would unload the model mid-recording.
                    if timeout == ModelUnloadTimeout::Immediately {
                        continue;
                    }

                    // While recording or transcribing a file, keep the idle
                    // timer fresh so the model is never unloaded mid-session.
                    let is_recording = app_handle_cloned
                        .try_state::<Arc<AudioRecordingManager>>()
                        .is_some_and(|a| a.is_recording());
                    if is_recording || manager_cloned.job_active() || manager_cloned.held() {
                        manager_cloned.touch_activity();
                        continue;
                    }

                    if let Some(limit_seconds) = timeout.to_seconds() {
                        let last = manager_cloned.last_activity.load(Ordering::Relaxed);
                        let now_ms = TranscriptionManager::now_ms();
                        let idle_ms = now_ms.saturating_sub(last);
                        let limit_ms = limit_seconds * 1000;

                        if idle_ms > limit_ms {
                            // idle -> unload
                            if manager_cloned.is_model_loaded() {
                                let unload_start = std::time::Instant::now();
                                info!(
                                    "Model idle for {}s (limit: {}s), unloading",
                                    idle_ms / 1000,
                                    limit_seconds
                                );
                                match manager_cloned.unload_model() {
                                    Ok(()) => {
                                        let unload_duration = unload_start.elapsed();
                                        info!(
                                            "Model unloaded due to inactivity (took {}ms)",
                                            unload_duration.as_millis()
                                        );
                                    }
                                    Err(e) => {
                                        error!("Failed to unload idle model: {}", e);
                                    }
                                }
                            }
                        }
                    }
                }
                debug!("Idle watcher thread shutting down gracefully");
            });
            *manager.watcher_handle.lock().unwrap() = Some(handle);
        }

        Ok(manager)
    }

    pub fn is_model_loaded(&self) -> bool {
        // A transcribe-cpp model stays loaded while it is busy, so a batch
        // run or stream in progress never reads as "unloaded".
        self.engine.loaded().is_some()
    }

    /// Accelerator changes should not disturb the current transcription. Mark
    /// the cached engine stale; the next model-use path reloads it with the
    /// latest settings.
    pub fn reload_model_on_next_use(&self) {
        self.reload_model_on_next_use.store(true, Ordering::Release);
    }

    /// An explicit transcribe.cpp accelerator or GPU device change is the
    /// user's way of trying the GPU again: forget every GPU failure so far,
    /// so the next load may use (and list) the GPU.
    pub fn retry_transcribe_gpu(&self, reason: &str) {
        self.engine.retry_gpu(reason);
    }

    /// The engine gives up on a model by itself when its worker can't be
    /// restarted (e.g. the file is gone, or it crashes on CPU too). Keep the
    /// loaded model id and the UI in step, so the next use loads the model
    /// again and reports why it can't.
    fn forget_model_if_engine_dropped(&self, model_id: &str, error: &str) {
        if self.engine.loaded().is_some() {
            return;
        }
        {
            let mut current_model = self.current_model_id.lock().unwrap();
            if current_model.as_deref() != Some(model_id) {
                return;
            }
            *current_model = None;
        }
        warn!(
            "Transcription model '{}' is no longer loaded: {}",
            model_id, error
        );
        let _ = self.app_handle.emit(
            "model-state-changed",
            ModelStateEvent {
                event_type: "unloaded".to_string(),
                model_id: None,
                model_name: None,
                error: Some(error.to_string()),
            },
        );
    }

    /// Atomically check whether a model load is in progress and, if not, mark
    /// one as starting. Returns a [`LoadingGuard`] whose [`Drop`] impl will
    /// clear the flag and wake waiters. Returns `None` if a load is already in
    /// progress.
    pub fn try_start_loading(&self) -> Option<LoadingGuard> {
        let mut is_loading = self.is_loading.lock().unwrap();
        if *is_loading {
            return None;
        }
        *is_loading = true;
        Some(LoadingGuard {
            is_loading: self.is_loading.clone(),
            loading_condvar: self.loading_condvar.clone(),
        })
    }

    /// Unload the model. Returns once the transcribe-cpp worker has exited,
    /// which frees all of its memory (e.g. before its file is deleted).
    pub fn unload_model(&self) -> Result<()> {
        let unload_start = std::time::Instant::now();
        debug!("Starting to unload model");
        self.begin_unload().wait();
        debug!(
            "Model unloaded manually (took {}ms)",
            unload_start.elapsed().as_millis()
        );
        Ok(())
    }

    /// Unload the model without waiting for the transcribe-cpp worker to
    /// exit, so it never blocks the caller (e.g. the event loop) behind a
    /// transcription in progress. The model reads as unloaded at once.
    pub fn request_unload(&self) {
        drop(self.begin_unload());
    }

    /// Every state change of an unload, done now on the caller's thread: a
    /// dictation started right after sees no model and loads it again, and
    /// its load is queued behind this unload, so the unload can never affect
    /// it. Only the worker's exit is left to wait for.
    fn begin_unload(&self) -> Unloading {
        let unloading = self.engine.unload();
        self.language_detector.unload();
        {
            let mut current_model = self.current_model_id.lock().unwrap();
            *current_model = None;
        }

        // Emit unloaded event
        let _ = self.app_handle.emit(
            "model-state-changed",
            ModelStateEvent {
                event_type: "unloaded".to_string(),
                model_id: None,
                model_name: None,
                error: None,
            },
        );
        unloading
    }

    fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64
    }

    /// Reset the idle timer to now.
    fn touch_activity(&self) {
        self.last_activity.store(Self::now_ms(), Ordering::Relaxed);
    }

    /// Unloads the model immediately if the setting is enabled and the model
    /// is loaded. Never waits for the worker to exit, so it is safe on any
    /// thread, including the event loop.
    pub fn maybe_unload_immediately(&self, context: &str) {
        // A file job keeps the model for its remaining chunks; it unloads
        // the model itself when it ends.
        if self.job_active() || self.held() {
            return;
        }
        let settings = get_settings(&self.app_handle);
        if settings.model_unload_timeout == ModelUnloadTimeout::Immediately
            && self.is_model_loaded()
        {
            info!("Immediately unloading model after {}", context);
            self.request_unload();
        }
    }

    pub fn load_model(&self, model_id: &str) -> Result<()> {
        self.load_model_with_device(model_id, None)
    }

    /// Like [`load_model`](Self::load_model), but lets a caller hard-select the
    /// compute device for this one load by its transcribe-cpp device
    /// registry index (the index shown by `--list-devices`). `None` keeps the
    /// persisted accelerator setting (which may be Auto). Only affects
    /// transcribe-cpp (whisper-family) models; the selection is not persisted.
    pub fn load_model_with_device(
        &self,
        model_id: &str,
        device_index: Option<usize>,
    ) -> Result<()> {
        let load_start = std::time::Instant::now();
        debug!("Starting to load model: {}", model_id);

        // Emit loading started event
        let _ = self.app_handle.emit(
            "model-state-changed",
            ModelStateEvent {
                event_type: "loading_started".to_string(),
                model_id: Some(model_id.to_string()),
                model_name: None,
                error: None,
            },
        );

        let model_info = match self.model_manager.get_model_info(model_id) {
            Some(model_info) => model_info,
            None => {
                let error_msg = format!("Model not found: {}", model_id);
                let _ = self.app_handle.emit(
                    "model-state-changed",
                    ModelStateEvent {
                        event_type: "loading_failed".to_string(),
                        model_id: Some(model_id.to_string()),
                        model_name: None,
                        error: Some(error_msg.clone()),
                    },
                );
                return Err(anyhow::anyhow!(error_msg));
            }
        };

        // Every failure after loading starts must emit a terminal event so the
        // frontend can never remain in its loading state.
        let emit_loading_failed = |error_msg: &str| {
            let _ = self.app_handle.emit(
                "model-state-changed",
                ModelStateEvent {
                    event_type: "loading_failed".to_string(),
                    model_id: Some(model_id.to_string()),
                    model_name: Some(model_info.name.clone()),
                    error: Some(error_msg.to_string()),
                },
            );
        };

        if !model_info.is_downloaded {
            let error_msg = "Model not downloaded";
            emit_loading_failed(error_msg);
            return Err(anyhow::anyhow!(error_msg));
        }

        let model_path = self
            .model_manager
            .get_model_path(model_id)
            .inspect_err(|error| emit_loading_failed(&error.to_string()))?;

        // Clear the id before loading: if the new load fails, status should
        // read "no loaded model", not the model the worker is replacing.
        {
            let mut current_model = self.current_model_id.lock().unwrap();
            *current_model = None;
        }

        // The backend is chosen at load time. With an explicit
        // `device_index` (the --device-index flag) hard-select that
        // registered device; otherwise re-read the persisted
        // accelerator preference (so an accelerator change marked for
        // reload takes effect here). The worker resolves the selector
        // to a device handle, and rejects an index that isn't a
        // loadable device (a host without GPU access lists none).
        let (backend, device) = match device_index {
            Some(index) => (Backend::Auto, DeviceSelector::Index(index)),
            None => {
                let settings = get_settings(&self.app_handle);
                let accelerator = settings.transcribe_accelerator;
                match resolve_gpu_device(accelerator, settings.transcribe_gpu_device.as_deref()) {
                    // Backend::Auto accepts an exact GPU device.
                    Some(key) => (Backend::Auto, DeviceSelector::Key(key)),
                    // Without a valid exact device, backend selection
                    // handles the retired generic GPU state and host
                    // CPU guard.
                    None => (select_transcribe_backend(accelerator), DeviceSelector::Auto),
                }
            }
        };
        let requested_device = format!("{:?}", device);
        let info = self
            .engine
            .load(LoadSpec {
                path: model_path.clone(),
                backend,
                device,
            })
            .map_err(|e| {
                // The worker's error already says it failed to load.
                let error_msg = e.to_string();
                emit_loading_failed(&error_msg);
                anyhow::anyhow!(error_msg)
            })?;
        // Reconcile the registry's advertised capabilities with the
        // loaded model's real ones (GGUF metadata) so badges/gating
        // reflect runtime truth, not the pre-download probe. The
        // load-completed event below triggers the frontend refresh.
        let caps = &info.capabilities;
        self.model_manager.set_runtime_capabilities(
            model_id,
            caps.supports_streaming,
            caps.supports_translate,
            caps.supports_language_detect,
            caps.languages.clone(),
        );
        // The bound backend may differ from the request (e.g. CPU
        // fallback under Auto or after a GPU crash); log what loaded.
        info!(
            "Loaded transcribe-cpp model '{}' (requested {:?}, requested device {}, \
             bound backend '{}', bound device '{}' (uuid {}), supports_streaming={}, \
             supports_translate={}, supports_language_detect={})",
            model_id,
            backend,
            requested_device,
            info.backend,
            info.device,
            info.device_uuid.as_deref().unwrap_or("none"),
            caps.supports_streaming,
            caps.supports_translate,
            caps.supports_language_detect
        );

        // Update the current model ID
        {
            let mut current_model = self.current_model_id.lock().unwrap();
            *current_model = Some(model_id.to_string());
        }
        let settings = get_settings(&self.app_handle);
        if settings.transcribe_accelerator != TranscribeAcceleratorSetting::Cpu
            && settings.spoken_languages.len() != 1
        {
            if let Some(detector) = self.model_manager.language_detector_path() {
                self.language_detector.warm_up(&detector);
            }
        }

        // Reset idle timer so the watcher doesn't immediately unload a just-loaded model
        self.touch_activity();

        // Emit loading completed event
        let _ = self.app_handle.emit(
            "model-state-changed",
            ModelStateEvent {
                event_type: "loading_completed".to_string(),
                model_id: Some(model_id.to_string()),
                model_name: Some(model_info.name.clone()),
                error: None,
            },
        );
        // Only this code: the source's other notices aren't about the model.
        for source in [NoticeSource::Dictation, NoticeSource::Model] {
            for code in [NoticeCode::ModelLoadFailed, NoticeCode::NoModelSelected] {
                notices::clear_matching(&self.app_handle, source, Some(code));
            }
        }

        let load_duration = load_start.elapsed();
        debug!(
            "Successfully loaded transcription model: {} (took {}ms)",
            model_id,
            load_duration.as_millis()
        );
        Ok(())
    }

    /// Starts loading the model in the background unless it's loaded or
    /// loading, and returns whether it did. Only a dictation sets
    /// `raise_notice`: file jobs and Settings report their own failures.
    pub fn initiate_model_load(&self, target: String, raise_notice: bool) -> bool {
        let mut is_loading = self.is_loading.lock().unwrap();
        if *is_loading {
            return false;
        }

        let reload_pending = self.reload_model_on_next_use.load(Ordering::Acquire);
        if !reload_pending
            && self.is_model_loaded()
            && self.get_current_model().as_deref() == Some(target.as_str())
        {
            return false;
        }
        if target.is_empty() {
            return false;
        }

        *is_loading = true;
        let self_clone = self.clone();
        thread::spawn(move || {
            if reload_pending {
                self_clone
                    .reload_model_on_next_use
                    .store(false, Ordering::Release);
            }
            let loaded = match self_clone.load_model(&target) {
                Ok(()) => true,
                Err(e) => {
                    error!("Failed to load model {}: {}", target, e);
                    if raise_notice {
                        self_clone.raise_model_load_failed(&target, &e);
                    }
                    false
                }
            };
            {
                let mut is_loading = self_clone.is_loading.lock().unwrap();
                *is_loading = false;
                self_clone.loading_condvar.notify_all();
            }
            if loaded {
                self_clone.warm_up(&target);
            }
        });
        true
    }

    /// [`warm_up`](Self::warm_up) on whatever is loaded (`--warm-up`).
    pub fn warm_up_loaded(&self) {
        if let Some(model) = self.get_current_model() {
            self.warm_up(&model);
        }
    }

    /// One short run on a model just loaded on the GPU, while the person is
    /// still talking: the GPU compiles its kernels on first use (about a
    /// second on Apple silicon), and that used to land on the first take
    /// after every load. Skipped for streaming models, whose stream needs the
    /// engine at once, and on the CPU, which compiles nothing.
    fn warm_up(&self, model_id: &str) {
        let Some(info) = self.engine.loaded() else {
            return;
        };
        if self.is_streaming() || self.active_stream_worker.load(Ordering::Acquire) != 0 {
            return;
        }
        self.run_warm_up(&info, model_id);
    }

    fn run_warm_up(&self, info: &LoadedInfo, model_id: &str) {
        if !info.on_gpu
            || info.capabilities.supports_streaming
            || self.get_current_model().as_deref() != Some(model_id)
        {
            return;
        }
        let settings = get_settings(&self.app_handle);
        let setup = run_setup(
            info,
            &settings,
            model_id,
            LanguageDecision {
                language: None,
                source: LanguageSource::Model,
            },
        );
        // Quiet noise, not silence: a model may skip a silent clip outright.
        let mut seed: u32 = 0x9E37_79B9;
        let pcm: Vec<f32> = (0..WARM_UP_SAMPLES)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                (seed as f32 / u32::MAX as f32 - 0.5) * 0.002
            })
            .collect();
        let started = Instant::now();
        match self.run_batch(self.engine.cancel_mark(), pcm, &setup.run_options, model_id) {
            Ok(_) => info!(
                "Warmed up {model_id} in {} ms",
                started.elapsed().as_millis()
            ),
            Err(e) => debug!("Warm-up of {model_id} skipped: {e}"),
        }
    }

    // --- Models & languages (Kalima) ---

    fn is_downloaded(&self, model_id: &str) -> bool {
        self.model_manager
            .get_model_info(model_id)
            .is_some_and(|m| m.is_downloaded)
    }

    fn model_supports(&self, model_id: &str, language: &str) -> bool {
        self.model_manager
            .get_model_info(model_id)
            .is_some_and(|m| {
                m.supported_languages.is_empty()
                    || crate::managers::model::supported_code(language, &m.supported_languages)
                        .is_some()
            })
    }

    /// The model a recording starts on: the dictation language's in Manual,
    /// in Automatic the loaded one when it serves a spoken language, else
    /// the first language's. Falls back to `selected_model`.
    pub fn recording_model(&self) -> String {
        let settings = get_settings(&self.app_handle);
        let loaded = self.get_current_model();
        if self.job_active() {
            return loaded.unwrap_or(settings.selected_model);
        }
        crate::language_routing::Routing::from_settings(&settings).recording_model_with_support(
            loaded.as_deref(),
            &|id| self.is_downloaded(id),
            &|id, lang| self.model_supports(id, lang),
        )
    }

    /// Whether `language` is heard by a model that recordings may go to.
    pub fn hears(&self, language: &str) -> bool {
        let settings = get_settings(&self.app_handle);
        let routing = crate::language_routing::Routing::from_settings(&settings);
        let supports = |id: &str, lang: &str| self.model_supports(id, lang);
        let spoken = match settings.selected_language.as_str() {
            "auto" => routing.detection_languages(),
            one => vec![one.to_string()],
        };
        if spoken.is_empty() {
            return supports(&settings.selected_model, language);
        }
        spoken.iter().any(|spoken| {
            let model =
                routing.model_for_with_support(spoken, &|id| self.is_downloaded(id), &supports);
            supports(&model, language)
        })
    }

    /// True when the recording has to finish before we know which model to run.
    pub fn needs_model_routing(&self) -> bool {
        if self.job_active() {
            return false;
        }
        let settings = get_settings(&self.app_handle);
        crate::language_routing::Routing::from_settings(&settings)
            .needs_detection_with_support(&|id| self.is_downloaded(id), &|id, lang| {
                self.model_supports(id, lang)
            })
    }

    /// Picks the model after one language decision, for recordings whose
    /// preferred languages use different models.
    fn route_by_language(&self, audio: &[f32]) -> Option<(LanguageDecision, String)> {
        if self.job_active() {
            return None;
        }
        let settings = get_settings(&self.app_handle);
        let routing = crate::language_routing::Routing::from_settings(&settings);
        let downloaded = |id: &str| self.is_downloaded(id);
        let supports = |id: &str, lang: &str| self.model_supports(id, lang);
        if !routing.needs_detection_with_support(&downloaded, &supports) {
            return None;
        }
        let preferred = routing.detection_languages();
        let detectable = detectable_languages(&preferred);
        let plan = if detectable.len() >= 2 {
            let (languages, allowed): (Vec<String>, Vec<String>) = detectable.into_iter().unzip();
            Some(Plan::Detect {
                languages,
                allowed,
                fallback: crate::language_detection::DetectFallback::FirstLanguage,
            })
        } else {
            preferred.first().map(|language| Plan::Fixed {
                language: language.clone(),
                source: LanguageSource::Fallback,
            })
        }?;
        let detector = self.model_manager.language_detector_path();
        let speech = detector
            .as_ref()
            .filter(|_| plan.detects())
            .map(|_| self.detection_speech(&settings, audio));
        let decision = plan.decide(speech.as_deref(), |speech, allowed| {
            let path = detector.as_deref().ok_or(IdentifyError::Missing)?;
            let recent = self.recent_label(&plan);
            self.identify_surely(path, &settings, audio, speech, allowed, recent.as_deref())
                .map_err(IdentifyError::Failed)
        });
        let decision = self.recall_language(&plan, decision);
        let model = routing.model_after_detection_with_support(
            decision.language.as_deref(),
            &downloaded,
            &supports,
        );
        info!("Language routing: {} → {}", decision.intent(), model);
        if let Some(language) = decision.language.clone() {
            *self.last_route.lock().unwrap_or_else(|e| e.into_inner()) =
                Some((model.clone(), language));
        }
        Some((decision, model))
    }

    /// Loads `model_id` for this transcription, after any load under way.
    /// On failure the model that was loaded is put back.
    fn switch_model_for_run(&self, model_id: &str) -> Result<()> {
        let guard = loop {
            if let Some(guard) = self.try_start_loading() {
                break guard;
            }
            let mut is_loading = self.is_loading.lock().unwrap();
            while *is_loading {
                is_loading = self.loading_condvar.wait(is_loading).unwrap();
            }
        };
        let previous = self.get_current_model();
        if previous.as_deref() == Some(model_id) && self.is_model_loaded() {
            return Ok(());
        }
        let result = self.load_model(model_id);
        if let Err(e) = &result {
            error!("Language routing: failed to load {model_id}: {e}");
            if let Some(previous) = previous.filter(|p| p != model_id) {
                let _ = self.load_model(&previous);
            }
        }
        drop(guard);
        result
    }

    /// Ends when a model next loads.
    pub fn model_load_notice(
        &self,
        model_id: &str,
        error: &anyhow::Error,
        source: NoticeSource,
    ) -> Notice {
        let detail = match self.model_manager.get_model_info(model_id) {
            Some(model) => format!("{}: {error}", model.name),
            None => error.to_string(),
        };
        Notice::new(NoticeCode::ModelLoadFailed, source).with_detail(detail)
    }

    pub fn raise_model_load_failed(&self, model_id: &str, error: &anyhow::Error) {
        let notice = self.model_load_notice(model_id, error, NoticeSource::Dictation);
        self.raise_dictation_notice(notice);
    }

    /// The selection is empty (its files were gone at startup), so there is
    /// nothing to load. Ends when a model next loads.
    pub fn raise_no_model_selected(&self) {
        self.raise_dictation_notice(Notice::new(
            NoticeCode::NoModelSelected,
            NoticeSource::Dictation,
        ));
    }

    fn raise_dictation_notice(&self, notice: Notice) {
        // A recording in progress keeps the overlay; its transcription fails
        // next and reports that itself.
        if overlay::is_session_showing() {
            notices::raise_without_overlay(&self.app_handle, notice);
        } else {
            notices::raise(&self.app_handle, notice);
        }
    }

    pub fn get_current_model(&self) -> Option<String> {
        let current_model = self.current_model_id.lock().unwrap();
        current_model.clone()
    }

    /// The compute backend the currently-loaded engine is bound to, for
    /// diagnostics (e.g. confirming `--device-index` actually bound a GPU rather
    /// than falling back to CPU/auto); `None` when no model is loaded.
    pub fn current_backend(&self) -> Option<String> {
        self.engine.loaded().map(|info| info.backend)
    }

    /// Whether a file job is queued or running, which holds the model.
    pub fn job_active(&self) -> bool {
        self.job_active.load(Ordering::Acquire)
    }

    pub fn set_job_active(&self, active: bool) {
        self.job_active.store(active, Ordering::Release);
    }

    /// Keeps the loaded model from being put away for being idle, until the
    /// answer is dropped.
    pub fn hold_model(&self) -> ModelHold {
        self.held.fetch_add(1, Ordering::AcqRel);
        ModelHold(self.held.clone())
    }

    fn held(&self) -> bool {
        self.held.load(Ordering::Acquire) > 0
    }

    /// Refuses a model switch, unload or delete while a file job holds the
    /// model.
    pub fn ensure_model_unlocked(&self) -> std::result::Result<(), String> {
        if self.job_active() {
            return Err("The model can't change while a file is transcribing".to_string());
        }
        Ok(())
    }

    /// Whether a live streaming run is currently in flight.
    pub fn is_streaming(&self) -> bool {
        self.stream_active.load(Ordering::Acquire)
    }

    /// Shared handle to the stream router, used by the audio recorder to feed
    /// real-time frames without going through Tauri state on every frame.
    pub fn stream_router(&self) -> Arc<StreamRouter> {
        Arc::clone(&self.router)
    }

    /// Begin a recording's live decode on the held engine's session. Audio
    /// frames pushed via [`StreamRouter::feed`] (captured directly by the
    /// audio recorder) are streamed, with preview text emitted to the overlay
    /// as [`StreamTextEvent`], or cut into long-form chunks decoded as the
    /// recording goes; [`policy::live_decode`] picks which.
    ///
    /// Non-blocking: spawns a worker that waits for any in-progress model load,
    /// then begins the live decode the loaded model calls for. With none, the
    /// worker idles until finalize/cancel and reports `None` so the caller
    /// falls back to batch transcription. Frames sent before the decode begins
    /// queue on the channel and are not lost.
    pub fn start_stream(&self) {
        if self.router.is_open() || self.active_stream_worker.load(Ordering::Acquire) != 0 {
            warn!("start_stream called while a stream worker is already active");
            return;
        }
        let worker_id = self.next_stream_worker_id.fetch_add(1, Ordering::Relaxed);
        if self
            .active_stream_worker
            .compare_exchange(0, worker_id, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            warn!("start_stream lost a race with another stream worker");
            return;
        }
        let (rx, cancelled) = self.router.open();
        self.stream_active.store(false, Ordering::Release);

        let manager = self.clone();
        thread::spawn(move || manager.run_stream_worker(rx, cancelled, worker_id));
    }

    fn run_stream_worker(
        &self,
        rx: mpsc::Receiver<StreamCmd>,
        cancelled: Arc<AtomicBool>,
        worker_id: u64,
    ) {
        let worker = StreamWorkerGuard {
            worker_id,
            active_stream_worker: Arc::clone(&self.active_stream_worker),
            stream_active: Arc::clone(&self.stream_active),
        };

        // Wait for any in-progress model load to finish (start_stream races the
        // background load kicked off when recording starts).
        {
            let mut is_loading = self.is_loading.lock().unwrap();
            while *is_loading {
                is_loading = self.loading_condvar.wait(is_loading).unwrap();
            }
        }

        let model_id = self.get_current_model().unwrap_or_default();

        // The loaded model (not the ModelManager copy) is the source of truth
        // for run-path capabilities.
        let Some(info) = self.engine.loaded() else {
            info!(
                "Live preview: model '{}' is not a loaded transcribe-cpp model; \
                 streaming is unavailable, using batch transcription",
                model_id
            );
            self.router.clear();
            drain_until_finalize(rx);
            return;
        };
        let caps = &info.capabilities;
        info!(
            "Live preview: model '{}' arch='{}' variant='{}' supports_streaming={} \
             supports_translate={} languages={:?}",
            model_id,
            info.arch,
            info.variant,
            caps.supports_streaming,
            caps.supports_translate,
            caps.languages,
        );
        let mode = live_decode(
            ModelTraits::of(&info),
            get_settings(&self.app_handle).long_form_chunking,
        );
        // More than one model could be right, and only this one is loaded: it
        // listens for the language as it goes, or nothing runs live.
        let routing = self.needs_model_routing();
        let mut session = if self.decodes_by_ear() {
            Some(LiveSession::by_ear(self))
        } else if routing {
            None
        } else {
            LiveSession::begin(self, mode, &info, &model_id)
        };
        let mut early = routing.then(|| EarlyLanguage::new(self, session.is_some()));
        if session.is_none() && early.is_none() {
            // Nothing to decode live: the recording is transcribed in batch.
            self.router.clear();
            drain_until_finalize(rx);
            return;
        }
        self.touch_activity();

        while let Ok(cmd) = rx.recv() {
            match cmd {
                StreamCmd::Feed(pcm) => {
                    // Audio queued ahead of a cancel is dropped, not decoded.
                    if cancelled.load(Ordering::Acquire) {
                        continue;
                    }
                    self.touch_activity();
                    let listened = early.as_mut().map(|early| early.hear(&pcm));
                    // Cancelled while listening: load nothing for it.
                    if cancelled.load(Ordering::Acquire) {
                        continue;
                    }
                    match listened {
                        Some(Listened::Found(language, model, heard)) => {
                            early = None;
                            if self.get_current_model().as_ref() != Some(&model) {
                                // A recording being written up has the model:
                                // this take finds its own once it stops.
                                let turn = Arc::clone(&self.run_turn);
                                let Ok(turn) = turn.try_lock() else {
                                    if let Some(session) = &mut session {
                                        session.feed(pcm);
                                        continue;
                                    }
                                    self.router.clear();
                                    drain_until_finalize(rx);
                                    return;
                                };
                                session = None;
                                if let Err(e) = self.switch_model_for_run(&model) {
                                    warn!("Couldn't switch to {model} early: {e}");
                                }
                                drop(turn);
                                if cancelled.load(Ordering::Acquire) {
                                    self.maybe_unload_immediately("cancelled while switching");
                                    return;
                                }
                                if let Some(info) = self.engine.loaded() {
                                    self.run_warm_up(&info, &model);
                                }
                            }
                            if let Some(session) = &mut session {
                                session.feed(pcm);
                            } else {
                                session = if self.decodes_by_ear() {
                                    Some(LiveSession::by_ear(self))
                                } else {
                                    LiveSession::known(self, &model, language)
                                };
                                if let Some(session) = &mut session {
                                    session.feed(heard);
                                }
                            }
                        }
                        heard => {
                            if matches!(heard, Some(Listened::GivenUp)) {
                                early = None;
                            }
                            if let Some(session) = &mut session {
                                session.feed(pcm);
                            }
                        }
                    }
                    if session.is_none() && early.is_none() {
                        self.router.clear();
                        drain_until_finalize(rx);
                        return;
                    }
                }
                StreamCmd::Finalize { reply, samples } => {
                    let result = session.map_or(Ok(None), |session| session.finish(samples));
                    // Before the reply: without a result, what comes next
                    // looks at whether anything still decodes live.
                    drop(worker);
                    let _ = reply.send(result);
                    return;
                }
                // Dropping the session resets the worker's stream.
                StreamCmd::Cancel => return,
            }
        }
        // The channel closed without finalize/cancel; dropping the session
        // resets the worker's stream. `worker` drops after, clearing this
        // worker's flags.
    }

    /// Flush the live decode (a stream, or chunks decoded while recording)
    /// and return what it produced. `recorded_samples` is the length of the
    /// whole recording: a chunked decode that saw less reports no result.
    ///
    /// `Ok(None)` means no usable live result exists and the caller should
    /// fall back to batch transcription. `Err` means the transcription was
    /// cancelled. There is no timeout here: waiting behind a model load is a
    /// queue position, not a failure (#1841), and the engine bounds the
    /// finalize itself by the audio it still has to decode.
    fn finalize_live(&self, recorded_samples: usize) -> Result<Option<RunOutcome>> {
        let Some(route) = self.router.take() else {
            return Ok(None);
        };
        let (reply_tx, reply_rx) = mpsc::channel();
        let finalize = StreamCmd::Finalize {
            reply: reply_tx,
            samples: recorded_samples,
        };
        if route.tx.send(finalize).is_err() {
            return Ok(None);
        }
        match reply_rx.recv() {
            Ok(Ok(outcome)) => Ok(outcome),
            Ok(Err(e)) => Err(e.into()),
            Err(_) => Ok(None),
        }
    }

    /// Abandon any live decode without producing text (e.g. on cancel). A
    /// chunk already decoding finishes; audio queued behind it is dropped.
    pub fn cancel_stream(&self) {
        if let Some(route) = self.router.take() {
            route.cancelled.store(true, Ordering::Release);
            let _ = route.tx.send(StreamCmd::Cancel);
        }
        self.stream_active.store(false, Ordering::Release);
    }

    /// Stop the transcription in progress (a batch run or stream finalize),
    /// and any queued behind it, for an explicit user cancel. The worker doing
    /// it is stopped; the model stays loaded and the next use starts a fresh
    /// worker for it.
    pub fn cancel_transcription(&self) {
        self.engine.cancel();
    }

    /// Emit a working-phase event to the streaming overlay (spinner + label).
    pub fn emit_stream_working(&self, kind: StreamWorkKind) {
        let _ = StreamPhaseEvent {
            phase: StreamPhase::Working,
            kind: Some(kind),
        }
        .emit(&self.app_handle);
    }

    /// Transcribe a whole clip in batch: a re-transcribed history entry, or
    /// a file from the CLI.
    pub fn transcribe(&self, audio: Vec<f32>) -> Result<String> {
        Ok(self.transcribe_with_language(audio)?.text)
    }

    /// [`Self::transcribe`], with the language it ran in.
    pub fn transcribe_with_language(&self, audio: Vec<f32>) -> Result<Transcription> {
        self.complete(Instant::now(), audio, None, None)
    }

    /// Transcribe a finished recording: what its live decode produced, or a
    /// batch run of the whole recording when there is no live result.
    pub fn transcribe_recording(&self, samples: Vec<f32>) -> Result<Transcription> {
        struct Waiting<'a>(&'a AtomicU64);
        impl Drop for Waiting<'_> {
            fn drop(&mut self) {
                self.0.fetch_sub(1, Ordering::AcqRel);
            }
        }
        self.dictations.fetch_add(1, Ordering::AcqRel);
        let _waiting = Waiting(&self.dictations);
        let _turn = self.run_turn.lock().unwrap_or_else(|e| e.into_inner());
        self.recording_text(samples, true)
    }

    /// [`Self::transcribe_session_audio`] for the script reader: in the
    /// language spoken, never translated, and quiet in the log, which would
    /// get a few lines a second.
    pub fn transcribe_as_spoken(
        &self,
        samples: Vec<f32>,
        busy: impl Fn() -> bool,
        stopped: impl Fn() -> bool,
    ) -> Result<Transcription> {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                AS_SPOKEN.set(false);
            }
        }
        AS_SPOKEN.set(true);
        let _reset = Reset;
        let free = || !busy() && self.dictations.load(Ordering::Acquire) == 0;
        // Never waits where it couldn't notice being stopped.
        let _turn = loop {
            if stopped() {
                return Err(anyhow::anyhow!("no longer needed"));
            }
            if free() {
                let turn = match self.run_turn.try_lock() {
                    Ok(turn) => Some(turn),
                    Err(std::sync::TryLockError::Poisoned(e)) => Some(e.into_inner()),
                    Err(std::sync::TryLockError::WouldBlock) => None,
                };
                if let Some(turn) = turn.filter(|_| free()) {
                    break turn;
                }
            }
            thread::sleep(Duration::from_millis(30));
        };
        self.session_text(samples)
    }

    /// One stretch of a session (a meeting, a lecture). It gives way to
    /// dictations and never touches their live decode. `busy` is anything
    /// else to wait for.
    pub fn transcribe_session_audio(
        &self,
        samples: Vec<f32>,
        busy: impl Fn() -> bool,
    ) -> Result<Transcription> {
        let _turn = loop {
            if !busy() && self.dictations.load(Ordering::Acquire) == 0 {
                let turn = self.run_turn.lock().unwrap_or_else(|e| e.into_inner());
                if !busy() && self.dictations.load(Ordering::Acquire) == 0 {
                    break turn;
                }
            }
            thread::sleep(Duration::from_millis(100));
        };
        self.session_text(samples)
    }

    /// With the turn held, so no dictation reads the language memory meanwhile.
    fn session_text(&self, samples: Vec<f32>) -> Result<Transcription> {
        let _not_dictated = NotDictated::start();
        self.swap_language_memory();
        let result = self.recording_text(samples, false);
        self.swap_language_memory();
        result
    }

    fn swap_language_memory(&self) {
        let lock = |e: std::sync::PoisonError<_>| e.into_inner();
        let mut session = self.session_memory.lock().unwrap_or_else(lock);
        std::mem::swap(
            &mut session.0,
            &mut self
                .last_detected_language
                .lock()
                .unwrap_or_else(|e| e.into_inner()),
        );
        std::mem::swap(
            &mut session.1,
            &mut self.last_route.lock().unwrap_or_else(|e| e.into_inner()),
        );
    }

    /// `live`: this recording may have been decoded while it ran.
    fn recording_text(&self, samples: Vec<f32>, live: bool) -> Result<Transcription> {
        let started = Instant::now();
        if !samples.is_empty() {
            if !self.has_speech(&samples) {
                if live {
                    self.cancel_stream();
                }
                self.maybe_unload_immediately("no speech");
                return Ok(Transcription {
                    text: String::new(),
                    language: None,
                });
            }
            // Decoded while they talked, each piece in its own language.
            if live && self.decodes_by_ear() {
                if let Some(outcome) = self.finalize_live(samples.len())? {
                    return self.finish(started, samples.len(), outcome);
                }
            }
            // Decoded while they talked, in the language heard early.
            let known = match live && self.needs_model_routing() {
                true => self.finalize_live(samples.len())?,
                false => None,
            };
            if let Some(outcome) = known {
                let route = self.route_by_language(&samples);
                match route {
                    Some((decision, model))
                        if self.get_current_model().as_ref() == Some(&model)
                            && decision.language == outcome.setup.language.language =>
                    {
                        if let Some(retry) = self.other_script_model(&decision, &outcome.text) {
                            return self.rerun_in_script(started, samples, retry);
                        }
                        return self.complete(started, samples, Some(outcome), None);
                    }
                    Some((decision, model)) => {
                        self.switch_model_for_run(&model)?;
                        return self.complete(started, samples, None, Some(decision));
                    }
                    None => return self.complete(started, samples, Some(outcome), None),
                }
            }
            // The first take after a pause: its model may still be loading.
            if self.needs_model_routing() {
                self.wait_for_load();
            }
            if self.hears_languages() {
                return self.transcribe_by_ear(started, samples);
            }
            if let Some(guess) = self.speculation(&samples) {
                return self.transcribe_speculatively(started, samples, guess);
            }
            if let Some((decision, model)) = self.route_by_language(&samples) {
                if live {
                    self.cancel_stream();
                }
                self.switch_model_for_run(&model)?;
                return self.complete(started, samples, None, Some(decision));
            }
        }
        let decoded = if live {
            self.finalize_live(samples.len())?
        } else {
            None
        };
        self.complete(started, samples, decoded, None)
    }

    /// Whether anyone speaks in `audio`. Speech models write something for
    /// silence and noise ("Thank you.", a tag for the noise), so those never
    /// reach one. When the check itself fails, the audio is transcribed.
    fn has_speech(&self, audio: &[f32]) -> bool {
        let settings = get_settings(&self.app_handle);
        let probabilities = create_detector(settings.vad_backend, &self.app_handle)
            .and_then(|mut vad| {
                let frame = vad.frame_samples();
                let mut audio = audio.to_vec();
                // A last part frame counts too: it may be the only one.
                audio.resize(audio.len().next_multiple_of(frame), 0.0);
                Ok((vad.score(&audio)?, frame))
            })
            .inspect_err(|e| warn!("Speech check failed: {e:#}"));
        let Ok((probabilities, frame)) = probabilities else {
            return true;
        };
        let heard = speech_heard(&probabilities, frame);
        let highest = probabilities.iter().copied().fold(0.0f32, f32::max);
        info!(
            "Speech check: {} ({} ms voiced, highest {highest:.2}, in {:.1} s)",
            if heard { "speech" } else { "none" },
            voiced_ms(&probabilities, frame, 0.5),
            audio.len() as f32 / 16_000.0
        );
        heard
    }

    /// Whether the take needs routing and the loaded model can tell which
    /// language it is in while transcribing it. That beats the detector,
    /// which hears the accent: English in an Arabic accent is "Arabic" to
    /// it, with full confidence.
    fn hears_languages(&self) -> bool {
        !self.is_streaming()
            && self.active_stream_worker.load(Ordering::Acquire) == 0
            && self.can_hear_languages()
            && self.needs_model_routing()
    }

    /// Whether a recording on the loaded model is decoded in pieces that each
    /// say their language ([`by_ear`]).
    fn decodes_by_ear(&self) -> bool {
        let settings = get_settings(&self.app_handle);
        let in_pieces = self.engine.loaded().is_some_and(|info| {
            batch_decode(ModelTraits::of(&info), settings.long_form_chunking)
                == BatchDecode::Chunked
        });
        in_pieces && self.can_hear_languages()
    }

    /// Whether the loaded model can tell which language it hears, and may.
    fn can_hear_languages(&self) -> bool {
        let settings = get_settings(&self.app_handle);
        settings.language_detection != crate::settings::LanguageDetectionMode::Always
            && !self.job_active()
            && !*self.is_loading.lock().unwrap()
            && self.is_model_loaded()
            && self
                .engine
                .loaded()
                .is_some_and(|info| info.capabilities.supports_language_detect)
    }

    /// The language the loaded model heard, when it is one of theirs, and the
    /// model that does it best. Both are kept in mind for the next take.
    fn route_by_ear(&self, outcome: &RunOutcome) -> (Option<String>, String) {
        let loaded = self.get_current_model().unwrap_or_default();
        let heard = outcome
            .setup
            .spoken_language(outcome.model_detected_language.as_deref())
            .language;
        let settings = get_settings(&self.app_handle);
        let key = crate::language_routing::language_key;
        let spoken = heard.as_ref().and_then(|heard| {
            settings
                .spoken_languages
                .iter()
                .find(|l| key(l) == key(heard))
                .cloned()
        });
        let model = match &spoken {
            // Two languages in one take: the loaded model wrote both.
            Some(language) if !outcome.mixed => {
                crate::language_routing::Routing::from_settings(&settings)
                    .model_after_detection_with_support(
                        Some(language),
                        &|id| self.is_downloaded(id),
                        &|id, lang| self.model_supports(id, lang),
                    )
            }
            _ => loaded,
        };
        info!("Language by ear: {heard:?} → {model}");
        if let Some(language) = spoken.clone() {
            *self
                .last_detected_language
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = Some(language.clone());
            *self.last_route.lock().unwrap_or_else(|e| e.into_inner()) =
                Some((model.clone(), language));
        }
        (spoken, model)
    }

    /// Decodes the take on the loaded model, which also says its language;
    /// when that language has a model of its own, the take runs there.
    fn transcribe_by_ear(&self, started: Instant, samples: Vec<f32>) -> Result<Transcription> {
        let audio_len = samples.len();
        // Up to here a take is decoded whole before its language is known: it
        // is mostly the loaded model's, and then nothing is decoded twice.
        let (kept, (spoken, model)) = if audio_len <= WHOLE_BY_EAR_SAMPLES {
            let outcome = self.decode_batch(samples.clone(), Some(LanguageDecision::by_model()))?;
            let route = self.route_by_ear(&outcome);
            (Some(outcome), route)
        } else {
            match by_ear::ByEar::new(self, chunking::ChunkLength::LONG).whole(samples.clone())? {
                Ok(Some(outcome)) => return self.finish(started, audio_len, outcome),
                Ok(None) => {
                    let decision = Some(LanguageDecision::by_model());
                    return self.complete(started, samples, None, decision);
                }
                Err(elsewhere) => (None, elsewhere),
            }
        };
        let elsewhere = self.get_current_model().as_ref() != Some(&model);
        let switched = match elsewhere {
            true => self
                .switch_model_for_run(&model)
                .inspect_err(|e| {
                    warn!("Couldn't switch to {model} ({e}); keeping to the loaded model")
                })
                .is_ok(),
            false => false,
        };
        if !switched {
            return match kept {
                Some(outcome) => self.finish(started, audio_len, outcome),
                None => {
                    let decision = Some(LanguageDecision::by_model());
                    self.complete(started, samples, None, decision)
                }
            };
        }
        self.complete(
            started,
            samples,
            None,
            Some(LanguageDecision {
                language: spoken,
                source: LanguageSource::Detected,
            }),
        )
    }

    /// For a routed take: the model and language of the last one, while that
    /// model is still loaded and nothing else holds the engine. Long takes
    /// aren't guessed: a wrong guess would cost a whole extra decode, and
    /// detection is a small share of their time anyway.
    fn speculation(&self, samples: &[f32]) -> Option<(String, LanguageDecision)> {
        if samples.len() > SPECULATE_MAX_SAMPLES
            || std::env::var_os("KALIMA_NO_SPECULATE").is_some()
            || self.job_active()
            || self.is_streaming()
            || self.active_stream_worker.load(Ordering::Acquire) != 0
            || *self.is_loading.lock().unwrap()
            || !self.is_model_loaded()
            || !self.needs_model_routing()
        {
            return None;
        }
        let (model, language) = self
            .last_route
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()?;
        (self.get_current_model().as_deref() == Some(model.as_str())).then(|| {
            (
                model,
                LanguageDecision {
                    language: Some(language),
                    source: LanguageSource::Detected,
                },
            )
        })
    }

    /// Detects the language while the loaded model already decodes the take
    /// in the language guessed. When detection agrees (most takes: people
    /// keep to one language), the decode is used and detection cost nothing;
    /// when it doesn't, the take runs again on the model it picked.
    fn transcribe_speculatively(
        &self,
        started: Instant,
        samples: Vec<f32>,
        (model, guess): (String, LanguageDecision),
    ) -> Result<Transcription> {
        let mark = self.engine.cancel_mark();
        let (routed, decoded) = thread::scope(|scope| {
            let route = scope.spawn(|| self.route_by_language(&samples));
            let decoded = self.decode_batch(samples.clone(), Some(guess.clone()));
            (route.join().ok().flatten(), decoded)
        });
        match routed {
            Some((decision, routed_model))
                if routed_model == model && decision.language == guess.language =>
            {
                match decoded {
                    Ok(outcome) => {
                        debug!("Language routing: the decode started early is kept");
                        if let Some(retry) = self.other_script_model(&decision, &outcome.text) {
                            return self.rerun_in_script(started, samples, retry);
                        }
                        self.finish(started, samples.len(), outcome)
                    }
                    Err(e) if self.engine.cancelled_since(mark) => Err(e),
                    Err(e) => {
                        warn!("The decode started early failed ({e}); running it again");
                        self.complete(started, samples, None, Some(decision))
                    }
                }
            }
            _ if self.engine.cancelled_since(mark) => {
                Err(anyhow::anyhow!("Transcription cancelled"))
            }
            Some((decision, routed_model)) => {
                info!(
                    "Language routing: guessed {:?} on {model}, heard {:?}; running again",
                    guess.language, decision.language
                );
                self.switch_model_for_run(&routed_model)?;
                self.complete(started, samples, None, Some(decision))
            }
            None => self.complete(started, samples, None, None),
        }
    }

    /// The final text of one transcription, from its live result or else a
    /// batch run of `audio`. Every transcription finishes here.
    /// `routed` is the language decision already made for a routed batch.
    fn complete(
        &self,
        started: Instant,
        audio: Vec<f32>,
        live: Option<RunOutcome>,
        routed: Option<LanguageDecision>,
    ) -> Result<Transcription> {
        #[cfg(debug_assertions)]
        if std::env::var("HANDY_FORCE_TRANSCRIPTION_FAILURE").is_ok() {
            return Err(anyhow::anyhow!(
                "Simulated transcription failure (HANDY_FORCE_TRANSCRIPTION_FAILURE)"
            ));
        }

        let audio_len = audio.len();
        debug!("Audio vector length: {}", audio_len);
        if audio.is_empty() {
            debug!("Empty audio vector");
            self.maybe_unload_immediately("empty audio");
            return Ok(Transcription {
                text: String::new(),
                language: None,
            });
        }

        let outcome = match live {
            Some(outcome) => self.split_if_mixed(outcome, &audio)?,
            None => match routed {
                Some(decision) if decision.source == LanguageSource::Detected => {
                    let outcome = self.decode_batch(audio.clone(), Some(decision.clone()))?;
                    if let Some(retry) = self.other_script_model(&decision, &outcome.text) {
                        return self.rerun_in_script(started, audio, retry);
                    }
                    outcome
                }
                routed => self.decode_batch(audio, routed)?,
            },
        };
        self.finish(started, audio_len, outcome)
    }

    /// After a take ran on one language's own model (Arabic, say): when the
    /// words came out in another spoken language's script, that is what was
    /// spoken, and this is its model.
    fn other_script_model(
        &self,
        decision: &LanguageDecision,
        text: &str,
    ) -> Option<(String, String)> {
        let loaded = self.get_current_model()?;
        let settings = get_settings(&self.app_handle);
        let language = language_in_other_script(
            decision.language.as_deref()?,
            text,
            &settings.spoken_languages,
        )?;
        let model = crate::language_routing::Routing::from_settings(&settings)
            .model_after_detection_with_support(
                Some(&language),
                &|id| self.is_downloaded(id),
                &|id, lang| self.model_supports(id, lang),
            );
        (model != loaded).then_some((model, language))
    }

    fn rerun_in_script(
        &self,
        started: Instant,
        audio: Vec<f32>,
        (model, language): (String, String),
    ) -> Result<Transcription> {
        info!("The words came out in another language's script; running again in '{language}'");
        self.switch_model_for_run(&model)?;
        *self
            .last_detected_language
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(language.clone());
        *self.last_route.lock().unwrap_or_else(|e| e.into_inner()) =
            Some((model, language.clone()));
        let audio_len = audio.len();
        let outcome = self.decode_batch(
            audio,
            Some(LanguageDecision {
                language: Some(language),
                source: LanguageSource::Fallback,
            }),
        )?;
        self.finish(started, audio_len, outcome)
    }

    /// The text, language and log line of a decoded take.
    fn finish(
        &self,
        started: Instant,
        audio_len: usize,
        outcome: RunOutcome,
    ) -> Result<Transcription> {
        let settings = get_settings(&self.app_handle);
        let language = outcome
            .setup
            .spoken_language(outcome.model_detected_language.as_deref());
        let final_result = finish_text(outcome, &settings);

        let translation_note = if settings.translate_to_english {
            " (translated)"
        } else {
            ""
        };
        // Real-time factor. Input PCM is 16 kHz mono, so audio length in seconds
        // is samples / 16000. `speedup` is audio_secs / elapsed_secs — e.g. 4.00x
        // means transcribed 4x faster than real time
        let elapsed_secs = started.elapsed().as_secs_f64();
        let audio_secs = audio_len as f64 / 16_000.0;
        let speedup = real_time_factor(audio_secs, elapsed_secs);
        let level = if AS_SPOKEN.get() {
            log::Level::Debug
        } else {
            log::Level::Info
        };
        log::log!(
            level,
            "Transcription completed in {:.2}s for {:.2}s of audio ({:.2}x real-time){}",
            elapsed_secs,
            audio_secs,
            speedup,
            translation_note
        );

        if final_result.is_empty() {
            log::log!(level, "Transcription result is empty");
        } else {
            log::log!(
                level,
                "Transcription result: {}",
                crate::utils::redact_text(&final_result)
            );
        }

        self.maybe_unload_immediately("transcription");

        Ok(Transcription {
            text: final_result,
            language: Some(language),
        })
    }

    /// A take decoded live, chunk by chunk, ran in one language. When it
    /// switched language between phrases, decode it again, each run in its
    /// own language, so the English half isn't written in Arabic.
    fn split_if_mixed(&self, outcome: RunOutcome, audio: &[f32]) -> Result<RunOutcome> {
        let Some(info) = self.engine.loaded() else {
            return Ok(outcome);
        };
        let mark = self.engine.cancel_mark();
        let settings = get_settings(&self.app_handle);
        let active_model = self
            .get_current_model()
            .unwrap_or_else(|| settings.selected_model.clone());
        if outcome.setup.language.source == LanguageSource::Model {
            let parts = self.heard_parts(mark, &info, &settings, audio, || {});
            return self
                .confirm_mixed(mark, &info, &settings, &active_model, outcome, parts, audio)
                .map_err(engine_error);
        }
        let Some(runs) =
            self.language_runs(mark, &settings, &info, &active_model, &outcome.setup, audio)
        else {
            return Ok(outcome);
        };
        let (transcripts, setup) = self
            .decode_runs(mark, &info, &settings, &active_model, runs, audio)
            .map_err(engine_error)?;
        let (text, model_detected_language) = join_chunks(transcripts);
        Ok(RunOutcome {
            setup,
            text,
            model_detected_language,
            mixed: true,
        })
    }

    /// Where the detector hears the take switch between their languages, for
    /// [`Self::part_by_part`]. Runs beside the engine, so it can go on
    /// during a decode.
    fn heard_parts(
        &self,
        mark: CancelMark,
        info: &LoadedInfo,
        settings: &AppSettings,
        audio: &[f32],
        on_switch: impl FnOnce(),
    ) -> Option<Vec<(std::ops::Range<usize>, String)>> {
        if !info.capabilities.supports_language_detect {
            return None;
        }
        let (languages, allowed): (Vec<String>, Vec<String>) =
            detectable_languages(&settings.spoken_languages)
                .into_iter()
                .unzip();
        if languages.len() < 2 {
            return None;
        }
        let started = Instant::now();
        let runs = self.detected_runs(mark, settings, &languages, &allowed, None, audio, on_switch);
        debug!(
            "Mixed-language check: {} ms for {:.1} s",
            started.elapsed().as_millis(),
            audio.len() as f32 / 16_000.0
        );
        runs
    }

    /// A model that detects languages itself writes most mixed takes right,
    /// but it can translate the second language, or skip it. Where the
    /// detector hears a switch, each part runs again on its own; when the
    /// model then agrees the parts are in different languages, their words
    /// are used. The detector alone never decides: it mistakes accents for
    /// languages.
    fn confirm_mixed(
        &self,
        mark: CancelMark,
        info: &LoadedInfo,
        settings: &AppSettings,
        active_model: &str,
        outcome: RunOutcome,
        runs: Option<Vec<(std::ops::Range<usize>, String)>>,
        audio: &[f32],
    ) -> Result<RunOutcome, EngineError> {
        let Some(runs) = runs.filter(|_| !outcome.setup.output_was_translated) else {
            return Ok(outcome);
        };
        let options = outcome.setup.run_options.clone();
        let parts = self.part_by_part(mark, info, settings, active_model, runs, audio, &options)?;
        Ok(match parts {
            Some((text, _)) => RunOutcome {
                text,
                mixed: true,
                ..outcome
            },
            None => outcome,
        })
    }

    /// The words of a take that switches language, each run of it decoded on
    /// its own, and the language of most of it. `None` when the model hears
    /// one language after all.
    #[allow(clippy::too_many_arguments)]
    fn part_by_part(
        &self,
        mark: CancelMark,
        info: &LoadedInfo,
        settings: &AppSettings,
        active_model: &str,
        runs: Vec<(std::ops::Range<usize>, String)>,
        audio: &[f32],
        options: &RunOptions,
    ) -> Result<Option<(String, Option<String>)>, EngineError> {
        let most = runs.iter().max_by_key(|(range, _)| range.len());
        let most = most.map(|(_, language)| language.clone());
        let key = crate::language_routing::language_key;
        let mut texts: Vec<Transcript> = Vec::new();
        let mut heard: Vec<String> = Vec::new();
        for (range, _) in runs {
            let decoded = match batch_decode(ModelTraits::of(info), settings.long_form_chunking) {
                BatchDecode::Chunked => {
                    ChunkedDecode::decode_clip(
                        self,
                        mark,
                        ChunkSetup::Ready(Box::new(run_setup(
                            info,
                            settings,
                            active_model,
                            LanguageDecision::by_model(),
                        ))),
                        audio[range].to_vec(),
                        active_model,
                        settings.vad_backend,
                    )?
                    .0
                }
                BatchDecode::Whole => {
                    vec![self.run_batch(mark, audio[range].to_vec(), options, active_model)?]
                }
            };
            heard.extend(
                decoded
                    .iter()
                    .filter_map(|t| t.language.as_deref())
                    .map(key),
            );
            texts.extend(decoded);
        }
        let spoken: Vec<String> = settings.spoken_languages.iter().map(|l| key(l)).collect();
        // Every part in a language of theirs, and not all in the same one.
        let mixed =
            heard.iter().all(|l| spoken.contains(l)) && heard.iter().any(|l| l != &heard[0]);
        if !mixed {
            return Ok(None);
        }
        info!("Mixed-language take, confirmed part by part: {heard:?}");
        let (text, _) = join_chunks(texts);
        Ok(Some((text, most)))
    }

    /// Blocks until no model load is under way.
    pub fn wait_for_load(&self) {
        let mut is_loading = self.is_loading.lock().unwrap();
        while *is_loading {
            is_loading = self.loading_condvar.wait(is_loading).unwrap();
        }
    }

    /// Decode a whole clip with the loaded model, loading it first if a load
    /// is under way.
    fn decode_batch(
        &self,
        audio: Vec<f32>,
        routed: Option<LanguageDecision>,
    ) -> Result<RunOutcome> {
        // A cancel from here on (during the model-load wait or chunk planning
        // included) stops every run of this transcription.
        let mark = self.engine.cancel_mark();
        self.touch_activity();
        let batch = self.batch_context(&audio, routed)?;
        self.transcribe_cpp(mark, batch, audio)
    }

    /// Waits out any model load, then reads what a batch transcription of
    /// `audio` runs with: the loaded model, the settings, and the language
    /// resolved for it.
    fn batch_context(
        &self,
        audio: &[f32],
        routed: Option<LanguageDecision>,
    ) -> Result<BatchContext> {
        {
            let mut is_loading = self.is_loading.lock().unwrap();
            while *is_loading {
                is_loading = self.loading_condvar.wait(is_loading).unwrap();
            }
        }
        let Some(info) = self.engine.loaded() else {
            return Err(anyhow::anyhow!("Model is not loaded for transcription."));
        };

        let settings = get_settings(&self.app_handle);
        // Validate against the model that's actually loaded (which can differ
        // from settings.selected_model when a caller loaded a specific model —
        // e.g. the --transcribe-file path's --model), not the persisted
        // selection.
        let active_model = self
            .get_current_model()
            .unwrap_or_else(|| settings.selected_model.clone());
        let setup = match routed {
            Some(decision) => {
                // When language routing picked a multilingual model that has
                // its own native language detection (e.g. Qwen3-ASR or Whisper)
                // and serves 2+ of the user's spoken languages, let the model
                // use native detection unless the user explicitly forced Always
                // mode. That prevents a brief ECAPA-TDNN mis-guess from locking
                // mixed Arabic–English speech into English-only decoding.
                let routing = crate::language_routing::Routing::from_settings(&settings);
                let downloaded = |id: &str| self.is_downloaded(id);
                let supports = |id: &str, lang: &str| self.model_supports(id, lang);
                let langs_on_active = settings
                    .spoken_languages
                    .iter()
                    .filter(|lang| {
                        routing.model_for_with_support(lang, &downloaded, &supports) == active_model
                    })
                    .count();
                let effective_decision = if info.capabilities.supports_language_detect
                    && settings.language_detection != crate::settings::LanguageDetectionMode::Always
                    && langs_on_active >= 2
                {
                    LanguageDecision {
                        language: None,
                        source: LanguageSource::Model,
                    }
                } else {
                    decision
                };
                run_setup(&info, &settings, &active_model, effective_decision)
            }
            None => {
                let plan = self.language_plan(&settings, &active_model, &info);
                self.setup_for(&info, &settings, &plan, audio)
            }
        };
        Ok(BatchContext {
            info,
            settings,
            active_model,
            setup,
        })
    }

    /// How a transcription on `model_id` picks its language, decided before
    /// any audio. Computed fresh each time and never written back to
    /// settings, so the persisted intent survives switching models and back.
    fn language_plan(&self, settings: &AppSettings, model_id: &str, info: &LoadedInfo) -> Plan {
        let model = self.model_manager.get_model_info(model_id);
        crate::language_detection::plan_for(
            settings,
            model.as_ref(),
            info.capabilities.supports_streaming,
        )
    }

    /// Resolves `plan` with the transcription's `audio` into the run setup
    /// every run of it uses. Detection runs only for a detect plan.
    fn setup_for(
        &self,
        info: &LoadedInfo,
        settings: &AppSettings,
        plan: &Plan,
        audio: &[f32],
    ) -> RunSetup {
        // No VAD pass when the detector isn't there to use the speech.
        let speech = if !plan.detects() {
            Some(Vec::new())
        } else if self.model_manager.language_detector_path().is_some() {
            Some(self.detection_speech(settings, audio))
        } else {
            None
        };
        let language = plan.decide(speech.as_deref(), |speech, allowed| {
            let path = self
                .model_manager
                .language_detector_path()
                .ok_or(IdentifyError::Missing)?;
            let recent = self.recent_label(plan);
            self.identify_surely(&path, settings, audio, speech, allowed, recent.as_deref())
                .map_err(IdentifyError::Failed)
        });
        let language = self.recall_language(plan, language);
        info!(
            "Transcription language: {} ({:?})",
            language.intent(),
            language.source
        );
        let current = self.get_current_model();
        let active_model = current.as_deref().unwrap_or(&settings.selected_model);
        run_setup(info, settings, active_model, language)
    }

    /// Runs the detector on `speech` (the first window of the take). When it
    /// can't tell the languages apart (the top two too close) and the take
    /// has more speech, it listens again to up to three times as much: a
    /// longer stretch is far more reliable than a coin flip on a few words.
    fn identify_surely(
        &self,
        path: &std::path::Path,
        settings: &AppSettings,
        audio: &[f32],
        speech: &[f32],
        allowed: &[String],
        recent: Option<&str>,
    ) -> Result<crate::language_detection::Identified> {
        let first = self.language_detector.identify(path, speech, allowed)?;
        let window = settings.language_detection_window_samples();
        if !is_unsure(&first) {
            return Ok(first);
        }
        if speech.len() < window {
            return Ok(lean_on_recent(first, speech.len(), recent));
        }
        let longer = create_smoothed_detector(settings.vad_backend, &self.app_handle)
            .and_then(|mut vad| speech_head(&mut vad, audio, window * 3))
            .unwrap_or_default();
        if longer.len() <= speech.len() {
            return Ok(first);
        }
        info!(
            "Language detection unsure on {:.1} s; listening to {:.1} s",
            speech.len() as f32 / 16_000.0,
            longer.len() as f32 / 16_000.0
        );
        match self.language_detector.identify(path, &longer, allowed) {
            Ok(second) => Ok(lean_on_recent(second, longer.len(), recent)),
            Err(e) => {
                warn!("Language detection on more speech failed: {e:#}");
                Ok(first)
            }
        }
    }

    /// Remembers a confident detection, and swaps a fallback to the first
    /// preferred language for the language detected last, when that is one
    /// of the plan's languages.
    /// The detector's label for the language detected last, if this plan
    /// can still pick it.
    fn recent_label(&self, plan: &Plan) -> Option<String> {
        let Plan::Detect {
            languages, allowed, ..
        } = plan
        else {
            return None;
        };
        let last = self
            .last_detected_language
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()?;
        let i = languages.iter().position(|l| *l == last)?;
        allowed.get(i).cloned()
    }

    fn recall_language(&self, plan: &Plan, decision: LanguageDecision) -> LanguageDecision {
        let Plan::Detect {
            languages,
            fallback: crate::language_detection::DetectFallback::FirstLanguage,
            ..
        } = plan
        else {
            return decision;
        };
        let mut last = self
            .last_detected_language
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        match decision.source {
            LanguageSource::Detected => {
                *last = decision.language.clone();
                decision
            }
            LanguageSource::Fallback => match last.as_ref().filter(|l| languages.contains(l)) {
                Some(recent) => {
                    info!("Language detection couldn't decide; using '{recent}', detected last");
                    LanguageDecision {
                        language: Some(recent.clone()),
                        source: LanguageSource::Fallback,
                    }
                }
                None => decision,
            },
            _ => decision,
        }
    }

    /// Where a take switches language, on a model that serves both: the
    /// take's runs of one language, cut in pauses. `None` keeps one language
    /// for the whole take (one language heard, too little speech to tell, a
    /// language the person picked, or the model detects it itself).
    fn language_runs(
        &self,
        mark: CancelMark,
        settings: &AppSettings,
        info: &LoadedInfo,
        active_model: &str,
        setup: &RunSetup,
        audio: &[f32],
    ) -> Option<Vec<(std::ops::Range<usize>, String)>> {
        if !matches!(
            setup.language.source,
            LanguageSource::Detected | LanguageSource::Fallback
        ) || setup.output_was_translated
        {
            return None;
        }
        let Plan::Detect {
            languages, allowed, ..
        } = self.language_plan(settings, active_model, info)
        else {
            return None;
        };
        self.detected_runs(
            mark,
            settings,
            &languages,
            &allowed,
            setup.language.language.clone(),
            audio,
            || {},
        )
    }

    /// The take's runs of one language as the detector hears them. `base` is
    /// the whole take's language, which a run needs a clear win to leave.
    fn detected_runs(
        &self,
        mark: CancelMark,
        settings: &AppSettings,
        languages: &[String],
        allowed: &[String],
        base: Option<String>,
        audio: &[f32],
        on_switch: impl FnOnce(),
    ) -> Option<Vec<(std::ops::Range<usize>, String)>> {
        use crate::language_detection::{runs, UNSURE_RATIO};
        let detector = self.model_manager.language_detector_path()?;
        let mut scorer = create_detector(settings.vad_backend, &self.app_handle)
            .inspect_err(|e| warn!("Mixed-language check: VAD failed to load: {e:#}"))
            .ok()?;
        let segments = chunking::clip_speech_segments(scorer.as_mut(), audio)
            .inspect_err(|e| warn!("Mixed-language check: VAD failed: {e:#}"))
            .ok()?;
        let speech: usize = segments.iter().map(|s| s.len()).sum();
        if speech < runs::MIN_SPLIT_SPEECH_SAMPLES {
            return None;
        }
        if self.language_detector.is_fast() {
            let hear = |part: &[f32]| {
                if self.engine.cancelled_since(mark) {
                    return None;
                }
                let heard = self.language_detector.identify(&detector, part, allowed);
                let heard = heard
                    .inspect_err(|e| debug!("Mixed-language check: detection failed: {e:#}"))
                    .ok()?;
                let named = heard.candidates.into_iter().filter_map(|(label, p)| {
                    let at = allowed.iter().position(|a| *a == label)?;
                    Some((languages.get(at)?.clone(), p))
                });
                Some(named.collect())
            };
            let runs = crate::language_detection::switches::find(audio, &segments, hear, on_switch);
            return logged_runs(runs);
        }
        let pieces = runs::pieces(&segments);
        if pieces.len() < 2 {
            return None;
        }
        let mut detected: Vec<Option<String>> = Vec::with_capacity(pieces.len());
        let started = Instant::now();
        let patience = mixed_check_patience(audio.len());
        for piece in &pieces {
            // The words are written by now: a computer too busy for this
            // check must not keep them waiting.
            if started.elapsed() > patience {
                warn!(
                    "Mixed-language check: stopped after {:.1} s, the computer is busy",
                    started.elapsed().as_secs_f32()
                );
                return None;
            }
            // Esc while checking: stop here, the decode notices the cancel.
            if self.engine.cancelled_since(mark) {
                return None;
            }
            // The head of a piece is enough to tell its language, and keeps
            // a long take's check cheap.
            let end = piece.end.min(piece.start + PIECE_LISTEN_SAMPLES);
            let identified =
                match self
                    .language_detector
                    .identify(&detector, &audio[piece.start..end], allowed)
                {
                    Ok(identified) => identified,
                    Err(e) => {
                        // One failure means the detector is unusable this take.
                        debug!("Mixed-language check: detection failed: {e:#}");
                        return None;
                    }
                };
            debug!(
                "Mixed-language check: {:.1}–{:.1} s: {:?}, allowed mass {:.2}",
                piece.start as f32 / 16_000.0,
                piece.end as f32 / 16_000.0,
                identified.candidates,
                identified.allowed_mass
            );
            let mut ranked = identified.candidates.iter();
            let language = ranked.next().and_then(|(label, p)| {
                let language = allowed
                    .iter()
                    .position(|a| a == label)
                    .and_then(|i| languages.get(i).cloned())?;
                // Leaving the take's language needs a clear win: a wrong
                // switch turns the words into the other language.
                let ratio = if base.as_ref() == Some(&language) {
                    UNSURE_RATIO
                } else {
                    SWITCH_RATIO
                };
                match ranked.next() {
                    Some((_, second)) if *p < ratio * second => None,
                    _ => Some(language),
                }
            });
            detected.push(language);
        }
        logged_runs(runs::runs(&pieces, &detected, audio.len(), base.as_deref()))
    }

    /// Decodes each run of a mixed-language take in its own language. The
    /// setup returned is the longest run's.
    fn decode_runs(
        &self,
        mark: CancelMark,
        info: &LoadedInfo,
        settings: &AppSettings,
        active_model: &str,
        runs: Vec<(std::ops::Range<usize>, String)>,
        audio: &[f32],
    ) -> Result<(Vec<Transcript>, RunSetup), EngineError> {
        let mut transcripts = Vec::new();
        let mut longest: Option<(usize, RunSetup)> = None;
        for (range, language) in runs {
            let setup = run_setup(
                info,
                settings,
                active_model,
                LanguageDecision {
                    language: Some(language),
                    source: LanguageSource::Detected,
                },
            );
            let len = range.len();
            let pcm = audio[range].to_vec();
            let (mut decoded, setup) =
                match batch_decode(ModelTraits::of(info), settings.long_form_chunking) {
                    BatchDecode::Chunked => ChunkedDecode::decode_clip(
                        self,
                        mark,
                        ChunkSetup::Ready(Box::new(setup)),
                        pcm,
                        active_model,
                        settings.vad_backend,
                    )?,
                    BatchDecode::Whole => {
                        let transcript =
                            self.run_batch(mark, pcm, &setup.run_options, active_model)?;
                        (vec![transcript], setup)
                    }
                };
            transcripts.append(&mut decoded);
            if longest.as_ref().is_none_or(|(most, _)| len > *most) {
                longest = Some((len, setup));
            }
        }
        let (_, setup) = longest.expect("at least two runs");
        Ok((transcripts, setup))
    }

    /// The first window of speech in `audio`: silence is always cut out by
    /// VAD first, whatever `vad_enabled` says, so the window is all speech.
    fn detection_speech(&self, settings: &AppSettings, audio: &[f32]) -> Vec<f32> {
        create_smoothed_detector(settings.vad_backend, &self.app_handle)
            .and_then(|mut vad| {
                speech_head(
                    &mut vad,
                    audio,
                    settings.language_detection_window_samples(),
                )
            })
            .unwrap_or_else(|e| {
                warn!("Language detection: VAD failed: {e:#}");
                Vec::new()
            })
    }

    fn transcribe_cpp(
        &self,
        mark: CancelMark,
        batch: BatchContext,
        audio: Vec<f32>,
    ) -> Result<RunOutcome> {
        let BatchContext {
            info,
            settings,
            active_model,
            setup,
        } = batch;
        // The model chose the language itself: keep the audio, in case it
        // chose one the person doesn't speak and the take must run again.
        let retry_audio = (setup.language.language.is_none()
            && !settings.spoken_languages.is_empty())
        .then(|| audio.clone());
        std::thread::scope(|scope| {
            let parts = retry_audio.as_deref().map(|audio| {
                let (info, settings) = (&info, &settings);
                let (tell, told) = std::sync::mpsc::channel();
                scope.spawn(move || {
                    let switching = tell.clone();
                    let on_switch = move || drop(switching.send(Heard::Switching));
                    let runs = self.heard_parts(mark, info, settings, audio, on_switch);
                    tell.send(Heard::Parts(runs))
                });
                told
            });
            // A take that switches goes straight to its parts, when that is
            // known in no time.
            let mut early = None;
            if let (Some(told), Some(audio)) = (&parts, retry_audio.as_deref()) {
                if self.language_detector.is_fast() && !setup.output_was_translated {
                    early = parts_in_time(told, audio.len());
                }
                if let Some(Some(runs)) = &early {
                    let options = setup.run_options.clone();
                    let found = self
                        .part_by_part(
                            mark,
                            &info,
                            &settings,
                            &active_model,
                            runs.clone(),
                            audio,
                            &options,
                        )
                        .map_err(engine_error)?;
                    if let Some((text, language)) = found {
                        return Ok(RunOutcome {
                            setup,
                            text,
                            model_detected_language: language,
                            mixed: true,
                        });
                    }
                }
            }
            // `mark` covers every chunk, so a cancel between two stops the rest.
            // A failed chunk fails the whole transcription.
            let runs = self.language_runs(mark, &settings, &info, &active_model, &setup, &audio);
            let (transcripts, setup) = if let Some(runs) = runs {
                self.decode_runs(mark, &info, &settings, &active_model, runs, &audio)
                    .map_err(engine_error)?
            } else {
                match batch_decode(ModelTraits::of(&info), settings.long_form_chunking) {
                    BatchDecode::Chunked => ChunkedDecode::decode_clip(
                        self,
                        mark,
                        ChunkSetup::Ready(Box::new(setup)),
                        audio,
                        &active_model,
                        settings.vad_backend,
                    )
                    .map_err(engine_error)?,
                    BatchDecode::Whole => {
                        let transcript = self
                            .run_batch(mark, audio, &setup.run_options, &active_model)
                            .map_err(engine_error)?;
                        (vec![transcript], setup)
                    }
                }
            };
            let (text, mut model_detected_language) = join_chunks(transcripts);
            // Chinese sentences sometimes come out right and called English.
            if retry_audio.is_some() {
                if let Some(language) = model_detected_language
                    .as_deref()
                    .filter(|said| *said == "en")
                    .and_then(|said| {
                        language_in_other_script(said, &text, &settings.spoken_languages)
                    })
                {
                    info!("Said to be {model_detected_language:?}, written in '{language}'");
                    model_detected_language = Some(language);
                }
            }
            // Heard in a language they don't speak (Arabic as Persian, Russian as
            // Macedonian, a short "شكرا" as Hindi): run once more in theirs.
            let misheard = retry_audio.as_deref().and_then(|audio| {
                self.their_language(
                    &settings,
                    &info,
                    model_detected_language.as_deref(),
                    &text,
                    audio,
                )
            });
            if let (Some(pcm), Some(language)) = (retry_audio.clone(), misheard) {
                info!(
                "The model heard {:?}, which isn't one of the spoken languages; running again in '{language}'",
                model_detected_language
            );
                let forced = run_setup(
                    &info,
                    &settings,
                    &active_model,
                    LanguageDecision {
                        language: Some(language),
                        source: LanguageSource::Fallback,
                    },
                );
                let redo = match batch_decode(ModelTraits::of(&info), settings.long_form_chunking) {
                    BatchDecode::Chunked => ChunkedDecode::decode_clip(
                        self,
                        mark,
                        ChunkSetup::Ready(Box::new(forced)),
                        pcm,
                        &active_model,
                        settings.vad_backend,
                    ),
                    BatchDecode::Whole => self
                        .run_batch(mark, pcm, &forced.run_options, &active_model)
                        .map(|t| (vec![t], forced)),
                };
                match redo {
                    Ok((transcripts, setup)) => {
                        let (text, model_detected_language) = join_chunks(transcripts);
                        return Ok(RunOutcome {
                            setup,
                            text,
                            model_detected_language,
                            mixed: false,
                        });
                    }
                    Err(EngineError::Cancelled) => {
                        return Err(engine_error(EngineError::Cancelled))
                    }
                    Err(e) => warn!(
                    "Running again in the spoken language failed ({e}); keeping the first result"
                ),
                }
            }
            let outcome = RunOutcome {
                setup,
                text,
                model_detected_language,
                mixed: false,
            };
            match retry_audio.as_deref() {
                Some(audio) => {
                    let parts = match (early, parts) {
                        // Known, and tried already.
                        (Some(_), _) => None,
                        (None, told) => told.and_then(|t| parts_at_last(&t)),
                    };
                    self.confirm_mixed(mark, &info, &settings, &active_model, outcome, parts, audio)
                        .map_err(engine_error)
                }
                None => Ok(outcome),
            }
        })
    }

    /// The spoken language to run again in, when the model reported one the
    /// person doesn't speak.
    fn their_language(
        &self,
        settings: &AppSettings,
        info: &LoadedInfo,
        detected: Option<&str>,
        text: &str,
        audio: &[f32],
    ) -> Option<String> {
        let short = audio.len() < SHORT_TAKE_SAMPLES;
        let mut speech = None;
        let wordless = text.trim().is_empty();
        let candidates = if short && wordless {
            // Speech, and not a word: the model can give up on a phrase it
            // writes well once it is told the language.
            let heard = speech.insert(self.detection_speech(settings, audio));
            if heard.len() < WORDLESS_SPEECH_SAMPLES {
                return None;
            }
            let key = crate::language_routing::language_key;
            let known = &info.capabilities.languages;
            let spoken = settings.spoken_languages.iter().map(|l| key(l));
            spoken
                .filter(|l| known.is_empty() || known.iter().any(|m| key(m) == *l))
                .collect()
        } else {
            unspoken_candidates(
                detected,
                text,
                &settings.spoken_languages,
                &info.capabilities.languages,
                short,
            )
        };
        if candidates.len() < 2 {
            return candidates.into_iter().next();
        }
        // More than one fits: the detector picks between them.
        let (languages, allowed): (Vec<String>, Vec<String>) =
            detectable_languages(&candidates).into_iter().unzip();
        let picked = self
            .model_manager
            .language_detector_path()
            .and_then(|path| {
                let speech = speech.unwrap_or_else(|| self.detection_speech(settings, audio));
                self.language_detector
                    .identify(&path, &speech, &allowed)
                    .inspect_err(|e| debug!("Couldn't pick a spoken language: {e:#}"))
                    .ok()
            });
        let picked = picked?;
        // No words and no telling the language: nothing it is.
        if wordless && is_unsure(&picked) {
            return None;
        }
        let named: Vec<(&str, f32)> = picked
            .candidates
            .iter()
            .filter_map(|(label, p)| {
                let at = allowed.iter().position(|a| a == label)?;
                Some((languages.get(at)?.as_str(), *p))
            })
            .collect();
        pick_misheard(&named, script_of_text(text)).map(str::to_string)
    }

    /// One batch run of a transcription that began at `mark`, so a cancel
    /// since then stops it. Keeps the idle watcher from unloading the model
    /// between the runs of a chunked transcription.
    fn run_batch(
        &self,
        mark: CancelMark,
        pcm: Vec<f32>,
        run_options: &RunOptions,
        active_model: &str,
    ) -> Result<Transcript, EngineError> {
        self.touch_activity();
        self.engine
            .transcribe_since(mark, pcm, run_options.clone())
            .inspect_err(|e| {
                if !matches!(e, EngineError::Cancelled) {
                    self.forget_model_if_engine_dropped(active_model, &e.to_string());
                }
            })
            .map(|mut transcript| {
                if echoes_vocabulary(&transcript.text, &run_options.vocabulary) {
                    info!("The model returned the custom words, not speech; dropping them");
                    transcript.text.clear();
                }
                if echoes_prompt(&transcript.text, run_options.prompt.as_deref()) {
                    info!("The model returned the dialect hint, not speech; dropping it");
                    transcript.text.clear();
                }
                transcript
            })
    }
}

/// What a batch transcription runs with, read once before its first run.
struct BatchContext {
    info: LoadedInfo,
    settings: AppSettings,
    active_model: String,
    setup: RunSetup,
}

/// A finished transcription.
pub struct Transcription {
    pub text: String,
    /// The language it ran in and how that was chosen; `None` when there was
    /// no audio to run.
    pub language: Option<LanguageDecision>,
}

/// What one transcription decoded (live or in batch), with how its runs were
/// set up, which post-processing needs to know.
struct RunOutcome {
    setup: RunSetup,
    text: String,
    /// The language the model itself detected, if it reported one.
    model_detected_language: Option<String>,
    /// Two languages were heard in it, each written in its own.
    mixed: bool,
}

/// One transcription's final text: its output language resolved, then
/// post-processed.
fn finish_text(outcome: RunOutcome, settings: &AppSettings) -> String {
    let RunOutcome {
        setup,
        text,
        model_detected_language,
        mixed: _,
    } = outcome;
    let text = without_loops(&without_noise_tags(&text));
    let output_language = setup.output_language(settings, model_detected_language);
    debug!("Output language evidence: {:?}", output_language);
    // Skip fuzzy correction if the model already got the custom words.
    post_process_transcription_text(
        text,
        settings,
        setup.custom_words_prompted(),
        &output_language,
        &setup.languages,
    )
}

/// How every run of one transcription (each chunk, or a whole clip) is
/// configured on the loaded model, and what post-processing needs to know.
struct RunSetup {
    run_options: RunOptions,
    /// The language every run uses, and how it was chosen.
    language: LanguageDecision,
    languages: Vec<String>,
    applied_language_hint: Option<String>,
    output_was_translated: bool,
}

impl RunSetup {
    /// Custom words went to the model as vocabulary; skip fuzzy correction.
    fn custom_words_prompted(&self) -> bool {
        !self.run_options.vocabulary.is_empty()
    }

    /// The language the runs were in. When the model decided, the language
    /// it reported (if any).
    fn spoken_language(&self, model_detected_language: Option<&str>) -> LanguageDecision {
        let mut decision = self.language.clone();
        if decision.language.is_none() {
            decision.language = model_detected_language
                .filter(|language| !language.is_empty() && *language != "auto")
                .map(str::to_string);
        }
        decision
    }

    /// What the output language is known to be, given the model's own
    /// detection when it reported one.
    fn output_language(
        &self,
        settings: &AppSettings,
        model_detected_language: Option<String>,
    ) -> OutputLanguageEvidence {
        with_model_detected_language(
            resolve_output_language_evidence(
                settings,
                self.applied_language_hint.as_deref(),
                self.language.source == LanguageSource::Detected,
                &self.languages,
                self.output_was_translated,
            ),
            model_detected_language,
        )
    }
}

/// The loaded model's live capabilities (cheap GGUF-metadata reads) are the
/// source of truth, not the ModelManager copy; translate is gated on what the
/// model advertises.
fn run_setup(
    info: &LoadedInfo,
    settings: &AppSettings,
    active_model: &str,
    language: LanguageDecision,
) -> RunSetup {
    let model_supports_translate = info.capabilities.supports_translate;
    let languages = info.capabilities.languages.clone();
    debug!(
        "transcribe-cpp model '{}' on '{}': initial_prompt={}, vocabulary={}, translate={}, languages={:?}",
        active_model,
        info.backend,
        info.supports_initial_prompt,
        info.supports_vocabulary,
        model_supports_translate,
        languages
    );

    let run_plan = transcribe_cpp_run_plan(
        into_english(
            settings.translate_to_english,
            crate::kalima_shortcuts::translating_this_recording(),
        ),
        language.intent(),
        &languages,
        model_supports_translate,
    );
    let output_was_translated = run_plan.target_language.as_deref() == Some("en");
    let applied_language_hint = run_plan.language.clone();
    if applied_language_hint.is_none()
        && matches!(
            language.source,
            LanguageSource::Detected | LanguageSource::Fallback
        )
    {
        if let Some(chosen) = &language.language {
            warn!(
                "Language '{}' isn't one the loaded model advertises ({:?}); it runs without a language",
                chosen, languages
            );
        }
    }
    // The model wasn't told a language, so record what it reports instead.
    let language = if applied_language_hint.is_none() && language.language.is_some() {
        LanguageDecision {
            language: None,
            source: LanguageSource::Model,
        }
    } else {
        language
    };

    let hint_language = run_plan.language.as_deref().or_else(|| {
        if let [language] = settings.spoken_languages.as_slice() {
            Some(language.as_str())
        } else {
            None
        }
    });
    let hint = crate::language_routing::prompt_for(settings, hint_language);
    let prompt = if info.supports_initial_prompt {
        hint.clone()
    } else {
        None
    };
    let mut vocabulary = vocabulary_for_model(info.supports_vocabulary, &settings.custom_words);
    if !info.supports_initial_prompt && info.supports_vocabulary {
        if let Some(hint) = hint {
            vocabulary.push(hint);
        }
    }
    let run_options = RunOptions {
        task: run_plan.task,
        language: run_plan.language,
        target_language: run_plan.target_language,
        vocabulary,
        prompt,
        ..Default::default()
    };

    debug!(
        "transcribe-cpp run: task={:?}, language={:?}, vocabulary_terms={}",
        run_options.task,
        run_options.language,
        run_options.vocabulary.len()
    );

    RunSetup {
        run_options,
        language,
        languages,
        applied_language_hint,
        output_was_translated,
    }
}

/// A batch run's error: a cancel stays recognisable as one.
fn engine_error(e: EngineError) -> anyhow::Error {
    match e {
        EngineError::Cancelled => EngineError::Cancelled.into(),
        e => anyhow::anyhow!("transcribe-cpp transcription failed: {}", e),
    }
}

/// One transcription's text from its chunks, in order, and the model's
/// detected language (Whisper's audio-based LID, auto mode only; `None` when a
/// language hint was passed). Chunks that disagree leave it unknown. A single
/// transcript passes through untouched.
/// The writing system a language or a text is in, for telling a misheard
/// language from the one that was spoken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Script {
    Latin,
    Arabic,
    Cyrillic,
    Han,
    Kana,
    Hangul,
    Devanagari,
    Hebrew,
    Greek,
    Thai,
    Other,
}

fn script_of_language(code: &str) -> Script {
    match crate::language_routing::language_key(code).as_str() {
        "ar" | "fa" | "ur" | "ps" | "ug" | "sd" | "ckb" | "ku" => Script::Arabic,
        "ru" | "uk" | "be" | "bg" | "sr" | "mk" | "kk" | "ky" | "tg" | "mn" | "tt" | "ba" => {
            Script::Cyrillic
        }
        "zh" | "yue" => Script::Han,
        "ja" => Script::Kana,
        "ko" => Script::Hangul,
        "hi" | "mr" | "ne" | "sa" => Script::Devanagari,
        "he" | "yi" => Script::Hebrew,
        "el" => Script::Greek,
        "th" => Script::Thai,
        "am" | "bn" | "gu" | "pa" | "ta" | "te" | "kn" | "ml" | "si" | "my" | "km" | "lo"
        | "ka" | "hy" => Script::Other,
        _ => Script::Latin,
    }
}

/// The script most of a text's letters are in.
fn script_of_text(text: &str) -> Option<Script> {
    let mut counts: Vec<(Script, usize)> = vec![];
    let mut kana = false;
    for c in text.chars().filter(|c| c.is_alphabetic()) {
        let script = match c as u32 {
            0..=0x024F | 0x1E00..=0x1EFF => Script::Latin,
            0x0600..=0x06FF
            | 0x0750..=0x077F
            | 0x08A0..=0x08FF
            | 0xFB50..=0xFDFF
            | 0xFE70..=0xFEFF => Script::Arabic,
            0x0400..=0x04FF => Script::Cyrillic,
            0x3040..=0x30FF => {
                kana = true;
                Script::Kana
            }
            0x4E00..=0x9FFF | 0x3400..=0x4DBF => Script::Han,
            0xAC00..=0xD7AF | 0x1100..=0x11FF => Script::Hangul,
            0x0900..=0x097F => Script::Devanagari,
            0x0590..=0x05FF => Script::Hebrew,
            0x0370..=0x03FF => Script::Greek,
            0x0E00..=0x0E7F => Script::Thai,
            _ => Script::Other,
        };
        match counts.iter_mut().find(|(s, _)| *s == script) {
            Some((_, n)) => *n += 1,
            None => counts.push((script, 1)),
        }
    }
    let best = counts.into_iter().max_by_key(|(_, n)| *n)?.0;
    // Japanese writes kanji among its kana.
    Some(if best == Script::Han && kana {
        Script::Kana
    } else {
        best
    })
}

/// Each of `languages` the detector knows, with its label there. One it
/// doesn't know never stops it telling the others apart.
fn detectable_languages(languages: &[String]) -> Vec<(String, String)> {
    let labels = crate::catalog::LANGUAGE_DETECTOR
        .as_ref()
        .map(|d| d.labels.as_slice())
        .unwrap_or_default();
    languages
        .iter()
        .filter_map(|language| {
            crate::language_detection::policy::detector_label(labels, language)
                .map(|label| (language.clone(), label))
        })
        .collect()
}

/// Shorter takes than this carry too few words for a model to name their
/// language reliably among a hundred.
const SHORT_TAKE_SAMPLES: usize = 16_000 * 5;

/// Less speech than this can honestly come out as no words.
const WORDLESS_SPEECH_SAMPLES: usize = 16_000 / 2;
/// Longer takes than this are decoded in pieces, the first of which says the
/// language.
const WHOLE_BY_EAR_SAMPLES: usize = 16_000 * 30;

/// How long the frames at least `sure` of speech last together.
fn voiced_ms(probabilities: &[f32], frame_samples: usize, sure: f32) -> usize {
    probabilities.iter().filter(|p| **p >= sure).count() * frame_samples / 16
}

/// Two frames of certain speech, or a little more of likely speech (a
/// whisper, a far microphone). The shortest "da" has over 350 ms of the
/// first; fans, typing and breathing have none of either.
fn speech_heard(probabilities: &[f32], frame_samples: usize) -> bool {
    voiced_ms(probabilities, frame_samples, 0.5) >= 60
        || voiced_ms(probabilities, frame_samples, 0.3) >= 160
}

/// The spoken language whose script `text` is written in, when that isn't
/// the script of the language it was transcribed in: an Arabic model writes
/// English words in Latin letters.
fn language_in_other_script(ran_in: &str, text: &str, spoken: &[String]) -> Option<String> {
    let ran = script_of_language(ran_in);
    let written = script_of_text(text)?;
    let letters = text.chars().filter(|c| c.is_alphabetic());
    let (mut all, mut own) = (0usize, 0usize);
    for c in letters {
        all += 1;
        own += usize::from(script_of_text(&c.to_string()) == Some(ran));
    }
    // A name or a brand in the sentence is no switch: nearly all of it is.
    if written == ran || written == Script::Other || own * 5 > all || all < 4 {
        return None;
    }
    spoken
        .iter()
        .find(|l| script_of_language(l) == written)
        .cloned()
}

/// Removes what speech models write for a sound that isn't speech: Cohere's
/// `@@@` tags and bracketed notes such as [BLANK_AUDIO], (music) or ♪.
fn without_noise_tags(text: &str) -> String {
    static TAGS: once_cell::sync::Lazy<regex::Regex> = once_cell::sync::Lazy::new(|| {
        regex::Regex::new(
            r"(?ix) @@@ [\p{L}\p{M}_]* | [♪♫]+
            | [\[(*] \s* (?: blank[_\s]audio | silence | (?:background\s+)?(?:noise|music)(?:\s+playing)?
                | music | applause | laughter | laughs | inaudible | no\s+(?:speech|audio) | coughs?(?:ing)?
                | sighs? | breathing | typing | clicking | موسيقى | ضوضاء | صمت | музыка | тишина | шум ) \s* [\])*]",
        )
        .expect("a valid pattern")
    });
    if !TAGS.is_match(text) {
        return text.to_string();
    }
    TAGS.replace_all(text, " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A speech model that loses its place writes the same words over and over.
/// Keeps one of a phrase said four times in a row, or a word said eight
/// times. People don't, and "no, no, no" is well short of it.
fn without_loops(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let bare: Vec<String> = words
        .iter()
        .map(|w| {
            w.chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect()
        })
        .collect();
    let mut kept: Vec<&str> = Vec::with_capacity(words.len());
    let (mut at, mut looped) = (0, false);
    while at < words.len() {
        let mut step = 1;
        for size in 1..=12usize.min((words.len() - at) / 4) {
            let phrase = &bare[at..at + size];
            if phrase.iter().all(String::is_empty) {
                continue;
            }
            let times = bare[at..]
                .chunks_exact(size)
                .take_while(|next| *next == phrase)
                .count();
            if times >= if size == 1 { 8 } else { 4 } {
                kept.extend(&words[at..at + size]);
                step = size * times;
                looped = true;
                break;
            }
        }
        if step == 1 {
            kept.push(words[at]);
        }
        at += step;
    }
    if looped {
        info!("The model repeated itself; kept one of each");
        kept.join(" ")
    } else {
        text.to_string()
    }
}

/// The languages to run again in when the model reported `detected`, which
/// the person doesn't speak: the one of theirs its words look like, or (on a
/// short take) all of theirs, those written in the script the words came out
/// in first. The script alone can't settle it: a short Russian phrase heard
/// as Portuguese comes out translated, in Latin letters. Empty when the
/// language is theirs, or they may really have spoken it: a long take in a
/// Latin-script language they didn't list is left alone.
fn unspoken_candidates(
    detected: Option<&str>,
    text: &str,
    spoken: &[String],
    model_languages: &[String],
    short: bool,
) -> Vec<String> {
    if let Some(one) = misheard_language(detected, text, spoken, model_languages) {
        return vec![one];
    }
    let key = crate::language_routing::language_key;
    let Some(detected) = detected.map(|d| key(d.trim())) else {
        return Vec::new();
    };
    if !short
        || detected.is_empty()
        || detected == "auto"
        || text.trim().is_empty()
        || spoken.iter().any(|l| key(l) == detected)
    {
        return Vec::new();
    }
    let theirs: Vec<String> = spoken
        .iter()
        .map(|l| key(l))
        .filter(|l| model_languages.is_empty() || model_languages.iter().any(|m| key(m) == *l))
        .collect();
    let script = script_of_text(text).unwrap_or_else(|| script_of_language(&detected));
    let (mut likely, others): (Vec<String>, Vec<String>) = theirs
        .into_iter()
        .partition(|l| script_of_language(l) == script);
    likely.extend(others);
    likely
}

/// The likeliest of `named` (language and likelihood, likeliest first), but
/// one written in the script the words came out in unless another is a clear
/// win: the detector takes a strong accent for a language.
fn pick_misheard<'a>(named: &[(&'a str, f32)], script: Option<Script>) -> Option<&'a str> {
    let (likeliest, most) = *named.first()?;
    let fits = script.and_then(|script| {
        let mut fitting = named.iter();
        fitting.find(|(language, _)| script_of_language(language) == script)
    });
    match fits {
        Some((language, p)) if most < SWITCH_RATIO * p => Some(language),
        _ => Some(likeliest),
    }
}

/// When the model reported a language the person doesn't speak, the spoken
/// language to run again in: the first of theirs, that the model hears,
/// written in the script the words came out in. `None` when the language is
/// theirs, or no language of theirs fits (they may really have switched).
fn misheard_language(
    detected: Option<&str>,
    text: &str,
    spoken: &[String],
    model_languages: &[String],
) -> Option<String> {
    let detected = crate::language_routing::language_key(detected?.trim());
    if detected.is_empty() || detected == "auto" || text.trim().is_empty() {
        return None;
    }
    let key = crate::language_routing::language_key;
    if spoken.iter().any(|l| key(l) == detected) {
        return None;
    }
    let script = script_of_text(text).unwrap_or_else(|| script_of_language(&detected));
    // Latin-script languages are told apart well, and someone may speak one
    // they didn't list: only look-alikes in another script are run again
    // (Arabic heard as Persian or Urdu, Russian as Ukrainian or Macedonian).
    if matches!(script, Script::Latin | Script::Other) {
        return None;
    }
    spoken
        .iter()
        .map(|l| key(l))
        .filter(|l| model_languages.is_empty() || model_languages.iter().any(|m| key(m) == *l))
        .find(|l| script_of_language(l) == script)
}

fn join_chunks(transcripts: Vec<Transcript>) -> (String, Option<String>) {
    let language = agreed_language(&transcripts);
    let text = match <[Transcript; 1]>::try_from(transcripts) {
        Ok([one]) => one.text,
        Err(many) => {
            chunking::join_transcripts(&many.iter().map(|t| t.text.as_str()).collect::<Vec<_>>())
        }
    };
    (text, language)
}

/// The language every chunk's model reported, if they all agree.
fn agreed_language(transcripts: &[Transcript]) -> Option<String> {
    let mut detected = transcripts.iter().map(|t| t.language.clone());
    detected
        .next()
        .flatten()
        .filter(|first| detected.all(|language| language.as_ref() == Some(first)))
}

fn emit_stream_text(app_handle: &AppHandle, committed: &str, tentative: &str) {
    let _ = StreamTextEvent {
        committed: committed.to_string(),
        tentative: tentative.to_string(),
    }
    .emit(app_handle);
}

fn lock_perf(perf: &Mutex<StreamPerf>) -> MutexGuard<'_, StreamPerf> {
    perf.lock().unwrap_or_else(|e| e.into_inner())
}

struct StreamPerf {
    feed_count: u64,
    emit_count: u64,
    streamed_samples: u64,
    stream_compute_elapsed: Duration,
    last_log: Instant,
    latest_revision: i32,
    latest_input_received_ms: i64,
    latest_audio_committed_ms: i64,
    latest_buffered_ms: i64,
}

impl StreamPerf {
    fn new() -> Self {
        Self {
            feed_count: 0,
            emit_count: 0,
            streamed_samples: 0,
            stream_compute_elapsed: Duration::ZERO,
            last_log: Instant::now(),
            latest_revision: 0,
            latest_input_received_ms: 0,
            latest_audio_committed_ms: 0,
            latest_buffered_ms: 0,
        }
    }

    fn record_feed(&mut self, samples: usize) {
        self.feed_count += 1;
        self.streamed_samples += samples as u64;
    }

    fn record_compute(&mut self, elapsed: Duration) {
        self.stream_compute_elapsed += elapsed;
    }

    fn record_update(&mut self, update: &transcribe_cpp::StreamUpdate) {
        self.latest_revision = update.revision;
        self.latest_input_received_ms = update.input_received_ms;
        self.latest_audio_committed_ms = update.audio_committed_ms;
        self.latest_buffered_ms = update.buffered_ms;
    }

    fn record_emit(&mut self) {
        self.emit_count += 1;
    }

    fn maybe_log(&mut self) {
        if self.last_log.elapsed() < STREAM_PERF_LOG_INTERVAL {
            return;
        }

        let audio_secs = self.audio_secs();
        let compute_secs = self.compute_secs();
        debug!(
            "Live preview perf: {:.2}s streamed audio, {:.2}s model compute ({:.2}x real-time), \
             input_received={:.2}s, committed_audio={:.2}s, buffered={}ms, revision={}, \
             {} frames fed, {} updates emitted",
            audio_secs,
            compute_secs,
            real_time_factor(audio_secs, compute_secs),
            self.latest_input_received_ms as f64 / 1000.0,
            self.latest_audio_committed_ms as f64 / 1000.0,
            self.latest_buffered_ms,
            self.latest_revision,
            self.feed_count,
            self.emit_count,
        );
        self.last_log = Instant::now();
    }

    fn log_finalized(&self, chars: usize) {
        let audio_secs = self.audio_secs();
        let compute_secs = self.compute_secs();
        info!(
            "Live preview finalized in {:.2}s model compute for {:.2}s streamed audio ({:.2}x real-time): \
             input_received={:.2}s, committed_audio={:.2}s, buffered={}ms, revision={}, \
             {} frames fed, {} updates emitted, {} chars",
            compute_secs,
            audio_secs,
            real_time_factor(audio_secs, compute_secs),
            self.latest_input_received_ms as f64 / 1000.0,
            self.latest_audio_committed_ms as f64 / 1000.0,
            self.latest_buffered_ms,
            self.latest_revision,
            self.feed_count,
            self.emit_count,
            chars
        );
    }

    fn audio_secs(&self) -> f64 {
        self.streamed_samples as f64 / 16_000.0
    }

    fn compute_secs(&self) -> f64 {
        self.stream_compute_elapsed.as_secs_f64()
    }
}

fn real_time_factor(audio_secs: f64, compute_secs: f64) -> f64 {
    if compute_secs > 0.0 {
        audio_secs / compute_secs
    } else {
        0.0
    }
}

/// Resolve how confidently Handy knows the language of the text produced by a
/// transcription run. The UI language is deliberately not part of this
/// decision.
fn resolve_output_language_evidence(
    settings: &AppSettings,
    applied_language_hint: Option<&str>,
    detected: bool,
    supported_languages: &[String],
    translated_to_english: bool,
) -> OutputLanguageEvidence {
    if translated_to_english {
        return OutputLanguageEvidence::TranslatedToEnglish;
    }

    // Stored language intent is only evidence when this specific engine run
    // actually received the hint. Some multilingual engines (notably Parakeet
    // V3) always auto-detect and ignore Handy's selection; transcribe-cpp also
    // drops a requested hint when the loaded model does not advertise it.
    if let Some(language) = applied_language_hint.filter(|lang| !lang.is_empty() && *lang != "auto")
    {
        if detected {
            return OutputLanguageEvidence::Detected(language.to_string());
        }
        if settings.selected_language != "auto"
            && crate::managers::model::canonical_language_code(&settings.selected_language)
                == crate::managers::model::canonical_language_code(language)
        {
            return OutputLanguageEvidence::UserSelected(language.to_string());
        }

        // The engine may have required a concrete fallback even though the
        // user's persisted language was auto or unsupported.
        return OutputLanguageEvidence::ModelConstrained(language.to_string());
    }

    // A single-language model has a known output language without needing a
    // selectable language hint.
    if let [language] = supported_languages {
        return OutputLanguageEvidence::ModelConstrained(language.clone());
    }

    OutputLanguageEvidence::Unknown
}

/// Upgrade [`OutputLanguageEvidence::Unknown`] with the language the model
/// itself detected during the run (audio-based LID, e.g. Whisper in auto
/// mode). Stronger evidence resolved before the run is never overridden.
fn with_model_detected_language(
    evidence: OutputLanguageEvidence,
    detected: Option<String>,
) -> OutputLanguageEvidence {
    match (evidence, detected) {
        (OutputLanguageEvidence::Unknown, Some(language))
            if !language.is_empty() && language != "auto" =>
        {
            OutputLanguageEvidence::ModelDetected(language)
        }
        (evidence, _) => evidence,
    }
}

/// Custom words for transcribe-cpp's `vocabulary` slot, in priority order.
/// Empty for models without Feature::Vocabulary, which would warn on every run
/// and rely on fuzzy correction instead.
fn vocabulary_for_model(supports_vocabulary: bool, custom_words: &[String]) -> Vec<String> {
    if supports_vocabulary {
        custom_words.to_vec()
    } else {
        Vec::new()
    }
}

/// Whether `text` is the custom words read back instead of a transcript. A
/// model that takes them as a prompt can answer audio with no speech in it by
/// repeating the list, or the end of it, in order.
fn echoes_vocabulary(text: &str, vocabulary: &[String]) -> bool {
    let words = |s: &str| -> Vec<String> {
        s.split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase)
            .collect()
    };
    let said = words(text);
    // Walk the text once, finding the custom words in the order of the list.
    let (mut at, mut found, mut covered) = (0, 0, 0);
    for term in vocabulary.iter().map(|term| words(term)) {
        if term.is_empty() {
            continue;
        }
        if let Some(offset) = said[at..].windows(term.len()).position(|w| w == term) {
            at += offset + term.len();
            found += 1;
            covered += term.len();
        }
    }
    // A sentence that uses a few custom words is speech. Three or more of
    // them in list order, with next to nothing else, is the list.
    found >= 3 && covered * 4 >= said.len() * 3
}

/// Whether `text` is only the prompt read back (audio with no speech).
fn echoes_prompt(text: &str, prompt: Option<&str>) -> bool {
    let bare = |s: &str| {
        s.chars()
            .filter(|c| c.is_alphanumeric() || c.is_whitespace())
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    prompt.is_some_and(|p| !p.is_empty() && bare(text) == bare(p))
}

struct TranscribeCppRunPlan {
    task: Task,
    language: Option<String>,
    target_language: Option<String>,
}

/// Build the transcribe-cpp language/task options shared by batch and live
/// streaming paths.
fn transcribe_cpp_run_plan(
    translate_to_english: bool,
    effective_language: &str,
    model_languages: &[String],
    model_supports_translate: bool,
) -> TranscribeCppRunPlan {
    let requested_language = match effective_language {
        "auto" => None,
        other => Some(other.to_string()),
    };
    // Only pass a language the loaded model actually advertises (per
    // capabilities().languages); otherwise auto-detect rather than failing with
    // UNSUPPORTED_LANGUAGE. Language-agnostic models report an empty list, so
    // they always stay on auto.
    let language = requested_language.filter(|lang| model_languages.iter().any(|l| l == lang));
    let (task, target_language) = cpp_translation_task(
        translate_to_english,
        model_supports_translate,
        language.as_deref(),
    );

    TranscribeCppRunPlan {
        task,
        language,
        target_language,
    }
}

fn post_process_transcription_text(
    raw: String,
    settings: &AppSettings,
    custom_words_already_prompted: bool,
    output_language: &OutputLanguageEvidence,
    supported_languages: &[String],
) -> String {
    fail_open_text_transform(raw, |raw| {
        // Last-resort language evidence: confidence-gated detection from the
        // transcribed text itself, constrained to the model's languages. Only
        // consulted when it can change the outcome (built-in gated fillers).
        let output_language = match output_language {
            OutputLanguageEvidence::Unknown
                if settings.filler_word_removal_enabled
                    && settings.custom_filler_words.is_none() =>
            {
                match detect_output_language(&raw, supported_languages) {
                    Some(language) => {
                        debug!("Text-based language detection resolved '{}'", language);
                        OutputLanguageEvidence::TextDetected(language)
                    }
                    None => OutputLanguageEvidence::Unknown,
                }
            }
            other => other.clone(),
        };

        // Convert the script before custom words so they match in the script
        // the user writes in. Decided from the text, since mixed Mandarin/English
        // is often detected as English; Japanese is never rewritten.
        let raw = match chinese_variety_for_text(&raw, &output_language) {
            Some(variety) => convert_chinese_script(
                &raw,
                variety,
                crate::language_routing::chinese_output_script(settings, variety),
            ),
            None => raw,
        };

        let corrected = if !settings.custom_words.is_empty() && !custom_words_already_prompted {
            apply_custom_words(
                &raw,
                &settings.custom_words,
                settings.word_correction_threshold,
            )
        } else {
            raw
        };

        let without_fillers = remove_filler_words(
            &corrected,
            &output_language,
            &settings.custom_filler_words,
            settings.filler_word_removal_enabled,
        );

        let text = normalize_transcription_output(&without_fillers);
        // Short, wordless clips often come back as just "." or "?".
        if text.chars().any(char::is_alphanumeric) {
            text
        } else {
            String::new()
        }
    })
}

/// Converts live-preview text into the configured Chinese script as it
/// streams, by the same rule as the final paste so the two agree.
struct PreviewScript {
    script: ChineseScript,
    output_language: OutputLanguageEvidence,
}

impl PreviewScript {
    fn new(script: ChineseScript, output_language: &OutputLanguageEvidence) -> Self {
        Self {
            script,
            output_language: output_language.clone(),
        }
    }

    /// Converts the model's raw committed/tentative text. Always fed the raw
    /// text, never a previous conversion.
    fn convert(&self, committed: &str, tentative: &str) -> (String, String) {
        let text = format!("{committed}{tentative}");
        match chinese_variety_for_text(&text, &self.output_language) {
            Some(variety) => (
                convert_chinese_script(committed, variety, self.script),
                convert_chinese_script(tentative, variety, self.script),
            ),
            None => (committed.to_string(), tentative.to_string()),
        }
    }
}

/// Optional text cleanup must never discard a successful model result. The
/// transform is pure and owns its input, so recovering the untouched text is
/// safe even if a bug in custom-word or filler filtering unwinds.
fn fail_open_text_transform<F>(raw: String, transform: F) -> String
where
    F: FnOnce(String) -> String,
{
    let fallback = raw.clone();
    match catch_unwind(AssertUnwindSafe(|| transform(raw))) {
        Ok(processed) => processed,
        Err(payload) => {
            // Cutting text in the wrong place panics with the text itself.
            let message = panic_payload_message(payload.as_ref());
            error!(
                "Optional transcription text post-processing panicked: {}; using the raw transcription",
                crate::utils::redact_text(&message)
            );
            fallback
        }
    }
}

/// Decide a transcribe-cpp run's task + translation target from settings.
///
/// "Translate to English" only fires where the model advertises translation.
/// Unlike transcribe-rs (which forces the target to English itself when its
/// `translate` flag is set), transcribe-cpp requires an explicit
/// `target_language`: a null target defaults to the *source*, so a non-English
/// source silently becomes e.g. es→es and Canary rejects the unadvertised pair.
/// An English source is skipped entirely — en→en is not a real translation, and
/// it's reachable by default since auto-detect-less models coerce intent to "en".
///
/// Returns `(task, target_language)` ready to drop into `RunOptions`.
fn cpp_translation_task(
    translate_to_english: bool,
    model_supports_translate: bool,
    source_language: Option<&str>,
) -> (Task, Option<String>) {
    let translate_to_en =
        translate_to_english && model_supports_translate && source_language != Some("en");
    if translate_to_en {
        (Task::Translate, Some("en".to_string()))
    } else {
        (Task::Transcribe, None)
    }
}

/// Drain a stream command channel, ignoring fed audio, until the caller
/// finalizes or cancels. Used when streaming can't actually run (model not
/// loaded / not streaming-capable) so the finalize handshake still completes
/// and the caller falls back to batch transcription.
fn drain_until_finalize(rx: mpsc::Receiver<StreamCmd>) {
    while let Ok(cmd) = rx.recv() {
        match cmd {
            StreamCmd::Feed(_) => {}
            StreamCmd::Finalize { reply, .. } => {
                let _ = reply.send(Ok(None));
                break;
            }
            StreamCmd::Cancel => break,
        }
    }
}

/// Log the compute devices transcribe-cpp registers.
///
/// Devices are listed by a transcription worker process (see
/// [`crate::engine_supervisor`]), so GPU driver initialization never runs in
/// the app process. Listing opens the GPU, which on macOS loads ggml's Metal
/// library and compiles it when the system shader cache does not hold it yet
/// (the first launch after an install or update), so the app calls this from
/// a background thread instead of its startup path.
pub fn report_compute_devices(tm: &TranscriptionManager) {
    if transcribe_gpu_disabled_for_host() {
        warn!(
            "Windows x64 build is running under emulation on an ARM64 host; \
             disabling transcribe.cpp GPU acceleration and using CPU"
        );
    }
    match transcribe_compute_devices(&tm.engine) {
        Ok(devices) => info!(
            "transcribe-cpp initialized with {} compute device(s): [{}]",
            devices.len(),
            devices
                .iter()
                .map(|d| format!("{} ({})", d.name, d.kind))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Err(e) => warn!("transcribe-cpp compute devices are unavailable: {}", e),
    }
}

/// Human-readable list of the transcribe-cpp compute devices, for the
/// `--list-devices` flag. The reported `index` is the value to pass to
/// `--device-index`. Errors if the devices could not be listed.
pub fn describe_compute_devices(tm: &TranscriptionManager) -> Result<Vec<String>> {
    Ok(transcribe_compute_devices(&tm.engine)?
        .into_iter()
        .map(|d| {
            let idx = d
                .index
                .map(|i| i.to_string())
                .unwrap_or_else(|| "-".to_string());
            let vram_mb = d.memory_total / (1024 * 1024);
            format!(
                "index={} kind={} name={} vram={}MB",
                idx,
                d.kind,
                d.label(),
                vram_mb
            )
        })
        .collect())
}

/// Map Handy's whisper accelerator setting to a transcribe-cpp [`Backend`].
///
/// `Auto` lets the library pick the best device (with CPU fallback), while
/// `Cpu` forces strict CPU. `Gpu` only remains as the companion setting for an
/// exact device; without a valid exact device it has the retired generic GPU
/// state's new Auto semantics. An emulated x64 process on Windows ARM64 forces
/// strict CPU for every setting.
fn select_transcribe_backend(setting: TranscribeAcceleratorSetting) -> Backend {
    select_transcribe_backend_for_host(setting, transcribe_gpu_disabled_for_host())
}

fn select_transcribe_backend_for_host(
    setting: TranscribeAcceleratorSetting,
    gpu_disabled: bool,
) -> Backend {
    match effective_transcribe_accelerator(setting, gpu_disabled) {
        TranscribeAcceleratorSetting::Cpu => Backend::Cpu,
        TranscribeAcceleratorSetting::Auto | TranscribeAcceleratorSetting::Gpu => Backend::Auto,
    }
}

/// Resolve the user's persisted GPU choice to the device key the worker
/// should load on. Registry indices and handles are process-local, so
/// settings store a key based on the backend's stable `device_id` (falling
/// back to name for backends such as Metal that do not report one). The
/// worker falls back to automatic selection if that device is gone.
fn resolve_gpu_device(
    setting: TranscribeAcceleratorSetting,
    gpu_device: Option<&str>,
) -> Option<String> {
    if transcribe_gpu_disabled_for_host() || setting != TranscribeAcceleratorSetting::Gpu {
        return None;
    }
    gpu_device.map(str::to_string)
}

#[derive(Serialize, Clone, Debug, Type)]
pub struct GpuDeviceOption {
    pub id: String,
    pub name: String,
    pub total_vram_mb: usize,
}

fn transcribe_gpu_disabled_for_host() -> bool {
    // Windows on ARM ships a CPU-only engine (see Cargo.toml), and an x64
    // build emulated there can't reach the GPU either.
    cfg!(all(windows, target_arch = "aarch64")) || crate::utils::is_windows_x64_emulated_on_arm64()
}

fn effective_transcribe_accelerator(
    setting: TranscribeAcceleratorSetting,
    gpu_disabled: bool,
) -> TranscribeAcceleratorSetting {
    if gpu_disabled {
        TranscribeAcceleratorSetting::Cpu
    } else {
        setting
    }
}

/// The compute devices the latest worker listed. On a host without GPU
/// access every worker is CPU-only, so it lists no GPU.
fn transcribe_compute_devices(engine: &EngineSupervisor) -> Result<Vec<DeviceInfo>> {
    engine
        .devices()
        .ok_or_else(|| anyhow::anyhow!("compute devices could not be listed (see the log for why)"))
}

fn available_transcribe_accelerators(gpu_disabled: bool) -> Vec<String> {
    if gpu_disabled {
        vec!["cpu".to_string()]
    } else {
        vec!["auto".to_string(), "cpu".to_string(), "gpu".to_string()]
    }
}

fn gpu_device_options(engine: &EngineSupervisor) -> Vec<GpuDeviceOption> {
    // GPU compute devices as the latest worker listed them, so a GPU that
    // comes back is picked up. `id` is a persistent identity key, never the
    // process-local registry index. It uses the backend's device_id where
    // available and its name otherwise (Metal). `total_vram_mb` is 0 when the
    // backend does not report capacity. Empty if listing failed.
    transcribe_compute_devices(engine)
        .unwrap_or_default()
        .into_iter()
        .filter(DeviceInfo::is_gpu)
        .map(|d| GpuDeviceOption {
            id: d.key.clone(),
            name: d.label().to_string(),
            total_vram_mb: (d.memory_total / (1024 * 1024)) as usize,
        })
        .collect()
}

#[derive(Serialize, Clone, Debug, Type)]
pub struct AvailableAccelerators {
    pub transcribe: Vec<String>,
    pub gpu_devices: Vec<GpuDeviceOption>,
}

/// Return the accelerators available to this process on its current host.
pub fn get_available_accelerators(tm: &TranscriptionManager) -> AvailableAccelerators {
    let transcribe_options = available_transcribe_accelerators(transcribe_gpu_disabled_for_host());

    AvailableAccelerators {
        transcribe: transcribe_options,
        gpu_devices: gpu_device_options(&tm.engine),
    }
}

/// How much of each piece the mixed-language check listens to.
const PIECE_LISTEN_SAMPLES: usize = 16_000 * 3;
/// How many times likelier than the runner-up a piece's language must be to
/// break away from the take's language.
const SWITCH_RATIO: f32 = 3.0;

type Parts = Option<Vec<(std::ops::Range<usize>, String)>>;

/// What the mixed-language check says while the decode waits for it.
enum Heard {
    /// More than one language; where it switches is still being looked for.
    Switching,
    Parts(Parts),
}

/// The check's answer, if it comes before waiting costs more than it saves.
/// Whether a take switches is known in a moment. Once it does, the parts are
/// worth a longer wait: a decode of the whole take would be thrown away.
fn parts_in_time(told: &mpsc::Receiver<Heard>, samples: usize) -> Option<Parts> {
    let seconds = (samples as f32 / 16_000.0).min(20.0);
    let mut patience = Duration::from_millis(60) + Duration::from_secs_f32(seconds / 50.0);
    loop {
        match told.recv_timeout(patience).ok()? {
            Heard::Switching => patience = Duration::from_millis(1500),
            Heard::Parts(parts) => return Some(parts),
        }
    }
}

/// The check's answer, however long it takes.
fn parts_at_last(told: &mpsc::Receiver<Heard>) -> Parts {
    loop {
        if let Heard::Parts(parts) = told.recv().ok()? {
            return parts;
        }
    }
}

/// How long the mixed-language check may take for this much audio. It needs
/// about a tenth of the audio's length on a quiet computer.
fn mixed_check_patience(samples: usize) -> Duration {
    Duration::from_secs(2) + Duration::from_secs_f32(samples as f32 / 16_000.0 / 5.0)
}

/// `runs` when there is more than one of them.
fn logged_runs(
    runs: Vec<(std::ops::Range<usize>, String)>,
) -> Option<Vec<(std::ops::Range<usize>, String)>> {
    if runs.len() < 2 {
        return None;
    }
    let seconds = |at: usize| at as f32 / 16_000.0;
    let parts: Vec<String> = runs
        .iter()
        .map(|(r, language)| format!("{language} {:.1}–{:.1} s", seconds(r.start), seconds(r.end)))
        .collect();
    info!("Mixed-language take: {}", parts.join(", "));
    Some(runs)
}

/// The detector's top two are too close to call.
fn is_unsure(identified: &crate::language_detection::Identified) -> bool {
    match (identified.candidates.first(), identified.candidates.get(1)) {
        (Some((_, top)), Some((_, second))) => {
            *top < crate::language_detection::UNSURE_RATIO * second
        }
        _ => false,
    }
}

/// Short takes ("ok", "thanks", a name) carry too little sound for the
/// detector to be sure. When it can't tell its top two apart on under
/// `SHORT_TAKE_SAMPLES` of speech and the runner-up is the language spoken
/// last, that one wins: people mostly keep talking in the language they
/// were just using, so it beats a coin flip. A clear pick is never
/// overridden, so switching languages still works.
fn lean_on_recent(
    mut identified: crate::language_detection::Identified,
    speech_samples: usize,
    recent: Option<&str>,
) -> crate::language_detection::Identified {
    const SHORT_TAKE_SAMPLES: usize = 16_000 * 2;
    if speech_samples >= SHORT_TAKE_SAMPLES || !is_unsure(&identified) {
        return identified;
    }
    let runner_up_is_recent = identified
        .candidates
        .get(1)
        .is_some_and(|(label, _)| Some(label.as_str()) == recent);
    if runner_up_is_recent {
        info!(
            "Language detection: too close to call on {:.1} s; keeping '{}', spoken last",
            speech_samples as f32 / 16_000.0,
            identified.candidates[1].0
        );
        identified.candidates.swap(0, 1);
    }
    identified
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identified(pairs: &[(&str, f32)]) -> crate::language_detection::Identified {
        crate::language_detection::Identified {
            candidates: pairs.iter().map(|(l, p)| (l.to_string(), *p)).collect(),
            allowed_mass: 1.0,
            elapsed: std::time::Duration::ZERO,
        }
    }

    #[test]
    fn a_short_coin_flip_keeps_the_language_spoken_last() {
        let close = identified(&[("en", 0.52), ("ar", 0.48)]);
        let kept = lean_on_recent(close, 16_000, Some("ar"));
        assert_eq!(kept.candidates[0].0, "ar");
    }

    #[test]
    fn a_clear_or_long_pick_is_never_overridden() {
        let clear = identified(&[("en", 0.9), ("ar", 0.1)]);
        assert_eq!(
            lean_on_recent(clear, 16_000, Some("ar")).candidates[0].0,
            "en"
        );
        let long = identified(&[("en", 0.52), ("ar", 0.48)]);
        assert_eq!(
            lean_on_recent(long, 16_000 * 4, Some("ar")).candidates[0].0,
            "en"
        );
    }

    fn languages(codes: &[&str]) -> Vec<String> {
        codes.iter().map(|code| (*code).to_string()).collect()
    }

    #[test]
    fn the_translate_shortcut_is_for_its_dictation_only() {
        assert!(into_english(false, true));
        {
            // A meeting or a file after a Translate dictation.
            let _meeting = NotDictated::start();
            assert!(!into_english(false, true));
            // The setting is for them too.
            assert!(into_english(true, false));
            drop(NotDictated::start());
            assert!(!into_english(false, true));
        }
        assert!(into_english(false, true));
    }

    #[test]
    fn silence_and_noise_are_not_speech_but_a_short_word_is() {
        // Silero scores 32 ms frames.
        assert!(!speech_heard(&[0.04; 100], 512));
        assert!(!speech_heard(&[], 512));
        // One click that fools the detector for a frame.
        let mut click = vec![0.02; 60];
        click[30] = 0.9;
        assert!(!speech_heard(&click, 512));
        let mut yes = vec![0.02; 60];
        yes[20..31].fill(0.95);
        assert!(speech_heard(&yes, 512));
        // Whispered: never certain, but for a while.
        let mut whisper = vec![0.02; 60];
        whisper[20..30].fill(0.35);
        assert!(speech_heard(&whisper, 512));
    }

    #[test]
    fn noise_tags_are_not_words() {
        for tag in [
            "@@@ضوضاء",
            "@@@فراغ",
            "[BLANK_AUDIO]",
            "(music)",
            " [Applause] ",
            "♪♪",
            "[ Background noise ]",
        ] {
            assert_eq!(without_noise_tags(tag).trim(), "", "{tag}");
        }
        assert_eq!(
            without_noise_tags("See you @@@ضوضاء at five [laughter] then"),
            "See you at five then"
        );
        // Words people do say, brackets they do dictate, spacing they made.
        for said in [
            "I love music (a lot)",
            "email me @ work",
            "silence is golden",
            "line one\nline  two",
        ] {
            assert_eq!(without_noise_tags(said), said);
        }
    }

    #[test]
    fn a_model_stuck_in_a_loop_is_cut_to_one() {
        let stuck = ["I think so. ", &"and then we go ".repeat(9), "home."].concat();
        assert_eq!(without_loops(&stuck), "I think so. and then we go home.");
        assert_eq!(without_loops(&"you ".repeat(30)), "you");
        for said in [
            "No, no, no, that is not what I meant.",
            "very very very very good\nnew line",
            "Again and again and again we tried.",
            "555 555 555 1234",
        ] {
            assert_eq!(without_loops(said), said);
        }
    }

    #[test]
    fn english_words_from_the_arabic_model_were_english() {
        let spoken = languages(&["en", "ar", "ru"]);
        assert_eq!(
            language_in_other_script("ar", "see what is there to work on", &spoken),
            Some("en".to_string())
        );
        // An Arabic sentence with a brand in it stays Arabic.
        assert_eq!(
            language_in_other_script("ar", "افتح تطبيق WhatsApp على الهاتف من فضلك", &spoken),
            None
        );
        // Mostly Latin, with real Arabic too: a mixed take, left alone.
        assert_eq!(
            language_in_other_script("ar", "يعني we should ship the update غدا", &spoken),
            None
        );
        assert_eq!(language_in_other_script("ar", "25", &spoken), None);
        assert_eq!(
            language_in_other_script("ar", "see you", &languages(&["ar", "ru"])),
            None
        );
    }

    #[test]
    fn a_short_take_in_an_unspoken_language_becomes_one_of_theirs() {
        let spoken = languages(&["en", "ar", "ru"]);
        let pick = |heard: &str, text: &str, short: bool| {
            unspoken_candidates(Some(heard), text, &spoken, &[], short)
        };
        // "Yes, exactly." heard as Dutch: Latin letters, so English first.
        assert_eq!(pick("nl", "Yes, exactly.", true)[0], "en");
        // Russian heard as Portuguese comes out in Latin letters too: the
        // detector must still be able to say Russian.
        assert!(pick("pt", "Sultão Marrocos.", true).contains(&"ru".to_string()));
        // English unless something else clearly wins, and never by a guess.
        let latin = Some(Script::Latin);
        assert_eq!(
            pick_misheard(&[("ar", 0.6), ("en", 0.4)], latin),
            Some("en")
        );
        assert_eq!(
            pick_misheard(&[("ru", 0.97), ("en", 0.01)], latin),
            Some("ru")
        );
        assert_eq!(pick_misheard(&[("ar", 0.6), ("en", 0.4)], None), Some("ar"));
        assert_eq!(pick_misheard(&[], latin), None);
        // "شكرا" heard as Hindi: no script fits, any of theirs may.
        assert_eq!(pick("hi", "शुक्रं", true), spoken);
        // A long French take is French, listed or not.
        assert!(pick("fr", "Je vous écris au sujet de la réunion.", false).is_empty());
        assert!(pick("en", "Yes.", true).is_empty());
        assert_eq!(pick("fa", "سلام دوست من", false), languages(&["ar"]));
    }

    #[test]
    fn a_chinese_sentence_called_english_is_chinese() {
        let spoken = languages(&["en", "zh"]);
        assert_eq!(
            language_in_other_script("en", "房子并不是多重要。", &spoken).as_deref(),
            Some("zh")
        );
        assert_eq!(
            language_in_other_script("en", "Tell 小明 I am late for the meeting.", &spoken),
            None
        );
    }

    #[test]
    fn a_language_they_dont_speak_runs_again_in_one_they_do() {
        let spoken = languages(&["en", "ar", "ru"]);
        let qwen = languages(&["zh", "en", "ar", "fa", "ru", "mk", "es"]);
        // Arabic heard as Persian, Russian as Macedonian.
        assert_eq!(
            misheard_language(Some("fa"), "ممكن تساعدني", &spoken, &qwen).as_deref(),
            Some("ar")
        );
        assert_eq!(
            misheard_language(Some("mk"), "привет как дела", &spoken, &qwen).as_deref(),
            Some("ru")
        );
        // Latin script: they may speak Spanish too, so it stays.
        assert_eq!(
            misheard_language(Some("es"), "puedes enviar el archivo", &spoken, &qwen),
            None
        );
        // Theirs, or nothing of theirs fits: leave it.
        assert_eq!(misheard_language(Some("ar"), "مرحبا", &spoken, &qwen), None);
        assert_eq!(misheard_language(Some("zh"), "你好", &spoken, &qwen), None);
        assert_eq!(misheard_language(None, "hello", &spoken, &qwen), None);
        assert_eq!(misheard_language(Some("es"), "", &spoken, &qwen), None);
        // A language the model can't be told is no fix.
        assert_eq!(
            misheard_language(Some("fa"), "سلام", &spoken, &languages(&["en", "fa"])),
            None
        );
        assert_eq!(script_of_text("今日は会議"), Some(Script::Kana));
    }

    #[test]
    fn normal_hosts_preserve_every_transcribe_accelerator_setting() {
        for setting in [
            TranscribeAcceleratorSetting::Auto,
            TranscribeAcceleratorSetting::Cpu,
            TranscribeAcceleratorSetting::Gpu,
        ] {
            assert_eq!(effective_transcribe_accelerator(setting, false), setting);
        }
        assert_eq!(
            available_transcribe_accelerators(false),
            ["auto", "cpu", "gpu"]
        );
        assert_eq!(
            select_transcribe_backend_for_host(TranscribeAcceleratorSetting::Auto, false),
            Backend::Auto
        );
        assert_eq!(
            select_transcribe_backend_for_host(TranscribeAcceleratorSetting::Cpu, false),
            Backend::Cpu
        );
        assert_eq!(
            select_transcribe_backend_for_host(TranscribeAcceleratorSetting::Gpu, false),
            Backend::Auto
        );
    }

    #[test]
    fn emulated_x64_on_arm64_forces_every_transcribe_setting_to_cpu() {
        for setting in [
            TranscribeAcceleratorSetting::Auto,
            TranscribeAcceleratorSetting::Cpu,
            TranscribeAcceleratorSetting::Gpu,
        ] {
            assert_eq!(
                effective_transcribe_accelerator(setting, true),
                TranscribeAcceleratorSetting::Cpu
            );
            assert_eq!(
                select_transcribe_backend_for_host(setting, true),
                Backend::Cpu
            );
        }
        assert_eq!(available_transcribe_accelerators(true), ["cpu"]);
    }

    #[test]
    fn optional_text_transform_falls_back_to_raw_text_after_panic() {
        let raw = "原始轉錄。".to_string();
        let result = fail_open_text_transform(raw.clone(), |_| {
            panic!("simulated optional cleanup failure")
        });

        assert_eq!(result, raw);
    }

    #[test]
    fn non_chinese_output_is_never_converted() {
        let settings = AppSettings {
            chinese_script: ChineseScript::TraditionalTw,
            ..Default::default()
        };
        for evidence in [
            OutputLanguageEvidence::ModelDetected("ja".to_string()),
            OutputLanguageEvidence::UserSelected("en".to_string()),
            OutputLanguageEvidence::TranslatedToEnglish,
        ] {
            let result = post_process_transcription_text(
                "学校に行きます".to_string(),
                &settings,
                false,
                &evidence,
                &languages(&["zh", "ja", "en"]),
            );

            assert_eq!(result, "学校に行きます", "{evidence:?}");
        }
    }

    #[test]
    fn mixed_chinese_english_detected_as_english_is_converted() {
        // #2239: Whisper tags mixed Mandarin/English runs as English.
        let settings = AppSettings {
            chinese_script: ChineseScript::TraditionalTw,
            filler_word_removal_enabled: false,
            ..Default::default()
        };
        let result = post_process_transcription_text(
            "欸我跟你说，我今天早上本来想要去咖啡厅工作，结果一打开电脑就发现，Oh my god, I forgot to charge my laptop last night.".to_string(),
            &settings,
            false,
            &OutputLanguageEvidence::ModelDetected("en".to_string()),
            &languages(&["zh", "en", "ja"]),
        );

        assert_eq!(
            result,
            "欸我跟你說，我今天早上本來想要去咖啡廳工作，結果一打開電腦就發現，Oh my god, I forgot to charge my laptop last night."
        );
    }

    #[test]
    fn preview_converts_mixed_text_but_not_japanese() {
        let preview = PreviewScript::new(
            ChineseScript::TraditionalTw,
            &OutputLanguageEvidence::Unknown,
        );
        assert_eq!(
            preview.convert("我跟你说，", "I forgot my laptop"),
            ("我跟你說，".to_string(), "I forgot my laptop".to_string())
        );
        assert_eq!(
            preview.convert("学校に", "行きます"),
            ("学校に".to_string(), "行きます".to_string())
        );
    }

    #[test]
    fn auto_detected_chinese_text_is_converted() {
        let settings = AppSettings {
            chinese_script: ChineseScript::Simplified,
            filler_word_removal_enabled: false,
            ..Default::default()
        };
        let result = post_process_transcription_text(
            "我們今天下午一起去學校圖書館看書，然後再去吃晚飯。".to_string(),
            &settings,
            false,
            &OutputLanguageEvidence::Unknown,
            &languages(&["zh", "en", "ja"]),
        );

        assert_eq!(result, "我们今天下午一起去学校图书馆看书，然后再去吃晚饭。");
    }

    #[test]
    fn portuguese_transcription_does_not_use_english_ui_filler_words() {
        let settings = AppSettings {
            app_language: "en".to_string(),
            selected_language: "pt-BR".to_string(),
            ..Default::default()
        };
        let supported = languages(&["en", "pt"]);
        let evidence =
            resolve_output_language_evidence(&settings, Some("pt"), false, &supported, false);

        let result = post_process_transcription_text(
            "eu vi um carro".to_string(),
            &settings,
            false,
            &evidence,
            &supported,
        );

        assert_eq!(
            evidence,
            OutputLanguageEvidence::UserSelected("pt".to_string())
        );
        assert_eq!(result, "eu vi um carro");
    }

    #[test]
    fn norwegian_alias_is_recorded_as_user_selected_evidence() {
        let settings = AppSettings {
            selected_language: "no".to_string(),
            ..Default::default()
        };

        let evidence = resolve_output_language_evidence(
            &settings,
            Some("nb"),
            false,
            &languages(&["nb"]),
            false,
        );

        assert_eq!(
            evidence,
            OutputLanguageEvidence::UserSelected("nb".to_string())
        );
    }

    #[test]
    fn auto_language_without_detection_skips_gated_filler_removal() {
        let settings = AppSettings {
            selected_language: "auto".to_string(),
            ..Default::default()
        };
        let evidence = resolve_output_language_evidence(
            &settings,
            None,
            false,
            &languages(&["en", "pt"]),
            false,
        );

        // Too short for a reliable text detection, so the gated "um" must
        // survive; the universal "uhm" is removed regardless.
        let result = post_process_transcription_text(
            "um uhm ok".to_string(),
            &settings,
            false,
            &evidence,
            &languages(&["en", "pt"]),
        );

        assert_eq!(evidence, OutputLanguageEvidence::Unknown);
        assert_eq!(result, "um ok");
    }

    #[test]
    fn unknown_evidence_with_confident_text_detection_removes_gated_fillers() {
        let settings = AppSettings {
            selected_language: "auto".to_string(),
            ..Default::default()
        };

        let result = post_process_transcription_text(
            "um so the weather forecast said it would probably rain throughout the whole weekend"
                .to_string(),
            &settings,
            false,
            &OutputLanguageEvidence::Unknown,
            &languages(&["en", "pt", "es", "de"]),
        );

        assert_eq!(
            result,
            "so the weather forecast said it would probably rain throughout the whole weekend"
        );
    }

    #[test]
    fn unknown_evidence_with_portuguese_text_preserves_um() {
        let settings = AppSettings {
            selected_language: "auto".to_string(),
            ..Default::default()
        };

        let result = post_process_transcription_text(
            "eu vi um carro na rua ontem de manhã quando fui ao mercado".to_string(),
            &settings,
            false,
            &OutputLanguageEvidence::Unknown,
            &languages(&["en", "pt", "es", "de"]),
        );

        assert_eq!(
            result,
            "eu vi um carro na rua ontem de manhã quando fui ao mercado"
        );
    }

    #[test]
    fn model_detected_language_upgrades_unknown_evidence_only() {
        assert_eq!(
            with_model_detected_language(OutputLanguageEvidence::Unknown, Some("en".to_string())),
            OutputLanguageEvidence::ModelDetected("en".to_string())
        );
        assert_eq!(
            with_model_detected_language(OutputLanguageEvidence::Unknown, Some("auto".to_string())),
            OutputLanguageEvidence::Unknown
        );
        assert_eq!(
            with_model_detected_language(OutputLanguageEvidence::Unknown, None),
            OutputLanguageEvidence::Unknown
        );
        assert_eq!(
            with_model_detected_language(
                OutputLanguageEvidence::UserSelected("pt".to_string()),
                Some("en".to_string())
            ),
            OutputLanguageEvidence::UserSelected("pt".to_string())
        );
    }

    #[test]
    fn auto_language_uses_single_language_model_as_evidence() {
        let settings = AppSettings {
            selected_language: "auto".to_string(),
            ..Default::default()
        };

        let evidence =
            resolve_output_language_evidence(&settings, None, false, &languages(&["en"]), false);

        assert_eq!(
            evidence,
            OutputLanguageEvidence::ModelConstrained("en".to_string())
        );
    }

    #[test]
    fn unsupported_explicit_language_uses_model_fallback_as_evidence() {
        let settings = AppSettings {
            selected_language: "pt".to_string(),
            ..Default::default()
        };

        let evidence = resolve_output_language_evidence(
            &settings,
            Some("en"),
            false,
            &languages(&["en", "de"]),
            false,
        );

        assert_eq!(
            evidence,
            OutputLanguageEvidence::ModelConstrained("en".to_string())
        );
    }

    #[test]
    fn ignored_user_language_is_not_output_evidence() {
        let settings = AppSettings {
            // Parakeet V3 ignores language hints and auto-detects even when a
            // selection from the previously active model remains persisted.
            selected_language: "en".to_string(),
            ..Default::default()
        };
        let supported = languages(&["en", "de", "pt"]);

        let evidence = resolve_output_language_evidence(&settings, None, false, &supported, false);
        assert_eq!(evidence, OutputLanguageEvidence::Unknown);

        let result = post_process_transcription_text(
            "eu vi um carro".to_string(),
            &settings,
            false,
            &evidence,
            &supported,
        );
        assert_eq!(result, "eu vi um carro");
    }

    #[test]
    fn unapplied_transcribe_cpp_language_is_not_output_evidence() {
        let settings = AppSettings {
            selected_language: "en".to_string(),
            ..Default::default()
        };
        let supported = languages(&[]);
        let plan = transcribe_cpp_run_plan(false, "en", &supported, false);

        assert_eq!(plan.language, None);
        assert_eq!(
            resolve_output_language_evidence(
                &settings,
                plan.language.as_deref(),
                false,
                &supported,
                false,
            ),
            OutputLanguageEvidence::Unknown
        );
    }

    #[test]
    fn translated_output_is_treated_as_english() {
        let settings = AppSettings {
            selected_language: "pt".to_string(),
            ..Default::default()
        };

        let evidence = resolve_output_language_evidence(
            &settings,
            Some("pt"),
            false,
            &languages(&["en", "pt"]),
            true,
        );

        assert_eq!(evidence, OutputLanguageEvidence::TranslatedToEnglish);
    }

    #[test]
    fn transcribe_cpp_run_plan_skips_english_translation() {
        let plan = transcribe_cpp_run_plan(true, "en", &languages(&["en", "es"]), true);

        assert!(matches!(plan.task, Task::Transcribe));
        assert_eq!(plan.language.as_deref(), Some("en"));
        assert_eq!(plan.target_language, None);
    }

    #[test]
    fn transcribe_cpp_run_plan_translates_supported_non_english() {
        let plan = transcribe_cpp_run_plan(true, "es", &languages(&["en", "es"]), true);

        assert!(matches!(plan.task, Task::Translate));
        assert_eq!(plan.language.as_deref(), Some("es"));
        assert_eq!(plan.target_language.as_deref(), Some("en"));
    }

    #[test]
    fn transcribe_cpp_run_plan_requires_model_translation_support() {
        let plan = transcribe_cpp_run_plan(true, "es", &languages(&["en", "es"]), false);

        assert!(matches!(plan.task, Task::Transcribe));
        assert_eq!(plan.language.as_deref(), Some("es"));
        assert_eq!(plan.target_language, None);
    }

    #[test]
    fn fuzzy_correction_is_skipped_exactly_when_vocabulary_was_sent() {
        let settings = AppSettings {
            selected_language: "en".to_string(),
            custom_words: vec!["Handy".to_string()],
            ..Default::default()
        };
        let evidence = OutputLanguageEvidence::UserSelected("en".to_string());
        let supported = languages(&["en"]);

        // The model was already prompted with the term: leave its output alone.
        let prompted = post_process_transcription_text(
            "i use handy every day".to_string(),
            &settings,
            true,
            &evidence,
            &supported,
        );
        assert_eq!(prompted, "i use handy every day");

        // No vocabulary sent: the fuzzy post-correction fixes the casing.
        let corrected = post_process_transcription_text(
            "i use handy every day".to_string(),
            &settings,
            false,
            &evidence,
            &supported,
        );
        assert_eq!(corrected, "i use Handy every day");
    }

    #[test]
    fn custom_words_read_back_are_not_a_transcript() {
        let words = [
            "Handy",
            "Qwen",
            "VRAM",
            "Claude",
            "Opus",
            "Codex",
            "GPT-6.1 Sol",
        ]
        .map(String::from);

        // The shapes Qwen3-ASR returned for recordings of room noise (#2498).
        for echo in [
            "Handy Qwen VRAM Claude Opus Codex GPT-6.1 Sol.",
            "手 Handy Qwen VRAM Claude Opus Codex GPT-6.1 Sol.",
            // Only the end of the list, as with a long one.
            "Claude Opus Codex GPT-6.1 Sol",
            // With a word of its own in front.
            "Ich bin ein Handy Qwen VRAM Claude Opus Codex GPT-6.1 Sol",
        ] {
            assert!(echoes_vocabulary(echo, &words), "{echo}");
        }

        for speech in [
            "",
            "Okay.",
            "I asked Claude to compare Opus and Codex on my Handy fork.",
            // Too few of them to tell from someone saying them.
            "Claude Opus",
            "GPT-6.1 Sol",
            // Not the order of the list.
            "Codex, Opus, Claude",
        ] {
            assert!(!echoes_vocabulary(speech, &words), "{speech}");
        }
        assert!(!echoes_vocabulary("Handy Qwen VRAM", &[]));
    }
}

impl Drop for TranscriptionManager {
    fn drop(&mut self) {
        // Skip shutdown unless this is the very last clone. TranscriptionManager
        // is cloned by initiate_model_load() and the watcher thread — those
        // clones dropping must not kill the watcher. The watcher thread holds
        // its own clone, so current_model_id's strong_count is always >= 2 while
        // the watcher is alive. (current_model_id is only ever cloned along with
        // the manager; shutdown_signal is not, since the watcher also holds a
        // standalone clone of it.) When it reaches 1, only this instance
        // remains and we can safely shut down.
        if Arc::strong_count(&self.current_model_id) > 1 {
            return;
        }

        // Signal the watcher thread to shutdown
        self.shutdown_signal.store(true, Ordering::Relaxed);

        // Wait for the thread to finish gracefully.
        // Use match instead of unwrap to avoid panicking if the mutex is
        // poisoned — a panic inside Drop calls abort().
        let mut guard = match self.watcher_handle.lock() {
            Ok(g) => g,
            Err(e) => {
                warn!("Recovered poisoned watcher_handle mutex during TranscriptionManager drop — a panic occurred earlier this session");
                e.into_inner()
            }
        };
        if let Some(handle) = guard.take() {
            if let Err(e) = handle.join() {
                warn!("Failed to join idle watcher thread: {:?}", e);
            } else {
                debug!("Idle watcher thread joined successfully");
            }
        }
    }
}
