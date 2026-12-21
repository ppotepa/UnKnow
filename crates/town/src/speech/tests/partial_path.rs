//! A line that reached the listener only in part binds and does nothing, on the whole path: the text the speaker
//! says, `route` and its `Delivery`, the `Pending` reply and its settlement (card D44). The helpers
//! `heard_quantity` and `for_delivery` are tested alone in `hearing_tests`; here nothing sets a flag by hand: the
//! words each listener caught come from the draws of `delivery::hear`, found by id, and are recorded in each case.

use super::super::*;
use crate::delivery;
use crate::turns::Kind;

/// How much of a line reached the listener.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Caught {
    All,
    /// Some word was lost: the first word, the last word, or another.
    Lost,
}

/// The first utterance id whose draws give the host `want` of `text` at this scene's distance, with the words heard.
/// The seed, the clarity and the listener are those `route` uses, so the same id gives the same words in the run.
fn id_for(f: &Fix, text: &str, want: impl Fn(&[&str], Caught) -> bool) -> (u64, String) {
    let seed = f.sim.world().params.seed;
    let c = delivery::clarity(Volume::Say, &f.visitor_stand(), &f.host_stand(), &delivery::TownTopology,
        delivery::noise_at(&f.visitor_stand(), &f.host_stand()), delivery::sensitivity_of(f.host));
    for id in 1_000..9_000u64 {
        let (heard, lost) = delivery::perceive(text, c, seed, SpeechId(id), f.host);
        let words: Vec<&str> = heard.split_whitespace().collect();
        if want(&words, if lost { Caught::Lost } else { Caught::All }) {
            return (id, heard);
        }
    }
    panic!("no id gives the wanted loss of {text:?} at clarity {c:?}");
}

/// The visitor says `text` to the host with a chosen id, as `Fix::say` does; gives what the host heard.
fn say_as(f: &mut Fix, id: u64, text: &str) -> String {
    let u = Utter { id, speaker: f.visitor, from: f.visitor_stand(), text: text.to_string(), volume: Volume::Say, to: Some(f.host) };
    let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
    let deliveries = f.life.say(u, &mut cx);
    deliveries.into_iter().find(|d| d.listener == f.host).expect("the host is delivered the line").heard
}

fn two_goods_wait_for_a_count() -> Fix {
    let mut f = Fix::new();
    f.life.set_speech_mode(SpeechMode::Organic);
    f.life.set_organic(crate::features::Organic { turns: true, ..conversation_on() });
    let (inn, tile) = (f.inn, f.host_stand().tile);
    // Far enough that words are lost, near enough to be delivered (a spoken line carries 6 tiles).
    f.place_visitor(Some(inn), Some(Pos::new(tile.x + 5, tile.y)));
    let now = f.sim.now();
    let (host, visitor) = (f.host, f.visitor);
    f.life.chat.turns.asked_quantity(host, visitor, now, 1, "How many bags of flour?", Some(Concept::Flour), (20, 40));
    f.life.chat.turns.asked_quantity(host, visitor, now, 2, "How many loaves?", Some(Concept::Bread), (20, 40));
    f
}

fn open_roles(f: &Fix) -> Vec<usize> {
    f.life.chat.turns.items().iter().map(|i| i.open.len()).collect()
}

/// With a number or its unit lost the two roles stay open, nothing is bound and "Which product?" is not asked: the
/// old route read the full line. Complete, the same line ties the two goods and asks which.
#[test]
fn five_bags_with_the_number_or_the_unit_lost_leaves_two_open_roles_and_complete_it_asks_which() {
    let said = "Five bags.";
    let cases: [(&str, fn(&[&str], Caught) -> bool); 3] = [
        ("number lost", |w, c| c == Caught::Lost && w.first() == Some(&"...") && w.get(1) == Some(&"bags.")),
        ("unit lost", |w, c| c == Caught::Lost && w.first() == Some(&"Five") && w.get(1) == Some(&"...")),
        ("complete", |_, c| c == Caught::All),
    ];
    for (name, want) in cases {
        let mut f = two_goods_wait_for_a_count();
        let (id, expected) = id_for(&f, said, want);
        let heard = say_as(&mut f, id, said);
        println!("{name}: utterance {id}, the host heard {heard:?}");
        assert_eq!(heard, expected, "{name}: the run delivers what the draw gave");
        let which = f.life.chat.turns.items().iter().filter(|i| i.kind == Kind::Which).count();
        if name == "complete" {
            assert_eq!(which, 1, "{name}: two goods tie, so the host asks which");
            assert!(f.life.chat.turns.bound().is_empty(), "{name}");
        } else {
            assert_eq!(which, 0, "{name}: a count that was not heard asks nothing");
            assert_eq!(open_roles(&f), vec![2], "{name}: both roles of the one question stay open");
            assert!(f.life.chat.turns.bound().is_empty(), "{name}: nothing is bound");
        }
    }
}

