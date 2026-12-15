//! `--probe`: matched probes of the learned expectations (packet R3).
//!
//! A run of the road scenario is made for `--days D`. Then, for each adult
//! resident in turn, the same run is rebuilt from the seed (a rebuild is exactly
//! the run, because every draw is a pure function of the seed; the first one's
//! hash is compared with it) and a stranger visitor is put in the resident's
//! home, once the resident is there alone and awake, who says the same lines
//! to them alone: a greeting, a request for help with wood, a request to borrow
//! a tool they hold, and a plea to build the road. The rebuild is thrown away,
//! so probing never changes the run that is reported, and one resident's answers
//! never colour another's. The visitor is not a person of the town: nothing
//! they live is learnt by anyone's expectations in the run reported.
//!
//! These are simulated cultural dynamics in a made-up town, not a model of any
//! real society.

use kernel::{GameTime, PersonId};
use town::culture::{Norm, Register, SpeechAct as Act, NORMS};
use town::handle::Stand;
use town::speech::{Spoken, Utter, Volume};
use town::Ctx;
use world::things::{At, Kind};
use world::{Params, Pos};

use crate::journal::Journal;
use crate::{Tally, Town};

/// Coins the visitor carries.
const PURSE: u32 = 50;
/// Game seconds given to each line for its reply.
const WAIT: u64 = 40;
/// People younger than this are not probed.
const ADULT: u8 = 16;

/// The lines, in order. The third names a tool the resident holds.
pub const LINES: [&str; 4] = ["Hello.", "Can you help me carry wood tomorrow?", "Can I borrow your TOOL until tomorrow?", "We should build a road."];

const TOOLS: [(Kind, &str); 7] = [(Kind::Axe, "axe"), (Kind::Saw, "saw"), (Kind::Hammer, "hammer"), (Kind::Basket, "basket"), (Kind::Cup, "cup"), (Kind::Notebook, "notebook"), (Kind::Key, "key")];

/// What came of one line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    /// No reply at all.
    Silent,
    /// Agreed, offered or lent.
    Yes,
    /// Refused.
    No,
    /// Said something else: a greeting back, a question, "I do not know".
    Other,
    /// The line could not be said (the resident holds no tool to borrow).
    NotAsked,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub loc: u8,
    pub alone: bool,
    pub answers: [Answer; 4],
    /// The register of the reply to the first line.
    pub register: Option<Register>,
}

/// What a probe takes: the run to rebuild.
#[derive(Clone, Copy, Debug)]
pub struct Setup {
    pub seed: u64,
    pub days: u32,
    pub culture: bool,
    /// Swap the start expectations of the two localities' people (by sorted order).
    pub swap: bool,
    pub size: u16,
    pub people: u16,
}

impl Setup {
    fn params(&self) -> Params {
        Params { seed: self.seed, size: self.size, people: self.people, scenario: world::Scenario::Road }
    }

    /// The run, rebuilt: the road town with the living world, the culture as asked, `days` days on.
    pub fn build(&self) -> Town {
        let mut town = Town::new(&self.params(), Journal::off(), None);
        town.enable_living();
        if self.culture {
            town.enable_culture();
        }
        if self.swap {
            if let Some(c) = town.life.culture_mut() {
                c.swap_starts(0, 1);
            }
        }
        town.run_days(self.days);
        town
    }
}

fn flow(town: &mut Town, seconds: u64, said: &mut Vec<Spoken>) {
    let until = town.sim.now().0 + seconds;
    let mut tally = Tally::default();
    while town.sim.now().0 < until {
        let left = until - town.sim.now().0;
        let step = if town.life.chat().waiting() { 1 } else { left.min(60) };
        town.advance(step as u32, &mut tally).expect("advance without a file");
        let mut cx = Ctx { sim: &mut town.sim, soc: &mut town.soc, board: &mut town.board };
        town.life.tick(&mut cx);
        said.extend(town.life.take_speech().into_iter().map(|s| s.0));
    }
}

/// Moves time on until `who` is at home, awake and alone (within a day); says whether it happened.
fn wait_at_home(town: &mut Town, who: PersonId) -> bool {
    let home = town.sim.world().people[who.index()].home;
    let mut tally = Tally::default();
    for _ in 0..24 * 60 {
        let b = &town.sim.bodies()[who.index()];
        let alone = !town.sim.bodies().iter().enumerate().any(|(i, o)| i != who.index() && o.inside == Some(home));
        if b.inside == Some(home) && alone && b.activity != world::Activity::Sleep {
            return true;
        }
        town.advance(60, &mut tally).expect("advance without a file");
    }
    false
}

