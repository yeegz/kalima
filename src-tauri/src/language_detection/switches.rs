//! Where a take switches language, pause or no pause. Overlapping windows of
//! speech are each asked for their language; where the answer changes, the
//! quiet moments in between are tried, and the cut goes where one language
//! is heard right up to it and the other right after.
//!
//! It asks some twenty times for a short take, so it is for a detector on
//! the GPU. It takes a strong accent for a language, as any detector does:
//! the speech model has to agree before its words are used.

use std::ops::Range;

const RATE: usize = 16_000;
const WINDOW: usize = RATE * 3 / 2;
const HOP: usize = WINDOW / 2;
/// Past this much speech, windows no longer overlap.
const LONG: usize = RATE * 30;
/// How likely a window's language must be to count.
const SURE: f32 = 0.9;
/// Speech listened to on each side of a cut.
const SIDE: usize = RATE * 6 / 5;
/// The quietest moments tried for one cut.
const TRIES: usize = 7;
/// Loudness is measured over 40 ms, every 10 ms.
const FRAME: usize = RATE / 25;
const STEP: usize = RATE / 100;

/// The take without its silences, and where each bit of it came from.
struct Speech {
    audio: Vec<f32>,
    /// Start in `audio`, and the stretch of the take it is.
    from: Vec<(usize, Range<usize>)>,
}

impl Speech {
    fn of(take: &[f32], segments: &[Range<usize>]) -> Self {
        let mut speech = Self {
            audio: Vec::new(),
            from: Vec::new(),
        };
        for segment in segments {
            speech.from.push((speech.audio.len(), segment.clone()));
            speech.audio.extend_from_slice(&take[segment.clone()]);
        }
        speech
    }

    /// The moment of the take that is `at` in the speech: the middle of the
    /// pause where two stretches meet.
    fn in_take(&self, at: usize) -> usize {
        let i = self.from.partition_point(|(start, _)| *start <= at) - 1;
        let (start, range) = &self.from[i];
        if at == *start && i > 0 {
            let before = self.from[i - 1].1.end;
            before + (range.start - before) / 2
        } else {
            range.start + (at - start)
        }
    }
}

/// A language's likelihoods for a bit of speech: `(language, p)`, likeliest
/// first.
pub type Heard = Vec<(String, f32)>;

/// The take's runs of one language, covering all of it. Empty when it is all
/// in one language, or `hear` gives up (`None`). `on_switch` is called as soon
/// as more than one language is heard, before the cuts are looked for.
pub fn find(
    take: &[f32],
    segments: &[Range<usize>],
    mut hear: impl FnMut(&[f32]) -> Option<Heard>,
    on_switch: impl FnOnce(),
) -> Vec<(Range<usize>, String)> {
    let speech = Speech::of(take, segments);
    let audio = &speech.audio[..];
    if audio.len() < 2 * WINDOW {
        return Vec::new();
    }
    let hop = if audio.len() > LONG { WINDOW } else { HOP };
    let last = audio.len() - WINDOW;
    let mut starts: Vec<usize> = (0..=last).step_by(hop).collect();
    if starts.last().is_some_and(|s| last - s > hop / 2) {
        starts.push(last);
    }

    // Stretches of windows in one language: language, first, last, how many.
    let mut stretches: Vec<(String, usize, usize, usize)> = Vec::new();
    for (i, start) in starts.iter().enumerate() {
        let Some(heard) = hear(&audio[*start..start + WINDOW]) else {
            return Vec::new();
        };
        let Some((language, _)) = heard.into_iter().next().filter(|(_, p)| *p >= SURE) else {
            continue;
        };
        match stretches.last_mut() {
            Some(s) if s.0 == language => (s.2, s.3) = (i, s.3 + 1),
            _ => stretches.push((language, i, i, 1)),
        }
    }
    // One window alone in the middle is a slip, or a name.
    stretches.retain(|s| s.3 >= 2 || s.1 == 0 || s.2 + 1 == starts.len());
    stretches.dedup_by(|next, kept| {
        let same = next.0 == kept.0;
        if same {
            kept.2 = next.2;
        }
        same
    });
    if stretches.len() < 2 {
        return Vec::new();
    }

    on_switch();

    let loudness = loudness(audio);
    let usual = median(&loudness).max(1e-6);
    let mut runs = Vec::new();
    let mut from = 0;
    for pair in stretches.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let between = starts[a.2] + RATE / 2..starts[b.1] + WINDOW - RATE / 2;
        let mut best: Option<(f32, usize)> = None;
        for (cut, quiet) in moments(&speech, &loudness, usual, between) {
            let before = &audio[cut.saturating_sub(SIDE)..cut];
            let after = &audio[cut..(cut + SIDE).min(audio.len())];
            if before.len() < RATE / 2 || after.len() < RATE / 2 {
                continue;
            }
            let mut fits = |part: &[f32], language: &str| {
                hear(part).map(|heard| {
                    let found = heard.iter().find(|(l, _)| l == language);
                    found.map_or(0.0, |(_, p)| *p)
                })
            };
            let (Some(before), Some(after)) = (fits(before, &a.0), fits(after, &b.0)) else {
                return Vec::new();
            };
            let score = before + after - 0.3 * quiet;
            if best.is_none_or(|(most, _)| score > most) {
                best = Some((score, cut));
            }
        }
        let Some((_, cut)) = best else {
            return Vec::new();
        };
        let cut = speech.in_take(cut);
        runs.push((from..cut, a.0.clone()));
        from = cut;
    }
    if let Some(last) = stretches.pop() {
        runs.push((from..take.len(), last.0));
    }
    runs
}

