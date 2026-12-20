use super::*;
use crate::admit::Intent;
use crate::board::Board;
use crate::living::{cook_of, Without};
use crate::motive::Motive;
use crate::organic::{SpeechMode, SpeechTarget};
use crate::speech::{Utter, Volume};
use kernel::Unit;
use lingua::english::{Certainty, Register, SpeechPlan, Utterance};
use overmind::{Persona, Society};
use world::things::Kind as Thing;
use world::{Params, PlaceKind, Sheet, Skill, Temperament};

struct Fix {
    sim: Sim,
    soc: Society,
    board: Board,
    life: Life,
    inn: PlaceId,
    cook: PersonId,
}

impl Fix {
    fn new() -> Fix {
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let world = genesis::generate(&Params { seed: 7, size: 44, people: 16, ..Params::default() });
        let board = Board::on_square(&world);
        let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
        let inn = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("an inn").id;
        let cook = cook_of(&world, &jobs, inn).expect("a cook");
        let mut sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona, sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.set_without(&[Without::Food]);
        life.set_speech_mode(SpeechMode::Organic);
        for _ in 0..(24 * 60) {
            if sim.bodies()[cook.index()].inside == Some(inn) && sim.bodies()[cook.index()].activity == Activity::Work {
                break;
            }
            sim.advance(60);
        }
        assert_eq!(sim.bodies()[cook.index()].inside, Some(inn), "the cook reaches the inn");
        Fix { sim, soc, board, life, inn, cook }
    }

    fn run(&mut self, minutes: u32) {
        for _ in 0..minutes {
            self.sim.advance(60);
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.tick(&mut cx);
        }
    }

    fn stand(&self, who: PersonId) -> Stand {
        self.life.chat_stands(&self.sim).into_iter().find(|s| s.who == who).expect("a stand")
    }

    /// Visitors standing beside the cook, one tile apart.
    fn visitors(&mut self, n: u32) -> Vec<PersonId> {
        let at = self.stand(self.cook);
        let base = self.sim.world().people.len() as u32;
        let v: Vec<Stand> = (0..n).map(|i| Stand { who: PersonId(base + i), place: at.place, tile: world::Pos::new(at.tile.x + 1 + i as i32, at.tile.y) }).collect();
        self.life.set_visitors(v.clone(), 0);
        v.iter().map(|s| s.who).collect()
    }

    fn say(&mut self, who: PersonId, text: &str, to: Option<PersonId>) {
        let id = self.life.next_line_id();
        let from = self.stand(who);
        let u = Utter { id, speaker: who, from, text: text.into(), volume: Volume::Say, to };
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        self.life.say(u, &mut cx);
    }

    /// Whether the floor would let `who` say a line of this worth now.
    fn may(&mut self, who: PersonId, c: &Candidate) -> bool {
        let me = self.stand(who);
        let cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        self.life.floor_allows(who, &me, c, &cx)
    }
}

fn cand(kind: CandKind, act: Option<Act>, urgency: u8) -> Candidate {
    let plan = act.map(|act| lingua::english::say::Say::bare(act).plan());
    Candidate { id: 1, kind, target: SpeechTarget::Open, motive: Motive::Hunger, evidence: None, expected_cost: 5, urgency, relevance: 80, plan, intent: Intent::Sincere, alt_of: None }
}

#[test]
fn t38_one_audible_turn_per_group_with_fair_credit() {
    let mut f = Fix::new();
    let (cook, inn) = (f.cook, f.inn);
    // Three more residents come to the inn and stay there: four at the inn.
    let others: Vec<PersonId> = f.sim.world().people.iter().map(|p| p.id).filter(|&p| p != cook).take(3).collect();
    let until = f.sim.now().plus(8 * GameTime::HOUR);
    for &o in &others {
        f.sim.send(o, Goal::Place(inn), until);
    }
    for _ in 0..240 {
        if others.iter().all(|&o| f.sim.bodies()[o.index()].inside == Some(inn)) {
            break;
        }
        f.run(1);
    }
    assert!(others.iter().all(|&o| f.sim.bodies()[o.index()].inside == Some(inn)), "three more reach the inn");
    let four: Vec<PersonId> = std::iter::once(cook).chain(others.iter().copied()).collect();
    let stands: Vec<Stand> = four.iter().map(|&w| f.stand(w)).collect();
    assert!(stands.iter().all(|s| four.iter().all(|&o| close(s, &f.stand(o)))), "they stand within hearing of each other: {stands:?}");
    let start = f.life.chat().emissions().len();
    let talk = cand(CandKind::ExpressNeed, Some(Act::Assert), 60);
    // Two hours: every minute each of the three wants a word, in the same order every time.
    for _ in 0..120 {
        f.run(1);
        for (i, &w) in others.iter().enumerate() {
            if f.may(w, &talk) {
                let to = others[(i + 1) % others.len()];
                f.say(w, "The bread is good today.", Some(to));
            }
        }
    }
    let lines: Vec<_> = f.life.chat().emissions()[start..].iter().filter(|e| four.contains(&e.speaker)).cloned().collect();
    assert!(lines.len() >= 40, "{} lines", lines.len());
    // One audible turn at a time: no line starts while the one before it is being said.
    for w in lines.windows(2) {
        assert!(w[1].at >= w[0].at.plus(u64::from(w[0].duration)), "{:?} over {:?}", w[1], w[0]);
    }
    // For a beat after a line the floor is its addressee's, unless something broke it.
    let broke = f.life.chat().floor().interruptions().len();
    for w in lines.windows(2) {
        let own = w[1].at >= w[0].at.plus(u64::from(w[0].duration) + 30);
        assert!(own || w[0].target == SpeechTarget::Person(w[1].speaker) || broke > 0, "{:?} after {:?}", w[1], w[0]);
    }
    // Fair: nobody has more than its share, and everyone who wanted a word had one.
    let mut count = std::collections::BTreeMap::new();
    for e in &lines {
        *count.entry(e.speaker).or_insert(0usize) += 1;
    }
    let top = count.values().copied().max().unwrap_or(0);
    assert!(top * 100 <= lines.len() * 40, "{count:?} of {}", lines.len());
    assert!(others.iter().all(|o| count.get(o).copied().unwrap_or(0) >= 5), "{count:?}");
    assert!(f.life.chat().floor().tally().overlap + f.life.chat().floor().tally().queue > 0, "the floor held lines back");
}

