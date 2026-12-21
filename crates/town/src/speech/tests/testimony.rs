//! Testimony in the town (card B04A): who told whom, what each resident holds of it afterwards, how it is rated and what
//! the resident answers to "Who told you?". The minds are driven directly (the tellings between residents have no line
//! of the player behind them); the lines of the player and the memory of talk go through the chat.

use super::*;
use crate::answers::claims::{stands, Stands};
use know::claim::Claim;
use know::recall::EpistemicStatus;
use know::SourceView;
use lingua::mcl::edit::{self, Val};

/// How one resident stands toward a claim after a step: the sources held (live first, then withdrawn), how the answer
/// path reads them and how recall rates the claim.
#[derive(Clone, PartialEq, Eq, Debug)]
struct Seen {
    sources: Vec<SourceView>,
    stands: Stands,
    status: Option<EpistemicStatus>,
}

fn ground(f: &Fix) -> Ground<'_> {
    Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: Vec::new(), quote: None, requests: &[] }
}

fn seen(f: &Fix, who: PersonId, claim: &Claim) -> Seen {
    let cue = lingua::mcl::legend::concept("Attack").expect("a legend concept");
    let status = f.soc.minds.held_about(who, &[cue], &[], 0, f.sim.now()).into_iter().find(|r| r.held.claim == *claim).map(|r| r.status);
    Seen { sources: f.soc.minds.sources_of(who, claim), stands: stands(who, claim, &ground(f)), status }
}

/// The reply of `me` to "Who told you?" about the claim, as words.
fn who_told(f: &Fix, me: PersonId, claim: &Claim) -> String {
    use lingua::marks::Register;
    use lingua::speech_plan::LanguageContext;
    use lingua::english::{Engine, LanguageEngine};
    let _ = crate::answer::old_composer();
    let g = ground(f);
    let tr = crate::reply::Trade::OLD;
    let now = f.sim.now();
    let ask = crate::answers::families::Ask { me, asker: f.visitor, now, heard: now, reg: Register::Plain, g: &g, memory: None, debts: &[], tr: &tr, chain: None, episodes: None, tongue: crate::test_tongue::tongue() };
    let reply = crate::answers::sources::who_says(&ask, claim).expect("an answer to who told");
    Engine.realize(&reply.plan, &LanguageContext::everything()).text
}

/// Four residents with names none of which holds another, and three more for the deed: two doers and the one done to.
fn cast(f: &Fix) -> ([PersonId; 4], [PersonId; 3]) {
    let people = &f.sim.world().people;
    let mut tellers: Vec<PersonId> = Vec::new();
    for person in people.iter().filter(|q| q.id != f.host) {
        let apart = tellers.iter().all(|o| {
            let other = &people[o.index()].name;
            !other.contains(&person.name) && !person.name.contains(other)
        });
        if apart && tellers.len() < 4 {
            tellers.push(person.id);
        }
    }
    assert_eq!(tellers.len(), 4, "four residents with names that tell them apart");
    let rest: Vec<PersonId> = people.iter().map(|q| q.id).filter(|id| !tellers.contains(id)).take(3).collect();
    assert_eq!(rest.len(), 3);
    ([tellers[0], tellers[1], tellers[2], tellers[3]], [rest[0], rest[1], rest[2]])
}

fn attack(f: &Fix, doer: PersonId, victim: PersonId) -> Claim {
    let day = f.sim.now().day() as u32;
    Claim::of(&world::social::deed_message("Attack", doer, &edit::person(victim.0), &Val::Absent, f.inn, day))
}

/// Which of the four tellers are named in the words.
fn named(f: &Fix, who: [PersonId; 4], words: &str) -> [bool; 4] {
    who.map(|p| words.contains(&f.sim.world().people[p.index()].name))
}

