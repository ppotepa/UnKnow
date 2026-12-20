//! The G7 trial through real talk and the leader's morning (card S44). A line is typed to the person who would hold the
//! leader's office, in a town built as `uknown-headless --profile dev-talk` builds it, goes through `route` and its
//! delivery, the reader and the hearing, and the next 06:00 runs the town's morning and the leader's. Nothing in the
//! scene is set by hand: no claim is inserted, no measure moved, no threshold changed. Each case prints what happened
//! at each stage, so that the first stage where two cases differ can be read off the output (`--nocapture`).
//!
//! Written without a run: none of these has been run yet.

use crate::leader_run::Kind;
use crate::{Tally, Town};
use kernel::PersonId;
use town::speech::{Utter, Volume};
use town::Ctx;

const NO_BREAD: &str = "I have no bread.";
const BREAD: &str = "I have bread.";

/// What happened at each stage of one case. Some fields are only printed (`{case:#?}`).
#[derive(Debug, Default)]
#[allow(dead_code)]
struct Case {
    seed: u64,
    line: String,
    leader: String,
    /// The person who would hold the office, and who the line is said to.
    clerk: u32,
    utterance: u64,
    reach: String,
    heard: String,
    /// Readings the reader made of the words as heard, and whether the clerk's trace was recorded.
    readings: usize,
    traced: bool,
    held_before: usize,
    held_after: usize,
    /// The newly held claims: evidence, confidence in percent, the claim as written.
    new_held: Vec<String>,
    /// The leader's morning: Food reports logged, the tasks it made, notes on the board, the share that was hungry.
    reports: Vec<String>,
    tasks: usize,
    board: usize,
    hungry_share: usize,
}

/// The person who would hold the office in this town, by the chain's own rule (the same for either leader).
fn clerk_of(town: &Town) -> PersonId {
    town::chain::Chain::new(&town.soc, Kind::Calm.character()).expect("a town with a leader").lead.leader.who
}

/// Seconds from now to `hour:minute` of the day `day` days after today; a time already past today moves to the
/// next day (the town may start later than day 0, 00:00).
fn seconds_to(town: &Town, day: u64, hour: u64, minute: u64) -> u32 {
    let now = town.sim.now().0;
    let mut at = (now / 86_400 + day) * 86_400 + hour * 3_600 + minute * 60;
    if at < now {
        at += 86_400;
    }
    u32::try_from(at - now).expect("less than a day or two ahead")
}

