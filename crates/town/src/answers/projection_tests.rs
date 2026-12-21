//! The projections of `projection.rs`: the purchase core behind `buying::asked`, and the issuer selector of the
//! order and wage rows of `common.rs`. Messages are written in the text of the notation, so no word of a language
//! is read here (docs/lingua.md 22.22).
use super::buying::{self, Offered};
use super::common;
use super::families::{Ask, Event};
use super::projection::{issuer, purchase, IssuerQuery, Theme};
use crate::speech::{resident_stands, Ground};
use crate::project::Projects;
use kernel::{GameTime, PersonId};
use lingua::marks::Register;
use lingua::mcl::{legend, Act, Message};
use overmind::{Persona, Society};
use sim::Sim;
use world::things::Stand;
use world::{Params, Pos, Sheet, Skill, Temperament};

fn msg(act: &str, nodes: &str) -> Message {
    Message::parse(&format!("mcl1 {act} sp:speaker ad:addressee c:Sure s:None | {nodes}")).expect("a message")
}

/// "Do you want to buy something?" with the theme node text given.
fn wish(theme: &str) -> Message {
    msg("AskIf", &format!("n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 | n3 {theme}"))
}

#[test]
fn do_you_want_to_buy_something_is_a_purchase_of_open_goods() {
    let p = purchase(&wish("En D Thing"), false).expect("a purchase");
    assert_eq!(p, super::projection::Purchase { buyer_is_listener: true, source_is_speaker_or_open: true, theme: Theme::Open, act: Act::AskIf });
}

#[test]
fn what_do_you_want_to_buy_is_a_purchase_of_open_goods_asked_for() {
    let m = msg("AskWh", "n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 | n3 En asked");
    let p = purchase(&m, false).expect("a purchase");
    assert_eq!((p.theme, p.act), (Theme::Open, Act::AskWh));
    // The question word asks for goods only under AskWh: "Do you want to buy what?" as AskIf is no such question.
    assert!(purchase(&wish("En asked"), false).is_none());
}

#[test]
fn a_named_kind_is_named_and_a_given_thing_is_no_open_goods() {
    let bread = legend::concept("Bread").expect("bread");
    assert_eq!(purchase(&wish("En D Bread"), false).map(|p| p.theme), Some(Theme::Named(bread)));
    assert!(purchase(&wish("En D Thing given"), false).is_none());
}

#[test]
fn an_unknown_word_as_goods_is_open_only_when_every_word_was_read() {
    assert_eq!(purchase(&wish("En unknown"), false).map(|p| p.theme), Some(Theme::Open));
    assert!(purchase(&wish("En unknown"), true).is_none());
}

#[test]
fn another_buyer_is_no_purchase_inquiry() {
    // "Do you want me to buy bread?"
    let m = msg("AskIf", "n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n3 theme:n4 | n3 En speaker | n4 En D Bread");
    assert!(purchase(&m, false).is_none());
    // "Does Yora want to buy something?"
    let m = msg("AskIf", "n0 Op Wants n1 n2 | n1 En P3 | n2 Ev Buy agent:n1 theme:n3 | n3 En D Thing");
    assert!(purchase(&m, false).is_none());
}

#[test]
fn a_past_purchase_is_not_immediate() {
    // "Did you buy bread?"
    let m = msg("AskIf", "n0 Ev Buy agent:n1 theme:n2 t:past | n1 En addressee | n2 En D Bread");
    assert!(purchase(&m, false).is_none());
    // The same question in the present, without the wish, is the event itself: "Do you buy bread?"
    let m = msg("AskIf", "n0 Ev Buy agent:n1 theme:n2 | n1 En addressee | n2 En D Bread");
    assert_eq!(purchase(&m, false).map(|p| p.theme), Some(Theme::Named(legend::concept("Bread").unwrap())));
}

#[test]
fn a_report_of_a_wish_is_no_purchase_inquiry() {
    // "I was told you wanted to buy bread." under a Says wrapper, asked back as a question.
    let m = msg("AskIf", "n0 Op Says n1 n2 | n1 En P3 | n2 Op Wants n3 n4 | n3 En addressee | n4 Ev Buy agent:n3 theme:n5 | n5 En D Bread");
    assert!(purchase(&m, false).is_none());
    let said = msg("Assert", "n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 | n3 En D Thing");
    assert!(purchase(&said, false).is_none(), "a statement asks nothing");
}

#[test]
fn goods_from_another_source_are_not_offered_by_the_asker() {
    let m = msg("AskIf", "n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 source:n4 | n3 En D Bread | n4 En L2");
    assert!(purchase(&m, false).is_none());
    let from_me = msg("AskIf", "n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 source:n4 | n3 En D Bread | n4 En speaker");
    assert!(purchase(&from_me, false).is_some());
}

