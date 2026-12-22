//! Which language is spoken, answered by a small process that keeps the
//! detector on the GPU: a check takes about 15 ms there, whatever else the
//! computer is doing, against half a second and up on a busy CPU. A process of
//! its own, because a GPU driver can take the one that uses it down with it.

use std::io::{self, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use transcribe_cpp::{
    Backend, DeviceType, LangIdOptions, LangIdSession, LangIdSessionOptions, Model, ModelOptions,
};

use super::protocol::{read_message, write_message};
use super::{supervisor::this_program, worker};

/// Hidden first argument: the detector's file follows.
pub const FLAG: &str = "--language-worker";

/// Longer than this for one check and the driver hangs.
const PATIENCE: Duration = Duration::from_secs(4);
/// The first start on a computer may have to compile the GPU's programs.
const START_PATIENCE: Duration = Duration::from_secs(60);

#[derive(Debug, Serialize, Deserialize)]
struct Ask {
    allowed: Vec<String>,
}

/// The languages by how likely they are, and how much of all the likelihood
/// they have between them.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spoken {
    pub candidates: Vec<(String, f32)>,
    pub allowed_mass: f32,
}

/// What came of a check.
#[derive(Debug)]
pub enum AskError {
    /// The detector turned the audio down, as it would anywhere.
    Refused(String),
    /// The process is no use any more.
    Gone(String),
}

/// The running process. Dropping it ends it.
pub struct LanguageProcess {
    child: Child,
    to: ChildStdin,
    answers: mpsc::Receiver<Result<Spoken, String>>,
}

impl LanguageProcess {
    /// Starts it and waits until the detector is on the GPU. An error when
    /// there is no GPU for it.
    pub fn start(model: &Path) -> Result<Self, String> {
        let mut child = this_program()
            .map_err(|e| e.to_string())?
            .arg(FLAG)
            .arg(model)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let (Some(to), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            return Err("the language process has no pipes".to_string());
        };
        let (sender, answers) = mpsc::channel();
        thread::spawn(move || {
            let mut output = BufReader::new(output);
            while let Ok(Some((answer, _))) = read_message(&mut output) {
                if sender.send(answer).is_err() {
                    break;
                }
            }
        });
        let started = Self { child, to, answers };
        match started.answers.recv_timeout(START_PATIENCE) {
            Ok(Ok(_)) => Ok(started),
            Ok(Err(e)) => Err(e),
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn ask(&mut self, speech: &[f32], allowed: &[String]) -> Result<Spoken, AskError> {
        let ask = Ask {
            allowed: allowed.to_vec(),
        };
        write_message(&mut self.to, &ask, Some(speech))
            .map_err(|e| AskError::Gone(e.to_string()))?;
        self.answers
            .recv_timeout(PATIENCE)
            .map_err(|e| AskError::Gone(e.to_string()))?
            .map_err(AskError::Refused)
    }
}

impl Drop for LanguageProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The child's side: loads, says it is ready, answers until its pipe closes.
pub fn run() -> i32 {
    crate::memory::init_allocator();
    #[cfg(unix)]
    worker::ignore_app_signals();
    #[cfg(target_os = "linux")]
    worker::set_process_name();
    let Ok(mut out) = worker::take_stdout_for_protocol() else {
        return 2;
    };
    let Some(model) = std::env::args_os().nth(2) else {
        return 2;
    };
    let mut session = match load(Path::new(&model)) {
        Ok(session) => session,
        Err(e) => {
            let _ = write_message(&mut out, &Err::<Spoken, String>(e), None);
            return 1;
        }
    };
    let ready = Ok::<_, String>(Spoken {
        candidates: Vec::new(),
        allowed_mass: 0.0,
    });
    if write_message(&mut out, &ready, None).is_err() {
        return 1;
    }
    let mut input = BufReader::new(io::stdin().lock());
    while let Ok(Some((ask, speech))) = read_message::<Ask>(&mut input) {
        let options = LangIdOptions {
            allowed: Some(ask.allowed),
        };
        let answer = session
            .run(&speech, &options)
            .map(|r| Spoken {
                candidates: r.candidates.into_iter().map(|c| (c.code, c.p)).collect(),
                allowed_mass: r.allowed_mass,
            })
            .map_err(|e| e.to_string());
        if write_message(&mut out, &answer, None).is_err() {
            break;
        }
    }
    let _ = io::stderr().flush();
    // Some GPU drivers crash while a process that used them winds down.
    worker::exit_now(0)
}

fn load(path: &Path) -> Result<LangIdSession, String> {
    transcribe_cpp::init_backends_default().map_err(|e| e.to_string())?;
    let model = Model::load_with(
        path,
        &ModelOptions {
            backend: Backend::Auto,
            device: None,
            ..Default::default()
        },
    )
    .map_err(|e| e.to_string())?;
    let on_gpu = model
        .device()
        .is_ok_and(|d| matches!(d.device_type, DeviceType::Gpu | DeviceType::Igpu));
    if !on_gpu {
        return Err("no GPU for the language detector".to_string());
    }
    let mut session = model
        .langid_session_with(&LangIdSessionOptions { n_threads: 1 })
        .map_err(|e| e.to_string())?;
    // The first run compiles what the GPU will run.
    let _ = session.run(&[0.0; 16_000 * 3], &LangIdOptions::default());
    Ok(session)
}