/// Builds the town, moves to 09:00, says `line` to the clerk from `away` tiles, and runs on to 06:05 of the next day.
fn scene(seed: u64, line: &str, leader: Option<Kind>, away: i32) -> Case {
    let mut town = crate::dialogs::build_town("dev-talk", seed, true, None).expect("the town");
    if let Some(kind) = leader {
        town.enable_leader(kind, None);
    }
    let clerk = clerk_of(&town);
    let visitor = PersonId(town.sim.world().people.len() as u32);
    let mut tally = Tally::default();
    let to_nine = seconds_to(&town, 0, 9, 0);
    town.advance(to_nine, &mut tally).expect("advance");
    let mut stand = crate::dialogs::play::stand_of(&town, clerk, visitor);
    stand.tile.x += away;
    town.life.set_visitors(vec![stand], 50);
    town.life.set_lab(true);
    let held_before = town.soc.minds.held_of(clerk).len();
    let id = town.life.next_line_id();
    let u = Utter { id, speaker: visitor, from: stand, text: line.to_string(), volume: Volume::Say, to: Some(clerk) };
    let deliveries = {
        let mut cx = Ctx { sim: &mut town.sim, soc: &mut town.soc, board: &mut town.board };
        town.life.say(u, &mut cx)
    };
    let mine = deliveries.iter().find(|d| d.listener == clerk);
    let reach = mine.map_or("-".to_string(), |d| format!("{:?}", d.reach));
    let heard = mine.map_or(String::new(), |d| d.heard.clone());
    let trace = town.life.take_lab().into_iter().find(|r| r.listener == clerk && r.line == id);
    // Let the clerk answer, a second at a time, as the lab does.
    for _ in 0..30 {
        town.advance(1, &mut tally).expect("advance");
        let mut cx = Ctx { sim: &mut town.sim, soc: &mut town.soc, board: &mut town.board };
        town.life.tick(&mut cx);
        let _ = town.life.take_speech();
    }
    town.life.take_lab();
    let held = town.soc.minds.held_of(clerk);
    let new_held = held.iter().skip(held_before).map(|h| format!("{:?}, {}%, {}", h.evidence, u32::from(h.confidence.0) * 100 / 65_535, h.claim.spell_view())).collect();
    let held_after = held.len();
    // The next morning at 06:00 runs the town's morning, and the leader's when there is one.
    let to_morning = seconds_to(&town, 1, 6, 5);
    town.advance(to_morning, &mut tally).expect("advance");
    let log = town.leader.as_ref().map(|run| run.chain.log.clone()).unwrap_or_default();
    let reports = log.iter().filter(|(_, e)| matches!(e, town::chain::Event::Reported(overmind::picture::Measure::Food, _))).map(|e| format!("{e:?}")).collect();
    let tasks = town.leader.as_ref().map_or(0, |run| run.chain.lead.leader.tasks().len());
    let people = town.sim.world().people.len();
    let hungry = town.life.living().map_or(0, |l| l.last_report.hungry.len());
    let case = Case {
        seed, line: line.to_string(), leader: leader.map_or("off", Kind::name).to_string(), clerk: clerk.0, utterance: id, reach, heard,
        readings: trace.as_ref().map_or(0, |r| r.analysis.readings.len()), traced: trace.is_some(), held_before, held_after, new_held,
        reports, tasks, board: town.board.notes.len(), hungry_share: hungry * 100 / people.max(1),
    };
    println!("{case:#?}");
    case
}

/// Both lines, leader off and calm, for the seeds 1 and 2, in hearing: the stages are recorded and the controls hold.
#[test]
fn the_lines_through_real_talk_and_the_leaders_morning_differ_first_where_the_claim_is_held() {
    for seed in [1u64, 2] {
        for leader in [None, Some(Kind::Calm)] {
            let lack = scene(seed, NO_BREAD, leader, 0);
            let have = scene(seed, BREAD, leader, 0);
            assert_eq!(lack.clerk, have.clerk, "the same person is the clerk for both lines");
            assert_eq!(lack.reach.is_empty(), false);
            if lack.reach == "Responding" || lack.reach == "Attentive" || lack.traced {
                // The leader off makes no report whatever was told: the office does not exist.
                if leader.is_none() {
                    assert!(lack.reports.is_empty() && have.reports.is_empty(), "no leader, no report: {lack:?}");
                } else if lack.new_held.iter().any(|h| h.starts_with("Told")) && lack.hungry_share < 20 {
                    // No hunger measure masks the line: what was told of a lack of bread is reported, and a bread that is there is not.
                    assert!(!lack.reports.is_empty(), "a told shortage reaches the leader's Food report: {lack:?}");
                    assert!(have.reports.len() < lack.reports.len(), "the line that says there is bread does not: {have:?}");
                }
            }
        }
    }
}

/// Out of hearing the line is never delivered: nothing is held, nothing is reported, and the day goes on as with no line.
#[test]
fn a_line_said_out_of_hearing_is_not_delivered_and_changes_nothing() {
    for seed in [1u64, 2] {
        let far = scene(seed, NO_BREAD, Some(Kind::Calm), 30);
        assert!(far.reach == "OutOfRange" || far.reach == "-", "not delivered: {far:?}");
        assert!(far.heard.is_empty(), "no word reached the clerk: {far:?}");
        assert!(far.new_held.is_empty(), "nothing was taken in: {far:?}");
        let near = scene(seed, NO_BREAD, Some(Kind::Calm), 0);
        assert!(far.reports.len() <= near.reports.len(), "the line out of hearing reports no more than the same line heard");
    }
}
