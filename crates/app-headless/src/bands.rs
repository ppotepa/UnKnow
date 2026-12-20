//! The bands of the 100-day run without a player (packet 8S4), written down from the table of
//! `docs/overmind.md#measured-state` (release run of ten seeds, 100 days each, living town, organic speech, no
//! chain): each band is the lowest and highest per-seed figure of that table, widened outward to whole
//! numbers. A run of 100 days that leaves a band is a regression to look at, not a failure of its own.
//! A run prints its figures against them at the end (`report`) when it was 100 days long.

/// Talks a day (mean over the 100 days): the table's 38.65 to 61.97.
pub const TALKS_A_DAY: (u32, u32) = (38, 62);
/// Quarrels a day: the table's 5.69 to 12.28.
pub const QUARRELS_A_DAY: (u32, u32) = (5, 13);
/// Mood, the mean of the daily level in percent: the table's 25.4 to 40.8.
pub const MOOD_PERCENT: (u32, u32) = (25, 41);
/// Loaves eaten in the 100 days: the table's 1854 to 1867.
pub const LOAVES_EATEN: (u32, u32) = (1850, 1870);
/// The run length the bands are for.
pub const DAYS: u32 = 100;
/// Hungry on a median day under one in ten, in people of thirty: fewer than 3.
#[allow(dead_code)]
pub const HUNGRY_MEDIAN_BELOW: u32 = 3;

fn verdict(value: u32, band: (u32, u32)) -> &'static str {
    if (band.0..=band.1).contains(&value) { "inside" } else { "OUTSIDE" }
}

/// One line of the figures against the bands; `loaves` is none when the run has no ledger.
pub fn report(talks: u32, quarrels: u32, mood_sum: u32, loaves: Option<u32>) -> String {
    let (talks, quarrels, mood) = (talks / DAYS, quarrels / DAYS, mood_sum / DAYS);
    let mut s = format!(
        "bands (100 days): talks a day {talks} {} {:?}, quarrels a day {quarrels} {} {:?}, mood {mood}% {} {:?}",
        verdict(talks, TALKS_A_DAY), TALKS_A_DAY, verdict(quarrels, QUARRELS_A_DAY), QUARRELS_A_DAY, verdict(mood, MOOD_PERCENT), MOOD_PERCENT
    );
    if let Some(n) = loaves {
        s.push_str(&format!(", loaves eaten {n} {} {:?}", verdict(n, LOAVES_EATEN), LOAVES_EATEN));
    }
    s
}
