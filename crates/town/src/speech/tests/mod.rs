//! The tests of `speech`: shared fixtures here, the tests in the modules below, grouped by subject.

use super::*;
use crate::{Board, Ctx, Life};
use kernel::Unit;
use lingua::marks::Certainty;
use overmind::Persona;
use world::built::UNIT;
use world::things::{Kind, Owner};
use world::{Params, PlaceKind, Pos, Sheet, Skill, Temperament};

mod attention;
mod ladder;
mod introduction;
mod opening;
mod clarification;
mod delivery;
mod exchange;
mod followups;
mod confided;
mod empty_participant;
mod hearing_listener;
mod inn_stock;
mod language;
mod language_refusal;
mod language_adapter;
mod message_route;
mod memory;
mod places;
mod place_talk;
mod quotes;
mod repair_flow;
mod requests_stance;
mod settlement;
mod spread_cohorts;
mod group_threads;
mod resume_expired;
mod mend_flow;
mod variant_domains;
mod after_the_change;
mod support;
mod testimony;
mod neighbours;
mod told_statements;
mod purchase_route;
mod orders;
mod unknown_thing;
mod salvage_talk;
mod trade_words;
mod going_on;
mod spoken_of;
pub(super) use support::with_counter_ground;
use support::{promise_run, LONG, organic_yard, heard_by, grain_fix, grain_of, coins_of, cost_of, quoted, variant_chat, gv, crowd_at, answers, at_the_counter, open_say, tell_host, TRADE_SEVEN, open_pair, met_pair, say_from, feud, cool_down, friendship, willing_of, grammar_on, heard_as, memory_on, buy_bread, texts, asked, conversation_on, queue_meat, queue_terms, owed, DecliningLanguage, concern, next_day, host_profile, when};

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona {
        sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]),
        temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
    }
}

struct Fix {
    sim: Sim,
    soc: Society,
    board: Board,
    life: Life,
    inn: kernel::PlaceId,
    host: PersonId,
    visitor: PersonId,
}

impl Fix {
    fn new() -> Fix {
        Fix::seeded(7)
    }

    fn seeded(seed: u64) -> Fix {
        Fix::seeded_as(seed, |_| {})
    }

    /// As `seeded`, the host changed before the town starts.
    fn seeded_as(seed: u64, change: impl FnOnce(&mut world::Person)) -> Fix {
        let mut world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
        let board = Board::on_square(&world);
        let jobs: Vec<kernel::PlaceId> = world.people.iter().map(|p| p.work).collect();
        let inn = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("an inn").id;
        let host = crate::living::seller_of(&world, &jobs, inn).expect("a host");
        change(&mut world.people[host.index()]);
        let visitor = PersonId(world.people.len() as u32);
        let mut sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.one_purse(&mut soc);
        // Wait until the host is at work in the inn.
        for _ in 0..(24 * 60) {
            if sim.bodies()[host.index()].inside() == Some(inn) {
                break;
            }
            sim.advance(60);
        }
        assert_eq!(sim.bodies()[host.index()].inside(), Some(inn), "the host reaches the inn");
        let mut f = Fix { sim, soc, board, life, inn, host, visitor };
        f.visitor_beside();
        f
    }

    fn host_stand(&self) -> Stand {
        speech_stand(&self.sim, self.host)
    }

    /// The visitor stands where the host stands.
    fn visitor_beside(&mut self) {
        self.life.set_visitors(vec![Stand { who: self.visitor, ..self.host_stand() }], 50);
    }

    /// The visitor stands out of doors on a tile.
    fn visitor_out(&mut self, tile: Pos) {
        self.life.set_visitors(vec![Stand::outdoors(self.visitor, tile)], 50);
    }

    /// The visitor stands so many tiles from the host, in sight.
    fn visitor_off(&mut self, tiles: i32) {
        let there = crate::sight::off(self.sim.world(), self.host_stand(), self.visitor, tiles);
        self.life.set_visitors(vec![there], 50);
    }

    /// The visitor is in the same building, on another level.
    fn visitor_elsewhere(&mut self) {
        let there = crate::sight::elsewhere(self.sim.world(), self.host_stand(), self.visitor);
        self.life.set_visitors(vec![there], 50);
    }

    fn visitor_stand(&self) -> Stand {
        self.life.chat().visitors()[0]
    }

    fn say(&mut self, text: &str, volume: Volume, to: Option<PersonId>) -> Vec<Delivery> {
        let id = self.life.chat.fresh_id();
        let u = Utter { id, speaker: self.visitor, from: self.visitor_stand(), text: text.to_string(), volume, to };
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        self.life.say(u, &mut cx)
    }

    /// Lets game seconds pass, a second at a time, and returns the replies spoken.
    fn wait(&mut self, seconds: u32) -> Vec<Spoken> {
        let mut out = Vec::new();
        for _ in 0..seconds {
            self.sim.advance(1);
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.tick(&mut cx);
            out.extend(self.life.take_speech().into_iter().map(|s| s.0));
        }
        out
    }

