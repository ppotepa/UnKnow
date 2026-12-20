use super::*;
use crate::handle::Stand;
use crate::minds::{Config, Minds, Mode};
use crate::organic::SpeechMode;
use mind::predict::{Kind as PKind, Resolution as PRes};
use world::things::{At, Kind, Owner};

struct Fix {
    sim: sim::Sim,
    soc: overmind::Society,
    board: crate::Board,
    life: crate::Life,
    a: PersonId,
    b: PersonId,
    near: PersonId,
    far: PersonId,
}

fn fix() -> Fix {
    let world = genesis::generate(&world::Params { seed: 7, size: 44, people: 16, ..world::Params::default() });
    let board = crate::Board::on_square(&world);
    let sim = sim::Sim::new(world);
    let h = kernel::Unit::HALF;
    let persona = overmind::Persona {
        sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
        temperament: world::Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
    };
    let mut soc = overmind::Society::from_world(sim.world(), persona, sim.now());
    let mut life = crate::Life::new(&sim, &mut soc);
    let cfg = Config { mode: Mode::Net, profile: mind::Profile::P64, learner: mind::Learner::Bandit { rate: kernel::Fx(1 << 14) }, mask: mind::Mask::none(), net_max: 20, weights: None };
    life.set_minds(Minds::new(cfg, 7, sim.world().people.len()));
    life.set_living(&sim);
    life.set_speech_mode(SpeechMode::Organic);
    Fix { sim, soc, board, life, a: PersonId(0), b: PersonId(1), near: PersonId(2), far: PersonId(3) }
}

impl Fix {
    fn now(&self) -> GameTime {
        self.sim.now()
    }

    /// Stands with `near` beside the lender and `far` a street away.
    fn stands(&self) -> Vec<Stand> {
        let mut s = crate::speech::resident_stands(&self.sim);
        let at = s[self.a.index()];
        s[self.near.index()] = Stand { who: self.near, place: at.place, tile: at.tile };
        let mut away = at;
        away.tile.x += 40;
        s[self.far.index()] = Stand { who: self.far, place: at.place, tile: away.tile };
        s
    }

    fn look(&mut self) {
        let stands = self.stands();
        let mut cx = crate::Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        self.life.settle_spoken(&stands, &mut cx);
        let now = cx.sim.now();
        for i in 0..4 {
            self.life.resolve_predictions(PersonId(i), now);
        }
    }

    /// `a` holds a tool; lends it to `b` and `b` promises it back by the end of `due_day`.
    fn lend(&mut self, due_day: u32) -> (world::things::ThingId, u32) {
        let (a, b, near, far) = (self.a, self.b, self.near, self.far);
        let world = self.sim.world();
        let l = self.life.living.as_mut().expect("living");
        let axe = l.ledger.import(&mut l.things, Kind::Axe, 1, At::Held(a), Owner::Person(a)).unwrap();
        l.ledger.sell(world, &mut l.things, axe, 1, a, b, 0, 0).unwrap();
        let mark = l.ledger.entries().len();
        let now = self.now();
        let id = self.life.chat.motives_mut().spoken_mut().open_loan(a, b, axe, now, due_day, mark, &[near, far]);
        (axe, id)
    }

    fn give_back(&mut self, axe: world::things::ThingId) {
        let (a, b) = (self.a, self.b);
        let world = self.sim.world();
        let l = self.life.living.as_mut().expect("living");
        l.ledger.sell(world, &mut l.things, axe, 1, b, a, 0, 0).unwrap();
    }

    /// Runs the looks, every ten minutes, until `until`.
    fn run_to(&mut self, until: GameTime) {
        while self.now() < until {
            self.sim.advance(600);
            self.look();
        }
    }

    fn resolutions(&self, who: PersonId) -> Vec<(PKind, PRes)> {
        self.life.minds().unwrap().predictor(who).unwrap().log().iter().map(|r| (r.kind, r.resolution)).collect()
    }

    fn trust(&self, holder: PersonId, about: PersonId) -> (u16, u16) {
        let t = self.soc.minds.trust(holder, about, know::other::TrustDomain::Promise);
        (t.successes, t.failures)
    }

    fn day(&self) -> u32 {
        self.now().day() as u32
    }
}

