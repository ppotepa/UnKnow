//! The opening requests: a few wishes of the neighbours on the board from the first morning, so that
//! the board is not empty before anything has happened. They go up through the one path every request
//! takes (`Life::post_request`), by authors and rewards drawn from the seed alone.
//!
//! Each asks for an item to be handed to its author ("bring bread"): the deed that settles it is the
//! giving, which the game already knows (`Give`, agent, recipient, theme). Only items a person can hand
//! over (`world::items::Item`).

use kernel::rng::stream;
use kernel::{draw_below, PersonId};
use know::claim::Claim;
use lingua::mcl::edit;
use lingua::mcl::Role as MRole;
use world::items::Item;

use crate::{Ctx, Life};

/// Separates the draws of choosing an author from every other use of the talk stream.
const SEED: u64 = 0x4F50_454E;
/// What the opening asks for, with the posted reward (one unit each, so the item's base price times one for wood
/// and herbs, which cost 2): bread, meat, a hide, wood and herbs, five requests by five neighbours. `claims::does`
/// compares the item, so one item does not pay a request for another. Each is handed over from the talk menu
/// (GiveBread, Give, GiveHide, and the offers for wood and herbs), and the recipient then holds the gift (`thanks_claim`).
const OPENING: [(Item, u16); 5] = [(Item::Bread, 4), (Item::Meat, 6), (Item::Hide, 5), (Item::Wood, 2), (Item::Herbs, 2)];

/// The fewest coins an author must hold to post (a third of it is what they put in, as in `weigh`).
const LEAST_COINS: u32 = 6;

/// The wish that `to` be given `item` by someone, wished by `by`: `wants(Give(agent: someone, theme: item, recipient: to))`.
pub(crate) fn wish_to_receive(item: Item, to: PersonId, by: PersonId) -> Claim {
    let m = edit::event("Give");
    let m = edit::with_role(&m, MRole::Agent, &edit::bare("Person"));
    let m = edit::with_role(&m, MRole::Theme, &edit::item(item as u8));
    let m = edit::with_role(&m, MRole::Recipient, &edit::person(to.0));
    overmind::claim_from(&edit::wanted_by(&m, &edit::person(by.0)))
}