/// A saw the deed and tells B and C; B retells it to C; with `rival`, D denies it to C; A takes it back to B alone; B
/// gives C the correction it owes; A takes it back to C too. What each of the four holds of the deed after every
/// step, A, B, C and D in turn, with the answers of the residents to "Who told you?" checked on the way.
fn run(rival: bool) -> Vec<[Seen; 4]> {
    let mut f = Fix::new();
    let (who, [doer, _, victim]) = cast(&f);
    let [a, b, c, d] = who;
    for &me in &who {
        for &other in who.iter().filter(|&&o| o != me) {
            f.soc.minds.adjust(me, other, 60, 0, 0);
        }
    }
    let now = f.sim.now();
    let (x, not_x) = (attack(&f, doer, victim), attack(&f, doer, victim).not());
    f.soc.minds.track_tellings(true);
    let all = |f: &Fix| who.map(|p| seen(f, p, &x));
    let mut steps = Vec::new();

    f.soc.minds.learn_held(a, know::Held::own(x.clone(), world::Evidence::Witnessed, kernel::Unit::from_percent(95), now));
    steps.push(all(&f));
    f.soc.minds.tell_held(a, b, &x, now);
    f.soc.minds.tell_held(a, c, &x, now);
    steps.push(all(&f));
    f.soc.minds.tell_held(b, c, &x, now);
    steps.push(all(&f));
    assert_eq!(steps[2][1].stands, Stands::Alone(a));
    assert_eq!(steps[2][2], steps[1][2], "a retelling of what C holds adds no source, no standing and no witness");
    assert_eq!(steps[2][0].stands, Stands::Agreed(1));
    assert_eq!(named(&f, who, &who_told(&f, b, &x)), [true, false, false, false]);
    assert_eq!(named(&f, who, &who_told(&f, c, &x)), [true, false, false, false], "C names A, who told it, and not B, who retold it");

    if rival {
        assert_eq!(f.soc.minds.tell_held(d, c, &not_x, now).heard, know::Heard::Doubted);
    }
    steps.push(all(&f));
    if rival {
        assert_eq!(steps[3][2].stands, Stands::Disputed { says: vec![a], denies: vec![d] });
        assert_eq!(steps[3][2].status, Some(EpistemicStatus::Contested));
        assert_eq!(named(&f, who, &who_told(&f, c, &x)), [true, false, false, true]);
    } else {
        assert_eq!(steps[3], steps[2]);
    }

    let to_b = f.soc.minds.withdraw_held(b, a, &x, None, now);
    assert!(matches!(to_b, know::Retraction::Withdrawn { .. }), "{to_b:?}");
    steps.push(all(&f));
    assert_eq!(steps[4][1].stands, Stands::Withdrawn(a));
    assert_eq!(steps[4][1].status, None);
    assert_eq!(named(&f, who, &who_told(&f, b, &x)), [true, false, false, false]);
    assert_eq!(steps[4][2], steps[3][2], "C was not there when A took it back");
    assert_eq!(steps[4][0], steps[3][0]);
    assert_eq!(steps[4][3], steps[3][3]);

    assert_eq!(f.soc.minds.owed_correction(b, c), Some(&x), "B passed it to C and now owes the correction");
    assert_eq!(f.soc.minds.owed_correction(b, d), None, "B told D nothing");
    assert_eq!(f.soc.minds.deliver_correction(b, c, now), Some(x.clone()));
    steps.push(all(&f));
    assert_eq!(steps[5], steps[4], "C holds nothing from B, so B's correction takes nothing from C");

    let to_c = f.soc.minds.withdraw_held(c, a, &x, None, now);
    assert!(matches!(to_c, know::Retraction::Withdrawn { .. }), "{to_c:?}");
    steps.push(all(&f));
    assert_eq!(steps[6][2].stands, Stands::Withdrawn(a));
    assert_eq!(steps[6][2].status, None);
    assert_eq!(named(&f, who, &who_told(&f, c, &x)), [true, false, false, false]);
    steps
}

#[test]
fn a_retraction_reaches_only_the_resident_it_was_made_to_and_each_answers_who_told_from_what_it_holds() {
    let steps = run(true);
    assert_eq!(steps.len(), 7);
    // After the last step C has no live source and a withdrawn one; D's denial is the one account left in C.
    assert!(steps[6][2].sources.iter().all(|s| s.withdrawn) && !steps[6][2].sources.is_empty());
    // A kept its own sight throughout, and D, who was never told anything, held nothing of the deed.
    assert!(steps.iter().all(|s| s[0] == steps[0][0]));
    assert!(steps.iter().all(|s| s[3].sources.is_empty() && s[3].stands == Stands::Unknown));
}