#[test]
fn promise_said_becomes_a_commitment_with_deadline() {
    let mut f = fix();
    let today = f.day();
    let (_, id) = f.lend(today + 1);
    let c = f.life.chat().motives().spoken().get(id).unwrap().clone();
    assert_eq!((c.promiser, c.promisee), (f.b, f.a), "the borrower owes the lender");
    assert_eq!(c.deadline, GameTime((u64::from(today) + 2) * GameTime::DAY - 1), "the end of the day named");
    assert_eq!(c.fate, Fate::Open);
    assert_eq!(c.witnesses, vec![f.near, f.far]);
    f.look();
    // Both who took part stated what they expected, once.
    let open = |f: &Fix, p: PersonId| f.life.minds().unwrap().predictor(p).unwrap().open_predictions().to_vec();
    let (pb, pa) = (open(&f, f.b), open(&f, f.a));
    assert_eq!((pb.len(), pa.len()), (1, 1));
    assert_eq!((pb[0].kind, pa[0].kind), (PKind::PromiseKept, PKind::LoanReturned));
    assert_eq!(pb[0].deadline, c.deadline.0 + GRACE + GameTime::HOUR);
    assert!(open(&f, f.near).is_empty() && open(&f, f.far).is_empty(), "a witness states nothing");
    f.look();
    assert_eq!(open(&f, f.a).len(), 1, "a second look opens nothing more");
}

#[test]
fn kept_promise_resolves_success_for_observers_only() {
    let mut f = fix();
    let today = f.day();
    let (axe, id) = f.lend(today + 1);
    f.look();
    f.sim.advance(3600);
    f.give_back(axe);
    f.look();
    let c = f.life.chat().motives().spoken().get(id).unwrap();
    assert!(matches!(c.fate, Fate::Kept(_)));
    assert_eq!(c.seen_by, vec![f.b, f.a, f.near], "the parties and the witness who stood by; not the one far off");
    assert_eq!(f.resolutions(f.a), vec![(PKind::LoanReturned, PRes::ObservedSuccess)]);
    assert_eq!(f.resolutions(f.b), vec![(PKind::PromiseKept, PRes::ObservedSuccess)]);
    assert!(f.resolutions(f.far).is_empty() && f.resolutions(f.near).is_empty());
    // Said again later, nothing more happens.
    f.look();
    assert_eq!(f.resolutions(f.a).len(), 1);
}

#[test]
fn broken_promise_after_deadline_resolves_failure() {
    let mut f = fix();
    let today = f.day();
    let (_, id) = f.lend(today);
    f.look();
    assert_eq!(f.life.chat().motives().spoken().get(id).unwrap().fate, Fate::Open, "not yet past the deadline");
    let end = f.life.chat().motives().spoken().get(id).unwrap().deadline;
    f.run_to(end);
    f.run_to(GameTime(end.0 + GRACE));
    let c = f.life.chat().motives().spoken().get(id).unwrap();
    assert!(matches!(c.fate, Fate::Broken(_)));
    assert!(c.seen_by.contains(&f.a) && c.seen_by.contains(&f.b), "both were awake at some look in the grace");
    assert!(!c.seen_by.contains(&f.near), "nobody who only heard it saw the lack");
    assert_eq!(f.resolutions(f.a), vec![(PKind::LoanReturned, PRes::ObservedFailure)]);
    assert_eq!(f.resolutions(f.b), vec![(PKind::PromiseKept, PRes::ObservedFailure)]);
}

#[test]
fn unobserved_outcome_is_censored() {
    let mut f = fix();
    let today = f.day();
    let (_, id) = f.lend(today);
    f.look();
    let end = f.life.chat().motives().spoken().get(id).unwrap().deadline;
    // The lender sleeps through the whole grace: the look happens only while nobody can notice.
    let awake = |p: PersonId| p != PersonId(0);
    let sleeping = f.life.chat.motives_mut().spoken_mut().clone();
    let mut ledger_town = sleeping;
    let l = f.life.living.as_ref().unwrap();
    let first = ledger_town.settle(GameTime(end.0 + 60), l, &awake, &|_, _| false);
    assert_eq!(first, vec![Notice { id, observer: f.b, about: f.b, kept: false }], "only the one awake saw the lack");
    assert!(!ledger_town.get(id).unwrap().seen_by.contains(&f.a));
    let later = ledger_town.settle(GameTime(end.0 + 60 + GRACE + 1), l, &|_| true, &|_, _| false);
    assert!(later.is_empty(), "after the grace nobody comes to see it any more");
    // In the town: the lender is never seen to notice; its prediction is censored, with no label.
    *f.life.chat.motives_mut().spoken_mut() = ledger_town;
    let skip = end.0 + GRACE + 2 * GameTime::HOUR - f.now().0;
    f.sim.advance(skip as u32);
    f.look();
    assert_eq!(f.resolutions(f.a), vec![(PKind::LoanReturned, PRes::Censored)]);
    assert_eq!(f.resolutions(f.b), vec![(PKind::PromiseKept, PRes::ObservedFailure)], "the borrower, awake, saw its own lapse");
    let stats = f.life.minds().unwrap().predictor(f.a).unwrap().stats();
    assert_eq!((stats.censored, stats.success, stats.failure, stats.trained), (1, 0, 0, 0));
    assert_eq!(f.trust(f.a, f.b), (0, 0), "no sighting, no trust");
}

