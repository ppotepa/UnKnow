use super::*;
use crate::project::Projects;
use crate::speech::resident_stands;
use kernel::Unit;
use know::fx::{Belief, GistForms};
use lingua::speech_plan::LanguageContext;
use crate::test_tongue::tongue;
use overmind::{Persona, Society};
use sim::Sim;
use world::things::Stand;
use world::{Params, Pos, Sheet, Skill, Temperament};

struct Town {
    sim: Sim,
    soc: Society,
    projects: Projects,
    stands: Vec<Stand>,
    requests: Vec<crate::request::Request>,
}

fn town() -> Town {
    let world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let sim = Sim::new(world);
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let mut soc = Society::from_world(sim.world(), persona, sim.now());
    // the town starts with the beliefs of its start (a deed of each); these tests hold what they say they hold
    soc.minds.cap_held(0);
    let mut stands = resident_stands(&sim);
    stands.push(Stand::outdoors(PersonId(sim.world().people.len() as u32), Pos::new(0, 0)));
    Town { sim, soc, projects: Projects::new(), stands, requests: Vec::new() }
}

const DAY: u32 = 70;

impl Town {
    fn said(&self, p: Option<SpeechPlan>) -> String {
        crate::answer::old_composer();
        let mut every = Concept::every();
        every.sort();
        every.dedup();
        let cx = LanguageContext { knows: every.clone(), says: every, ..LanguageContext::everything() };
        tongue().realize(&p.expect("a plan"), &cx).text
    }

    fn with<R>(&self, me: PersonId, asker: PersonId, f: impl FnOnce(&Ask) -> R) -> R {
        let g = Ground { sim: &self.sim, soc: &self.soc, needs: None, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &self.requests };
        f(&Ask { me, asker, now: GameTime(u64::from(DAY) * 86_400 + 40_000), reg: Register::Plain, g: &g, mentioned: &[] })
    }

    /// What `me` tells `asker` to a wanted thing.
    fn tell(&self, me: PersonId, asker: PersonId, w: Want) -> String {
        self.said(self.with(me, asker, |a| Some(tell(a, w))))
    }

    /// What `me` tells `asker` to a line, read by the reader.
    fn ask(&self, me: PersonId, asker: PersonId, line: &str) -> String {
        let analysis = tongue().analyze(line, &LanguageContext::everything());
        let r = analysis.readings.first().unwrap_or_else(|| panic!("no reading of {line:?}"));
        let said = self.with(me, asker, |a| r.utt.content.as_ref().and_then(|c| reply(a, r.utt.act, c)));
        match said {
            Some(p) => tongue().realize(&p, &LanguageContext::everything()).text,
            None => "(not a question of news)".to_string(),
        }
    }

    fn ids(&self) -> (PersonId, PersonId, PersonId, PersonId) {
        let ids: Vec<PersonId> = self.sim.world().people.iter().map(|p| p.id).collect();
        (ids[0], ids[1], ids[2], ids[3])
    }

    fn name(&self, p: PersonId) -> String {
        self.sim.world().people[p.index()].name.clone()
    }

    fn hold(&mut self, who: PersonId, f: Gist, confidence: u8, evidence: Evidence, teller: Option<PersonId>, hops: u8) {
        let b = Belief { claim: f, confidence: Unit::from_percent(confidence), evidence, teller, via: None, hops, acquired: GameTime(0), worn: 0 };
        self.soc.minds.learn(who, b);
    }

    fn place_name(&self) -> (kernel::PlaceId, String) {
        let p = &self.sim.world().places[1];
        (p.id, p.name.clone())
    }
}

fn bread() -> Stuff {
    Stuff::Item(world::items::Item::Bread as u8)
}

fn theft(by: PersonId, from: PersonId, day: u32) -> Gist {
    Gist::new("Steal").agent(Who::Person(by)).patient(Who::Person(from)).thing(bread()).on(Moment::Day(day))
}

const DONT: &str = "I don't know.";
/// No news held (4S6).
const NOTHING: &str = "Nothing much.";

