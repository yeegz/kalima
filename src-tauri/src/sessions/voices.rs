//! Who is talking: tells the voices on one recording apart by how they sound.
//! It knows them as voice 1, 2, 3 or 4, in the order they first speak, never
//! by name; the person can name them. Runs on this computer, once
//! the session is over: voices are only told apart well when all of them
//! have been heard.

use std::ops::Range;
use std::path::Path;

use crate::engine_supervisor::{hear_voices, Heard};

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
    let sample = |ms: i64| ((ms.max(0) as usize) * RATE / 1000).min(audio.len());
    let mut turns: Vec<Turn> = heard
        .into_iter()
        .map(|h| Turn {
            voice: h.voice.clamp(1, 9) as u8,
            range: sample(h.from_ms)..sample(h.to_ms),
        })
        .collect();
    turns.sort_by_key(|t| t.range.start);
    Ok(turns)
}

/// More threads than free cores wait for each other and make it far slower.
fn on_the_cpu(model: &Path, audio: &[f32]) -> Result<Vec<Heard>, String> {
    let threads = if crate::language_detection::computer_is_busy() {
        1
    } else {
        4
    };
    hear_voices(model, audio, false, threads)
}

/// Less than this in a whole session isn't a person in it: a cough, a door,
/// one voice heard as two for a moment.
const VOICE_MIN: usize = 3 * RATE;
/// A shorter bit stays with whoever spoke around it.
const STRETCH_MIN: usize = RATE * 6 / 10;

/// `turns` without the voices that hardly spoke, numbered in the order the
/// rest first speak.
pub fn settle(mut turns: Vec<Turn>) -> Vec<Turn> {
    let mut spoke = [0usize; 10];
    for t in &turns {
        spoke[t.voice as usize] += t.range.len();
    }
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
}
