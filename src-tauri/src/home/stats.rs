//! Home's week line: words and talking time per day, kept as totals only
//! (no text), summed over the last seven days.

use chrono::{Duration, NaiveDate};
use serde::Serialize;
use specta::Type;

/// Typing speed the time saved is measured against, in words a minute.
pub const TYPING_WPM: f64 = 40.0;

/// Below this much talking, a pace would be noise.
const MIN_TALK_MS_FOR_PACE: u64 = 5_000;

/// One day's totals as stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayTotal {
    pub day: NaiveDate,
    pub words: u64,
    pub talk_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
pub struct DayWords {
    /// Local date, `YYYY-MM-DD`.
    pub date: String,
    pub words: u32,
}

/// The last seven days, today included.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Type)]
pub struct WeekStats {
    pub words: u32,
    pub talk_seconds: u32,
    /// The seven days before these.
    pub last_week_words: u32,
    /// Oldest first; the last one is today.
    pub days: Vec<DayWords>,
    /// Words a minute of talking; `None` with too little talking to say.
    pub pace_wpm: Option<u32>,
    /// Minutes typing these words at [`TYPING_WPM`] would have taken, less
    /// the time spent saying them.
    pub saved_minutes: u32,
}

fn clamp_u32(n: u64) -> u32 {
    n.min(u32::MAX as u64) as u32
}

/// Sums `totals` into the week ending `today`.
pub fn week_stats(totals: &[DayTotal], today: NaiveDate) -> WeekStats {
    let first = today - Duration::days(6);
    let before = first - Duration::days(7);
    let in_week = |d: NaiveDate| d >= first && d <= today;
    let in_last_week = |d: NaiveDate| d >= before && d < first;

    let words: u64 = totals
        .iter()
        .filter(|t| in_week(t.day))
        .map(|t| t.words)
        .sum();
    let talk_ms: u64 = totals
        .iter()
        .filter(|t| in_week(t.day))
        .map(|t| t.talk_ms)
        .sum();
    let last_week_words: u64 = totals
        .iter()
        .filter(|t| in_last_week(t.day))
        .map(|t| t.words)
        .sum();

    let days = (0..7)
        .map(|k| {
            let day = first + Duration::days(k);
            DayWords {
                // NaiveDate displays as ISO 8601, YYYY-MM-DD.
                date: day.to_string(),
                words: clamp_u32(
                    totals
                        .iter()
                        .filter(|t| t.day == day)
                        .map(|t| t.words)
                        .sum(),
                ),
            }
        })
        .collect();

    let talk_minutes = talk_ms as f64 / 60_000.0;
    let pace_wpm = (talk_ms >= MIN_TALK_MS_FOR_PACE && words > 0)
        .then(|| (words as f64 / talk_minutes).round() as u32);
    let saved_minutes = (words as f64 / TYPING_WPM - talk_minutes).max(0.0).round() as u32;

    WeekStats {
        words: clamp_u32(words),
        talk_seconds: clamp_u32(talk_ms / 1000),
        last_week_words: clamp_u32(last_week_words),
        days,
        pace_wpm,
        saved_minutes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn total(d: &str, words: u64, talk_min: f64) -> DayTotal {
        DayTotal {
            day: day(d),
            words,
            talk_ms: (talk_min * 60_000.0) as u64,
        }
    }

    #[test]
    fn the_boards_week_adds_up() {
        // The board: 4,812 words in 34 minutes this week, 4,172 the week before.
        let today = day("2026-12-08");
        let counts: [u32; 7] = [610, 940, 520, 180, 0, 1190, 1372];
        let mut totals: Vec<DayTotal> = counts
            .iter()
            .enumerate()
            .map(|(k, &w)| DayTotal {
                day: today - Duration::days(6 - k as i64),
                words: u64::from(w),
                talk_ms: 0,
            })
            .collect();
        totals[6].talk_ms = 34 * 60_000;
        totals.push(total("2026-12-01", 4000, 30.0));
        totals.push(total("2026-11-25", 172, 2.0));
        // Too old for either week.
        totals.push(total("2026-11-24", 999, 9.0));

        let s = week_stats(&totals, today);
        assert_eq!(s.words, 4812);
        assert_eq!(s.talk_seconds, 34 * 60);
        assert_eq!(s.last_week_words, 4172);
        assert_eq!(s.pace_wpm, Some(142));
        // 4,812 words typed at 40 a minute is 120.3 min; said in 34.
        assert_eq!(s.saved_minutes, 86);
        assert_eq!(s.days.len(), 7);
        assert_eq!(s.days[0].date, "2026-12-02");
        assert_eq!(s.days[6].date, "2026-12-08");
        assert_eq!(
            s.days.iter().map(|d| d.words).collect::<Vec<_>>(),
            counts.to_vec()
        );
    }

    #[test]
    fn an_empty_week_says_nothing_about_pace() {
        let s = week_stats(&[], day("2026-12-08"));
        assert_eq!(s.words, 0);
        assert_eq!(s.pace_wpm, None);
        assert_eq!(s.saved_minutes, 0);
        assert!(s.days.iter().all(|d| d.words == 0));
    }

    #[test]
    fn slow_talking_never_saves_negative_time() {
        let s = week_stats(&[total("2026-12-08", 20, 2.0)], day("2026-12-08"));
        assert_eq!(s.pace_wpm, Some(10));
        assert_eq!(s.saved_minutes, 0);
    }

    #[test]
    fn a_few_seconds_of_talking_has_no_pace() {
        let s = week_stats(
            &[DayTotal {
                day: day("2026-12-08"),
                words: 3,
                talk_ms: 1_200,
            }],
            day("2026-12-08"),
        );
        assert_eq!(s.pace_wpm, None);
    }
}
