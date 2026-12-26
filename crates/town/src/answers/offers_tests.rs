//! The work the town offers, as the one asked tells it: the facts of an offer of each origin, who may tell them, and the
//! questions about the job that they answer.

use super::*;
use crate::answers::query::ask;
use crate::project::Projects;
use crate::reply::Trade;
use crate::request::Request;
use crate::speech::{resident_stands, Ground};
use kernel::{CityId, GameTime, PlaceId, Unit};
use lingua::acts::Wh;
use overmind::{Persona, Society};
use sim::Sim;
use world::items::Item;
use world::{Params, Sheet, Skill, Temperament};

struct Town {
    sim: Sim,
    soc: Society,
    projects: Projects,
    requests: Vec<Request>,
}

fn town() -> Town {
    let sim = Sim::new(genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() }));
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let mut soc = Society::from_world(sim.world(), persona, sim.now());
    soc.minds.cap_held(0);
    let want = know::claim::Claim::from_gist(&world::Gist::new("Kill").patient(world::Who::Beast(world::beast::BOAR)));
    let r = Request { id: 1, want, author: PersonId(0), backers: vec![(PersonId(0), 8), (PersonId(1), 5)], day: 70, mark: 0, terms: Vec::new(), done: None, by: None, lapsed: false, false_claim: false, gone: None };
    Town { sim, soc, projects: Projects::new(), requests: vec![r] }
}

fn asker(t: &Town) -> PersonId {
    PersonId(t.sim.world().people.len() as u32)
}

fn offer(origin: Origin, issuer: u32, place: Option<PlaceId>, wants: Vec<(Item, u16)>, reward: u32, channels: u8) -> Opportunity {
    Opportunity { id: crate::opportunity::OpportunityId(1 << 28), city: CityId::default(), origin, issuer: PersonId(issuer), place, wants, reward, deadline: None, status: OpportunityStatus::Open, channels: Channels(channels), day: 70, text: String::new() }
}

/// The facts the one asked finds for a question, with the offers shown to the talk.
fn found(t: &Town, offers: &[Opportunity], me: u32, question: &Message) -> Vec<Found> {
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &Projects::new(), stands: resident_stands(&t.sim), quote: None, requests: &t.requests };
    let tr = Trade { offers, ..Trade::OLD };
    let q = Query { me: PersonId(me), asker: asker(t), now: GameTime(70 * 86_400 + 40_000), g: &g, tr: &tr };
    ask(&q, question)
}

fn events(t: &Town, offers: &[Opportunity], me: u32) -> Vec<String> {
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: resident_stands(&t.sim), quote: None, requests: &t.requests };
    let tr = Trade { offers, ..Trade::OLD };
    let q = Query { me: PersonId(me), asker: asker(t), now: GameTime(70 * 86_400 + 40_000), g: &g, tr: &tr };
    facts(&q).iter().map(|f| f.message.spell()).collect()
}

fn named(t: &Town, id: u32) -> String {
    t.sim.world().people[id as usize].name.clone()
}

fn where_is_the_job() -> Message {
    Say::new(Act::AskWh(Wh::Where), Concept::Be).agent(Np::The(Concept::Job)).place(Np::Asked).message()
}

fn what_does_the_job_pay() -> Message {
    Say::new(Act::AskWh(Wh::HowMuch), Concept::Pay).agent(Np::The(Concept::Job)).message()
}

fn who_needs_help() -> Message {
    Say::new(Act::AskWh(Wh::Who), Concept::Need).agent(Np::Asked).thing(Np::Bare(Concept::Help)).message()
}

#[test]
fn a_shift_is_told_by_its_need_its_place_its_pay_and_whom_to_ask() {
    let t = town();
    let farm = t.sim.world().places[0].id;
    let shift = offer(Origin::Shift, 3, Some(farm), Vec::new(), 4, Channels::BOARD);
    let offers = [shift];
    let facts = events(&t, &offers, 5);
    assert_eq!(facts.len(), 5, "need, place (of the job and of the help), pay, whom to ask: {facts:?}");
    let place = found(&t, &offers, 5, &where_is_the_job());
    assert_eq!(place.len(), 1);
    assert!(place[0].message.names.contains(&t.sim.world().place(farm).name) || place[0].message.spell().contains(&format!("{}", farm.0)), "{}", place[0].message.spell());
    let pay = found(&t, &offers, 5, &what_does_the_job_pay());
    assert_eq!(pay.first().map(|f| crate::memory::amounts(&f.message).1), Some(4));
    let who = found(&t, &offers, 5, &who_needs_help());
    assert!(who.first().is_some_and(|f| f.message.names.contains(&named(&t, 3))), "{who:?}");
    assert_eq!(who[0].basis, Basis::World("offers"));
}