#[test]
fn a_request_the_listener_backs_is_work_with_its_reward() {
    let mut t = town();
    // a town with its boar (the default size has no lair)
    t.sim = Sim::new(genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() }));
    t.stands = resident_stands(&t.sim);
    assert!(t.sim.trouble().is_some(), "the boar is up");
    let (me, asker, other, _) = t.ids();
    assert_eq!(t.tell(me, asker, Want::Work), DONT, "no request, no work");
    let want = know::claim::Claim::from_gist(&Gist::new("Kill").patient(Who::Beast(world::beast::BOAR)));
    t.requests.push(crate::request::Request { id: 1, want, author: me, backers: vec![(me, 8), (other, 5)], day: DAY, mark: 0, terms: Vec::new(), done: None, by: None, lapsed: false, false_claim: false, gone: None });
    let said = t.tell(me, asker, Want::Work);
    assert_eq!(said, "Someone should kill the boar.");
    let pay = t.with(me, asker, |a| super::job_pay(a, &request_work(a).expect("work")));
    assert_eq!(t.said(pay), "The job pays 13 coins.");
    assert_eq!(t.tell(other, asker, Want::Work), said, "a backer tells it too");
    let third = t.ids().3;
    assert_eq!(t.tell(third, asker, Want::Work), DONT, "one who backs none knows of none");
    t.requests[0].done = Some(1);
    assert_eq!(t.tell(me, asker, Want::Work), DONT, "a done request is no work");
}

#[test]
fn what_happened_is_the_newest_most_confident_thing_held() {
    let mut t = town();
    let (me, asker, bran, mara) = t.ids();
    assert_eq!(t.tell(me, asker, Want::News), NOTHING, "nothing held");
    let (b, m) = (t.name(bran), t.name(mara));
    // One from five days ago is told as "earlier" (4S6).
    t.hold(me, theft(bran, mara, DAY - 5), 95, Evidence::Witnessed, None, 0);
    assert_eq!(t.tell(me, asker, Want::News), format!("{b} took {m}'s bread earlier."));
    // Yesterday's is told, and today's before it.
    t.hold(me, theft(mara, bran, DAY - 1), 90, Evidence::Witnessed, None, 0);
    assert_eq!(t.tell(me, asker, Want::News), format!("{m} took {b}'s bread yesterday."));
    t.hold(me, theft(bran, mara, DAY), 90, Evidence::Witnessed, None, 0);
    assert_eq!(t.tell(me, asker, Want::News), format!("{b} is taking {m}'s bread today."));
    // Of one day, the more confident.
    let mut t = town();
    t.hold(me, theft(bran, mara, DAY - 1), 60, Evidence::Witnessed, None, 0);
    t.hold(me, theft(mara, bran, DAY - 1), 95, Evidence::Witnessed, None, 0);
    assert_eq!(t.tell(me, asker, Want::News), format!("{m} took {b}'s bread yesterday."));
    let said = t.tell(me, asker, Want::News);
    println!("{said}");
}

#[test]
fn a_theft_seen_is_narrated_as_a_taking_and_a_theft_heard_of_stays_a_theft() {
    let (me, asker, bran, mara) = town().ids();
    let (b, m) = (town().name(bran), town().name(mara));
    // Seen (or done): the narration of an observation uses the general view.
    let mut t = town();
    t.hold(me, theft(bran, mara, DAY - 1), 95, Evidence::Witnessed, None, 0);
    assert_eq!(t.tell(me, asker, Want::News), format!("{b} took {m}'s bread yesterday."));
    // Hearsay: the word is the claim's own, so a taking is not told where a theft is held.
    let mut t = town();
    t.hold(me, theft(bran, mara, DAY - 1), 95, Evidence::Hearsay, None, 2);
    let said = t.tell(me, asker, Want::News);
    assert_eq!(said, format!("I heard that {b} stole {m}'s bread yesterday."));
    assert!(!said.contains("took"), "{said}");
}

#[test]
fn a_theft_told_by_a_named_teller_keeps_the_teller() {
    let mut t = town();
    let (me, asker, bran, mara) = t.ids();
    let (b, m) = (t.name(bran), t.name(mara));
    // the teller is kept: a theft told by a named person is reported, and still a theft
    t.hold(me, theft(bran, asker, DAY - 1), 70, Evidence::Told, Some(mara), 1);
    assert_eq!(t.tell(me, asker, Want::News), format!("{m} said that {b} stole bread from you yesterday."));
}