#[test]
fn t39_urgent_interruption_breaks_the_floor() {
    let mut f = Fix::new();
    let v = f.visitors(2);
    f.say(v[0], "Hello there.", Some(v[1]));
    let talk = cand(CandKind::ExpressNeed, Some(Act::Assert), 70);
    let warn = cand(CandKind::ExpressNeed, Some(Act::Warn), 95);
    // Another line is being said and the floor is the addressee's: an ordinary line waits.
    assert!(!f.may(f.cook, &talk));
    // A warning does not.
    assert!(f.may(f.cook, &warn));
    let broke = f.life.chat().floor().interruptions();
    assert_eq!(broke.len(), 1);
    assert_eq!((broke[0].by, broke[0].over), (f.cook, v[0]));
    // A warning that presses less is just a line; and the same voice cannot break in again at once.
    assert!(!f.may(f.cook, &cand(CandKind::ExpressNeed, Some(Act::Warn), 50)));
    assert!(!f.may(f.cook, &warn));
    assert_eq!(f.life.chat().floor().interruptions().len(), 1);
}

#[test]
fn overhearing_a_cared_topic_makes_a_resident_join() {
    let mut f = Fix::new();
    let v = f.visitors(2);
    let cook = f.cook;
    // The cook has seen its shelves bare.
    let now = f.sim.now();
    for k in [Thing::Flour, Thing::Grain] {
        let key = crate::motive::place_key(k, f.inn);
        f.soc.minds.observe_state(cook, key, 0, now, now, know::state::Stability::Mutable);
    }
    // Small talk that does not concern it: it stays out.
    f.say(v[0], "Good day to you.", Some(v[1]));
    {
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.floor_look(&mut cx);
    }
    assert!(f.life.chat().floor().joins().iter().all(|j| j.who != cook), "{:?}", f.life.chat().floor().joins());
    // A request for flour, said to someone else, is a topic it cares about.
    f.say(v[0], "Can you bring me some flour?", Some(v[1]));
    {
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.floor_look(&mut cx);
    }
    let joins: Vec<_> = f.life.chat().floor().joins().iter().filter(|j| j.who == cook).collect();
    assert_eq!(joins.len(), 1, "{:?}", f.life.chat().floor().joins());
    assert_eq!(joins[0].reason, JoinReason::Topic(Concept::Flour));
    assert!(f.life.chat().floor().members_of(v[0]).contains(&cook));
    // And it is a side participant of what is said there next.
    f.say(v[1], "I will see.", Some(v[0]));
    let last = f.life.chat().emissions().last().unwrap().id.0;
    assert_eq!(f.life.chat().floor().roles_of(last).and_then(|r| r.of(cook)), Some(Role::Side));
}

/// B06A: the floor is asked last. A check that is held back queues the speaker, so a line that admission refuses (an assertion
/// with no claim behind it) must never reach the floor, or it would hold a place at the head of the queue for a line never said.
#[test]
fn a_line_that_admission_refuses_never_queues_for_a_turn_it_would_not_take() {
    let mut f = Fix::new();
    let v = f.visitors(2);
    f.say(v[0], "Hello there.", Some(v[1]));
    let cook = f.cook;
    let me = f.stand(cook);
    let refused = cand(CandKind::ExpressNeed, Some(Act::Assert), 70);
    let said = {
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.say_candidate(cook, &me, &refused, &mut cx)
    };
    assert!(!said, "an assertion with no claim is refused");
    assert!(f.life.chat().floor().deferrals().iter().all(|d| d.who != cook), "{:?}", f.life.chat().floor().deferrals());
    // Control: in this very state the floor does hold an ordinary line of the cook back, and says so; so the line above was
    // kept from the floor by admission and not by the floor being free.
    assert!(!f.may(cook, &cand(CandKind::ExpressNeed, Some(Act::Assert), 70)));
    assert!(f.life.chat().floor().deferrals().iter().any(|d| d.who == cook), "{:?}", f.life.chat().floor().deferrals());
}
