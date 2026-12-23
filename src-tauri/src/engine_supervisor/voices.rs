//! Telling voices apart, in a process of its own that ends with the job. It
//! uses the GPU, whose drivers can crash or hang a process, and the model's
//! memory goes back with it.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, Stdio};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use transcribe_cpp::{
    Backend, BackendMask, DiarizeExtension, DiarizeOptions, DiarizeSession, DiarizeSessionOptions,
    Model, ModelOptions, Nemotron3DiarDiarizeOptions, Nemotron3DiarPreset, SpeakerSegment,
};

use super::{supervisor::this_program, worker};

/// Hidden first argument: the model, `gpu` or `cpu`, the threads, and `live`
/// or `all` follow.
pub const FLAG: &str = "--voices-worker";
const LIVE: &str = "live";

/// One voice heard from one moment to another.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Heard {
    pub voice: i32,
    pub from_ms: i64,
    pub to_ms: i64,
}

impl From<SpeakerSegment> for Heard {
    fn from(s: SpeakerSegment) -> Self {
        Heard {
            voice: s.speaker_id,
            from_ms: s.t0_ms,
            to_ms: s.t1_ms,
        }
    }
}

fn spawn(model: &Path, gpu: bool, threads: i32, how: &str) -> Result<Child, String> {
    this_program()
        .map_err(|e| e.to_string())?
        .arg(FLAG)
        .arg(model)
        .arg(if gpu { "gpu" } else { "cpu" })
        .arg(threads.to_string())
        .arg(how)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())
}

fn bytes_of(audio: &[f32]) -> Vec<u8> {
    audio.iter().flat_map(|s| s.to_le_bytes()).collect()
}

/// Who is heard when in 16 kHz mono `audio`, from a new process.
pub fn hear(model: &Path, audio: &[f32], gpu: bool, threads: i32) -> Result<Vec<Heard>, String> {
    let mut child = spawn(model, gpu, threads, "all")?;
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
    let bytes = bytes_of(audio);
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

/// What the live process says after each piece of audio.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Update {
    /// How far into the audio the turns are settled.
    upto_ms: i64,
    /// The turns still open at the last update, and the ones since.
    turns: Vec<Heard>,
    /// A slow computer: always half a minute behind, so there's no use in
    /// waiting for it.
    #[serde(default)]
    slow: bool,
    /// It started over from this moment: from there on, these turns are all
    /// there are.
    #[serde(default)]
    again: Option<i64>,
}

#[derive(Debug, Default)]
struct Known {
    upto_ms: i64,
    turns: Vec<Heard>,
    slow: bool,
    over: bool,
}

impl Known {
    fn take_in(&mut self, update: Update) {
        self.upto_ms = update.upto_ms;
        self.slow = update.slow;
        if let Some(from) = update.again {
            self.turns.retain(|t| t.from_ms < from);
            for t in &mut self.turns {
                t.to_ms = t.to_ms.min(from);
            }
        }
        for new in update.turns {
            // The one that was open: it only goes on.
            let open = self
                .turns
                .iter_mut()
                .rev()
                .find(|t| t.voice == new.voice && t.from_ms == new.from_ms);
            match open {
                Some(turn) => turn.to_ms = new.to_ms,
                None => self.turns.push(new),
            }
        }
    }
}

/// Hears who talks while it is being recorded, in a process of its own.
/// Dropping it ends the process.
pub struct Listening {
    audio: Mutex<Option<mpsc::Sender<Vec<u8>>>>,
    known: Arc<(Mutex<Known>, Condvar)>,
    child: Mutex<Child>,
}