#[test]
fn what_was_heard_is_said_as_heard_and_a_weak_thing_is_not_told() {
    let mut t = town();
    let (me, asker, bran, mara) = t.ids();
    t.hold(me, theft(bran, mara, DAY - 1), 70, Evidence::Told, Some(asker), 1);
    let (b, m) = (t.name(bran), t.name(mara));
    assert_eq!(t.tell(me, asker, Want::News), format!("I heard that {b} stole {m}'s bread yesterday."));
    // A named teller remains attached to the allegation when it is repeated.
    let mut t = town();
    let (me, asker, bran, mara) = t.ids();
    // Use a claim not already present in the generated world, so this belief remains sourced
    // to Mara rather than being corroborated by the listener's prior observation.
    t.hold(me, Gist::new("Steal").agent(Who::Person(bran)).patient(Who::Person(asker)).thing(Stuff::Coins(3)).on(Moment::Day(DAY - 1)), 70, Evidence::Told, Some(mara), 1);
    assert_eq!(
        t.tell(me, asker, Want::News),
        format!("{} said that {} stole three coins from you yesterday.", t.name(mara), t.name(bran))
    );
    // Thought, not known: a witnessed thing held at 60 percent.
    let mut t = town();
    t.hold(me, theft(bran, mara, DAY - 1), 60, Evidence::Witnessed, None, 0);
    assert_eq!(t.tell(me, asker, Want::News), format!("I think {b} took {m}'s bread yesterday."));
    // A rumour held under the floor is not told.
    let mut t = town();
    t.hold(me, theft(bran, mara, DAY - 1), 10, Evidence::Hearsay, None, 2);
    assert_eq!(t.tell(me, asker, Want::News), NOTHING);
}

#[test]
fn what_cannot_be_worded_or_is_ones_own_is_passed_over() {
    let mut t = town();
    let (me, asker, bran, mara) = t.ids();
    // A quarrel is told (4S6); the listener's own theft is not confessed.
    t.hold(me, Gist::new("Quarrel").agent(Who::Person(bran)).patient(Who::Person(mara)).on(Moment::Day(DAY - 1)), 95, Evidence::Witnessed, None, 0);
    t.hold(me, theft(me, mara, DAY - 1), 95, Evidence::Own, None, 0);
    assert_eq!(t.tell(me, asker, Want::News), format!("{} quarrelled with {} yesterday.", t.name(bran), t.name(mara)));
    // A newer thing is told before it.
    t.hold(me, Gist::new("Aid").agent(Who::Person(bran)).patient(Who::Person(mara)).on(Moment::Day(DAY)), 95, Evidence::Witnessed, None, 0);
    assert_eq!(t.tell(me, asker, Want::News), format!("{} is helping {} today.", t.name(bran), t.name(mara)));
}

#[test]
fn a_private_offer_of_work_is_not_a_public_vacancy() {
    let mut t = town();
    let (me, asker, employer, other) = t.ids();
    let (place, name) = t.place_name();
    let offer = Gist::new("Offer").agent(Who::Person(employer)).patient(Who::Person(other))
        .thing(Stuff::Work).at(Site::At(place));
    t.hold(me, offer, 95, Evidence::Witnessed, None, 0);
    assert_eq!(t.tell(me, asker, Want::Work), DONT);
    assert_eq!(t.tell(me, other, Want::Work), format!("A job is at {name}."));
}

#[test]
fn the_board_is_what_was_read_there() {
    let mut t = town();
    let (me, asker, bran, mara) = t.ids();
    let (place, pname) = t.place_name();
    assert_eq!(t.tell(me, asker, Want::Board), DONT, "nothing read");
    // An event witnessed is no board reading; a notice read (told by none, one hop) is.
    t.hold(me, theft(bran, mara, DAY - 1), 95, Evidence::Witnessed, None, 0);
    assert_eq!(t.tell(me, asker, Want::Board), DONT);
    t.hold(me, Gist::new("Offer").agent(Who::Person(bran)).thing(Stuff::Work).at(Site::At(place)).on(Moment::Day(DAY - 2)), 60, Evidence::Told, None, 1);
    assert_eq!(t.tell(me, asker, Want::Board), format!("A job is at {pname}."));
    let said = t.tell(me, asker, Want::Board);
    println!("{said}");
}