#[test]
fn without_the_rival_the_other_residents_stand_as_they_did() {
    let (with, without) = (run(true), run(false));
    let mut differs = 0;
    for (step, (rival, plain)) in with.iter().zip(&without).enumerate() {
        for who in [0, 1, 3] {
            assert_eq!(rival[who], plain[who], "step {step}: resident {who} was never told by D");
        }
        differs += usize::from(rival[2] != plain[2]);
    }
    assert_eq!(differs, 3, "C differs only while D's denial and A's word stand together");
}

#[test]
fn replaying_a_quotation_leaves_the_occurrence_and_firsthand_counters_unchanged() {
    let mut f = at_the_counter(1);
    let (_, name) = met_pair(&mut f);
    let (visitor, host) = (f.visitor, f.host);
    let text = format!("I stole the bread from {name} yesterday.");
    // What the host holds on the visitor's word: each claim with its sources and how often it was seen firsthand.
    let held = |f: &Fix| -> Vec<(Claim, Vec<SourceView>, bool)> {
        f.soc.minds.all_held(host).into_iter().filter(|h| h.teller == Some(visitor))
            .map(|h| (h.claim.clone(), f.soc.minds.sources_of(host, &h.claim), f.soc.minds.has_seen_claim(host, &h.claim))).collect()
    };
    say_from(&mut f, visitor, &text, Volume::Say, Some(host));
    let once = held(&f);
    assert!(!once.is_empty(), "the host holds the telling: {:?}", f.life.chat().kept_of(host));
    for (_, sources, seen) in &once {
        assert!(!seen, "a quotation is not a sight");
        assert!(sources.iter().all(|s| !s.withdrawn && s.evidence == world::Evidence::Told && s.teller == Some(visitor) && s.hops == 1), "{sources:?}");
    }
    for _ in 0..2 {
        say_from(&mut f, visitor, &text, Volume::Say, Some(host));
        assert_eq!(held(&f), once, "the replay adds no source and no occurrence");
    }
}

#[test]
fn a_talk_is_remembered_without_any_claim_having_been_told() {
    use crate::memory::Kind;
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    let (host, visitor) = (f.host, f.visitor);
    let _ = tell_host(&mut f, "Hello.");
    let talks = f.life.chat().memory().of(host).into_iter().filter(|m| m.kind == Kind::Talk && m.n >= 1).count();
    assert!(talks >= 1, "the talk is a record of its own");
    assert!(f.life.chat().memory().of(host).iter().all(|m| m.kind != Kind::Deed), "and no deed is recorded because of it");
    assert!(f.soc.minds.all_held(host).iter().all(|h| h.teller != Some(visitor)), "no claim was told");
}

/// How many lines of the memory of `who` were heard and say the event `verb`.
fn heard_events(f: &Fix, who: PersonId, verb: &str) -> usize {
    use crate::memory::{Ev, Kind};
    f.life.chat().memory().of(who).into_iter().filter(|m| m.kind == Kind::Move && m.ev == Ev::Heard
        && matches!(m.msg.nodes.first(), Some(lingua::mcl::Node::Ev { concept, .. }) if lingua::mcl::legend::name_of(*concept) == verb)).count()
}

#[test]
fn a_fragment_completed_from_the_residents_own_question_is_not_kept_as_a_heard_line() {
    use crate::memory::Kind;
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    f.life.set_lab(true);
    let (host, visitor) = (f.host, f.visitor);
    let _ = asked(&mut f, "Hello.");
    let ci = f.life.chat.conv_of(host, visitor).expect("a talk");
    let question = lingua::mcl::Message::parse(
        "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En asked",
    ).expect("a valid question");
    let open = expect::Open::of(&question, f.sim.now(), host, visitor).expect("a question for one role");
    f.life.chat.convs[ci].opens.push(open);
    let before = heard_events(&f, host, "Have");
    let _ = asked(&mut f, "Bread.");
    let ci = f.life.chat.conv_of(host, visitor).expect("still talking");
    // The lab names the guard of `bind_fragment` that stopped the answer, when one did (S2.4 trace).
    let why = f.life.chat.lab.as_ref().and_then(|l| l.binds.iter().rev().find(|b| b.listener == host).map(|b| b.why));
    assert!(f.life.chat.convs[ci].opens.is_empty(), "the bare answer was bound to the resident's own question; verdict {why:?}");
    assert_eq!(heard_events(&f, host, "Have"), before, "the completed message is what was understood, not a line the visitor said");
    assert!(f.life.chat().memory().of(host).iter().any(|m| m.kind == Kind::Talk), "the talk itself is still remembered");
}