impl Listening {
    pub fn start(model: &Path, gpu: bool, threads: i32) -> Result<Self, String> {
        let mut child = spawn(model, gpu, threads, LIVE)?;
        let (Some(mut input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            return Err("the voices process has no pipes".to_string());
        };
        // Recording never waits for this: a thread of its own hands it over.
        let (audio, waiting) = mpsc::channel::<Vec<u8>>();
        thread::spawn(move || {
            for bytes in waiting {
                if input.write_all(&bytes).is_err() {
                    return;
                }
            }
        });
        let known = Arc::new((Mutex::new(Known::default()), Condvar::new()));
        let told = known.clone();
        thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let Some(update) = line.ok().and_then(|l| serde_json::from_str(&l).ok()) else {
                    break;
                };
                told.0
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .take_in(update);
                told.1.notify_all();
            }
            told.0.lock().unwrap_or_else(|e| e.into_inner()).over = true;
            told.1.notify_all();
        });
        Ok(Self {
            audio: Mutex::new(Some(audio)),
            known,
            child: Mutex::new(child),
        })
    }

    /// More 16 kHz mono audio, right after the last.
    pub fn feed(&self, audio: &[f32]) {
        let sender = self.audio.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(sender) = sender.as_ref() {
            let _ = sender.send(bytes_of(audio));
        }
    }

    /// That was all of it: the last turns are settled now.
    pub fn finish(&self) {
        *self.audio.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// The turns so far and how far they are settled, once that is `ms` or
    /// `patience` runs out, at once on a slow computer. None when the process has given up before that.
    pub fn heard(&self, ms: i64, patience: Duration) -> Option<(Vec<Heard>, i64)> {
        let known = self.known.0.lock().unwrap_or_else(|e| e.into_inner());
        let (known, _) = self
            .known
            .1
            .wait_timeout_while(known, patience, |k| k.upto_ms < ms && !k.over && !k.slow)
            .unwrap_or_else(|e| e.into_inner());
        (known.upto_ms >= ms || !known.over).then(|| (known.turns.clone(), known.upto_ms))
    }
}

impl Drop for Listening {
    fn drop(&mut self) {
        self.finish();
        let mut child = self.child.lock().unwrap_or_else(|e| e.into_inner());
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// The child's side: reads the audio, answers and ends.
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
    let [model, device, threads, how] = args.as_slice() else {
        return 2;
    };
    let threads = threads.to_string_lossy().parse().unwrap_or(1);
    let session = open(Path::new(model), device == "gpu", threads);
    let sent = if how == LIVE {
        session
            .and_then(|mut session| listen_along(&mut session, &mut out))
            .map_err(io::Error::other)
    } else {
        let heard = session.and_then(|mut session| listen(&mut session));
        serde_json::to_vec(&heard)
            .map_err(io::Error::other)
            .and_then(|said| out.write_all(&said))
            .and_then(|_| out.flush())
    };
    drop(out);
    // Some GPU drivers crash while a process that used them winds down.
    worker::exit_now(if sent.is_ok() { 0 } else { 1 })
}

fn open(model: &Path, gpu: bool, threads: i32) -> Result<DiarizeSession, String> {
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
    Model::load_with(model, &options)
        .map_err(|e| e.to_string())?
        .diarize_session_with(&DiarizeSessionOptions { n_threads: threads })
        .map_err(|e| e.to_string())
}

fn options(preset: Nemotron3DiarPreset) -> DiarizeOptions {
    DiarizeOptions {
        family: Some(DiarizeExtension::Nemotron3Diar(
            Nemotron3DiarDiarizeOptions {
                preset: Some(preset),
            },
        )),
    }
}

fn listen(session: &mut DiarizeSession) -> Result<Vec<Heard>, String> {
    let mut bytes = Vec::new();
    io::stdin()
        .lock()
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let heard = session
        .run(
            &samples_in(&bytes),
            &options(Nemotron3DiarPreset::VeryHighLatency),
        )
        .map_err(|e| e.to_string())?;
    Ok(heard.into_iter().map(Heard::from).collect())
}

fn samples_in(bytes: &[u8]) -> Vec<f32> {
    bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect()
}

/// Above this share of real time, hearing a second behind would take the
/// computer from everything else.
const TOO_SLOW: f32 = 0.45;

/// A second behind on a fast computer. On a slow one half a minute behind,
/// which costs it some twenty times less.
fn pace(session: &mut DiarizeSession) -> Result<Nemotron3DiarPreset, String> {
    let quick = Nemotron3DiarPreset::LowLatency;
    let mut trial = session.stream(&options(quick)).map_err(|e| e.to_string())?;
    let second = vec![0.0f32; 16_000];
    // The first ones also set the GPU up.
    for _ in 0..3 {
        trial.feed(&second).map_err(|e| e.to_string())?;
    }
    let started = Instant::now();
    for _ in 0..3 {
        trial.feed(&second).map_err(|e| e.to_string())?;
    }
    // It grows to about twice this once it has heard a few minutes.
    let share = started.elapsed().as_secs_f32() / 3.0 * 2.0;
    Ok(if share > TOO_SLOW {
        Nemotron3DiarPreset::VeryHighLatency
    } else {
        quick
    })
}

fn tell(out: &mut impl Write, update: &Update) -> Result<(), String> {
    serde_json::to_writer(&mut *out, update).map_err(|e| e.to_string())?;
    out.write_all(b"\n").map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())
}

