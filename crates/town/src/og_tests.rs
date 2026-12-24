//! Tests of packet OG: lying (`deceit`) and challenge (`presume`), switches off and on.

use kernel::{GameTime, PersonId, Unit};
use know::state::Stability;
use lingua::speech_plan::LanguageContext;
use crate::test_tongue::tongue;
use overmind::{Persona, Society};
use sim::Sim;
use world::things::{At, Kind, Owner, Stand};
use world::{Params, Pos, Sheet, Skill, Temperament};

use crate::deceit::{Lied, Log, Og};
use crate::features::Organic;
use crate::living::Living;
use crate::reply::Trade;
use crate::speech::{resident_stands, Ground};

const ME: PersonId = PersonId(0);
const OTHER: PersonId = PersonId(1);

struct Scene {
    sim: Sim,
    soc: Society,
    living: Living,
    projects: crate::project::Projects,
    stands: Vec<Stand>,
    asker: PersonId,
    log: Log,
    heard: crate::overhear::Log,
}

fn scene(honesty: u8, held: u16) -> Scene {
    scene_of(Kind::Notebook, honesty, held)
}

fn scene_of(kind: Kind, honesty: u8, held: u16) -> Scene {
    let _ = crate::answer::old_composer();
    let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
    world.people[ME.index()].character.honesty = honesty;
    let asker = PersonId(world.people.len() as u32);
    let sim = Sim::new(world);
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let mut soc = Society::from_world(sim.world(), persona, sim.now());
    // the asker is not liked: that is whom a dishonest resident lies to
    soc.minds.adjust(ME, asker, 0, -30, 0);
    let mut living = Living::seed(sim.world(), 1);
    if held > 0 {
        living.ledger.import(&mut living.things, kind, held, At::Held(ME), Owner::Person(ME)).expect("a thing");
    }
    let mut stands = resident_stands(&sim);
    for s in stands.iter_mut() {
        s.place = Some(kernel::PlaceId(1));
        s.tile = Pos::new(40, 40);
    }
    stands[ME.index()] = Stand { who: ME, place: Some(kernel::PlaceId(0)), tile: Pos::new(10, 10) };
    stands.push(Stand { who: asker, place: Some(kernel::PlaceId(0)), tile: Pos::new(20, 10) });
    Scene { sim, soc, living, projects: crate::project::Projects::new(), stands, asker, log: Log::default(), heard: Default::default() }
}

impl Scene {
    fn ground(&self) -> Ground<'_> {
        Ground { sim: &self.sim, soc: &self.soc, living: Some(&self.living), projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] }
    }

    /// The asker comes within a tile of `ME` (the held things are then in sight), or goes back.
    fn near(&mut self, near: bool) {
        let a = self.asker;
        if let Some(s) = self.stands.iter_mut().find(|s| s.who == a) {
            s.tile = Pos::new(if near { 11 } else { 20 }, 10);
        }
    }

    /// What `ME` says to `line` on `day`, as text, and the lies it told.
    fn says(&self, line: &str, day: u64, org: Organic) -> (String, Vec<Lied>) {
        let g = self.ground();
        let analysis = tongue().analyze(line, &LanguageContext::everything());
        let tr = Trade { organic: true, og: Og::of(org, &self.log, &self.heard), ..Trade::OLD };
        let mut ctx = know::context::Context::new(1);
        ctx.owner = Some(self.asker);
        let now = self.sim.now().plus(day * GameTime::DAY);
        let turn = crate::reply::respond(ME, &analysis, &mut ctx, &g, now, 0, &tr).expect("an answer");
        (tongue().realize(&turn.parts[0].said.plan, &LanguageContext::everything()).text, turn.lies)
    }
}

fn deceit() -> Organic {
    Organic { deceit: true, ..Organic::default() }
}

fn presume() -> Organic {
    Organic { presume: true, ..Organic::default() }
}

const HAVE: &str = "Do you have a notebook?";
const CUPS: &str = "Do you have planks?";

#[test]
fn off_every_answer_is_true() {
    let s = scene(0, 1);
    for day in 0..40 {
        let (text, lies) = s.says(HAVE, day, Organic::default());
        assert_eq!(text, "I have one notebook.");
        assert!(lies.is_empty());
    }
    let on_but_presume_only = s.says(HAVE, 3, presume());
    assert_eq!(on_but_presume_only.0, "I have one notebook.");
}

