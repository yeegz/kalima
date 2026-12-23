//! Who is talking: tells the voices on one recording apart by how they sound.
//! It knows them as voice 1, 2, 3 and so on, up to 8 on each channel, in the
//! order they first speak, never by name; the person can name them. Runs on
//! this computer: along with the recording, a second or so behind it, and
//! once more over all of it when it ends, which puts right what couldn't be
//! known at the time.

use std::ops::Range;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use crate::engine_supervisor::{hear_voices, Heard, Listening};

use super::RATE;

/// One voice talking, in samples of the recording.
#[derive(Debug, Clone, PartialEq)]
pub struct Turn {
    /// From 1, in the order they first speak.
    pub voice: u8,
    pub range: Range<usize>,
}

/// The turns the model at `model` hears in 16 kHz mono `audio`, in order. On
/// the GPU if it may, and on the CPU if that fails.
pub fn listen(model: &Path, audio: &[f32], gpu: bool) -> Result<Vec<Turn>, String> {
    let heard = if gpu {
        hear_voices(model, audio, true, 2).or_else(|e| {
            log::warn!("Voices on the GPU failed, using the CPU: {e}");
            on_the_cpu(model, audio)
        })
    } else {
        on_the_cpu(model, audio)
    }?;
    Ok(in_order(heard, |ms| at(ms).min(audio.len())))
}

fn at(ms: i64) -> usize {
    ms.max(0) as usize * RATE / 1000
}

fn in_order(heard: Vec<Heard>, sample: impl Fn(i64) -> usize) -> Vec<Turn> {
    let mut turns: Vec<Turn> = heard
        .into_iter()
        .map(|h| Turn {
            voice: h.voice.clamp(1, 9) as u8,
            range: sample(h.from_ms)..sample(h.to_ms),
        })
        .collect();
    turns.sort_by_key(|t| t.range.start);
    turns
}

/// More threads than free cores wait for each other and make it far slower.
fn threads() -> i32 {
    if crate::language_detection::computer_is_busy() {
        1
    } else {
        4
    }
}

fn on_the_cpu(model: &Path, audio: &[f32]) -> Result<Vec<Heard>, String> {
    hear_voices(model, audio, false, threads())
}

/// Hears one channel of a session while it is recorded.
pub struct Ear {
    listening: Listening,
    fed: Mutex<Fed>,
}

/// How the session's time and the listener's go together: long silences are
/// left out for it, which costs nothing and is most of a call's other side.
#[derive(Default)]
struct Fed {
    /// Samples of the session, and those of them handed on.
    session: usize,
    sent: usize,
    /// How long it has been dead silent.
    silent: usize,
    /// Where each stretch without a gap starts: for the listener, and in the
    /// session.
    joins: Vec<(usize, usize)>,
}

/// This much of a silence is still handed on.
const SILENCE: usize = 2 * RATE;

impl Fed {
    /// Whether this next bit is to be handed on.
    fn take(&mut self, audio: &[f32]) -> bool {
        let start = self.session;
        self.session += audio.len();
        if audio.iter().all(|s| s.abs() < 1e-5) {
            self.silent += audio.len();
        } else {
            self.silent = 0;
        }
        if self.silent > SILENCE {
            return false;
        }
        let goes_on = self
            .joins
            .last()
            .is_some_and(|(sent, session)| self.sent - sent == start - session);
        if !goes_on {
            self.joins.push((self.sent, start));
        }
        self.sent += audio.len();
        true
    }

    /// The listener's `sample`, in the session.
    fn in_session(&self, sample: usize) -> usize {
        let after = self.joins.partition_point(|(sent, _)| *sent <= sample);
        match self.joins.get(after.wrapping_sub(1)) {
            Some((sent, session)) => session + sample - sent,
            None => sample,
        }
    }

    /// The last of what was handed on before `sample` of the session, as the
    /// listener counts.
    fn for_listener(&self, sample: usize) -> usize {
        let after = self.joins.partition_point(|(_, start)| *start < sample);
        let end = self.joins.get(after).map_or(self.sent, |(sent, _)| *sent);
        match self.joins.get(after.wrapping_sub(1)) {
            Some((sent, start)) => (sent + sample - start).min(end),
            None => 0,
        }
    }
}

impl Ear {
    pub fn open(model: &Path, gpu: bool) -> Result<Self, String> {
        Ok(Self {
            listening: Listening::start(model, gpu, if gpu { 2 } else { threads() })?,
            fed: Mutex::default(),
        })
    }