/// How much is kept to start over with when the computer turns out slow.
const KEPT: usize = 10 * 60 * 16_000;
/// Slower than this, measured over ten seconds, it falls ever further behind.
const FALLS_BEHIND: f32 = 0.75;

/// Gives every voice in `new` that has no number yet the one of whoever was
/// heard at the same time in `old`, or the next free one. `numbers` are from
/// the voice to its number.
fn number(numbers: &mut Vec<(i32, i32)>, old: &[Heard], new: &[Heard]) {
    let mut both: Vec<(i64, i32, i32)> = Vec::new();
    for n in new {
        for o in old {
            let ms = n.to_ms.min(o.to_ms) - n.from_ms.max(o.from_ms);
            if ms <= 0 {
                continue;
            }
            match both
                .iter_mut()
                .find(|(_, v, w)| (*v, *w) == (n.voice, o.voice))
            {
                Some((sum, ..)) => *sum += ms,
                None => both.push((ms, n.voice, o.voice)),
            }
        }
    }
    both.sort_by_key(|(ms, voice, _)| (std::cmp::Reverse(*ms), *voice));
    for (_, voice, was) in both {
        if numbers.iter().all(|(v, n)| *v != voice && *n != was) {
            numbers.push((voice, was));
        }
    }
    for n in new {
        if numbers.iter().all(|(v, _)| *v != n.voice) {
            let taken =
                |x: i32| old.iter().any(|o| o.voice == x) || numbers.iter().any(|(_, y)| *y == x);
            let next = (1..).find(|x| !taken(*x)).unwrap_or(n.voice);
            numbers.push((n.voice, next));
        }
    }
}

