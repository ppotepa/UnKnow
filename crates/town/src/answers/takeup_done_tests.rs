//! The report of a deed to the one who paid, to one who knows and to one who does not. Written by reading the source; not compiled
//! or run.

use super::*;
use crate::report::Answer;
use crate::request::{Request, Terms};
use crate::speech::{resident_stands, Ground};
use kernel::{GameTime, PersonId, Unit};
use lingua::marks::{Det, Register};
use lingua::say::Arg;
use overmind::{Persona, Society};
use sim::Sim;
use world::{Params, Sheet, Skill, Temperament};

const AUTHOR: PersonId = PersonId(0);
const BACKER: PersonId = PersonId(1);
const THIRD: PersonId = PersonId(2);

fn up() -> (Sim, Society) {
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let sim = Sim::new(genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() }));
    let soc = Society::from_world(sim.world(), persona, sim.now());
    (sim, soc)
}

/// "I killed the boar.": the speaker's own past kill of the beast.
fn i_killed_the_boar() -> Content {
    let mut c = Content::new(Concept::Kill);
    c.agent = Arg::Speaker;
    c.patient = Arg::Thing { concept: Concept::Boar, det: Det::The, referent: None };
    c
}

/// The boar request, done by `by` and paid when `paid`.
fn request(by: PersonId, paid: bool) -> Request {
    let want = know::claim::Claim::from_gist(&world::Gist::new("Kill").patient(world::Who::Beast(world::beast::BOAR)));
    let deed = crate::claims::deed_by_claim(&want, by);
    let terms = Terms { taker: by, with: AUTHOR, reward: 13, day: 70, mark: 0, answer: if paid { Answer::Paid } else { Answer::Agree } };
    Request { id: 1, want, author: AUTHOR, backers: vec![(AUTHOR, 8), (BACKER, 5)], day: 70, mark: 0, terms: vec![terms], done: Some(2), by: Some((by, deed)), lapsed: false, false_claim: false, gone: None }
}

fn report(sim: &Sim, soc: &Society, requests: &[Request], me: PersonId, asker: PersonId, credulous: bool) -> Option<Report> {
    let projects = crate::project::Projects::new();
    let g = Ground { sim, soc, needs: None, living: None, projects: &projects, stands: resident_stands(sim), quote: None, requests };
    let a = Ask { me, asker, now: GameTime(70 * 86_400 + 40_000), reg: Register::Plain, g: &g, again: None };
    reported_elsewhere(&a, &i_killed_the_boar(), credulous)
}

fn preds(r: Option<Report>) -> Vec<(Act, Option<Concept>)> {
    match r {
        Some(Report::Said(plans)) => plans.iter().map(|p| (p.utt.act, p.utt.content.as_ref().map(|c| c.pred))).collect(),
        _ => Vec::new(),
    }
}

#[test]
fn the_author_and_a_backer_of_a_paid_request_say_i_know_thank_you_i_paid_you() {
    let (sim, soc) = up();
    let asker = PersonId(sim.world().people.len() as u32);
    let requests = [request(asker, true)];
    // before: "I see." from both, the request being closed
    for me in [AUTHOR, BACKER] {
        let said = preds(report(&sim, &soc, &requests, me, asker, true));
        assert_eq!(said, vec![(Act::Assert, Some(Concept::Know)), (Act::Thank, None), (Act::Assert, Some(Concept::Pay))], "{me:?}");
    }
}

#[test]
fn one_who_holds_the_claim_says_i_know_and_one_who_does_not_is_glad() {
    let (sim, mut soc) = up();
    let asker = PersonId(sim.world().people.len() as u32);
    let requests = [request(asker, true)];
    assert_eq!(preds(report(&sim, &soc, &requests, THIRD, asker, true)), vec![(Act::Praise, None)], "told for the first time");
    let deed = requests[0].deed_by(asker);
    soc.minds.learn_held(THIRD, know::Held { claim: deed, confidence: Unit::ONE, evidence: world::Evidence::Told, teller: None, via: None, hops: 1, acquired: GameTime(0), worn: 0 });
    assert_eq!(preds(report(&sim, &soc, &requests, THIRD, asker, true)), vec![(Act::Assert, Some(Concept::Know))], "already held");
}

#[test]
fn one_who_distrusts_the_speaker_gives_no_reaction_here() {
    let (sim, soc) = up();
    let asker = PersonId(sim.world().people.len() as u32);
    assert!(report(&sim, &soc, &[request(asker, true)], THIRD, asker, false).is_none());
}

#[test]
fn an_open_request_the_listener_backs_is_left_to_the_older_answer() {
    let (sim, soc) = up();
    let asker = PersonId(sim.world().people.len() as u32);
    let mut r = request(asker, false);
    r.done = None;
    r.by = None;
    assert!(report(&sim, &soc, &[r], AUTHOR, asker, true).is_none());
}

#[test]
fn one_asked_will_you_pay_me_answers_from_the_paid_request() {
    let (sim, soc) = up();
    let requests = [request(AUTHOR, true)];
    let projects = crate::project::Projects::new();
    let g = Ground { sim: &sim, soc: &soc, needs: None, living: None, projects: &projects, stands: resident_stands(&sim), quote: None, requests: &requests };
    // the one who did it asks its author
    let a = Ask { me: AUTHOR, asker: AUTHOR, now: GameTime(70 * 86_400 + 40_000), reg: Register::Plain, g: &g, again: None };
    let plan = pay_reply(&a).expect("a backer answers");
    let content = plan.utt.content.expect("a deed");
    assert_eq!((content.pred, content.frame.and_then(|f| f.tense)), (Concept::Pay, Some(lingua::mcl::Tense::Past)));
}

#[test]
fn a_closed_job_nobody_of_these_took_is_not_asked_for_pay() {
    let (sim, soc) = up();
    let mut closed = request(THIRD, true);
    closed.terms.clear();
    let requests = [closed];
    let projects = crate::project::Projects::new();
    let g = Ground { sim: &sim, soc: &soc, needs: None, living: None, projects: &projects, stands: resident_stands(&sim), quote: None, requests: &requests };
    let a = Ask { me: AUTHOR, asker: BACKER, now: GameTime(70 * 86_400 + 40_000), reg: Register::Plain, g: &g, again: None };
    let mut c = Content::new(Concept::Pay);
    c.agent = Arg::Addressee;
    c.patient = Arg::Speaker;
    assert!(!asks_pay(&a, Act::AskIf, &c));
}

#[test]
fn a_board_with_a_job_of_the_askers_own_is_not_called_empty() {
    let (sim, soc) = up();
    let mut open = request(THIRD, false);
    (open.done, open.by, open.terms) = (None, None, Vec::new());
    let requests = [open];
    let projects = crate::project::Projects::new();
    let g = Ground { sim: &sim, soc: &soc, needs: None, living: None, projects: &projects, stands: resident_stands(&sim), quote: None, requests: &requests };
    let m = lingua::mcl::Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Say agent:n1 topic:n2 t:now | n1 En D NoticeBoard given | n2 En asked").expect("a message");
    let a = crate::answers::own::Ask { me: THIRD, asker: AUTHOR, now: GameTime(70 * 86_400 + 40_000), reg: Register::Plain, g: &g };
    assert!(crate::answers::posted::answer(&a, &m).is_none());
}