#[test]
fn buying_asked_gives_exactly_what_purchase_gives() {
    let all = [wish("En D Thing"), wish("En D Bread"), wish("En D Thing given"), wish("En unknown"), wish("En asked"),
        msg("AskWh", "n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 | n3 En asked"),
        msg("AskIf", "n0 Ev Buy agent:n1 theme:n2 t:past | n1 En addressee | n2 En D Bread")];
    for m in &all {
        for unread in [false, true] {
            let want = purchase(m, unread).map(|p| match p.theme { Theme::Open => Offered::Unsaid, Theme::Named(_) => Offered::Named });
            assert_eq!(buying::asked(m, unread), want, "{}", m.spell());
        }
    }
}

struct Fx {
    sim: Sim,
    soc: Society,
    projects: Projects,
    stands: Vec<Stand>,
}

fn fx() -> Fx {
    let sim = Sim::new(genesis::generate(&Params { seed: 1, ..Params::default() }));
    let h = kernel::Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    stands.push(Stand { who: PersonId(sim.world().people.len() as u32), place: None, tile: Pos::new(0, 0) });
    Fx { sim, soc, projects: Projects::new(), stands }
}

/// What the issuer selector and the common row say to a question, for a resident that holds no chain of orders.
fn issuer_of(m: &Message) -> (Option<IssuerQuery>, bool) {
    let f = fx();
    let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: &f.projects, stands: f.stands.clone(), quote: None, requests: &[] };
    let tr = crate::reply::Trade::OLD;
    let now = GameTime(f.sim.now().day() as u64 * GameTime::DAY + 12 * GameTime::HOUR);
    let a = Ask { me: PersonId(0), asker: PersonId(f.sim.world().people.len() as u32), now, heard: now, reg: Register::Plain, g: &g,
        memory: None, debts: &[], tr: &tr, chain: None, episodes: None, tongue: crate::test_tongue::tongue() };
    let e = Event::of(m).expect("an event");
    (issuer(&a, &e), common::answer(&a, &e).is_some())
}

#[test]
fn the_issuer_selector_tells_told_asked_and_paid_apart() {
    let told = msg("AskWh", "n0 Ev Tell agent:n1 patient:n2 topic:n3 t:past | n1 En asked | n2 En addressee | n3 En D Job given");
    let asked = msg("AskWh", "n0 Ev Ask agent:n1 patient:n2 t:past | n1 En asked | n2 En addressee");
    let paid = msg("AskIf", "n0 Ev Pay agent:n1 recipient:n2 t:past | n1 En P3 | n2 En addressee");
    assert_eq!(issuer_of(&told).0, Some(IssuerQuery::Told));
    assert_eq!(issuer_of(&asked).0, Some(IssuerQuery::Asked));
    assert_eq!(issuer_of(&paid).0, Some(IssuerQuery::Paid));
}

#[test]
fn did_you_pay_me_has_the_one_asked_as_payer_and_is_not_paid() {
    let m = msg("AskIf", "n0 Ev Pay agent:n1 recipient:n2 t:past | n1 En addressee | n2 En speaker");
    assert_eq!(issuer_of(&m).0, None);
    // "Who told you that?": the topic is no job.
    let m = msg("AskWh", "n0 Ev Tell agent:n1 patient:n2 topic:n3 t:past | n1 En asked | n2 En addressee | n3 En D Bread given");
    assert_eq!(issuer_of(&m).0, None);
}

#[test]
fn who_asked_you_without_an_order_held_gets_no_answer() {
    let m = msg("AskWh", "n0 Ev Ask agent:n1 patient:n2 t:past | n1 En asked | n2 En addressee");
    assert_eq!(issuer_of(&m), (Some(IssuerQuery::Asked), false));
}

#[test]
fn the_role_selectors_read_the_root_event_through_select_and_agree_with_the_event() {
    use super::projection::{asks, filler, has, is_me};
    use lingua::mcl::{Node, Role};
    // "Who is working on the road?" and a negated root: the event is found under the `Not` as `Event::of` takes it.
    let m = msg("AskWh", "n0 Ev Labour agent:n1 place:n2 t:now a:ong | n1 En asked | n2 En D Road");
    let e = Event::of(&m).expect("an event");
    assert!(asks(&e, Role::Agent) && has(&e, Role::Place) && !has(&e, Role::Recipient) && !is_me(&e, Role::Agent));
    assert_eq!(filler(&e, Role::Agent), e.node(Role::Agent));
    let m = msg("AskIf", "n0 Op Not n1 | n1 Ev Pay agent:n2 recipient:n3 t:past | n2 En addressee | n3 En speaker");
    let e = Event::of(&m).expect("an event under a Not");
    assert!(e.negated && is_me(&e, Role::Agent) && matches!(filler(&e, Role::Recipient), Some(Node::En(_))));
    // An event inside a wish is not the root event: the selector does not take it for one, and the event's own roles answer.
    let m = msg("AskIf", "n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 | n3 En D Thing");
    let e = Event::at(&m, 2).expect("the wished event");
    assert!(is_me(&e, Role::Agent) && has(&e, Role::Theme));
}