/// A sale accepted in words that arrived in part makes no sale; the control with the whole line makes it.
#[test]
fn a_sale_in_words_that_arrived_in_part_is_not_made_and_the_whole_line_makes_it() {
    for caught in [Caught::Lost, Caught::All] {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        assert!(asked(&mut f, "How much for two loaves?").contains("3 coins"));
        let (place, tile) = (f.host_stand().place, f.host_stand().tile);
        f.life.set_visitors(vec![Stand { who: f.visitor, place, tile: Pos::new(tile.x + 5, tile.y) }], 0);
        let said = "I'll take both.";
        let (id, expected) = id_for(&f, said, |_, c| c == caught);
        let sales = f.life.chat.counters.sales;
        let heard = say_as(&mut f, id, said);
        println!("{caught:?}: utterance {id}, the host heard {heard:?}");
        assert_eq!(heard, expected);
        f.wait(14);
        let made = f.life.chat.counters.sales - sales;
        assert_eq!(made, u32::from(caught == Caught::All), "{caught:?}: {heard:?}");
    }
}

/// What a deed left behind: loans, promises and gifts of meat waiting for the game.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct Made {
    loans: usize,
    promises: usize,
    meat: usize,
}

fn made(f: &mut Fix) -> Made {
    Made { loans: f.life.chat.loans.len(), promises: f.life.chat.promised.len(), meat: f.life.take_meat_orders().len() }
}

/// A line whose deed needs a condition: the scene in which the whole line makes the deed, the line, the word that
/// carries the condition, and what the deed leaves.
struct DeedCase {
    name: &'static str,
    line: &'static str,
    condition: &'static str,
    scene: fn() -> Fix,
    made: Made,
}

fn lend_scene() -> Fix {
    let mut f = at_the_counter(7);
    f.life.set_organic(crate::features::Organic { listening: true, ..memory_on() });
    let who = f.host;
    let l = f.things();
    l.ledger.import(&mut l.things, world::things::Kind::Axe, 1, At::Held(who), Owner::Person(who)).expect("the host's axe");
    f.soc.minds.adjust(who, f.visitor, 60, 40, 40);
    f
}

fn promise_scene() -> Fix {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { listening: true, ..memory_on() });
    f
}

fn meat_scene() -> Fix {
    let mut f = at_the_counter(1);
    // Without overhearing: a crowd and each ear cost clarity in `route`, which `id_for` does not draw.
    f.life.set_organic(crate::features::Organic { overhear: false, ..crate::features::Organic::all() });
    let visitor = f.visitor;
    f.soc.goods[visitor.index()].add(world::items::Item::Meat, 1);
    f
}

const DEEDS: [DeedCase; 3] = [
    DeedCase { name: "Lend", line: "Can I borrow your axe until tomorrow?", condition: "tomorrow", scene: lend_scene,
        made: Made { loans: 1, promises: 0, meat: 0 } },
    DeedCase { name: "Promise", line: "I can bring wood tomorrow.", condition: "tomorrow", scene: promise_scene,
        made: Made { loans: 0, promises: 1, meat: 0 } },
    DeedCase { name: "TakeMeat", line: "You can have the meat.", condition: "meat", scene: meat_scene,
        made: Made { loans: 0, promises: 0, meat: 1 } },
];

/// A loan, a promise or a gift of meat said in words of which the condition was lost makes no loan, no promise and no
/// order: the line is blurred, so the reply keeps the ban on deeds. The control, the whole line from the same place,
/// makes exactly its deed. Nothing sets a flag by hand: the loss is a draw of `delivery::hear`, found by id.
#[test]
fn a_loan_a_promise_or_a_gift_of_meat_whose_condition_was_lost_makes_nothing_and_the_whole_line_makes_it() {
    for case in DEEDS {
        for caught in [Caught::Lost, Caught::All] {
            let mut f = (case.scene)();
            let (place, tile) = (f.host_stand().place, f.host_stand().tile);
            f.life.set_visitors(vec![Stand { who: f.visitor, place, tile: Pos::new(tile.x + 5, tile.y) }], 0);
            let before = made(&mut f);
            assert_eq!(before, Made::default(), "{}: nothing before the line", case.name);
            let (id, expected) = id_for(&f, case.line, |w, c| c == caught &&
                (c == Caught::All || !w.iter().any(|w| w.starts_with(case.condition))));
            let heard = say_as(&mut f, id, case.line);
            println!("{} {caught:?}: utterance {id}, the host heard {heard:?}", case.name);
            assert_eq!(heard, expected, "{}: the run delivers what the draw gave", case.name);
            // A loan is handed from hand to hand (`reply::lending::borrow` asks one more than a tile away to come): once the
            // line is heard the borrower steps up to the host. The words were lost or kept at the distance above.
            f.life.set_visitors(vec![Stand { who: f.visitor, place, tile: Pos::new(tile.x + 1, tile.y) }], 0);
            let mut replies: Vec<String> = f.wait(14).into_iter().map(|s| s.utter.text).collect();
            // `borrow` only asks the borrower to come ("Could you please come?") and makes no loan from a line said from afar: the
            // loan is made by the line said again from hand to hand (the red run of 78fa4366 had the borrower step up but never ask
            // again). Only the whole line is asked again; the blurred one is not, so it still makes nothing.
            if case.name == "Lend" && caught == Caught::All {
                let host = f.host;
                f.say(case.line, Volume::Say, Some(host));
                replies.extend(f.wait(14).into_iter().map(|s| s.utter.text));
            }
            let after = made(&mut f);
            let want = if caught == Caught::All { case.made } else { Made::default() };
            assert_eq!(after, want, "{} {caught:?}: heard {heard:?}, replies {replies:?}", case.name);
        }
    }
}