fn loudness(audio: &[f32]) -> Vec<f32> {
    (0..=audio.len() - FRAME)
        .step_by(STEP)
        .map(|i| {
            let frame = &audio[i..i + FRAME];
            (frame.iter().map(|s| s * s).sum::<f32>() / FRAME as f32).sqrt()
        })
        .collect()
}

fn median(values: &[f32]) -> f32 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f32::total_cmp);
    sorted.get(sorted.len() / 2).copied().unwrap_or(0.0)
}

/// Where a cut could go in `between`, with how loud it is there against the
/// `usual`: the pauses, and the quietest moments of the speech itself.
fn moments(
    speech: &Speech,
    loudness: &[f32],
    usual: f32,
    between: Range<usize>,
) -> Vec<(usize, f32)> {
    let pauses = speech
        .from
        .iter()
        .map(|(start, _)| (*start, 0.0))
        .filter(|(start, _)| between.contains(start));
    let frames = between.start / STEP..(between.end / STEP).min(loudness.len());
    let mut dips: Vec<(usize, f32)> = frames
        .clone()
        .filter(|i| {
            let around = i.saturating_sub(6).max(frames.start)..(i + 7).min(frames.end);
            loudness[around].iter().all(|l| *l >= loudness[*i])
        })
        .map(|i| (i * STEP + FRAME / 2, loudness[i] / usual))
        .collect();
    dips.sort_by(|a, b| a.1.total_cmp(&b.1));
    dips.truncate(TRIES);
    pauses.chain(dips).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Speech where every sample says its language by its sign, loud but for
    /// the dips given.
    fn take(parts: &[(f32, f32)], dips: &[f32]) -> Vec<f32> {
        let mut audio = Vec::new();
        for (sign, seconds) in parts {
            audio.extend(vec![*sign; (seconds * RATE as f32) as usize]);
        }
        for dip in dips {
            let at = (dip * RATE as f32) as usize;
            audio[at - 400..at + 400]
                .iter_mut()
                .for_each(|s| *s *= 0.05);
        }
        audio
    }

    fn hear(part: &[f32]) -> Option<Heard> {
        let up = part.iter().filter(|s| **s > 0.0).count() as f32 / part.len() as f32;
        let mut heard = vec![("en".to_string(), up), ("fr".to_string(), 1.0 - up)];
        heard.sort_by(|a, b| b.1.total_cmp(&a.1));
        Some(heard)
    }

    fn seconds(runs: &[(Range<usize>, String)]) -> Vec<(f32, &str)> {
        runs.iter()
            .map(|(r, l)| {
                (
                    (r.end as f32 / RATE as f32 * 10.0).round() / 10.0,
                    l.as_str(),
                )
            })
            .collect()
    }

    #[test]
    fn a_switch_without_a_pause_is_cut_in_the_quiet_moment() {
        let audio = take(&[(1.0, 4.0), (-1.0, 4.0)], &[1.0, 3.2, 4.0, 5.1, 7.0]);
        let runs = find(&audio, &[0..audio.len()], hear, || {});
        assert_eq!(seconds(&runs), [(4.0, "en"), (8.0, "fr")]);
        assert_eq!(runs[0].0.end, runs[1].0.start);
    }

    #[test]
    fn a_switch_is_told_before_it_is_cut() {
        let audio = take(&[(1.0, 4.0), (-1.0, 4.0)], &[4.0]);
        let asked = std::cell::Cell::new(0);
        let told_at = std::cell::Cell::new(None);
        let count = |part: &[f32]| {
            asked.set(asked.get() + 1);
            hear(part)
        };
        find(&audio, &[0..audio.len()], count, || {
            told_at.set(Some(asked.get()))
        });
        assert!(told_at.get().is_some_and(|at| at < asked.get()));
        let one = take(&[(1.0, 8.0)], &[]);
        find(&one, &[0..one.len()], hear, || panic!("no switch here"));
    }

    #[test]
    fn there_and_back_makes_three() {
        let audio = take(&[(1.0, 4.0), (-1.0, 3.5), (1.0, 4.0)], &[4.0, 7.5]);
        let runs = find(&audio, &[0..audio.len()], hear, || {});
        assert_eq!(seconds(&runs), [(4.0, "en"), (7.5, "fr"), (11.5, "en")]);
    }

    #[test]
    fn a_cut_in_a_pause_lands_in_its_middle() {
        let mut audio = take(&[(1.0, 4.0)], &[]);
        audio.extend(vec![0.0; RATE]);
        audio.extend(take(&[(-1.0, 4.0)], &[]));
        let runs = find(&audio, &[0..4 * RATE, 5 * RATE..9 * RATE], hear, || {});
        assert_eq!(seconds(&runs), [(4.5, "en"), (9.0, "fr")]);
    }

    #[test]
    fn one_language_a_name_or_too_little_speech_is_no_switch() {
        let one = take(&[(1.0, 9.0)], &[2.0, 5.0]);
        assert!(find(&one, &[0..one.len()], hear, || {}).is_empty());
        let name = take(&[(1.0, 4.0), (-1.0, 0.8), (1.0, 4.0)], &[4.0, 4.8]);
        assert!(find(&name, &[0..name.len()], hear, || {}).is_empty());
        let short = take(&[(1.0, 1.0), (-1.0, 1.0)], &[1.0]);
        assert!(find(&short, &[0..short.len()], hear, || {}).is_empty());
        assert!(find(&[], &[], hear, || {}).is_empty());
        // The detector stopped answering.
        let mixed = take(&[(1.0, 4.0), (-1.0, 4.0)], &[4.0]);
        assert!(find(&mixed, &[0..mixed.len()], |_| None, || {}).is_empty());
    }
}