#[test]
fn a_dishonest_resident_lies_and_an_honest_one_does_not() {
    let liar = scene(0, 1);
    let honest = scene(100, 1);
    let (mut lied, mut other) = (0, 0);
    for day in 0..200 {
        let (text, lies) = liar.says(HAVE, day, deceit());
        if lies.is_empty() {
            assert_eq!(text, "I have one notebook.");
        } else {
            lied += 1;
            assert_eq!(lies.len(), 1, "{text}");
            assert_eq!((lies[0].liar, lies[0].asker, lies[0].kind, lies[0].held), (ME, liar.asker, Kind::Notebook, 1));
            assert_ne!(text, "I have one notebook.", "a lie says otherwise: {text}");
            println!("lie ({:?}): {text}", lies[0].how);
        }
        let (text, lies) = honest.says(HAVE, day, deceit());
        assert!(lies.is_empty());
        assert_eq!(text, "I have one notebook.");
        other += lies.len();
    }
    assert!((20..=60).contains(&lied), "{lied} of 200: about one in five");
    assert_eq!(other, 0);
}

#[test]
fn the_same_day_gives_the_same_lie() {
    let s = scene(0, 1);
    for day in 0..20 {
        assert_eq!(s.says(HAVE, day, deceit()).0, s.says(HAVE, day, deceit()).0);
    }
}

#[test]
fn a_liked_asker_is_lied_to_less_than_a_disliked_one() {
    let count = |liking: i16, trust: i16| {
        let mut s = scene(50, 1);
        s.soc.minds.adjust(ME, s.asker, 0, liking, trust);
        (0..100).filter(|&d| !s.says(HAVE, d, deceit()).1.is_empty()).count()
    };
    let (liked, disliked) = (count(80, 60), count(-80, -60));
    println!("liked {liked}, disliked {disliked} of 100 days");
    assert!(liked < disliked, "{liked} {disliked}");
}

#[test]
fn a_scarce_thing_is_denied_more_than_a_plenty() {
    let few = scene_of(Kind::Plank, 50, 1);
    let many = scene_of(Kind::Plank, 50, 9);
    let n = |s: &Scene| (0..100).filter(|&d| !s.says(CUPS, d, deceit()).1.is_empty()).count();
    assert!(n(&few) > n(&many), "{} {}", n(&few), n(&many));
}

#[test]
fn a_thing_held_for_another_is_denied_more() {
    let mut mine = scene_of(Kind::Plank, 50, 3);
    let mut kept = scene_of(Kind::Plank, 50, 3);
    let ids = kept.living.things.held_by(ME);
    for id in ids {
        kept.living.things.set_owner(id, Owner::Person(OTHER)).expect("an owner");
    }
    let n = |s: &mut Scene| (0..100).filter(|&d| !s.says(CUPS, d, deceit()).1.is_empty()).count();
    let (a, b) = (n(&mut mine), n(&mut kept));
    assert!(b > a, "{a} {b}");
}

#[test]
fn every_lie_is_in_the_log_and_one_found_out_costs_trust() {
    let mut s = scene(0, 1);
    let mut chat = crate::speech::Chat::new();
    chat.set_organic(deceit());
    let mut told = Vec::new();
    for day in 0..10 {
        let (_, lies) = s.says(HAVE, day, deceit());
        told.extend(lies.clone());
        chat.lies_told(lies);
    }
    assert!(!told.is_empty());
    assert_eq!(chat.lies(), &told[..]);
    // Out of sight the lie stands; in sight it is found out, once, and the asker's trust in the liar falls.
    s.log = chat.lies().iter().fold(Log::default(), |mut l, e| {
        l.push(*e);
        l
    });
    {
        let g = s.ground();
        assert!(crate::deceit::find_out(&mut s.log.clone(), &g, s.sim.now()).is_empty(), "nothing is in sight at 10 tiles");
    }
    s.near(true);
    let before = s.soc.minds.relation(s.asker, ME);
    let found = {
        let mut log = s.log.clone();
        let f = { let g = s.ground(); crate::deceit::find_out(&mut log, &g, s.sim.now()) };
        s.log = log;
        f
    };
    assert!(!found.is_empty());
    // Felt as in `Life::say`: through the one table of slights, with feelings on.
    s.soc.enable_affect();
    let mut board = crate::Board::on_square(s.sim.world());
    for (asker, liar) in &found {
        let mut cx = crate::Ctx { sim: &mut s.sim, soc: &mut s.soc, board: &mut board };
        let _ = crate::slight::apply(&mut cx, &crate::slight::Felt { who: *asker, by: *liar, kind: crate::slight::Kind::LieFound }, None);
    }
    let after = s.soc.minds.relation(s.asker, ME);
    assert!(after.trust < before.trust && after.liking < before.liking);
    assert!(s.log.entries().iter().filter(|e| e.how != crate::deceit::How::PutOff).all(|e| e.found.is_some()));
    // Asked again by one who has seen the truth: no lie.
    s.near(false);
    for day in 0..40 {
        let (text, lies) = s.says(HAVE, day, deceit());
        let denied = lies.iter().any(|l| l.how != crate::deceit::How::PutOff);
        assert!(!denied, "{text}");
    }
}