fn listen_along(session: &mut DiarizeSession, out: &mut impl Write) -> Result<(), String> {
    let mut preset = pace(session)?;
    let slowly = Nemotron3DiarPreset::VeryHighLatency;
    if preset == slowly {
        let said = Update {
            slow: true,
            ..Default::default()
        };
        tell(out, &said)?;
    }
    let mut stream = session
        .stream(&options(preset))
        .map_err(|e| e.to_string())?;
    let mut input = io::stdin().lock();
    let mut before = 0;
    let (mut spent, mut heard) = (Duration::ZERO, 0);
    // The last ten minutes and who was heard in them, to start over with.
    let mut kept: Vec<f32> = Vec::new();
    let mut known = Known::default();
    let mut fed = 0;
    // Once it has: when that was from, and who everyone is now.
    let mut from = 0;
    let mut numbers: Vec<(i32, i32)> = Vec::new();
    loop {
        // Half a second at a time.
        let mut bytes = Vec::with_capacity(32_000);
        let read = input
            .by_ref()
            .take(32_000)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        let last = read < 32_000;
        let samples = samples_in(&bytes);
        let started = Instant::now();
        let mut update = stream.feed(&samples).map_err(|e| e.to_string())?;
        spent += started.elapsed();
        heard += samples.len();
        fed += samples.len();
        let mut again = None;
        if preset != slowly {
            kept.extend_from_slice(&samples);
            if kept.len() > KEPT + KEPT / 10 {
                kept.drain(..kept.len() - KEPT);
            }
        }
        if heard >= 160_000 {
            let share = spent.as_secs_f32() * 16_000.0 / heard as f32;
            (spent, heard) = (Duration::ZERO, 0);
            if share > FALLS_BEHIND && preset != slowly {
                // Those ten minutes again, a twentieth of the work: half a
                // minute behind from here on, and everyone keeps their number.
                let all = std::mem::take(&mut kept);
                from = ((fed - all.len()) / 16) as i64;
                drop(stream);
                preset = slowly;
                stream = session
                    .stream(&options(preset))
                    .map_err(|e| e.to_string())?;
                update = stream.feed(&all).map_err(|e| e.to_string())?;
                (again, before) = (Some(from), 0);
            }
        }
        if last {
            update = stream.flush().map_err(|e| e.to_string())?;
        }
        let upto_ms = update.processed_ms + from;
        if upto_ms > before || last || again.is_some() {
            let mut turns: Vec<Heard> = update
                .segments
                .into_iter()
                .map(Heard::from)
                .map(|t| Heard {
                    voice: t.voice,
                    from_ms: t.from_ms + from,
                    to_ms: t.to_ms + from,
                })
                .filter(|t| t.to_ms >= before)
                .collect();
            if preset == slowly {
                // `known` is as it was before the start over.
                number(&mut numbers, &known.turns, &turns);
                for t in &mut turns {
                    let number = numbers.iter().find(|(v, _)| *v == t.voice);
                    t.voice = number.map_or(t.voice, |(_, n)| *n);
                }
            }
            let said = Update {
                upto_ms,
                turns,
                slow: preset == slowly,
                again,
            };
            before = upto_ms;
            tell(out, &said)?;
            if preset != slowly {
                known.take_in(said);
            }
        }
        if last {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(voice: i32, from_ms: i64, to_ms: i64) -> Heard {
        Heard {
            voice,
            from_ms,
            to_ms,
        }
    }

    #[test]
    fn an_open_turn_goes_on_and_a_new_one_is_added() {
        let mut known = Known::default();
        known.take_in(Update {
            upto_ms: 1000,
            turns: vec![heard(1, 200, 1000)],
            ..Default::default()
        });
        known.take_in(Update {
            upto_ms: 3000,
            turns: vec![heard(1, 200, 1800), heard(2, 2000, 3000)],
            ..Default::default()
        });
        assert_eq!(known.upto_ms, 3000);
        assert_eq!(known.turns, vec![heard(1, 200, 1800), heard(2, 2000, 3000)]);
        // A slow computer starts over, half a minute behind.
        known.take_in(Update {
            upto_ms: 2100,
            turns: vec![heard(2, 1500, 2100)],
            slow: true,
            again: Some(1500),
        });
        assert_eq!(known.turns, vec![heard(1, 200, 1500), heard(2, 1500, 2100)]);
        assert!(known.slow);
    }

    #[test]
    fn starting_over_keeps_everyones_number() {
        let old = [heard(1, 0, 900), heard(2, 1000, 4000), heard(3, 4000, 4500)];
        let mut numbers = Vec::new();
        // Heard in another order this time, and only some of them so far.
        number(&mut numbers, &old, &[heard(1, 900, 3900)]);
        assert_eq!(numbers, [(1, 2)]);
        number(
            &mut numbers,
            &old,
            &[
                heard(1, 900, 4100),
                heard(2, 4100, 4600),
                heard(3, 5000, 6000),
            ],
        );
        // Who comes in afterwards is someone new, not the one it missed.
        assert_eq!(numbers, [(1, 2), (2, 3), (3, 4)]);
        // Nothing before it: as the model counts.
        let mut fresh = Vec::new();
        number(&mut fresh, &[], &[heard(1, 0, 10), heard(2, 10, 20)]);
        assert_eq!(fresh, [(1, 1), (2, 2)]);
    }
}