#[test]
fn who_needs_help_is_a_need_held() {
    let mut t = town();
    let (me, asker, yora, _) = t.ids();
    let (place, pname) = t.place_name();
    assert_eq!(t.tell(me, asker, Want::Help), DONT);
    // One's own need is not told as another's; a need of another is.
    t.hold(me, Gist::new("Need").agent(Who::Person(me)).thing(Stuff::Help), 95, Evidence::Own, None, 0);
    assert_eq!(t.tell(me, asker, Want::Help), DONT);
    t.hold(me, Gist::new("Need").agent(Who::Person(yora)).thing(Stuff::Help).at(Site::At(place)), 95, Evidence::Witnessed, None, 0);
    assert_eq!(t.tell(me, asker, Want::Help), format!("{} needs help at {pname}.", t.name(yora)));
    // Goods needed are told too, newest first.
    t.hold(me, Gist::new("Need").agent(Who::Person(yora)).thing(bread()).on(Moment::Day(DAY - 1)), 95, Evidence::Witnessed, None, 0);
    assert_eq!(t.tell(me, asker, Want::Help), format!("{} needs bread.", t.name(yora)));
}

#[test]
fn what_there_is_to_do_is_work_offered_or_a_need() {
    let mut t = town();
    let (me, asker, yora, _) = t.ids();
    let (place, pname) = t.place_name();
    assert_eq!(t.tell(me, asker, Want::Work), DONT);
    // Only a need held: the need is the work.
    t.hold(me, Gist::new("Need").agent(Who::Person(yora)).thing(Stuff::Help), 95, Evidence::Witnessed, None, 0);
    assert_eq!(t.tell(me, asker, Want::Work), format!("{} needs help.", t.name(yora)));
    // A place short of hands, or work offered, comes first.
    t.hold(me, Gist::new("Need").agent(Who::Town).thing(Stuff::Help).at(Site::At(place)), 90, Evidence::Witnessed, None, 0);
    assert_eq!(t.tell(me, asker, Want::Work), format!("Work is at {pname}."));
}

#[test]
fn the_reader_reads_the_questions_it_can() {
    let t = town();
    let (me, asker, ..) = t.ids();
    for line in ["What's new in town?", "Does anyone need help?", "Who needs help?", "Is there work?", "Is there any work here?"] {
        let said = t.ask(me, asker, line);
        assert!(said == DONT || (line.starts_with("What's new") && said == NOTHING), "{line}: {said}");
    }
    let mut t = town();
    let (_, _, yora, _) = t.ids();
    let (place, pname) = t.place_name();
    t.hold(me, Gist::new("Need").agent(Who::Person(yora)).thing(Stuff::Help), 95, Evidence::Witnessed, None, 0);
    t.hold(me, Gist::new("Offer").agent(Who::Person(yora)).thing(Stuff::Work).at(Site::At(place)), 95, Evidence::Witnessed, None, 0);
    for line in ["Does anyone need help?", "Who needs help?"] {
        assert_eq!(t.ask(me, asker, line), format!("{} needs help.", t.name(yora)), "{line}");
    }
    for line in ["Is there work?", "Is there any work here?"] {
        assert_eq!(t.ask(me, asker, line), format!("A job is at {pname}."), "{line}");
    }
    t.hold(me, theft(yora, asker, DAY - 1), 95, Evidence::Witnessed, None, 0);
    assert_eq!(t.ask(me, asker, "What's new in town?"), format!("{} took your bread yesterday.", t.name(yora)));
}

