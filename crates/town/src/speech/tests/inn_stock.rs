//! "I need bread." when the only loaf at the inn lies in a private closed chest (card D43), through real talk: the
//! keeper who owns the chest, a bystander, and a visitor who saw the loaves before the chest was shut. None of them is
//! told that the inn has bread, nothing is priced from the chest, and the ledger does not move. The control, the
//! inn's own loaf, is claimed.

use super::*;

/// Who owns the one loaf of the inn, and where it lies.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Loaf {
    /// In a chest of the keeper's own, shut.
    PrivateShut,
    /// In the inn's own chest, open: the inn's stock.
    Inns,
}

/// The counter of seed 1 with every loaf in town gone and one put back as `loaf`; gives the chest and the loaves.
fn inn_with(loaf: Loaf) -> (Fix, ThingId, ThingId) {
    let mut f = at_the_counter(1);
    let (me, inn, tile) = (f.host, f.inn, f.host_stand().tile);
    let l = f.things();
    let all: Vec<ThingId> = l.things.ids().into_iter().filter(|&id| l.things.get(id).is_some_and(|t| t.kind == Kind::Loaf && t.qty > 0)).collect();
    for id in all {
        let qty = l.things.get(id).map_or(0, |t| t.qty);
        l.things.consume(id, qty).expect("a loaf taken away");
    }
    let owner = if loaf == Loaf::Inns { Owner::Place(inn) } else { Owner::Person(me) };
    let chest = l.things.spawn(Kind::Chest, At::Room(inn, tile), 1, owner).expect("a chest");
    let loaves = l.things.spawn(Kind::Loaf, At::In(chest), 4, owner).expect("four loaves");
    if loaf == Loaf::PrivateShut {
        l.things.set_open(chest, false).expect("shut");
    }
    (f, chest, loaves)
}

/// The visitor stands by `to` and says `line` to them; gives the words of the replies to the visitor.
fn said_to(f: &mut Fix, to: PersonId, line: &str) -> String {
    let at = speech_stand(&f.sim, to);
    f.life.set_visitors(vec![Stand { who: f.visitor, place: at.place, tile: Pos::new(at.tile.x + 1, at.tile.y) }], 0);
    f.say(line, Volume::Say, Some(to));
    let visitor = f.visitor;
    texts(f.wait(14).into_iter().filter(|s| s.utter.to == Some(visitor)).collect())
        .join(" | ")
}

fn claims_the_inns_bread(said: &str) -> bool {
    let s = said.to_lowercase();
    s.contains("inn") && s.contains("bread")
}

fn ledger_len(f: &mut Fix) -> usize {
    f.things().ledger.entries().len()
}

/// A resident other than the keeper who, at the control, tells the visitor of the inn's bread.
fn bystander() -> PersonId {
    let (mut f, _, _) = inn_with(Loaf::Inns);
    let people = f.sim.world().people.len() as u32;
    let host = f.host;
    (0..people).map(PersonId).filter(|&p| p != host)
        .find(|&p| claims_the_inns_bread(&said_to(&mut f, p, "I need bread.")))
        .expect("someone besides the keeper answers a need of bread with the inn's")
}

#[test]
fn the_keeper_a_bystander_and_an_informed_visitor_are_not_told_of_bread_in_a_private_shut_chest() {
    let by = bystander();
    for loaf in [Loaf::PrivateShut, Loaf::Inns] {
        // The keeper who owns the chest.
        let (mut f, _, _) = inn_with(loaf);
        let (host, mark, sales) = (f.host, ledger_len(&mut f), f.life.chat.counters.sales);
        let keeper = said_to(&mut f, host, "I need bread.");
        // A bystander, asked the same.
        let (mut g, _, _) = inn_with(loaf);
        let bystander = said_to(&mut g, by, "I need bread.");
        // A visitor who saw the loaves in the open chest, before it was shut.
        let (mut h, chest, _) = inn_with(loaf);
        let host_h = h.host;
        h.things().things.set_open(chest, true).expect("open");
        let seen = said_to(&mut h, host_h, "Do you have bread?");
        if loaf == Loaf::PrivateShut {
            h.things().things.set_open(chest, false).expect("shut again");
        }
        let informed = said_to(&mut h, host_h, "I need bread.");
        println!("{loaf:?}: keeper {keeper:?} / bystander {by:?} {bystander:?} / seen {seen:?} then {informed:?}");
        for (who, said) in [("keeper", &keeper), ("bystander", &bystander), ("informed", &informed)] {
            if loaf == Loaf::Inns {
                assert!(claims_the_inns_bread(said), "{who}: the inn's own loaf is its stock: {said:?}");
            } else {
                assert!(!claims_the_inns_bread(said), "{who}: a private shut chest is not the inn's stock: {said:?}");
                assert!(!said.contains("coins"), "{who}: nothing is priced from the chest: {said:?}");
            }
        }
        assert_eq!(ledger_len(&mut f), mark, "{loaf:?}: talk moves no ledger entry");
        assert_eq!(f.life.chat.counters.sales, sales, "{loaf:?}: no sale");
    }
}
