//! Fixtures and tests of the motive rules, in groups under `motive/tests/`: the town fixture and the
//! helpers shared by the groups live here; each group reaches them through `use super::*`.

use know::fx::GistForms;
use super::*;
use crate::board::Board;
use crate::organic::SpeechMode;

use kernel::Unit;
use overmind::{Persona, Society};
use sim::Sim;
use world::{Params, Sheet, Skill, Temperament};

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

struct Fix {
    sim: Sim,
    soc: Society,
    board: Board,
    life: Life,
    inn: PlaceId,
    cook: PersonId,
    other: PersonId,
}

impl Fix {
    /// A living town in organic mode, with the cook at the inn and a neighbour beside the cook.
    fn new(without: &[crate::living::Without]) -> Fix {
        Fix::with_minds(without, None)
    }

    /// As `new`, with the residents' minds when a configuration is given.
    fn with_minds(without: &[crate::living::Without], minds: Option<crate::minds::Config>) -> Fix {
        let world = genesis::generate(&Params { seed: 7, size: 44, people: 16, ..Params::default() });
        let board = Board::on_square(&world);
        let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
        let inn = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("an inn").id;
        let cook = cook_of(&world, &jobs, inn).expect("a cook");
        let other = world.people.iter().map(|p| p.id).find(|&p| p != cook).expect("someone");
        let mut sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        if let Some(cfg) = minds {
            life.set_minds(crate::minds::Minds::new(cfg, 7, sim.world().people.len()));
        }
        life.set_living(&sim);
        life.one_purse(&mut soc);
        life.set_without(without);
        life.set_speech_mode(SpeechMode::Organic);
        for _ in 0..(24 * 60) {
            if sim.bodies()[cook.index()].inside == Some(inn) && sim.bodies()[cook.index()].activity == Activity::Work {
                break;
            }
            sim.advance(60);
        }
        assert_eq!(sim.bodies()[cook.index()].inside, Some(inn), "the cook reaches the inn");
        let mut f = Fix { sim, soc, board, life, inn, cook, other };
        f.stand_beside_cook();
        f
    }

    /// A visitor who is not a townsman stands beside the cook, so that someone is near to hear.
    fn stand_beside_cook(&mut self) {
        let at = crate::speech::resident_stands(&self.sim)[self.cook.index()];
        let v = PersonId(self.sim.world().people.len() as u32);
        self.life.set_visitors(vec![Stand { who: v, place: at.place, tile: at.tile }], 0);
    }

    fn run(&mut self, minutes: u32) {
        for _ in 0..minutes {
            self.sim.advance(60);
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.tick(&mut cx);
        }
    }

    fn cook_lines(&self) -> Vec<crate::organic::SpeechEmission> {
        self.life.chat().emissions().iter().filter(|e| e.speaker == self.cook && e.target != SpeechTarget::Open).cloned().collect()
    }
}

use crate::living::Without;

/// Runs a world with the given things taken away, as many minutes as asked, and returns it.
fn world(without: &[Without], minutes: u32) -> Fix {
    let mut f = Fix::new(without);
    f.run(minutes);
    f
}

/// Counts the minutes in which some resident (the cook included) is on an errand to the inn, over `days` days.
fn inn_errand_minutes(f: &mut Fix, days: u32) -> u32 {
    let (inn, folk) = (f.inn, f.sim.world().people.len());
    let mut seen = 0;
    for _ in 0..days * 24 * 60 {
        f.run(1);
        seen += (0..folk).filter(|&i| f.sim.errand(PersonId(i as u32)).is_some_and(|e| e.goal == sim::Goal::Place(inn))).count() as u32;
    }
    seen
}

use crate::minds::{Config, Minds, Mode};
use crate::scheduler::{Reason, State};
use mind::heads::Head;
use mind::{Learner, Mask, Profile};
use world::Pos;

fn cfg(mode: Mode, mask: Mask) -> Config {
    Config { mode, profile: Profile::P64, learner: Learner::Off, mask, net_max: 20, weights: None }
}

fn folk(f: &Fix) -> u32 {
    f.sim.world().people.len() as u32
}

/// A visitor standing `dx` tiles from the cook, in the cook's room.
fn visitor_at(f: &Fix, n: u32, dx: i32) -> Stand {
    let at = crate::speech::resident_stands(&f.sim)[f.cook.index()];
    Stand { who: PersonId(folk(f) + n), place: at.place, tile: Pos::new(at.tile.x + dx, at.tile.y) }
}

fn first_ask(f: &Fix) -> Option<crate::organic::SpeechEmission> {
    f.cook_lines().into_iter().find(|e| matches!(e.motive, Some(Motive::Shortage(_))))
}