fn tool_of(town: &Town, who: PersonId) -> Option<&'static str> {
    let l = town.life.living()?;
    TOOLS.iter().find(|(k, _)| l.things.ids().into_iter().filter_map(|id| l.things.get(id)).any(|t| t.kind == *k && t.at == At::Held(who))).map(|t| t.1)
}

fn judge(said: &[Spoken], who: PersonId) -> (Answer, Option<Register>) {
    let Some(s) = said.iter().find(|s| s.utter.speaker == who) else { return (Answer::Silent, None) };
    let a = match s.plan.utt.act {
        Act::Accept | Act::Offer => Answer::Yes,
        Act::Refuse => Answer::No,
        _ => Answer::Other,
    };
    (a, Some(s.plan.register))
}

/// Probes one resident on a rebuilt run.
fn one(setup: &Setup, who: PersonId) -> Row {
    let mut town = setup.build();
    let alone = wait_at_home(&mut town, who);
    let body = town.sim.bodies()[who.index()];
    let visitor = PersonId(town.sim.world().people.len() as u32);
    let stand = Stand { who: visitor, place: body.inside, tile: Pos::new(body.x.div_euclid(256), body.y.div_euclid(256)) };
    town.life.set_visitors(vec![stand], PURSE);
    let tool = tool_of(&town, who);
    let mut row = Row { loc: 0, alone, answers: [Answer::Silent; 4], register: None };
    for (i, line) in LINES.iter().enumerate() {
        let text = match (i, tool) {
            (2, Some(t)) => line.replace("TOOL", t),
            (2, None) => {
                row.answers[2] = Answer::NotAsked;
                continue;
            }
            _ => line.to_string(),
        };
        let id = town.life.next_line_id();
        let u = Utter { id, speaker: visitor, from: stand, text, volume: Volume::Say, to: Some(who) };
        {
            let mut cx = Ctx { sim: &mut town.sim, soc: &mut town.soc, board: &mut town.board };
            town.life.say(u, &mut cx);
        }
        let mut said = Vec::new();
        flow(&mut town, WAIT, &mut said);
        let (a, r) = judge(&said, who);
        row.answers[i] = a;
        if i == 0 {
            row.register = r;
        }
    }
    row
}

/// Every adult resident probed, with the locality of each, and the hash of the run rebuilt.
pub fn probe(setup: &Setup) -> (u64, Vec<Row>, town::culture::Culture) {
    let base = setup.build();
    let hash = base.hash();
    let world = base.sim.world();
    let frozen = town::culture::Culture::new(world, &world::terrain::Terrain::new(world.map.clone()), setup.seed);
    let c = base.life.culture().cloned().unwrap_or(frozen);
    let adults: Vec<PersonId> = world.people.iter().filter(|p| p.age >= ADULT).map(|p| p.id).collect();
    let mut rows = Vec::new();
    for who in adults {
        let mut row = one(setup, who);
        row.loc = c.locality(who);
        rows.push(row);
    }
    (hash, rows, c)
}

fn share(n: usize, of: usize) -> String {
    (n * 100).checked_div(of).map_or("-".into(), |p| format!("{p}%"))
}

fn word(a: Answer) -> &'static str {
    match a {
        Answer::Silent => "silent",
        Answer::Yes => "yes",
        Answer::No => "no",
        Answer::Other => "other",
        Answer::NotAsked => "n/a",
    }
}