    /// The next sound on this channel.
    pub fn hear(&self, audio: &[f32]) {
        let mut fed = self.fed.lock().unwrap_or_else(|e| e.into_inner());
        if !audio.is_empty() && fed.take(audio) {
            self.listening.feed(audio);
        }
    }

    pub fn finish(&self) {
        self.listening.finish();
    }

    /// The turns so far, and up to where in the session they are settled.
    /// Waits up to `patience` for them to reach `sample`.
    pub fn turns(&self, sample: usize, patience: Duration) -> Option<(Vec<Turn>, usize)> {
        let wanted = self
            .fed
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .for_listener(sample);
        // It counts in tens of milliseconds.
        let ms = (wanted * 1000 / RATE) as i64 - 10;
        let (heard, upto) = self.listening.heard(ms, patience)?;
        let fed = self.fed.lock().unwrap_or_else(|e| e.into_inner());
        let upto = if upto >= ms {
            sample
        } else {
            fed.in_session(at(upto))
        };
        Some((
            settled_now(in_order(heard, |ms| fed.in_session(at(ms)))),
            upto,
        ))
    }
}

/// Less than this so far isn't a person yet: a cough or a door.
const VOICE_NOW: usize = RATE * 12 / 10;

fn settled_now(mut turns: Vec<Turn>) -> Vec<Turn> {
    let spoke = spoken(&turns);
    turns.retain(|t| spoke[t.voice as usize] >= VOICE_NOW);
    turns
}

fn spoken(turns: &[Turn]) -> [usize; 10] {
    let mut spoke = [0usize; 10];
    for t in turns {
        spoke[t.voice as usize] += t.range.len();
    }
    spoke
}

/// The numbers the voices of a finished recording keep: each is whoever its
/// lines were given to while it was recorded, so a name stays on its person.
/// `lines` are those, with their numbers; `several` are the numbers more than
/// one voice can have. The others are None: new.
pub fn numbers(turns: &[Turn], lines: &[(Range<usize>, u8)], several: &[u8]) -> [Option<u8>; 10] {
    let mut shared: Vec<(usize, u8, u8)> = Vec::new();
    for t in turns {
        for (range, number) in lines {
            let both = t.range.end.min(range.end) as i64 - t.range.start.max(range.start) as i64;
            if both <= 0 {
                continue;
            }
            match shared
                .iter_mut()
                .find(|(_, v, n)| (*v, *n) == (t.voice, *number))
            {
                Some((much, ..)) => *much += both as usize,
                None => shared.push((both as usize, t.voice, *number)),
            }
        }
    }
    shared.sort_by_key(|(much, voice, _)| (std::cmp::Reverse(*much), *voice));
    let mut kept = [None; 10];
    for (_, voice, number) in shared {
        let free = several.contains(&number) || !kept.contains(&Some(number));
        if kept[voice as usize].is_none() && free {
            kept[voice as usize] = Some(number);
        }
    }
    kept
}

/// Less than this in a whole session isn't a person in it: a cough, a door,
/// one voice heard as two for a moment.
const VOICE_MIN: usize = 3 * RATE;
/// A shorter bit stays with whoever spoke around it.
const STRETCH_MIN: usize = RATE * 6 / 10;

/// `turns` without the voices that hardly spoke, numbered in the order the
/// rest first speak.
pub fn settle(mut turns: Vec<Turn>) -> Vec<Turn> {
    let spoke = spoken(&turns);
    let all: usize = spoke.iter().sum();
    let real = |voice: u8| {
        let much = spoke[voice as usize];
        much >= VOICE_MIN && much * 50 >= all
    };
    turns.retain(|t| real(t.voice));
    let mut order: Vec<u8> = Vec::new();
    for t in &mut turns {
        if !order.contains(&t.voice) {
            order.push(t.voice);
        }
        t.voice = order.iter().position(|v| *v == t.voice).unwrap_or(0) as u8 + 1;
    }
    turns
}