/// A stranger stands beside the cook and an acquaintance, believed to hold flour, a little further.
fn two_listeners(minds: Option<Config>) -> Fix {
    let mut f = Fix::with_minds(&[Without::Food], minds);
    let (stranger, acq) = (visitor_at(&f, 0, 1), visitor_at(&f, 1, 3));
    f.life.set_visitors(vec![stranger, acq], 0);
    let cook = f.cook;
    let now = f.sim.now();
    f.soc.minds.adjust(cook, acq.who, 60, 40, 40);
    f.soc.minds.observe_state(cook, person_key(Stuff::Flour, acq.who), 4, now, now, Stability::Mutable);
    f
}

/// The candidates of the paired fixture without a world: silence, and a late, tiring, costly greeting.
fn greeting_fixture() -> (Vec<Candidate>, Vec<Feats>) {
    let wait = Candidate { id: 0, kind: CandKind::Wait, target: SpeechTarget::SelfTalk, motive: Motive::Question, evidence: None, expected_cost: 0, urgency: 0, relevance: 0, plan: None, intent: Intent::Sincere, alt_of: None };
    let greet = Candidate { id: 1, kind: CandKind::Greet, target: SpeechTarget::Open, motive: Motive::Greeting, expected_cost: 12, urgency: 30, relevance: 45, ..wait.clone() };
    let w = Feats::new().set(at::KIND_SILENT, Fx::ONE);
    let pct = |v: i32| Fx::from_ratio(v, 100);
    let g = Feats::new()
        .set(at::KIND_SOCIAL, Fx::ONE)
        .set(at::URGENCY, pct(30))
        .set(at::RELEVANCE, pct(45))
        .set(at::COST, pct(12))
        .set(at::FATIGUE, Fx::ONE)
        .set(at::SINCE_LAST, pct(20))
        .unknown(at::HUNGER)
        .unknown(at::AFFECT);
    (vec![wait, greet], vec![w, g])
}

/// The candidate taken when the heads, with this mask, add to the rule scores.
fn taken(seed: u64, mask: Mask, cands: &[Candidate], feats: &[Feats], rule: &[Fx]) -> CandKind {
    let mut m = Minds::new(cfg(Mode::Net, mask), seed, 4);
    let per = m.head_scores(PersonId(3), feats, 0);
    let net: Vec<Fx> = rule.iter().zip(&per).map(|(&r, p)| r + m.head_points(p, None)).collect();
    let ties = vec![0; cands.len()];
    cands[chosen(cands, &scores_order(cands, &net, &ties), &net)].kind
}

/// A line the cook means to say to `to`, for the scheduler fixtures.
fn ask_of(_f: &Fix, kind: CandKind, to: PersonId) -> Candidate {
    Candidate { id: 1, kind, target: SpeechTarget::Person(to), motive: Motive::Shortage(Stuff::Flour), evidence: None, expected_cost: 5, urgency: 70, relevance: 80, plan: Some(need_plan(Concept::Flour, 2)), intent: Intent::Sincere, alt_of: None }
}

fn schedule(f: &mut Fix, c: Candidate, delay: u64) -> u32 {
    let (cook, now) = (f.cook, f.sim.now());
    f.life.chat.motives_mut().sched.propose(cook, c, now, delay).expect("scheduled")
}

use crate::snapshot::Reader;

/// All the readers of one resident's snapshot in one instant, with the serial each saw.
fn readers_at(f: &Fix, who: PersonId, at: GameTime) -> Vec<(Reader, crate::snapshot::Snapshot)> {
    let same = |mut s: crate::snapshot::Snapshot| { s.serial = 0; s };
    f.life.snaps.reads.iter().filter(|r| r.1 == who && r.2 == at).map(|r| (r.0, same(r.3))).collect()
}

/// What the cook says to the air.
fn cook_mutters(f: &Fix) -> Vec<(Option<Motive>, String)> {
    f.life.chat().emissions().iter().filter(|e| e.speaker == f.cook && e.target == SpeechTarget::Open).map(|e| (e.motive, e.surface.clone())).collect()
}

/// The candidates `who` has with `other` standing beside it, at a moment the town is at work.
fn candidates_beside(f: &mut Fix, who: PersonId, other: PersonId) -> Vec<Candidate> {
    let mut stands = f.life.chat_stands(&f.sim);
    let at = stands[who.index()];
    stands[other.index()] = Stand { who: other, place: at.place, tile: at.tile };
    let grid = Grid::build(&stands);
    let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
    f.life.candidates(who, &at, &stands, &grid, false, true, &mut cx)
}

mod heads;
mod murmur;
mod organic;
mod registry;
mod snapshot;