#[test]
fn a_spoken_offer_says_what_is_wanted_and_how_many() {
    let t = town();
    let bread = offer(Origin::Spoken(1), 3, None, vec![(Item::Bread, 2)], 3, Channels::SPOKEN);
    let offers = [bread];
    let what = Say::new(Act::AskWh(Wh::What), Concept::Need).agent(Np::Name(named(&t, 3))).thing(Np::Asked).message();
    let f = found(&t, &offers, 3, &what);
    assert!(f.first().is_some_and(|f| f.message.spell().contains("Bread") || f.message.spell().contains("87")), "{f:?}");
    assert_eq!(f.first().map(|f| crate::memory::amounts(&f.message).0), Some(2));
}

#[test]
fn a_request_is_told_by_its_wish() {
    let t = town();
    let mut request = offer(Origin::Request(1), 0, None, Vec::new(), 13, Channels::BOARD);
    request.id = crate::opportunity::OpportunityId(1 | 1 << 28);
    let facts = events(&t, &[request], 7);
    assert!(facts.iter().any(|f| f.contains("Kill")), "the deed of the request: {facts:?}");
    assert!(facts.iter().any(|f| f.contains("Pay")), "{facts:?}");
}

#[test]
fn a_spoken_offer_is_told_by_its_issuer_alone() {
    let t = town();
    let bread = offer(Origin::Spoken(1), 3, None, vec![(Item::Bread, 2)], 3, Channels::SPOKEN);
    assert!(!events(&t, std::slice::from_ref(&bread), 3).is_empty(), "its issuer tells it");
    assert!(events(&t, std::slice::from_ref(&bread), 5).is_empty(), "another resident has no word of it");
    assert!(found(&t, std::slice::from_ref(&bread), 5, &what_does_the_job_pay()).is_empty());
}

#[test]
fn a_posting_is_told_by_anyone_and_a_lapsed_one_by_no_one() {
    let t = town();
    let mut posted = offer(Origin::Shift, 3, None, Vec::new(), 4, Channels::BOARD);
    assert!(!events(&t, std::slice::from_ref(&posted), 9).is_empty());
    posted.status = OpportunityStatus::Lapsed;
    assert!(events(&t, &[posted], 9).is_empty());
}

#[test]
fn who_took_the_job_is_told_and_the_one_who_took_it_is_not_pointed_to_the_issuer() {
    let t = town();
    let mut shift = offer(Origin::Shift, 3, None, Vec::new(), 4, Channels::BOARD);
    shift.status = OpportunityStatus::TakenByOther(PersonId(4));
    let took = Say::new(Act::AskWh(Wh::Who), Concept::Take).agent(Np::Asked).thing(Np::The(Concept::Job)).verb_group(Some(Tense::Past), None, Modality::None).message();
    let f = found(&t, std::slice::from_ref(&shift), 5, &took);
    assert!(f.first().is_some_and(|f| f.message.names.contains(&named(&t, 4))), "{f:?}");
    assert!(!events(&t, &[shift], 5).iter().any(|e| e.contains("Ask")), "a job taken needs no one to ask");
}

#[test]
fn a_resident_asker_gets_nothing() {
    let t = town();
    let bread = offer(Origin::Shift, 3, None, Vec::new(), 4, Channels::BOARD);
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: resident_stands(&t.sim), quote: None, requests: &t.requests };
    let offers = [bread];
    let tr = Trade { offers: &offers, ..Trade::OLD };
    let q = Query { me: PersonId(5), asker: PersonId(6), now: GameTime(70 * 86_400 + 40_000), g: &g, tr: &tr };
    assert!(facts(&q).is_empty() && first_to_tell(&q).is_none());
    // The opening the world's hearsay tells of is the visitor's too: a talk of two residents never holds one.
    let none = Trade::OLD;
    let q2 = Query { tr: &none, ..q };
    assert!(first_to_tell(&q2).is_none() && facts(&q2).is_empty());
    let q = Query { asker: asker(&t), ..q };
    assert!(!facts(&q).is_empty() && first_to_tell(&q).is_some());
}