/// Who talks through `range`, as stretches that cover all of it with no gap
/// and no overlap. Cut in the middle of the pause between two people, or
/// where the next one starts when they talk over each other.
pub fn within(turns: &[Turn], range: Range<usize>) -> Vec<Turn> {
    let mut here: Vec<Turn> = Vec::new();
    for t in turns {
        let clipped = t.range.start.max(range.start)..t.range.end.min(range.end);
        if clipped.end <= clipped.start + STRETCH_MIN {
            continue;
        }
        match here.last_mut() {
            Some(last) if last.voice == t.voice => {
                last.range.end = last.range.end.max(clipped.end);
            }
            // Said under someone who goes on talking.
            Some(last) if clipped.end <= last.range.end => {}
            _ => here.push(Turn {
                voice: t.voice,
                range: clipped,
            }),
        }
    }
    for i in 1..here.len() {
        let (end, start) = (here[i - 1].range.end, here[i].range.start);
        let cut = if start >= end {
            end + (start - end) / 2
        } else {
            start
        };
        here[i - 1].range.end = cut;
        here[i].range.start = cut;
    }
    if let Some(first) = here.first_mut() {
        first.range.start = range.start;
    }
    if let Some(last) = here.last_mut() {
        last.range.end = range.end;
    }
    here
}