/// 5L3c: the five questions of 4S6 that the reader could not read are read and get the answer of their want.
#[test]
fn the_five_questions_of_the_news_are_read_and_answered() {
    let mut t = town();
    let (me, asker, yora, mara) = t.ids();
    let (place, pname) = t.place_name();
    for line in [
        "What news is there?",
        "What happened?",
        "What is on the notice board?",
        "What are people talking about these days?",
        "Do you know anyone who needs a hand?",
        "Has anything happened lately?",
        "Is there any news?",
    ] {
        // with nothing held: "Nothing much." for a line read as news, "I don't know." for one the reader does not
        // read as news yet (the reader reads more of them as it grows: "What news is there?" since 2026-12-17)
        let said = t.ask(me, asker, line);
        assert!(said == NOTHING || said == DONT, "{line}: {said}");
    }
    t.hold(me, Gist::new("Need").agent(Who::Person(yora)).thing(Stuff::Help).at(Site::At(place)), 95, Evidence::Witnessed, None, 0);
    t.hold(me, theft(yora, mara, DAY - 1), 95, Evidence::Witnessed, None, 0);
    t.hold(me, Gist::new("Offer").agent(Who::Person(mara)).thing(Stuff::Work).at(Site::At(place)).on(Moment::Day(DAY - 2)), 60, Evidence::Told, None, 1);
    let (y, m) = (t.name(yora), t.name(mara));
    for line in ["What news is there?", "What happened?", "What are people talking about these days?", "Has anything happened lately?", "Is there any news?"] {
        assert_eq!(t.ask(me, asker, line), format!("{y} took {m}'s bread yesterday."), "{line}");
    }
    assert_eq!(t.ask(me, asker, "Do you know anyone who needs a hand?"), format!("{y} needs help at {pname}."));
    assert_eq!(t.ask(me, asker, "What is on the notice board?"), format!("A job is at {pname}."));
}

#[test]
fn other_questions_are_not_taken() {
    let t = town();
    let (me, asker, ..) = t.ids();
    for line in ["Where do you work?", "Is it late?", "What is the bread?", "Who is Mara?", "Is it good?"] {
        let a = tongue().analyze(line, &LanguageContext::everything());
        let taken = a.readings.first().is_some_and(|r| asks(r.utt.act, r.utt.content.as_ref()));
        assert!(!taken, "{line}");
    }
    let _ = (me, asker);
}

/// A probe-like run: two residents of seed 1 are asked the same questions, once with nothing
/// held beyond what the town began with, once with what each heard.
#[test]
fn two_villagers_are_asked() {
    let mut t = town();
    let (a, b, bran, mara) = t.ids();
    let (place, _) = t.place_name();
    t.hold(a, theft(bran, mara, DAY - 1), 95, Evidence::Witnessed, None, 0);
    t.hold(b, theft(bran, mara, DAY - 1), 70, Evidence::Told, Some(a), 1);
    t.hold(b, Gist::new("Need").agent(Who::Person(mara)).thing(Stuff::Help).at(Site::At(place)), 90, Evidence::Told, None, 1);
    t.hold(b, Gist::new("Offer").agent(Who::Person(bran)).thing(Stuff::Work).at(Site::At(place)), 90, Evidence::Told, None, 1);
    for (me, asker) in [(a, b), (b, a)] {
        for line in ["What's new in town?", "Does anyone need help?", "Is there work?"] {
            println!("NEWS {}: {line} -> {}", t.name(me), t.ask(me, asker, line));
        }
        println!("NEWS {}: board -> {}", t.name(me), t.tell(me, asker, Want::Board));
    }
    assert_ne!(t.ask(a, b, "What's new in town?"), t.ask(b, a, "What's new in town?"));
}

#[test]
fn a_told_gift_of_coins_keeps_its_amount() {
    let mut t = town();
    let (me, asker, bran, mara) = t.ids();
    t.hold(me, Gist::new("Give").agent(Who::Person(bran)).patient(Who::Person(asker)).thing(Stuff::Coins(2)).on(Moment::Day(DAY - 1)), 70, Evidence::Told, Some(mara), 1);
    let said = t.tell(me, asker, Want::News);
    assert!(said.contains("two coins"), "{said}");
    assert!(said.contains("gave you"), "{said}");
}