impl Life {
    /// Posts the opening requests: for each thing asked, unless a request for that thing is up already, one by a
    /// resident who holds enough coins and has no open request, drawn from the seed by id. An earlier post of
    /// another kind or author therefore does not suppress the rest, and a second call posts nothing. Gives how
    /// many went up. The caller chooses when (the first morning) and whether (the game's switch, off by default).
    pub fn seed_opening(&mut self, cx: &mut Ctx) -> usize {
        let residents = cx.sim.world().people.len();
        let mut used: Vec<PersonId> = Vec::new();
        for (k, (item, base)) in OPENING.into_iter().enumerate() {
            // A slot is filled when as many requests for its item are up as slots up to it ask for that item.
            let asked = |r: &&crate::request::Request| r.open() && r.want.gist().verb == "Give" && r.want.gist().thing == world::Stuff::Item(item as u8);
            let slots = OPENING[..=k].iter().filter(|o| o.0 as u8 == item as u8).count();
            if self.requests.iter().filter(asked).count() >= slots {
                continue;
            }
            let pick = (0..residents as u32)
                .map(PersonId)
                .filter(|p| !used.contains(p) && self.requests_of(*p).is_empty() && self.coins(cx.soc, *p) >= LEAST_COINS)
                .max_by_key(|p| (draw_below(self.seed, stream::TALK, p.0 as u64, SEED, k as u64, 1000), p.0));
            let Some(author) = pick else { continue };
            used.push(author);
            let coins = base.min((self.coins(cx.soc, author) / 3) as u16);
            self.post_request(author, wish_to_receive(item, author, author), coins, 0, cx);
        }
        used.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::{Act, Answer, Cause, What};
    use crate::Board;
    use kernel::Unit;
    use know::Held;
    use overmind::{Op, Persona, Society};
    use sim::Sim;
    use world::Evidence;

    fn town(seed: u64) -> (Sim, Society, Board, Life) {
        let h = Unit::HALF;
        let persona = Persona {
            sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
            temperament: world::Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
        };
        let world = genesis::generate(&world::Params { seed, size: 44, people: 16, ..world::Params::default() });
        let board = Board::on_square(&world);
        let sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona, sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.one_purse(&mut soc);
        (sim, soc, board, life)
    }

    fn authors(life: &Life) -> Vec<PersonId> {
        life.requests().iter().map(|r| r.author).collect()
    }

    #[test]
    fn the_opening_posts_requests_once_by_different_neighbours_and_twin_towns_agree() {
        let (mut sim, mut soc, mut board, mut life) = town(3);
        let n = {
            let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
            life.seed_opening(&mut cx)
        };
        assert!((1..=OPENING.len()).contains(&n), "{n} went up");
        assert_eq!(life.requests().len(), n);
        let mut who = authors(&life);
        who.sort();
        who.dedup();
        assert_eq!(who.len(), n, "one request for each author");
        assert!(life.requests().iter().all(|r| r.open() && r.reward() > 0), "each is open with a reward");
        assert!(board.notes.iter().filter(|x| matches!(x.source, crate::Source::Request(_))).count() >= n, "each is on the board");
        let again = {
            let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
            life.seed_opening(&mut cx)
        };
        assert_eq!(again, 0, "what is asked already is not asked twice");
        let (mut sim2, mut soc2, mut board2, mut life2) = town(3);
        let mut cx = Ctx { sim: &mut sim2, soc: &mut soc2, board: &mut board2 };
        life2.seed_opening(&mut cx);
        assert_eq!(authors(&life2), authors(&life), "the same seed gives the same authors");
        assert_eq!(life2.requests().iter().map(|r| r.reward()).collect::<Vec<_>>(), life.requests().iter().map(|r| r.reward()).collect::<Vec<_>>());
    }

    /// A seeded request taken up by a resident, who is then held by its author to have given the item: it is
    /// done and paid, as a kill is, though this is no kill.
    #[test]
    fn a_seeded_request_that_is_no_kill_is_done_and_paid_when_its_author_holds_the_giving() {
        let (mut sim, mut soc, mut board, mut life) = town(3);
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        life.seed_opening(&mut cx);
        let r = life.requests()[0].clone();
        let taker = (0..16).map(PersonId).find(|p| !r.backs(*p)).expect("another resident");
        let (answer, _) = life.take_up(taker, r.author, r.id, r.reward(), Cause::None, &mut cx);
        assert_eq!(answer, Answer::Agree, "a resident is taken on for the posted reward");
        let deed = r.deed_by(taker);
        let now = cx.sim.now();
        cx.soc.minds.learn_held(r.author, Held { claim: deed, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
        let reports = life.settle(&mut cx);
        assert!(reports.iter().any(|x| matches!(x.what, What::Act(Act::Done { by, .. }) if by == taker)), "reported done");
        assert!(reports.iter().any(|x| matches!(x.what, What::Op { op: Op::Pay { to, n, .. }, .. } if to == taker && n > 0)), "and paid");
        assert!(life.request(r.id).is_some_and(|q| q.done.is_some()), "the request is closed");
    }

    #[test]
    fn those_who_hunted_together_share_the_reward() {
        let (mut sim, mut soc, mut board, mut life) = town(3);
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        life.seed_opening(&mut cx);
        let r = life.requests()[0].clone();
        let mut others = (0..16).map(PersonId).filter(|p| !r.backs(*p));
        let (taker, mate) = (others.next().expect("a resident"), others.next().expect("a second"));
        life.take_up(taker, r.author, r.id, r.reward(), Cause::None, &mut cx);
        let terms = *life.request(r.id).and_then(|q| q.terms_of(taker)).expect("terms");
        let q = life.requests.iter_mut().find(|q| q.id == r.id).expect("the request");
        q.terms.push(crate::Terms { taker: mate, reward: 0, ..terms });
        let now = cx.sim.now();
        cx.soc.minds.learn_held(r.author, Held { claim: r.deed_by(taker), confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
        let reports = life.settle(&mut cx);
        let paid = |who| reports.iter().filter_map(|x| match x.what { What::Op { op: Op::Pay { from, to, n }, .. } if from == taker && to == who => Some(n), _ => None }).sum::<u32>();
        assert_eq!(paid(mate), u32::from(r.reward()) / 2);
    }

    #[test]
    fn a_request_taken_can_be_given_back_once_and_only_by_its_taker() {
        let (mut sim, mut soc, mut board, mut life) = town(3);
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        life.seed_opening(&mut cx);
        let r = life.requests()[0].clone();
        let taker = (0..16).map(PersonId).find(|p| !r.backs(*p)).expect("another resident");
        assert!(!life.withdraw(r.id, taker), "nothing taken, nothing to give back");
        let (answer, _) = life.take_up(taker, r.author, r.id, r.reward(), Cause::None, &mut cx);
        assert_eq!(answer, Answer::Agree);
        let other = (0..16).map(PersonId).find(|p| !r.backs(*p) && *p != taker).expect("a third resident");
        assert!(!life.withdraw(r.id, other), "another's terms are not given back");
        assert!(life.withdraw(r.id, taker));
        assert_eq!(life.request(r.id).and_then(|q| q.terms_of(taker)).map(|t| t.answer), Some(Answer::Void));
        assert!(!life.withdraw(r.id, taker), "once");
        assert!(life.request(r.id).is_some_and(|q| q.open()), "the request itself stays up");
    }

    #[test]
    fn an_earlier_post_of_another_kind_does_not_suppress_the_opening() {
        let (mut sim, mut soc, mut board, mut life) = town(3);
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        let who = PersonId(0);
        let boar = know::claim::Claim::from_gist(&world::Gist::new("Kill").patient(world::Who::Beast(world::beast::BOAR)));
        life.post_request(who, boar, 2, 0, &mut cx);
        let n = life.seed_opening(&mut cx);
        assert!(n >= 1, "the opening still goes up beside one post of another kind");
        assert!(life.requests().len() > 1);
    }

    #[test]
    fn a_gift_of_another_item_does_not_settle_a_request_for_bread() {
        let (mut sim, mut soc, mut board, mut life) = town(3);
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        life.seed_opening(&mut cx);
        let r = life.requests().iter().find(|r| r.want.gist().thing == world::Stuff::Item(Item::Bread as u8)).expect("a bread request").clone();
        let taker = (0..16).map(PersonId).find(|p| !r.backs(*p)).expect("another resident");
        let (answer, _) = life.take_up(taker, r.author, r.id, r.reward(), Cause::None, &mut cx);
        assert_eq!(answer, Answer::Agree);
        // The author holds that the taker gave meat to them: not what was asked.
        let meat = wish_to_receive(Item::Meat, r.author, r.author);
        let deed = {
            let m = lingua::mcl::edit::as_fact(meat.message());
            let m = edit::with_role(&m, MRole::Agent, &edit::person(taker.0));
            overmind::claim_from(&m)
        };
        let now = cx.sim.now();
        cx.soc.minds.learn_held(r.author, Held { claim: deed, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
        let reports = life.settle(&mut cx);
        assert!(!reports.iter().any(|x| matches!(x.what, What::Act(Act::Done { request, .. }) if request == r.id)), "meat does not pay for bread");
        assert!(life.request(r.id).is_some_and(|q| q.open()));
    }

    /// The deed of `taker` giving `item` to `to`, as their author would hold it.
    fn gift_held(item: Item, to: PersonId, taker: PersonId) -> know::claim::Claim {
        let m = edit::as_fact(wish_to_receive(item, to, to).message());
        overmind::claim_from(&edit::with_role(&m, MRole::Agent, &edit::person(taker.0)))
    }

    /// The hide request is settled by a hide given, and by neither bread nor meat.
    #[test]
    fn a_hide_gift_settles_a_hide_request_and_bread_or_meat_does_not() {
        let (mut sim, mut soc, mut board, mut life) = town(3);
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        life.seed_opening(&mut cx);
        let r = life.requests().iter().find(|r| r.want.gist().thing == world::Stuff::Item(Item::Hide as u8)).expect("a hide request").clone();
        let taker = (0..16).map(PersonId).find(|p| !r.backs(*p)).expect("another resident");
        let (answer, _) = life.take_up(taker, r.author, r.id, r.reward(), Cause::None, &mut cx);
        assert_eq!(answer, Answer::Agree);
        let now = cx.sim.now();
        let hold = |cx: &mut Ctx, item| cx.soc.minds.learn_held(r.author, Held { claim: gift_held(item, r.author, taker), confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
        let done = |reports: &[crate::Report]| reports.iter().any(|x| matches!(x.what, What::Act(Act::Done { request, .. }) if request == r.id));
        hold(&mut cx, Item::Bread);
        hold(&mut cx, Item::Meat);
        assert!(!done(&life.settle(&mut cx)), "bread and meat do not pay for a hide");
        hold(&mut cx, Item::Hide);
        assert!(done(&life.settle(&mut cx)), "a hide does");
    }

    /// A wood request is settled by wood given, and by neither herbs nor bread.
    #[test]
    fn a_wood_gift_settles_a_wood_request_and_herbs_or_bread_do_not() {
        let (mut sim, mut soc, mut board, mut life) = town(3);
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        life.seed_opening(&mut cx);
        let r = life.requests().iter().find(|r| r.want.gist().thing == world::Stuff::Item(Item::Wood as u8)).cloned().expect("the opening posts a wood request");
        let taker = (0..16).map(PersonId).find(|p| !r.backs(*p)).expect("another resident");
        let (answer, _) = life.take_up(taker, r.author, r.id, r.reward(), Cause::None, &mut cx);
        assert_eq!(answer, Answer::Agree);
        let now = cx.sim.now();
        let hold = |cx: &mut Ctx, item| cx.soc.minds.learn_held(r.author, Held { claim: gift_held(item, r.author, taker), confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
        let done = |reports: &[crate::Report]| reports.iter().any(|x| matches!(x.what, What::Act(Act::Done { request, .. }) if request == r.id));
        hold(&mut cx, Item::Herbs);
        hold(&mut cx, Item::Bread);
        assert!(!done(&life.settle(&mut cx)), "herbs and bread do not pay for wood");
        hold(&mut cx, Item::Wood);
        assert!(done(&life.settle(&mut cx)), "wood does");
    }
}
