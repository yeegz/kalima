//! The spoken-language detector model: on the GPU in a small process of its
//! own once that is up, and until then, or without a GPU, on the CPU in this
//! one. Unloaded with the transcription model.

use anyhow::Result;
use log::{debug, info, warn};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, TryLockError};
use std::time::{Duration, Instant};

use transcribe_cpp::{
    Backend, LangIdOptions, LangIdResult, LangIdSession, LangIdSessionOptions, Model, ModelOptions,
};

use super::Identified;
use crate::audio_toolkit::cpu_engine::init_cpu_backends;
use crate::engine_supervisor::{AskError, LanguageProcess};

#[derive(Default)]
pub struct LanguageDetector {
    // `LangIdSession` is Send but not Sync.
    loaded: Mutex<Option<Loaded>>,
    /// An unload is pending: it found a run holding the model, so that run
    /// drops it once it lets go of the lock.
    unload_requested: AtomicBool,
    on_gpu: Arc<Mutex<OnGpu>>,
}

/// The detector's process on the GPU.
#[derive(Default)]
enum OnGpu {
    #[default]
    Off,
    /// Checks run on the CPU meanwhile.
    Starting(PathBuf),
    Ready(PathBuf, LanguageProcess),
    /// It didn't start, or died: the CPU has it until the app restarts.
    Failed,
}

/// The library's threads wait for each other at every step. On a computer
/// busy with a build, say, one of them is always parked, and a check that
/// takes 0.2 s took minutes. One thread takes 0.5 s and has nobody to wait
/// for. A run can't be stopped part-way, so which to use is chosen first.
struct Loaded {
    path: PathBuf,
    fast: LangIdSession,
    alone: LangIdSession,
    busy_until: Option<Instant>,
}

const STAY_ALONE: Duration = Duration::from_secs(60);

/// Well over what the fast way needs for this much speech (0.05 s for each
/// second of it), so only a busy computer reaches it.
fn overrun(samples: usize) -> Duration {
    Duration::from_millis(300 + samples as u64 * 150 / 16_000)
}

/// Whether far more is waiting to run than there are cores to run it.
#[cfg(unix)]
pub fn computer_is_busy() -> bool {
    let mut load = [0f64; 1];
    let cores = std::thread::available_parallelism().map_or(8, |n| n.get());
    let read = unsafe { libc::getloadavg(load.as_mut_ptr(), 1) };
    read == 1 && load[0] > cores as f64 * 1.5
}

/// Windows keeps no such count: there, a run that overruns tells.
#[cfg(not(unix))]
pub fn computer_is_busy() -> bool {
    false
}

impl Loaded {
    fn open(path: &Path) -> Result<Self> {
        init_cpu_backends()?;
        let started = Instant::now();
        let model = Model::load_with(
            path,
            &ModelOptions {
                backend: Backend::Cpu,
                device: None,
                ..Default::default()
            },
        )
        .map_err(|e| anyhow::anyhow!("Failed to load the language detector: {e}"))?;
        // The sessions keep the native model alive on their own.
        let session = |n_threads| {
            model
                .langid_session_with(&LangIdSessionOptions { n_threads })
                .map_err(|e| anyhow::anyhow!("Model is not a language detector: {e}"))
        };
        let (fast, alone) = (session(0)?, session(1)?);
        info!(
            "Loaded the language detector {} in {} ms",
            path.file_name().unwrap_or_default().to_string_lossy(),
            started.elapsed().as_millis()
        );
        Ok(Self {
            path: path.to_path_buf(),
            fast,
            alone,
            busy_until: None,
        })
    }

    fn identify(&mut self, speech: &[f32], options: &LangIdOptions) -> Result<LangIdResult> {
        if computer_is_busy() || self.busy_until.is_some_and(|until| Instant::now() < until) {
            return Ok(self.alone.run(speech, options)?);
        }
        let started = Instant::now();
        let result = self.fast.run(speech, options)?;
        if started.elapsed() > overrun(speech.len()) {
            self.busy_until = Some(Instant::now() + STAY_ALONE);
        }
        Ok(result)
    }
}

impl LanguageDetector {
    /// Puts the detector at `path` on the GPU, in the background.
    pub fn warm_up(&self, path: &Path) {
        let mut on_gpu = self.on_gpu.lock().unwrap_or_else(PoisonError::into_inner);
        if !matches!(*on_gpu, OnGpu::Off) {
            return;
        }
        *on_gpu = OnGpu::Starting(path.to_path_buf());
        let (path, shared) = (path.to_path_buf(), self.on_gpu.clone());
        std::thread::spawn(move || {
            let started = Instant::now();
            let process = LanguageProcess::start(&path);
            let mut on_gpu = shared.lock().unwrap_or_else(PoisonError::into_inner);
            // Unloaded while it started: not wanted any more.
            if !matches!(&*on_gpu, OnGpu::Starting(p) if *p == path) {
                return;
            }
            *on_gpu = match process {
                Ok(process) => {
                    info!(
                        "Language detector on the GPU in {} ms",
                        started.elapsed().as_millis()
                    );
                    OnGpu::Ready(path, process)
                }
                Err(e) => {
                    info!("Language detector stays on the CPU: {e}");
                    OnGpu::Failed
                }
            };
        });
    }

    /// Whether checks run on the GPU, where a few dozen cost next to nothing.
    pub fn is_fast(&self) -> bool {
        let on_gpu = self.on_gpu.lock().unwrap_or_else(PoisonError::into_inner);
        matches!(*on_gpu, OnGpu::Ready(..))
    }