#[test]
fn an_item_has_no_amount() {
    assert_eq!(item_amount(bread()), None);
    assert_eq!(item_amount(Stuff::Item(world::items::Item::Meat as u8)), None);
    assert_eq!(item_amount(Stuff::Coins(7)), Some(7));
    // a stolen bread keeps its word and no number, seen or heard of
    let mut t = town();
    let (me, asker, bran, mara) = t.ids();
    t.hold(me, theft(bran, mara, DAY - 1), 95, Evidence::Witnessed, None, 0);
    assert_eq!(t.tell(me, asker, Want::News), format!("{} took {}'s bread yesterday.", t.name(bran), t.name(mara)));
    let mut t = town();
    let (me, asker, bran, mara) = t.ids();
    t.hold(me, theft(bran, mara, DAY - 1), 95, Evidence::Hearsay, None, 2);
    assert_eq!(t.tell(me, asker, Want::News), format!("I heard that {} stole {}'s bread yesterday.", t.name(bran), t.name(mara)));
}

#[test]
fn no_news_line_is_silent() {
    // Every line of the corpus on news, and the two on work, is answered by someone: a reply, if
    // only to ask what is meant (never silence).
    let rows: Vec<&str> = include_str!("../../../../../docs/chat-english-baseline.tsv")
        .lines()
        .skip(1)
        .filter(|l| l.starts_with("news\t") || l.starts_with("work\t"))
        .map(|l| l.split('\t').nth(1).unwrap_or(""))
        .collect();
    assert!(rows.len() >= 14);
    for line in rows {
        let (_, text) = crate::pin_said::back_to(line);
        println!("CORPUS {line:?} -> {text}");
        assert!(!text.is_empty(), "silent: {line}");
    }
}
include!("../news_amount_tests.rs");

/// What `me` answers "What happened?" with the order by weight, after the reports told already.
fn weighed(t: &Town, me: PersonId, asker: PersonId, told: &[Event]) -> (String, Option<Event>) {
    match t.with(me, asker, |a| next_event(a, false, told, None, Some(&[]))) {
        Some((plan, stamp)) => (t.said(Some(plan)), Some(stamp)),
        None => (NOTHING.to_string(), None),
    }
}

#[test]
fn a_quarrel_outranks_a_helping_hand() {
    let mut t = town();
    let (me, asker, bran, mara) = t.ids();
    t.hold(me, Gist::new("Quarrel").agent(Who::Person(bran)).patient(Who::Person(mara)).on(Moment::Day(DAY - 1)), 95, Evidence::Witnessed, None, 0);
    t.hold(me, Gist::new("Aid").agent(Who::Person(bran)).patient(Who::Person(mara)).on(Moment::Day(DAY)), 95, Evidence::Witnessed, None, 0);
    let (first, _) = weighed(&t, me, asker, &[]);
    assert_eq!(first, format!("{} quarrelled with {} yesterday.", t.name(bran), t.name(mara)));
    // with the order of before the newer one is told first
    assert_eq!(t.tell(me, asker, Want::News), format!("{} is helping {} today.", t.name(bran), t.name(mara)));
}

#[test]
fn the_same_report_is_not_told_twice_in_a_talk() {
    let mut t = town();
    let (me, asker, bran, mara) = t.ids();
    t.hold(me, theft(bran, mara, DAY - 1), 95, Evidence::Witnessed, None, 0);
    let (_, id) = weighed(&t, me, asker, &[]);
    let (words, next) = weighed(&t, me, asker, &[id.expect("one report")]);
    assert_eq!(words, NOTHING);
    assert!(next.is_none());
}

#[test]
fn anything_else_gives_the_next_report() {
    let mut t = town();
    let (me, asker, bran, mara) = t.ids();
    t.hold(me, theft(bran, mara, DAY - 1), 95, Evidence::Witnessed, None, 0);
    t.hold(me, Gist::new("Quarrel").agent(Who::Person(bran)).patient(Who::Person(mara)).on(Moment::Day(DAY - 2)), 95, Evidence::Witnessed, None, 0);
    let (first, a) = weighed(&t, me, asker, &[]);
    let a = a.expect("first report");
    let (second, b) = weighed(&t, me, asker, std::slice::from_ref(&a));
    assert!(!b.expect("next report").same(&a) && first != second, "{first} / {second}");
}