#[test]
fn trust_in_promises_moves_only_for_observers() {
    let mut kept = fix();
    let today = kept.day();
    let (axe, _) = kept.lend(today + 1);
    kept.look();
    kept.give_back(axe);
    kept.look();
    // The lender saw its tool come back; the witness beside saw too; the one far off did not.
    assert_eq!(kept.trust(kept.a, kept.b), (1, 0));
    assert_eq!(kept.trust(kept.near, kept.b), (1, 0));
    assert_eq!(kept.trust(kept.far, kept.b), (0, 0));
    assert_eq!(kept.trust(kept.b, kept.b), (0, 0), "no one weighs their own word");
    assert_eq!(kept.trust(kept.b, kept.a), (0, 0), "nor is the lender's word in question");

    let mut broken = fix();
    let today = broken.day();
    broken.lend(today);
    broken.look();
    let end = broken.life.chat().motives().spoken().all()[0].deadline;
    broken.run_to(GameTime(end.0 + GRACE));
    assert_eq!(broken.trust(broken.a, broken.b), (0, 1));
    assert_eq!((broken.trust(broken.near, broken.b), broken.trust(broken.far, broken.b)), ((0, 0), (0, 0)), "witnesses of the saying do not see the lack");
}

#[test]
fn borrowed_tool_fixture() {
    // One town in which the tool comes back and one in which it does not.
    let run = |returned: bool| {
        let mut f = fix();
        let today = f.day();
        let (axe, id) = f.lend(today);
        f.look();
        if returned {
            f.sim.advance(2 * 3600);
            f.give_back(axe);
        }
        let end = f.life.chat().motives().spoken().get(id).unwrap().deadline;
        f.run_to(GameTime(end.0 + GRACE));
        f
    };
    let (kept, broken) = (run(true), run(false));
    let lender = kept.a;
    assert_eq!(kept.resolutions(lender), vec![(PKind::LoanReturned, PRes::ObservedSuccess)]);
    assert_eq!(broken.resolutions(lender), vec![(PKind::LoanReturned, PRes::ObservedFailure)]);
    assert_eq!(kept.resolutions(kept.b), vec![(PKind::PromiseKept, PRes::ObservedSuccess)]);
    assert_eq!(broken.resolutions(broken.b), vec![(PKind::PromiseKept, PRes::ObservedFailure)]);
    // The lender's own state differs: it learnt from a label, and not the same way.
    let (pk, pb) = (kept.life.minds().unwrap().predictor(lender).unwrap(), broken.life.minds().unwrap().predictor(lender).unwrap());
    assert_eq!((pk.stats().success, pk.stats().failure), (1, 0));
    assert_eq!((pb.stats().success, pb.stats().failure), (0, 1));
    let f = mind::heads::Feats::new().set(mind::heads::at::KIND_REPLY, kernel::Fx::ONE);
    assert!(pk.bonus(mind::heads::Head::Recipient, &f) > pb.bonus(mind::heads::Head::Recipient, &f));
    // Its trust in the borrower's word, and so its next willingness to lend.
    assert_eq!((kept.trust(lender, kept.b), broken.trust(lender, broken.b)), ((1, 0), (0, 1)));
    let (good, bad) = (crate::reply::promise_trust(&kept.soc, lender, kept.b), crate::reply::promise_trust(&broken.soc, lender, broken.b));
    assert!(good > 0 && bad < 0, "{good} {bad}");
    let base = 17; // short of the 20 that lending asks
    assert!(base + good >= 20 && base + bad < 20, "one who kept lends again, one who did not does not");
    let stranger = crate::reply::promise_trust(&kept.soc, lender, kept.far);
    assert_eq!(stranger, 0, "no evidence, no change");
}

#[test]
fn the_same_town_twice_gives_the_same_commitments() {
    let run = || {
        let mut f = fix();
        let today = f.day();
        let (axe, id) = f.lend(today + 1);
        f.look();
        f.give_back(axe);
        f.look();
        let mut h = Hash64::new();
        f.life.chat().motives().spoken().hash_into(&mut h);
        (h.finish(), f.life.chat().motives().spoken().get(id).unwrap().clone(), f.life.minds().unwrap().predictor(f.a).unwrap().stats())
    };
    assert_eq!(run(), run());
}