/// Whether what the parts say is still all that was said: a part cut badly
/// can lose words, and then the line as it was is better.
pub fn keeps_the_words(whole: &str, parts: &[String]) -> bool {
    let count = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).count();
    let said: usize = parts.iter().map(|p| count(p)).sum();
    said * 10 >= count(whole) * 8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn(voice: u8, from: usize, to: usize) -> Turn {
        Turn {
            voice,
            range: from * RATE / 10..to * RATE / 10,
        }
    }

    #[test]
    fn a_cough_is_not_a_person() {
        let heard = vec![turn(2, 0, 300), turn(4, 310, 318), turn(1, 320, 600)];
        assert_eq!(settle(heard), vec![turn(1, 0, 300), turn(2, 320, 600)]);
    }

    #[test]
    fn stretches_cover_all_of_a_part() {
        let turns = vec![turn(1, 0, 100), turn(2, 110, 200), turn(1, 200, 400)];
        let all = within(&turns, turn(1, 50, 250).range);
        assert_eq!(
            all,
            vec![turn(1, 50, 105), turn(2, 105, 200), turn(1, 200, 250)]
        );
        assert_eq!(
            within(&turns, turn(1, 210, 390).range),
            vec![turn(1, 210, 390)]
        );
        assert!(within(&turns, turn(1, 500, 600).range).is_empty());
    }

    #[test]
    fn a_yes_under_someone_talking_does_not_cut_them_off() {
        let turns = vec![turn(1, 0, 200), turn(2, 80, 90), turn(2, 190, 300)];
        assert_eq!(
            within(&turns, turn(1, 0, 300).range),
            vec![turn(1, 0, 190), turn(2, 190, 300)]
        );
    }

    #[test]
    fn long_silences_are_left_out_and_times_still_fit() {
        let mut fed = Fed::default();
        let (talk, quiet) = (vec![0.1; RATE], vec![0.0; RATE]);
        assert!(fed.take(&talk));
        // Two seconds of a silence go on, the rest of it doesn't.
        assert!(fed.take(&quiet) && fed.take(&quiet));
        assert!(!fed.take(&quiet) && !fed.take(&quiet));
        assert!(fed.take(&talk));
        assert_eq!((fed.sent, fed.session), (4 * RATE, 6 * RATE));
        assert_eq!(fed.in_session(RATE / 2), RATE / 2);
        assert_eq!(fed.in_session(3 * RATE + 5), 5 * RATE + 5);
        assert_eq!(fed.for_listener(RATE), RATE);
        // Within the silence there is nothing more to wait for.
        assert_eq!(fed.for_listener(4 * RATE), 3 * RATE);
        assert_eq!(fed.for_listener(5 * RATE + 5), 3 * RATE + 5);
        assert_eq!(fed.for_listener(6 * RATE), 4 * RATE);
    }

    #[test]
    fn a_name_stays_on_its_person_once_it_is_over() {
        let line = |number: u8, from: usize, to: usize| (turn(1, from, to).range, number);
        // Heard live as 1, 2, 3; the whole recording has them in another
        // order, and a fourth person.
        let lines = [line(1, 0, 100), line(2, 100, 200), line(3, 200, 300)];
        let turns = [
            turn(1, 100, 195),
            turn(2, 0, 100),
            turn(3, 195, 290),
            turn(4, 290, 300),
        ];
        let kept = numbers(&turns, &lines, &[]);
        assert_eq!(kept[1..5], [Some(2), Some(1), Some(3), None]);
        assert_eq!(numbers(&turns, &[], &[]), [None; 10]);
        // Voices 2 and 3 are one person, somebody said.
        let lines = [line(1, 0, 100), line(2, 100, 200), line(2, 200, 300)];
        assert_eq!(numbers(&turns, &lines, &[])[1..4], [Some(2), Some(1), None]);
        assert_eq!(
            numbers(&turns, &lines, &[2])[1..4],
            [Some(2), Some(1), Some(2)]
        );
    }

    #[test]
    fn a_split_that_loses_words_is_refused() {
        let whole = "Could we do the sixteenth instead? Yes, that works.";
        assert!(keeps_the_words(
            whole,
            &[
                "Could we do the sixteenth instead?".into(),
                "Yes that works".into()
            ]
        ));
        assert!(!keeps_the_words(
            whole,
            &["Could we do".into(), "works".into()]
        ));
    }

    /// Against recordings whose speakers are known: KALIMA_VOICES is the
    /// model, KALIMA_CLIPS wav files with the truth in a .json beside each.
    #[test]
    #[ignore = "needs the speaker model and clips"]
    fn against_known_speakers() {
        let model = std::env::var("KALIMA_VOICES").unwrap();
        let gpu = std::env::var_os("KALIMA_CPU").is_none();
        for clip in std::env::var("KALIMA_CLIPS").unwrap().split(',') {
            let audio = crate::audio_toolkit::decode_audio_file(Path::new(clip)).unwrap();
            let truth: Vec<(f64, f64, usize, String)> = serde_json::from_str(
                &std::fs::read_to_string(clip.replace(".wav", ".json")).unwrap(),
            )
            .unwrap();
            let started = std::time::Instant::now();
            let turns = listen(Path::new(&model), &audio, gpu).unwrap();
            let took = started.elapsed().as_secs_f32();
            // Every 10 ms of speech: which voice was heard, whose it was.
            let mut met = vec![[0usize; 10]; 8];
            let (mut frames, mut missed) = (0, 0);
            for (from, to, who, _) in &truth {
                let mut at = (*from * RATE as f64) as usize;
                while at < (*to * RATE as f64) as usize {
                    frames += 1;
                    match turns.iter().find(|t| t.range.contains(&at)) {
                        Some(t) => met[*who][t.voice as usize] += 1,
                        None => missed += 1,
                    }
                    at += RATE / 100;
                }
            }
            if std::env::var("KALIMA_SHOW").is_ok() {
                for (who, row) in met
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.iter().any(|n| *n > 0))
                {
                    println!("  speaker {who}: heard as voice {row:?}");
                }
            }
            // Each voice belongs to whoever it was heard with most.
            let right: usize = (0..10)
                .map(|v| (0..8).map(|w| met[w][v]).max().unwrap())
                .sum();
            let voices: std::collections::BTreeSet<u8> = turns.iter().map(|t| t.voice).collect();
            println!(
                "{}: {} voices heard, {:.1}% of speech given to the right one, {:.1}% missed, {} turns (really {}), {took:.1} s for {:.0} s",
                clip.rsplit('/').next().unwrap(),
                voices.len(),
                right as f32 * 100.0 / frames as f32,
                missed as f32 * 100.0 / frames as f32,
                turns.len(),
                truth.len(),
                audio.len() as f32 / RATE as f32
            );
        }
    }

    /// The same recordings as they come in while recording: which voice each
    /// part is given at the time, against whose it was. KALIMA_SPEED plays
    /// them that many times faster than life.
    #[test]
    #[ignore = "needs the speaker model and clips"]
    fn live_against_known_speakers() {
        let model = std::env::var("KALIMA_VOICES").unwrap();
        let gpu = std::env::var_os("KALIMA_CPU").is_none();
        let speed: f32 = std::env::var("KALIMA_SPEED").map_or(8.0, |s| s.parse().unwrap());
        for clip in std::env::var("KALIMA_CLIPS").unwrap().split(',') {
            let audio = crate::audio_toolkit::decode_audio_file(Path::new(clip)).unwrap();
            let truth: Vec<(f64, f64, usize, String)> = serde_json::from_str(
                &std::fs::read_to_string(clip.replace(".wav", ".json")).unwrap(),
            )
            .unwrap();
            let whose = |i: usize| {
                let s = i as f64 / RATE as f64;
                truth
                    .iter()
                    .find(|(a, b, ..)| (*a..*b).contains(&s))
                    .map(|t| t.2)
            };
            let ear = Ear::open(Path::new(&model), gpu).unwrap();
            let started = std::time::Instant::now();
            let (mut cut, mut waits, mut late) = (0, Vec::new(), 0);
            let mut met = vec![[0usize; 10]; 8];
            let (mut frames, mut lines) = (0, Vec::new());
            // Lines that got their name later, as in the app.
            let mut unnamed: Vec<Range<usize>> = Vec::new();
            let mut lags = Vec::new();
            let mut then_met = vec![[0usize; 10]; 8];
            let tick = RATE / 5;
            let ends = || {
                (tick..audio.len() + tick)
                    .step_by(tick)
                    .map(|end| end.min(audio.len()))
            };
            let due = |end: usize| Duration::from_secs_f32(end as f32 / RATE as f32 / speed);
            // Sound keeps coming in while a line waits for its name, as in
            // the app.
            let (ear, audio, due) = (&ear, &audio, &due);
            std::thread::scope(|scope| {
                scope.spawn(move || {
                    let mut from = 0;
                    for end in ends() {
                        std::thread::sleep(due(end).saturating_sub(started.elapsed()));
                        ear.hear(&audio[from..end]);
                        from = end;
                    }
                    ear.finish();
                });
                for end in ends() {
                    std::thread::sleep(due(end).saturating_sub(started.elapsed()));
                    let patience = Duration::from_secs(if end == audio.len() { 60 } else { 0 });
                    let mut name_late = |unnamed: &mut Vec<Range<usize>>| {
                        let (turns, upto) = ear.turns(end, patience).unwrap();
                        unnamed.retain(|line| {
                            if line.end > upto {
                                return true;
                            }
                            for t in within(&turns, line.clone()) {
                                for i in t.range.step_by(RATE / 100) {
                                    if let Some(who) = whose(i) {
                                        then_met[who][t.voice as usize] += 1;
                                    }
                                }
                            }
                            lags.push((end - line.end) as f32 / RATE as f32);
                            false
                        });
                    };
                    if !unnamed.is_empty() {
                        name_late(&mut unnamed);
                    }
                    let range = match super::super::cut_point(&audio[cut..end]) {
                        Some(len) => cut..cut + len,
                        None if end == audio.len() => cut..end,
                        None => continue,
                    };
                    cut = range.end;
                    let asked = std::time::Instant::now();
                    let (turns, upto) = ear.turns(range.end, Duration::from_secs(3)).unwrap();
                    waits.push(asked.elapsed().as_secs_f32());
                    frames += range
                        .clone()
                        .step_by(RATE / 100)
                        .filter(|i| whose(*i).is_some())
                        .count();
                    if upto < range.end {
                        late += 1;
                        unnamed.push(range);
                        if end == audio.len() {
                            name_late(&mut unnamed);
                        }
                        continue;
                    }
                    for t in within(&turns, range.clone()) {
                        for i in t.range.clone().step_by(RATE / 100) {
                            if let Some(who) = whose(i) {
                                met[who][t.voice as usize] += 1;
                                then_met[who][t.voice as usize] += 1;
                            }
                        }
                        lines.push((t.range, t.voice));
                    }
                }
            });
            let share = |met: &[[usize; 10]]| {
                let right: usize = (0..10)
                    .map(|v| met.iter().map(|w| w[v]).max().unwrap())
                    .sum();
                right as f32 * 100.0 / frames as f32
            };
            let people: std::collections::BTreeSet<usize> = truth.iter().map(|t| t.2).collect();
            let voices: std::collections::BTreeSet<u8> = lines.iter().map(|l| l.1).collect();
            let turns = settle(listen(Path::new(&model), &audio, gpu).unwrap());
            let kept = numbers(&turns, &lines, &[]);
            println!(
                "{}: {} people, {} voices live, {:.1}% of speech given to the right one at once, {:.1}% while recording ({:.0} s later at most); {} at the end, {} keep their number; waited {:.2} s, at most {:.2}, {late} of {} late",
                clip.rsplit('/').next().unwrap(),
                people.len(),
                voices.len(),
                share(&met),
                share(&then_met),
                lags.iter().fold(0.0f32, |a, b| a.max(*b)),
                turns.iter().map(|t| t.voice).max().unwrap_or(0),
                kept.iter().flatten().count(),
                waits.iter().sum::<f32>() / waits.len() as f32,
                waits.iter().fold(0.0f32, |a, b| a.max(*b)),
                waits.len(),
            );
        }
    }
}
