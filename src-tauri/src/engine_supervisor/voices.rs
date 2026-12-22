//! Telling voices apart, in a process of its own that ends with the job. It
//! uses the GPU, whose drivers can crash or hang a process, and the model's
//! memory goes back with it.

use std::io::{self, Read, Write};
use std::path::Path;
use std::process::Stdio;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use transcribe_cpp::{
    Backend, BackendMask, DiarizeExtension, DiarizeOptions, DiarizeSessionOptions, Model,
    ModelOptions, SortformerDiarizeOptions, SortformerPreset,
};

use super::{supervisor::this_program, worker};

/// Hidden first argument: the model, `gpu` or `cpu`, and the threads follow.
pub const FLAG: &str = "--voices-worker";

/// One voice heard from one moment to another.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Heard {
    pub voice: i32,
    pub from_ms: i64,
    pub to_ms: i64,
}

/// Who is heard when in 16 kHz mono `audio`, from a new process.
pub fn hear(model: &Path, audio: &[f32], gpu: bool, threads: i32) -> Result<Vec<Heard>, String> {
    let mut child = this_program()
        .map_err(|e| e.to_string())?
        .arg(FLAG)
        .arg(model)
        .arg(if gpu { "gpu" } else { "cpu" })
        .arg(threads.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let (Some(mut input), Some(mut output)) = (child.stdin.take(), child.stdout.take()) else {
        return Err("the voices process has no pipes".to_string());
    };
    let (done, answer) = mpsc::channel();
    thread::spawn(move || {
        let mut said = Vec::new();
        let read = output.read_to_end(&mut said).map(|_| said);
        let _ = done.send(read);
    });
    // Closing the pipe says that this is all of it.
    let bytes: Vec<u8> = audio.iter().flat_map(|s| s.to_le_bytes()).collect();
    thread::spawn(move || {
        let _ = input.write_all(&bytes);
    });
    // A driver can hang. The CPU only gets slow, so it may take its time.
    let seconds = audio.len() as u64 / 16_000;
    let limit = if gpu {
        Duration::from_secs(45 + seconds / 2)
    } else {
        Duration::from_secs(120 + seconds * 4)
    };
    let said = answer.recv_timeout(limit);
    if said.is_err() {
        let _ = child.kill();
    }
    let _ = child.wait();
    let said = said
        .map_err(|_| "telling voices apart took too long".to_string())?
        .map_err(|e| e.to_string())?;
    serde_json::from_slice::<Result<Vec<Heard>, String>>(&said)
        .map_err(|_| "the voices process ended early".to_string())?
}

/// The child's side: reads the audio, answers once and ends.
pub fn run() -> i32 {
    crate::memory::init_allocator();
    #[cfg(unix)]
    worker::ignore_app_signals();
    #[cfg(target_os = "linux")]
    worker::set_process_name();
    let Ok(mut out) = worker::take_stdout_for_protocol() else {
        return 2;
    };
    let args: Vec<_> = std::env::args_os().skip(2).collect();
    let [model, device, threads] = args.as_slice() else {
        return 2;
    };
    let threads = threads.to_string_lossy().parse().unwrap_or(1);
    let mut bytes = Vec::new();
    let heard = io::stdin()
        .lock()
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())
        .and_then(|_| {
            let audio: Vec<f32> = bytes
                .chunks_exact(4)
                .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                .collect();
            listen(Path::new(model), &audio, device == "gpu", threads)
        });
    let sent = serde_json::to_vec(&heard)
        .map_err(io::Error::other)
        .and_then(|said| out.write_all(&said))
        .and_then(|_| out.flush());
    drop(out);
    // Some GPU drivers crash while a process that used them winds down.
    worker::exit_now(if sent.is_ok() { 0 } else { 1 })
}

fn listen(model: &Path, audio: &[f32], gpu: bool, threads: i32) -> Result<Vec<Heard>, String> {
    if gpu {
        transcribe_cpp::init_backends_default()
    } else {
        transcribe_cpp::init_backends_with(None::<&Path>, BackendMask::CPU)
    }
    .map_err(|e| e.to_string())?;
    let options = ModelOptions {
        backend: if gpu { Backend::Auto } else { Backend::Cpu },
        device: None,
        ..Default::default()
    };
    let mut session = Model::load_with(model, &options)
        .map_err(|e| e.to_string())?
        .diarize_session_with(&DiarizeSessionOptions { n_threads: threads })
        .map_err(|e| e.to_string())?;
    let options = DiarizeOptions {
        family: Some(DiarizeExtension::Sortformer(SortformerDiarizeOptions {
            preset: Some(SortformerPreset::VeryHighLatency),
        })),
    };
    let heard = session.run(audio, &options).map_err(|e| e.to_string())?;
    Ok(heard
        .into_iter()
        .map(|s| Heard {
            voice: s.speaker_id,
            from_ms: s.t0_ms,
            to_ms: s.t1_ms,
        })
        .collect())
}