const SELL: &str = "Can you sell me a notebook?";

#[test]
fn a_request_for_what_was_out_of_sight_is_challenged() {
    let mut s = scene(100, 1);
    let (off, _) = s.says(SELL, 0, Organic::default());
    let (on, _) = s.says(SELL, 0, presume());
    println!("off: {off}\non: {on}");
    assert_eq!(on, "How do you know I have a notebook?");
    assert_ne!(off, on);
    // In sight, or in the resident's own trade, or one the asker holds a belief of: not challenged.
    s.near(true);
    assert_ne!(s.says(SELL, 0, presume()).0, on);
    s.near(false);
    let key = crate::admit::stock_key(Kind::Notebook, ME.0);
    // Another was told, and the asker (a resident) was not: "Who told you?".
    let third = OTHER;
    let at = s.sim.now();
    s.soc.minds.hear_state(third, Some(ME), key, Some(1), at, at, Stability::Mutable);
    assert_eq!(s.says(SELL, 0, presume()).0, "Who told you that?");
}

#[test]
fn what_the_asker_was_told_is_not_challenged() {
    let mut s = scene(100, 1);
    // The asker is a resident here, who holds a belief told by ME.
    let asker = OTHER;
    s.asker = asker;
    s.stands.pop();
    let at = s.sim.now();
    let key = crate::admit::stock_key(Kind::Notebook, ME.0);
    let far = s.says(SELL, 0, presume()).0;
    assert_eq!(far, "How do you know I have a notebook?");
    s.soc.minds.hear_state(asker, Some(ME), key, Some(1), at, at, Stability::Mutable);
    assert_ne!(s.says(SELL, 0, presume()).0, far);
}

#[test]
fn a_chain_of_belief_is_a_way_to_know() {
    let mut s = scene(100, 1);
    s.asker = OTHER;
    s.stands.pop();
    let key = crate::admit::stock_key(Kind::Notebook, ME.0);
    let at = s.sim.now();
    assert_eq!(s.says(SELL, 0, presume()).0, "How do you know I have a notebook?");
    s.soc.minds.note_chain(OTHER, &[ME, PersonId(2)], key, at);
    assert_ne!(s.says(SELL, 0, presume()).0, "How do you know I have a notebook?");
}

#[test]
fn a_thing_in_the_open_of_the_trade_is_not_challenged() {
    let mut s = scene(100, 1);
    let smith = s.sim.world().people.iter().find(|p| p.trade == "smith").map(|p| p.id);
    let Some(smith) = smith else { return };
    let _ = s.living.ledger.import(&mut s.living.things, Kind::Hammer, 1, At::Held(smith), Owner::Person(smith));
    let g = s.ground();
    let say = crate::presume::challenge(smith, s.asker, s.sim.now(), &g, &Og { presume: true, ..Og::OFF }, s.living.things.held_by(smith)[0], Kind::Hammer, lingua::concepts::Concept::Hammer, false, lingua::marks::Register::Plain);
    assert!(say.is_none());
}

#[test]
fn the_player_who_offers_a_hide_is_not_told_there_are_none() {
    let s = scene(100, 0);
    let line = "How much would you give me for a hide?";
    let off = s.says(line, 0, Organic::default()).0;
    assert_eq!(off, "I don't have hides.");
    for org in [deceit(), presume()] {
        let on = s.says(line, 0, org).0;
        println!("hide: {on}");
        assert!(!on.contains("have"), "{on}");
        assert!(on.contains("hides") || on.contains("coin"), "{on}");
    }
}

#[test]
fn a_dishonest_holder_of_several_may_say_it_has_fewer() {
    let s = scene_of(Kind::Plank, 0, 6);
    let mut seen = std::collections::BTreeSet::new();
    for d in 0..60 {
        let (text, lies) = s.says(CUPS, d, deceit());
        for l in &lies {
            seen.insert(format!("{:?}", l.how));
            if l.how == crate::deceit::How::Understate {
                assert!(l.said < l.held && l.said >= 1 && text.starts_with("I have") && text != "I have six planks.", "{text}");
            }
        }
    }
    println!("kinds of lie seen: {seen:?}");
    assert!(seen.contains("Understate") && seen.contains("Deny"));
}

#[test]
fn what_is_in_sight_is_never_denied_only_put_off() {
    let mut s = scene(0, 1);
    s.near(true);
    let mut put_off = 0;
    for d in 0..100 {
        let (text, lies) = s.says(HAVE, d, deceit());
        for l in &lies {
            assert_eq!(l.how, crate::deceit::How::PutOff);
            put_off += 1;
            println!("put off: {text}");
            assert!(text.to_lowercase().contains("sell"), "{text}");
        }
    }
    assert!(put_off > 0);
}