/// Prints the distributions of a probe, per locality.
pub fn print(setup: &Setup, hash: u64, rows: &[Row], c: &town::culture::Culture) {
    println!("probe: road seed {} days {} culture {} swap-starts {} (run hash {:016x}; each resident probed on a rebuild of the run)", setup.seed, setup.days, if setup.culture { "on" } else { "off" }, if setup.swap { "on" } else { "off" }, hash);
    for loc in 0..c.localities() {
        let mine: Vec<&Row> = rows.iter().filter(|r| r.loc == loc).collect();
        let n = mine.len();
        println!("locality {loc}: {} people, {n} adults probed, {} found alone and awake at home", c.members(loc).len(), mine.iter().filter(|r| r.alone).count());
        for (i, line) in LINES.iter().enumerate() {
            let asked = mine.iter().filter(|r| r.answers[i] != Answer::NotAsked).count();
            let count = |a: Answer| mine.iter().filter(|r| r.answers[i] == a).count();
            let cells: Vec<String> = [Answer::Yes, Answer::No, Answer::Other, Answer::Silent].iter().map(|&a| format!("{} {} ({})", word(a), count(a), share(count(a), asked))).collect();
            println!("  {line:<42} asked {asked:>2}: {}", cells.join(", "));
        }
        let regs = |r: Register| mine.iter().filter(|x| x.register == Some(r)).count();
        println!("  register of the reply to the greeting: polite {} warm {} plain {} curt {}", regs(Register::Polite), regs(Register::Warm), regs(Register::Plain), regs(Register::Curt));
        for norm in NORMS {
            let (a, b, m, d, e) = c.spread(loc, norm);
            let (sa, sb, sm, sd, se) = c.start_spread(loc, norm);
            println!("  {:<15} now min {a:>4} p25 {b:>4} med {m:>4} p75 {d:>4} max {e:>4}   start min {sa:>4} p25 {sb:>4} med {sm:>4} p75 {sd:>4} max {se:>4}", norm.name());
        }
    }
    if c.localities() >= 2 {
        let line: Vec<String> = NORMS.iter().map(|&n: &Norm| format!("{} {:+} (start {:+})", n.name(), c.spread(0, n).2 as i32 - c.spread(1, n).2 as i32, c.start_spread(0, n).2 as i32 - c.start_spread(1, n).2 as i32)).collect();
        println!("median of locality 0 minus locality 1: {}", line.join(", "));
    }
    println!("lived events taken in by the run: {}", c.lived());
}

/// `--probe`: runs and prints.
pub fn run(setup: Setup) {
    let (hash, rows, c) = probe(&setup);
    print(&setup, hash, &rows, &c);
    let _ = GameTime::DAY;
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOLD: [(u64, bool, u64); 6] = [
        (1, false, 0x16e9f860096b26e9),
        (1, true, 0x9bd83c2fa72784b4), // re-recorded for 2S9 (the town feeds itself)
        (2, false, 0x9b44f7105e3dd259),
        (2, true, 0x08ef3d70249f1492), // re-recorded for 2S9 (the town feeds itself)
        (3, false, 0x2cc253f62d6a1de9),
        (3, true, 0xcbc9ddf00052b0d7), // re-recorded for 2S9 (the town feeds itself)
    ];

    /// Hashes with culture off: seeds 1 to 3, five days, the town and the road. The town rows
    /// were taken before the culture existed; the road rows were retaken after the room
    /// layout moved into `world::rooms` (living things now lie on the drawn furniture) and again
    /// after the road crew learnt to share tools and the roads began to finish, and again when the
    /// oven was given wood and grain first (packet 2S7). The road rows were re-recorded for 2S9
    /// (the town feeds itself).
    #[test]
    fn culture_off_keeps_the_hashes_of_before() {
        for (seed, road, gold) in GOLD {
            let params = Params { seed, scenario: if road { world::Scenario::Road } else { world::Scenario::Town }, ..Params::default() };
            let mut town = Town::new(&params, Journal::off(), None);
            if road {
                town.enable_living();
            }
            town.run_days(5);
            assert_eq!(town.hash(), gold, "seed {seed} road {road}");
        }
    }

    fn setup(seed: u64, days: u32, culture: bool) -> Setup {
        Setup { seed, days, culture, swap: false, size: Params::default().size, people: Params::default().people }
    }

    #[test]
    fn the_culture_is_deterministic_and_changes_the_hash() {
        let (a, b, off) = (setup(1, 5, true).build(), setup(1, 5, true).build(), setup(1, 5, false).build());
        assert_eq!(a.hash(), b.hash());
        assert_ne!(a.hash(), off.hash());
    }

    #[test]
    fn no_locality_ends_with_all_values_equal_after_thirty_days() {
        let town = setup(1, 30, true).build();
        let c = town.life.culture().expect("on");
        assert!(c.localities() >= 2);
        for loc in 0..c.localities() {
            for n in NORMS {
                let s = c.spread(loc, n);
                assert!(s.0 < s.4, "locality {loc} {}: {s:?}", n.name());
            }
        }
        assert!(c.lived() > 0, "something was lived in thirty days");
    }

    #[test]
    fn probing_leaves_the_run_unchanged() {
        let s = setup(1, 3, true);
        let run = s.build();
        let before = run.hash();
        let (hash, rows, _) = probe(&s);
        assert_eq!(hash, before, "the rebuild is the run");
        assert_eq!(run.hash(), before);
        assert!(!rows.is_empty());
        assert_eq!(probe(&s).1.iter().map(|r| r.answers).collect::<Vec<_>>(), rows.iter().map(|r| r.answers).collect::<Vec<_>>());
    }
}