#[test]
fn with_no_offers_nothing_is_found() {
    let t = town();
    assert!(found(&t, &[], 5, &where_is_the_job()).is_empty());
    assert!(found(&t, &[], 5, &what_does_the_job_pay()).is_empty());
}

fn parsed(text: &str) -> Message {
    Message::parse(&format!("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | {text}")).expect(text)
}

#[test]
fn the_questions_of_the_job_are_read_from_the_event_and_its_asked_role() {
    use super::WorkAsk::*;
    let table = [
        ("n0 Ev Start agent:n1 place:n2 t:now | n1 En speaker | n2 En asked", Some(Where)),
        ("n0 Ev Start agent:n1 time:n2 t:now m:can | n1 En speaker | n2 En asked", Some(When)),
        ("n0 Ev Pay agent:n1 theme:n2 t:now | n1 En unknown | n2 En asked", Some(Pay)),
        ("n0 Ev Do agent:n1 theme:n2 t:now | n1 En speaker | n2 En asked", Some(What)),
        ("n0 Ev Do agent:n1 theme:n2 t:now | n1 En addressee | n2 En asked", None),
        ("n0 Ev Bring agent:n1 theme:n2 t:now | n1 En speaker | n2 En asked", Some(What)),
        ("n0 Ev Labour agent:n1 beneficiary:n2 t:now | n1 En speaker | n2 En asked", Some(Whom)),
        ("n0 Ev Get agent:n1 theme:n2 instrument:n3 t:now a:state | n1 En speaker | n2 En D Job given | n3 En asked", Some(How)),
        ("n0 Ev Ask agent:n1 recipient:n2 topic:n3 t:now m:should | n1 En speaker | n2 En asked | n3 En unknown", Some(How)),
        ("n0 Ev Ask agent:n1 recipient:n2 t:past | n1 En speaker | n2 En asked", None),
        ("n0 Ev Need agent:n1 theme:n2 t:now a:state | n1 En asked | n2 En unknown", Some(Needs)),
        ("n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En unknown | n2 En asked", Some(Where)),
        ("n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Well given | n2 En asked", None),
    ];
    for (text, want) in table {
        assert_eq!(work_ask(&parsed(text)), want, "{text}");
    }
}

#[test]
fn what_the_offer_holds_is_said_and_what_it_does_not_is_left_to_its_issuer() {
    let t = town();
    let farm = t.sim.world().places[0].id;
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &Projects::new(), stands: resident_stands(&t.sim), quote: None, requests: &t.requests };
    let tr = Trade::OLD;
    let q = Query { me: PersonId(5), asker: asker(&t), now: GameTime(70 * 86_400 + 40_000), g: &g, tr: &tr };
    let paid = offer(Origin::Shift, 3, Some(farm), Vec::new(), 4, Channels::BOARD);
    let unpaid = offer(Origin::Shift, 3, None, Vec::new(), 0, Channels::BOARD);
    let reg = lingua::marks::Register::Plain;
    assert!(held_line(&q, &paid, WorkAsk::Pay, reg).is_some_and(|p| p.utt.content.is_some_and(|c| c.coins == Some(4))));
    assert!(held_line(&q, &paid, WorkAsk::Where, reg).is_some());
    assert!(held_line(&q, &unpaid, WorkAsk::Pay, reg).is_none() && held_line(&q, &unpaid, WorkAsk::Where, reg).is_none());
    assert!(held_line(&q, &paid, WorkAsk::When, reg).is_none());
    // who needs a thing is a question of the offer only for the thing it wants
    let bread = offer(Origin::Shift, 3, Some(farm), vec![(world::items::Item::Bread, 2)], 4, Channels::BOARD);
    let needs = |thing: &str| parsed(&format!("n0 Ev Need agent:n1 theme:n2 t:now a:state | n1 En asked | n2 En {thing}"));
    for (thing, of_bread, of_help) in [("D Bread given", true, false), ("D Help given", false, true), ("D Iron", false, false), ("unknown", true, true)] {
        assert_eq!((asked_of(&needs(thing), &bread).is_some(), asked_of(&needs(thing), &unpaid).is_some()), (of_bread, of_help), "{thing}");
    }
}