    fn ask_host(&mut self, text: &str) -> (Vec<Delivery>, Vec<Spoken>) {
        let to = Some(self.host);
        let d = self.say(text, Volume::Say, to);
        let s = self.wait(12);
        println!("{text:?} -> {:?}", s.iter().map(|x| (x.plan.utt.act, x.utter.text.clone())).collect::<Vec<_>>());
        (d, s)
    }

    fn things(&mut self) -> &mut crate::living::Living {
        self.life.living.as_mut().expect("living")
    }
}

const EIGHT: [&str; 8] = [
    "Good day.",
    "What is your name?",
    "Do you have wood?",
    "How much is the wood?",
    "Can I borrow an axe?",
    "Good day.",
    "How much is the bread?",
    "Thank you.",
];

/// The eight lines said to the host in turn, one in two addressed; what came of each (the
/// seconds until the reply, and its act), and the hash of the town afterwards.
fn eight_lines(seed: u64, cfg: Option<crate::minds::Config>, affect: bool) -> (Vec<Option<(u32, Act)>>, u64, Fix) {
    let mut f = Fix::seeded(seed);
    if affect {
        f.life.set_affect(true, &mut f.soc);
    }
    if let Some(cfg) = cfg {
        let n = f.sim.world().people.len();
        f.life.set_minds(crate::minds::Minds::new(cfg, seed, n));
    }
    let mut out = Vec::new();
    for (i, text) in EIGHT.iter().enumerate() {
        let to = (i % 2 == 0).then_some(f.host);
        f.say(text, Volume::Say, to);
        let mut got = None;
        for sec in 1..=12u32 {
            let s = f.wait(1);
            if let Some(x) = s.first() {
                got = Some((sec, x.plan.utt.act));
                break;
            }
        }
        f.wait(30);
        out.push(got);
    }
    let h = f.life.hash();
    (out, h, f)
}

fn cfg(mode: crate::minds::Mode, mask: mind::Mask) -> crate::minds::Config {
    crate::minds::Config { mode, profile: mind::Profile::P64, learner: mind::Learner::Off, mask, net_max: 20, weights: None }
}

/// Lines whose answer or delay changed from the rules', over seeds 1 to 3, and how many
/// lines there were; and the same count of speak decisions the net moved at all.
fn share(mode: crate::minds::Mode, mask: mind::Mask) -> (u32, u32, u32) {
    let (mut changed, mut lines, mut moved) = (0, 0, 0);
    for seed in 1..=3u64 {
        let (plain, _, _) = eight_lines(seed, None, true);
        let (net, _, f) = eight_lines(seed, Some(cfg(mode, mask)), true);
        lines += plain.len() as u32;
        changed += plain.iter().zip(&net).filter(|(a, b)| a != b).count() as u32;
        let note = f.life.minds().and_then(|m| m.last_speak().copied());
        println!("seed {seed} last speak decision {note:?}");
        moved += u32::from(note.is_some_and(|n| n.net != 0 || n.delay != 0));
    }
    (changed, lines, moved)
}

/// The spot on the floor somebody in a building stands on.
fn floor_under(s: &Stand) -> At {
    At::Floor { place: s.place.expect("in a building"), level: s.level, x: s.x, y: s.y }
}

fn speech_stand(sim: &Sim, who: PersonId) -> Stand {
    resident_stands(sim)[who.index()]
}

fn content(s: &Spoken) -> &Content {
    s.plan.utt.content.as_ref().expect("a plan with content")
}

fn only(spoken: Vec<Spoken>) -> Spoken {
    assert_eq!(spoken.len(), 1, "exactly one reply: {spoken:?}");
    spoken.into_iter().next().unwrap()
}

fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

impl Fix {
    fn stock_of(&mut self, who: PersonId, kind: Kind) -> u32 {
        let l = self.things();
        l.things
            .ids()
            .into_iter()
            .filter_map(|i| l.things.get(i))
            .filter(|t| t.kind == kind && (t.at == At::Held(who) || t.owner == Owner::Person(who)))
            .map(|t| u32::from(t.qty))
            .sum()
    }

    /// Settles the days of the chat as if `days` more had passed.
    fn later(&mut self, days: u64) {
        let now = self.sim.now().plus(days * GameTime::DAY);
        let mut gm = GroundMut {
            sim: &self.sim,
            soc: &self.soc,
            requests: &[],
            needs: self.life.needs.as_ref(),
            living: self.life.living.as_mut(),
            projects: &self.life.projects,
            stands: Vec::new(),
            minds: self.life.minds.as_mut(),
        };
        self.life.chat.tick(now, &mut gm);
    }
}

include!("../../h3_tests.rs");
include!("../learning_order_tests.rs");
mod parts_lines;
mod initiative;