    /// `None`: the CPU has to do it.
    fn ask_the_gpu(
        &self,
        path: &Path,
        speech: &[f32],
        allowed: &[String],
    ) -> Option<Result<Identified>> {
        let mut on_gpu = self.on_gpu.lock().unwrap_or_else(PoisonError::into_inner);
        let OnGpu::Ready(theirs, process) = &mut *on_gpu else {
            return None;
        };
        if theirs != path {
            return None;
        }
        let started = Instant::now();
        match process.ask(speech, allowed) {
            Ok(spoken) => Some(Ok(Identified {
                candidates: spoken.candidates,
                allowed_mass: spoken.allowed_mass,
                elapsed: started.elapsed(),
            })),
            Err(AskError::Refused(e)) => Some(Err(anyhow::anyhow!(e))),
            Err(AskError::Gone(e)) => {
                warn!("The language process stopped ({e}); using the CPU");
                *on_gpu = OnGpu::Failed;
                None
            }
        }
    }

    /// Rank `allowed` (the detector's labels) for 16 kHz mono `speech`,
    /// loading the model at `path` first if it isn't loaded.
    pub fn identify(&self, path: &Path, speech: &[f32], allowed: &[String]) -> Result<Identified> {
        if let Some(answer) = self.ask_the_gpu(path, speech, allowed) {
            return answer;
        }
        let result = self.run(path, speech, allowed);
        // Checked only after the lock is released: an unload that found it
        // held posted its request first, so it can't be missed here.
        if self.unload_requested.load(Ordering::SeqCst) {
            self.unload();
        }
        result
    }

    fn run(&self, path: &Path, speech: &[f32], allowed: &[String]) -> Result<Identified> {
        let mut guard = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.as_ref().is_some_and(|l| l.path != path) {
            *guard = None;
        }
        let loaded = match &mut *guard {
            Some(loaded) => loaded,
            slot @ None => slot.insert(Loaded::open(path)?),
        };
        let started = Instant::now();
        let options = LangIdOptions {
            allowed: Some(allowed.to_vec()),
        };
        let result = loaded.identify(speech, &options)?;
        Ok(Identified {
            candidates: result
                .candidates
                .into_iter()
                .map(|c| (c.code, c.p))
                .collect(),
            allowed_mass: result.allowed_mass,
            elapsed: started.elapsed(),
        })
    }

    /// Never waits: an unload that lands mid-run is done by the run when it
    /// ends, so a model unload never blocks its caller (e.g. the event loop).
    pub fn unload(&self) {
        // Busy with a check: it stays up for the next load.
        if let Ok(mut on_gpu) = self.on_gpu.try_lock() {
            if !matches!(*on_gpu, OnGpu::Failed) {
                *on_gpu = OnGpu::Off;
            }
        }
        // Posted before trying the lock, so a run that releases it in between
        // still sees the request.
        self.unload_requested.store(true, Ordering::SeqCst);
        let mut loaded = match self.loaded.try_lock() {
            Ok(loaded) => loaded,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return,
        };
        self.unload_requested.store(false, Ordering::SeqCst);
        if loaded.take().is_some() {
            debug!("Language detector unloaded");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A check while every core is taken three times over, as during a big
    /// build. Needs KALIMA_DETECTOR and KALIMA_CLIP.
    #[test]
    #[ignore = "needs the detector model and a clip"]
    fn a_busy_computer_does_not_hold_up_a_check() {
        let model = PathBuf::from(std::env::var("KALIMA_DETECTOR").unwrap());
        let clip = PathBuf::from(std::env::var("KALIMA_CLIP").unwrap());
        let samples = crate::audio_toolkit::decode_audio_file(&clip).unwrap();
        let options = LangIdOptions {
            allowed: Some(vec!["en".into(), "ar".into(), "ru".into()]),
        };
        let part = |n: usize| {
            let from = (n * 16_000 * 4) % (samples.len() - 16_000 * 4);
            &samples[from..from + 16_000 * 4]
        };
        let mut loaded = Loaded::open(&model).unwrap();
        let report = |name: &str, mut times: Vec<u128>| {
            times.sort_unstable();
            let (mid, worst) = (times[times.len() / 2], times[times.len() - 1]);
            println!(
                "{name}: median {mid} ms, worst {worst} ms, {} runs",
                times.len()
            );
            worst
        };
        let timed = |run: &mut dyn FnMut()| {
            let started = Instant::now();
            run();
            started.elapsed().as_millis()
        };
        let quiet = (0..10)
            .map(|n| timed(&mut || drop(loaded.identify(part(n), &options).unwrap())))
            .collect();
        report("quiet", quiet);

        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let cores = std::thread::available_parallelism().map_or(8, |n| n.get());
        let load: Vec<_> = (0..cores * 3)
            .map(|_| {
                let stop = stop.clone();
                std::thread::spawn(move || {
                    // Ahead of the check in the queue, as a build started
                    // from the terminal can be.
                    #[cfg(target_os = "macos")]
                    unsafe {
                        libc::pthread_set_qos_class_self_np(
                            libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE,
                            0,
                        );
                    }
                    while !stop.load(Ordering::Relaxed) {
                        std::hint::spin_loop();
                    }
                })
            })
            .collect();
        let started = Instant::now();
        let (mut before, mut now) = (Vec::new(), Vec::new());
        for n in 0..8 {
            now.push(timed(&mut || {
                drop(loaded.identify(part(n), &options).unwrap())
            }));
            if started.elapsed().as_secs() < 25 {
                let mut old = Loaded::open(&model).unwrap().fast;
                before.push(timed(&mut || drop(old.run(part(n), &options).unwrap())));
            }
        }
        stop.store(true, Ordering::Relaxed);
        load.into_iter().for_each(|t| t.join().unwrap());
        println!("stepped in: {}", loaded.busy_until.is_some());
        report("busy, as it was", before);
        let worst = report("busy, now", now);
        assert!(worst < 15_000, "a check took {worst} ms");
    }
}
