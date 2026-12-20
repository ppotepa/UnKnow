//! Waiting: a talk kept waiting follows the table of `wait.rs` (moved whole from `qa_tests.rs`).

use super::*;

// ---------------------------------------------------------------------------------------
// 6. Waiting
// ---------------------------------------------------------------------------------------

/// Frames per game second while a talk is open (`converse::TALK_FRAMES`).
const TALK_FRAMES: u32 = 6;

/// What one talk with one person came to.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Waited {
    who: u32,
    kind: String,
    patience: u32,
    /// The reply after a short pause, and the mood then.
    short: Option<talk::Act>,
    short_mood: Option<town::wait::Mood>,
    /// The reply after a long pause (restless, not yet gone).
    long: Option<talk::Act>,
    /// The wait before the overlong pause, and the game seconds they stood it.
    last_wait: u32,
    stood: u64,
    /// The line in their thread and the chronicle's line of their leaving.
    line: String,
    chronicle: String,
    hash: u64,
}

fn kind_of(p: &town::wait::Person) -> String {
    format!(
        "{} soc{} warm{} irr{} anx{} susp{} fam{} like{} trust{}",
        if p.busy { "busy" } else { "free" },
        p.sociability,
        p.warmth,
        p.irritability,
        p.anxiety,
        p.suspicion,
        p.familiarity,
        p.liking,
        p.trust
    )
}

/// Says a line the person has not been asked yet: Ask, about the first topic not asked,
/// in plain words. True when a line was said (the wait counted it).
fn say_line(g: &mut Game) -> bool {
    let before = g.life.waiting().map_or(0, |w| w.lines);
    for down in 0..6 {
        let keys = format!("Z{}Z,Z", ",Down".repeat(down) + ",");
        crate::feed(g, &keys);
        if g.life.waiting().map_or(0, |w| w.lines) > before || g.conv.is_none() {
            return g.conv.is_some();
        }
        // Not said: back to the first stage for the next try.
        while g.conv.as_ref().is_some_and(|c| c.stage != crate::converse::Stage::Group) {
            crate::feed(g, "X");
        }
    }
    false
}

fn steps(g: &mut Game, frames: u32) {
    for _ in 0..frames {
        g.step();
    }
}

/// The same talk with one person: a short pause and a line, a long pause and a line, then
/// an overlong pause. None when the person cannot be talked to here.
fn talk_with(seed: &str, warp: &str, who: PersonId) -> Option<Waited> {
    // The menu talk of old speech, with the living world off as it was before organic speech.
    let mut g = crate::session(&crate::parse_options(&args(&["--seed", seed, "--warp", warp, "--living", "off"])), true);
    g.life.set_speech_mode(town::organic::SpeechMode::Old);
    g.screen = Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
    if !g.with_player(who) || g.sim.bodies()[who.index()].inside.is_some() {
        return None;
    }
    (g.x, g.y) = g.feet(who);
    g.begin_talk(who);
    let w = *g.life.waiting().filter(|w| w.who == who)?;
    let person = town::wait::Person::of(who, g.player, &g.sim, &g.soc);
    assert_eq!(w.length, town::wait::patience(&person), "the wait is the table's");
    let gone = |g: &Game| g.conv.as_ref().is_none_or(|c| c.who != who);

    // Short: a third of the wait, then a line.
    steps(&mut g, w.length * 30 / 100 * TALK_FRAMES);
    if gone(&g) {
        return None;
    }
    let short_mood = g.life.waiting().map(|w| w.mood);
    if !say_line(&mut g) {
        return None;
    }
    let short = g.conv.as_ref().and_then(|c| c.reply);
    // Long: past restlessness, short of leaving, then a line.
    let w2 = *g.life.waiting()?;
    steps(&mut g, w2.length * 80 / 100 * TALK_FRAMES);
    if gone(&g) {
        return None;
    }
    assert_eq!(g.life.waiting().map(|w| w.mood), Some(town::wait::Mood::Restless), "restless at 80 percent");
    if !say_line(&mut g) {
        return None;
    }
    let long = g.conv.as_ref().and_then(|c| c.reply);
    // Overlong: wait three times the wait; they leave when it runs out.
    let w3 = *g.life.waiting()?;
    let began = g.sim.now();
    let mut n = 0;
    while !gone(&g) && n < 3 * w3.length * TALK_FRAMES {
        g.step();
        n += 1;
    }
    let stood = g.sim.now().since(began);
    let line = g.lines.in_thread(crate::lines::Thread::Person(who)).last().map(|l| l.text.clone()).unwrap_or_default();
    g.jot_end();
    let name = g.journal.name(who);
    let chronicle = g.journal.lines_from(0).iter().find(|l| l.contains("OP TALK_LEFT") && l.contains(&name)).cloned().unwrap_or_default();
    Some(Waited {
        who: who.0,
        kind: kind_of(&person),
        patience: w.length,
        short,
        short_mood,
        long,
        last_wait: w3.length,
        stood,
        line,
        chronicle: chronicle.trim().to_string(),
        hash: g.hash(),
    })
}

#[test]
fn a_talk_kept_waiting_follows_the_table_of_wait_rs_for_several_people() {
    let mut all = Vec::new();
    for (seed, warp) in [("1", "0"), ("2", "0"), ("1", "420"), ("2", "420"), ("127", "180")] {
        let g = crate::session(&crate::parse_options(&args(&["--seed", seed, "--warp", warp])), false);
        let outdoors: Vec<PersonId> = (0..g.player.0).map(PersonId).filter(|&w| g.sim.bodies()[w.index()].inside.is_none()).collect();
        for who in outdoors.into_iter().take(5) {
            let Some(a) = talk_with(seed, warp, who) else { continue };
            assert_eq!(talk_with(seed, warp, who).as_ref(), Some(&a), "two runs agree: seed {seed} warp {warp} {who:?}");
            println!("QA wait: seed {seed} warp {warp} {a:?}");
            all.push(a);
        }
    }
    assert!(all.len() >= 4, "too few people could be kept waiting: {}", all.len());
    for a in &all {
        // A short pause: they listen and answer.
        // (Whether they answer kindly is the rules' business; it is printed, not asserted.)
        assert_eq!(a.short_mood, Some(town::wait::Mood::Attending), "{a:?}");
        // A long pause: they brush the line off.
        assert_eq!(a.long, Some(talk::Act::Refuse), "{a:?}");
        // Overlong: they leave when the wait runs out, the player is told why, and the
        // chronicle has the leaving with its cause.
        if a.line.contains("has waited long enough") {
            // Measured from the end of the line, a game second after the wait began.
            assert!(a.stood + 1 >= u64::from(a.last_wait) && a.stood <= u64::from(a.last_wait), "{a:?}");
            assert!(a.chronicle.contains(&format!("waited:{}", a.last_wait)), "{a:?}");
            assert!(a.chronicle.contains("why:patience") && a.chronicle.contains("because:#"), "{a:?}");
        } else {
            assert!(a.chronicle.contains("why:"), "left with no recorded cause: {a:?}");
        }
    }
    // The order of patience is the table's: of those who left for patience, whoever waits
    // longer by `wait.rs` stood the overlong pause longer.
    let left: Vec<&Waited> = all.iter().filter(|a| a.line.contains("has waited long enough")).collect();
    assert!(left.len() >= 3, "too few left for patience: {}", left.len());
    for a in &left {
        for b in &left {
            if a.patience > b.patience {
                assert!(a.stood >= b.stood, "{a:?} {b:?}");
            }
        }
    }
}