#[test]
fn a_news_line_says_how_it_is_known() {
    let (seen, told, heard) = (Evidence::Witnessed, Evidence::Told, Evidence::Hearsay);
    for (evidence, from_someone, confidence) in [(seen, false, 95), (told, true, 95), (heard, false, 95), (seen, false, 35)] {
        let mut t = town();
        let (me, asker, bran, mara) = t.ids();
        let teller = from_someone.then_some(mara);
        t.hold(me, theft(bran, asker, DAY - 1), confidence, evidence, teller, u8::from(evidence != seen));
        let certainty = t.with(me, asker, |a| next_event(a, false, &[], None, Some(&[]))).expect("news").0.certainty;
        assert_ne!(certainty, Certainty::DontKnow);
    }
}

#[test]
fn news_event_identity() {
    use kernel::{AccountId, SourceId};
    use know::claim::Claim;
    let mut t = town();
    let (me, asker, actor, other) = t.ids();
    let place = t.place_name().0;
    let deed = Gist::new("Kill").agent(Who::Person(actor)).patient(Who::Beast(world::social::beast::BOAR))
        .at(Site::At(place)).on(Moment::Day(DAY - 3));
    let claim = Claim::from_gist(&deed);
    let hold = |t: &mut Town, c: &Claim, account, root| {
        let held = know::Held::own(c.clone(), Evidence::Witnessed, Unit::ONE, GameTime(0));
        t.soc.minds.absorb_account_held(me, held, AccountId(account), SourceId(root));
    };
    hold(&mut t, &claim, 17, 100);
    let (plain, stamp) = t.with(me, asker, |a| next_event(a, false, &[], None, Some(&[]))).unwrap();
    let mut delivered = Vec::new();
    t.with(me, asker, |a| {
        assert_eq!(claim_reported(a, report_id(&plain)), Some(claim.clone()));
        let mut more = Ask { me, asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[Concept::Boar.mcl()] };
        let (definite, same) = next_event(&more, false, &[], None, None).unwrap();
        assert_ne!(report_id(&plain), report_id(&definite), "article is still part of the wording");
        let said = |plan: &SpeechPlan| crate::speech::default_tongue().said(plan).0;
        assert_eq!(content_of(&said(&plain)), content_of(&said(&definite)));
        assert_eq!(claim_reported(&more, report_id(&definite)), Some(claim.clone()));
        assert!(same.covered(&stamp));
        assert!(next_event(&more, false, &[], Some(&stamp), None).is_none());
        assert!(next_event(&more, false, &[], None, None).is_some(), "selection alone consumes nothing");
        stamp.remember(&mut delivered);
        assert!(next_event(&more, false, &delivered, None, Some(&[])).is_none());
        let elsewhere = Ask { me, asker: other, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
        assert!(next_event(&elsewhere, false, &[], None, Some(&[])).is_some());
        more.mentioned = &[];
        assert!(next_event(&more, true, &[], None, None).is_none());
    });
    hold(&mut t, &claim, 18, 100);
    let (twin, second) = t.with(me, asker, |a| next_event(a, false, &delivered, None, Some(&[]))).unwrap();
    assert_eq!(report_id(&plain), report_id(&twin));
    assert!(!stamp.same(&second));
    second.remember(&mut delivered);
    hold(&mut t, &claim, 17, 100);
    assert!(t.with(me, asker, |a| next_event(a, false, &delivered, None, None)).is_none());
    hold(&mut t, &claim, 17, 101);
    let (_, backed) = t.with(me, asker, |a| next_event(a, false, &delivered, None, None)).unwrap();
    assert!(backed.same(&stamp) && !backed.covered(&stamp));
    backed.remember(&mut delivered);
    assert_eq!(delivered.len(), 2);
    assert!(t.with(me, asker, |a| next_event(a, false, &delivered, None, None)).is_none());
    t.soc.minds.close_held(me, &claim);
    let corrected = claim.edited(|g| g.agent(Who::Person(other)));
    hold(&mut t, &corrected, 17, 101);
    let (_, revision) = t.with(me, asker, |a| next_event(a, false, &delivered, None, None)).unwrap();
    assert!(!revision.same(&stamp));
    let _quiet = crate::answers::hush::quiet(me, Some(asker), &[corrected]);
    assert!(t.with(me, asker, |a| next_event(a, false, &delivered, None, None)).is_none());
}
