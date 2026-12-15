//! Mixed-language takes: someone who speaks Arabic and English may switch
//! halfway through a dictation. One language for the whole take would make the
//! model write the English part in Arabic (or the other way round), so the take
//! is cut at pauses into pieces, each piece's language is detected, and
//! neighbouring pieces in the same language are joined into runs. Each run is
//! then transcribed in its own language.
//!
//! Everything here is pure; `TranscriptionManager` runs the detector.

use std::ops::Range;

/// A piece needs this much speech for its language to be worth detecting.
/// Shorter pauses-apart bits join their neighbour.
pub const MIN_PIECE_SPEECH_SAMPLES: usize = 16_000 * 3 / 2;

/// A take with less speech than this isn't split: there is too little of it
/// for two languages to be told apart reliably.
pub const MIN_SPLIT_SPEECH_SAMPLES: usize = 16_000 * 3;

/// Pieces of a take: whole speech segments grouped until each has at least
/// [`MIN_PIECE_SPEECH_SAMPLES`] of speech. A short last group joins the one
/// before it. Each piece is the span from its first segment's start to its
/// last segment's end.
pub fn pieces(segments: &[Range<usize>]) -> Vec<Range<usize>> {
    let mut pieces: Vec<(Range<usize>, usize)> = Vec::new();
    let mut open: Option<(Range<usize>, usize)> = None;
    for segment in segments {
        let speech = segment.len();
        let (range, total) = match open.take() {
            Some((range, total)) => (range.start..segment.end, total + speech),
            None => (segment.clone(), speech),
        };
        if total >= MIN_PIECE_SPEECH_SAMPLES {
            pieces.push((range, total));
        } else {
            open = Some((range, total));
        }
    }
    if let Some((range, total)) = open {
        match pieces.last_mut() {
            Some((last, last_total)) => {
                last.end = range.end;
                *last_total += total;
            }
            None => pieces.push((range, total)),
        }
    }
    pieces.into_iter().map(|(range, _)| range).collect()
}

/// Runs of one language over `samples` of audio, from `pieces` and the
/// language detected for each (`None`: too unsure to say). An unsure piece
/// takes the whole take's language (`base`) when there is one, else its
/// neighbour's: guessing a switch wrong forces a language on speech that
/// isn't in it, and the words come out translated. Cuts fall in the middle
/// of the pause between two runs, so no audio is lost. Empty when no piece
/// was detected.
pub fn runs(
    pieces: &[Range<usize>],
    detected: &[Option<String>],
    samples: usize,
    base: Option<&str>,
) -> Vec<(Range<usize>, String)> {
    debug_assert_eq!(pieces.len(), detected.len());
    let based: Vec<Option<String>>;
    let detected = match base {
        Some(base) => {
            based = detected
                .iter()
                .map(|l| Some(l.clone().unwrap_or_else(|| base.to_string())))
                .collect();
            &based[..]
        }
        None => detected,
    };
    // Fill each unsure piece from the piece before it, then the first ones
    // from the first piece that is sure.
    let mut filled: Vec<Option<String>> = Vec::with_capacity(detected.len());
    let mut last: Option<String> = None;
    for language in detected {
        if language.is_some() {
            last = language.clone();
        }
        filled.push(last.clone());
    }
    let Some(first) = detected.iter().flatten().next().cloned() else {
        return Vec::new();
    };
    for language in filled.iter_mut() {
        if language.is_some() {
            break;
        }
        *language = Some(first.clone());
    }

    let mut runs: Vec<(Range<usize>, String)> = Vec::new();
    for (i, (piece, language)) in pieces.iter().zip(filled).enumerate() {
        let language = language.expect("filled above");
        let start = if i == 0 {
            0
        } else {
            let before = &pieces[i - 1];
            before.end + piece.start.saturating_sub(before.end) / 2
        };
        let end = if i + 1 == pieces.len() {
            samples
        } else {
            piece.end + pieces[i + 1].start.saturating_sub(piece.end) / 2
        };
        match runs.last_mut() {
            Some((range, same)) if *same == language => range.end = end,
            _ => runs.push((start..end, language)),
        }
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: usize = 16_000;

    fn lang(code: &str) -> Option<String> {
        Some(code.to_string())
    }

    #[test]
    fn short_segments_group_until_they_have_enough_speech() {
        // 1 s, 1 s, 2 s, 0.5 s of speech with gaps.
        let segments = [0..S, 2 * S..3 * S, 4 * S..6 * S, 7 * S..7 * S + S / 2];
        assert_eq!(pieces(&segments), vec![0..3 * S, 4 * S..7 * S + S / 2]);
        // Too little for even one piece: one piece anyway.
        assert_eq!(pieces(&[0..S / 2]), vec![0..S / 2]);
        assert!(pieces(&[]).is_empty());
    }

    #[test]
    fn a_switch_makes_two_runs_cut_in_the_pause() {
        let pieces = [0..2 * S, 3 * S..5 * S, 7 * S..9 * S];
        let runs = runs(&pieces, &[lang("ar"), lang("ar"), lang("en")], 10 * S, None);
        assert_eq!(
            runs,
            vec![
                (0..6 * S, "ar".to_string()),
                (6 * S..10 * S, "en".to_string())
            ]
        );
    }

    #[test]
    fn an_unsure_piece_takes_its_neighbours_language() {
        let pieces = [0..2 * S, 3 * S..5 * S, 6 * S..8 * S];
        let one = runs(&pieces, &[lang("en"), None, lang("en")], 8 * S, None);
        assert_eq!(one, vec![(0..8 * S, "en".to_string())]);
        // Unsure at the start: the first sure piece's language.
        let start = runs(&pieces, &[None, lang("ar"), lang("en")], 8 * S, None);
        assert_eq!(start[0], (0..5 * S + S / 2, "ar".to_string()));
        assert_eq!(start.len(), 2);
        assert!(runs(&pieces, &[None, None, None], 8 * S, None).is_empty());
    }

    #[test]
    fn unsure_pieces_keep_the_takes_language() {
        let pieces = [0..2 * S, 3 * S..5 * S, 6 * S..8 * S, 9 * S..11 * S];
        let runs = runs(
            &pieces,
            &[lang("ar"), lang("en"), None, None],
            12 * S,
            Some("ar"),
        );
        let langs: Vec<_> = runs.iter().map(|(_, l)| l.as_str()).collect();
        assert_eq!(langs, ["ar", "en", "ar"]);
    }
}
