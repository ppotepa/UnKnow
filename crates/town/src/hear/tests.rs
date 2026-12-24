use super::*;
use crate::handle::Stand;
use crate::speech::{Spoken, Utter, Volume};
use crate::{Board, Ctx, Life};
use kernel::PlaceId;
use lingua::concepts::Concept;
use lingua::speech_plan::LanguageContext;
use crate::test_tongue::tongue;
use overmind::{Persona, Society};
use sim::Sim;
mod offered_work;
mod postings;
mod taking_up;
use taking_up::{counter, pass, say_to, request_up, words};

const LISTENER: PersonId = PersonId(1);
const SPEAKER: PersonId = PersonId(4);
const BRAN: PersonId = PersonId(2);
const ILSE: PersonId = PersonId(3);

fn known(name: &str) -> Option<PersonId> {
    match name {
        "Bran" => Some(BRAN),
        "Ilse" => Some(ILSE),
        _ => None,
    }
}

/// The first reading of a line, as the listener's analysis gives it.
fn read(text: &str) -> Reading {
    tongue().analyze(text, &LanguageContext::everything()).readings.into_iter().next().expect("a reading")
}

fn hearing<'a>(known: &'a dyn Fn(&str) -> Option<PersonId>) -> Hearing<'a> {
    Hearing { listener: LISTENER, speaker: SPEAKER, trust: 0, now: GameTime(10 * GameTime::DAY), known, places: &[], likely: None }
}

fn refusal(text: &str) -> &'static str {
    normalise(&read(text), &hearing(&known)).expect_err("refused").reason
}

#[test]
fn public_schedule_time_survives_wide_hearing() {
    use lingua::marks::Register;
    use lingua::asked::Hours;
    use lingua::response::Response;
    for (when, time, bound) in [(Hours::Opening, "ClockHour", 8), (Hours::Night, "Night", 23)] {
        let plan = Response::Schedule { site: "The Ember Plow".into(), id: 42, opens: 8, closes: 23,
            when, daypart: (when == Hours::Night).then_some(Concept::Night), open: true, request: false }
            .plan(Register::Plain);
        let reading = Reading { utt: plan.utt, confidence: 92, certainty: plan.certainty };
        let heard = normalise_with(&reading, &hearing(&known), true, 100).expect("public schedule claim");
        let claim = &heard.held.claim;
        assert_eq!(claim.gist().place, world::Site::At(PlaceId(42)));
        assert_eq!(claim.gist().time, world::Moment::ClockHour(bound));
        let message = claim.message();
        let Node::Ev { roles, .. } = &message.nodes[0] else { panic!("expected a schedule event"); };
        let id = roles.iter().find(|(role, _)| *role == Role::Time).unwrap().1;
        assert!(matches!(&message.nodes[id.0 as usize], Node::En(Ent::Desc { concept, .. })
            if legend::name_of(*concept) == time));
        assert_eq!(heard.held.evidence, Evidence::Told);
        assert_eq!(heard.held.teller, Some(SPEAKER));
    }
}

#[test]
fn a_compound_schedule_keeps_only_the_asserted_components() {
    use lingua::marks::Register;
    use lingua::asked::Hours;
    use lingua::response::Response;
    for (when, request, transition, hour, count) in [
        (Hours::Now, true, "BusinessOpen", 8, 1),
        (Hours::Night, false, "BusinessClose", 23, 2),
    ] {
        let plan = Response::Schedule { site: "The Ember Plow".into(), id: 42, opens: 8, closes: 23,
            when, daypart: (when == Hours::Night).then_some(Concept::Night), open: false, request }
            .plan(Register::Plain);
        let reading = Reading { utt: plan.utt, confidence: 92, certainty: plan.certainty };
        let original = reading_to_mcl(&reading).0;
        let report = tongue().report_plan(&original).expect("reportable schedule");
        let reported = Reading { utt: report.utt, confidence: 92, certainty: report.certainty };
        let claims = normalise_line(&reading, &hearing(&known), true, 100).expect("public schedule claims");
        let reported_claims = normalise_line(&reported, &hearing(&known), true, 100).expect("reported schedule claims");
        assert_eq!(claims.len(), count);
        assert_eq!(reported_claims.len(), count);
        for heard in reported_claims {
            assert_eq!(heard.held.evidence, Evidence::Hearsay);
            assert_eq!(heard.held.via, Some(SPEAKER));
            assert!(claims.iter().any(|direct| direct.held.claim == heard.held.claim));
        }
        assert!(claims.iter().any(|heard| heard.held.claim.gist().verb == transition
            && heard.held.claim.gist().time == world::Moment::ClockHour(hour)));
        for heard in claims {
            let gist = heard.held.claim.gist();
            assert_ne!(gist.verb, "Open");
            assert_eq!(gist.place, world::Site::At(PlaceId(42)));
            assert_eq!(heard.held.evidence, Evidence::Told);
            assert_eq!(heard.held.teller, Some(SPEAKER));
        }
    }
}

#[test]
fn each_field_of_the_table() {
    let k = known;
    let h = hearing(&k);
    // A first-hand telling, yesterday: the claim, the day, Told, one hop, 70 percent.
    let heard = normalise(&read("Bran gave Ilse the bread yesterday."), &h).expect("kept");
    let held = &heard.held;
    let view = held.claim.gist();
    assert_eq!(view.verb, "Give");
    assert_eq!(view.agent, world::Who::Person(BRAN));
    assert_eq!(view.patient, world::Who::Person(ILSE));
    assert_eq!(view.thing, world::Stuff::Item(0));
    assert_eq!(view.time, world::Moment::Day(9));
    assert_eq!(view.mode, world::Stance::Fact);
    assert_eq!(held.evidence, Evidence::Told);
    assert_eq!(held.teller, Some(SPEAKER));
    assert_eq!(held.via, None);
    assert_eq!(held.hops, 1);
    assert_eq!(held.confidence, Unit(pct(70) as u16));
    assert_eq!(held.acquired, h.now);
    assert_eq!(held.worn, 0);
    assert_eq!(heard.via_said, None);
    // Coins said of a deed are its thing.
    assert_eq!(normalise(&read("Bran gave Ilse 5 coins."), &h).expect("kept").held.claim.gist().thing, world::Stuff::Coins(5));
    // A negative line is a negative claim.
    assert_eq!(normalise(&read("Bran does not give Ilse the bread."), &h).expect("kept").held.claim.gist().mode, world::Stance::Not);
    // Reported speech, sure as the reader says it: hearsay, through the one who said it, two hops,
    // 45 percent less 8 for the second hop.
    let mut sure = read("Ilse said Bran gave Ilse the bread.");
    sure.certainty = Certainty::Sure;
    let heard = normalise(&sure, &h).expect("kept");
    assert_eq!(heard.held.evidence, Evidence::Hearsay);
    assert_eq!(heard.held.via, Some(ILSE));
    assert_eq!(heard.via_said, Some(ILSE));
    assert_eq!(heard.held.hops, 2);
    assert_eq!(heard.held.confidence, Unit((pct(45) - pct(8)) as u16));
    // The reader's own "Heard" on a report is its one discount: the same as "Sure" (see below).
    let heard = normalise(&read("Ilse said Bran gave Ilse the bread."), &h).expect("kept");
    assert_eq!(heard.held.confidence, Unit((pct(45) - pct(8)) as u16));
    // Trust at full adds 30 percent of the base.
    let full = Hearing { trust: 100, ..hearing(&k) };
    assert_eq!(normalise(&read("Bran gave Ilse the bread."), &full).expect("kept").held.confidence, Unit((pct(70) * 130 / 100) as u16));
    // The reader's Think takes a fifth off, Guess two fifths.
    let mut thought = read("Bran gave Ilse the bread.");
    thought.certainty = Certainty::Think;
    assert_eq!(normalise(&thought, &h).expect("kept").held.confidence, Unit((pct(70) * 4 / 5) as u16));
    let mut guessed = read("Bran gave Ilse the bread.");
    guessed.certainty = Certainty::Guess;
    assert_eq!(normalise(&guessed, &h).expect("kept").held.confidence, Unit((pct(70) * 3 / 5) as u16));
    // A deed the speaker did, said of self: the speaker is the giver, Told.
    let own = normalise(&read("I gave Ilse the bread."), &h).expect("kept");
    assert_eq!(own.held.claim.gist().agent, world::Who::Person(SPEAKER));
    assert_eq!(own.held.evidence, Evidence::Told);
    // Today is the day of the line; no day said is the unknown day.
    assert_eq!(normalise(&read("Bran gave Ilse the bread today."), &h).expect("kept").held.claim.gist().time, world::Moment::Day(10));
    assert_eq!(normalise(&read("Bran gave Ilse the bread."), &h).expect("kept").held.claim.gist().time, world::Moment::Unknown);
}

#[test]
fn each_refusal_has_a_case() {
    let k = known;
    let h = hearing(&k);
    assert_eq!(refusal("Did Bran give Ilse the bread?"), "act");
    assert_eq!(refusal("Hello."), "act");
    let mut doubtful = read("Bran gave Ilse the bread.");
    doubtful.certainty = Certainty::DontKnow;
    assert_eq!(normalise(&doubtful, &h).expect_err("refused").reason, "dont_know");
    assert_eq!(refusal("Bran has 3 loaves."), "stock");
    assert_eq!(refusal("The bread costs 2 coins."), "stock");
    // with no one spoken of "he" is no message of the frame reader (packet 6L9): refused as "shape" there, as "lost" by the older reader
    assert!(matches!(refusal("He gave Ilse the bread."), "lost" | "shape"));
    assert_eq!(refusal("Zed said Bran gave Ilse the bread."), "via");
    assert_eq!(refusal("Bran wants to give Ilse the bread."), "wish");
    assert_eq!(refusal("Bran needs to give Ilse the bread."), "modality");
    assert_eq!(refusal("Bran gives Ilse the bread tomorrow."), "future");
    assert_eq!(refusal("Bran gave Mira the bread."), "name");
    assert_eq!(refusal("Bran gave the baker the bread."), "name");
    assert_eq!(refusal("Bran gave Ilse the bread in the town."), "place");
    assert_eq!(refusal("Bran ate the bread."), "concept");
    assert_eq!(refusal("Bran gave Ilse the bread for 2 coins."), "role");
    assert_eq!(refusal("The bread gave Ilse the bread."), "participant");
    assert_eq!(refusal("Bran gave Ilse the stone."), "thing");
    assert_eq!(refusal("Bran gave Ilse the bread because Ilse gave Bran the bread."), "condition");
    let early = Hearing { now: GameTime(0), ..hearing(&k) };
    assert_eq!(normalise(&read("Bran gave Ilse the bread yesterday."), &early).expect_err("refused").reason, "time");
    // The reasons no reading of these lines reaches: this module writes the header, the source,
    // the sureness and the aspect itself; `reading_to_mcl` turns an unfilled question word into an
    // unknown; a root that is not an event does not come from these lines; and the reader itself refuses a nested
    // report, so the depth refusal here is only a guard.
    const NOT_REACHED: [&str; 7] = ["header", "source", "certainty", "attribute", "asked", "shape", "depth"];
    let covered = [
        "dont_know", "act", "stock", "lost", "via", "wish", "modality", "future", "name", "place", "concept",
        "role", "participant", "thing", "condition", "time",
    ];
    for reason in REASONS {
        assert!(covered.contains(&reason) || NOT_REACHED.contains(&reason), "no case for {reason}");
    }
}

#[test]
fn a_relative_day_is_absolute() {
    let k = known;
    let h = hearing(&k);
    let day = |text: &str| normalise(&read(text), &h).expect("kept").held.claim.gist().time;
    assert_eq!(day("Bran gave Ilse the bread yesterday."), world::Moment::Day(9));
    assert_eq!(day("Bran gave Ilse the bread today."), world::Moment::Day(10));
    assert_eq!(day("Bran gave Ilse the bread."), world::Moment::Unknown);
    // Yesterday of the first day has no day before it: refused, not taken as today.
    let first = Hearing { now: GameTime(0), ..hearing(&k) };
    assert!(normalise(&read("Bran gave Ilse the bread yesterday."), &first).is_err());
}

#[test]
fn a_name_not_met_is_refused() {
    assert_eq!(refusal("Bran gave Mira the bread."), "name");
    let k = known;
    let heard = normalise(&read("Bran gave Ilse the bread."), &hearing(&k)).expect("kept");
    assert_eq!(heard.held.claim.gist().agent, world::Who::Person(BRAN));
}

#[test]
fn hearsay_is_discounted_once() {
    let k = known;
    let h = hearing(&k);
    let report = |certainty: Certainty| {
        let mut r = read("Ilse said Bran gave Ilse the bread.");
        r.certainty = certainty;
        normalise(&r, &h).expect("kept").held.confidence
    };
    let sure = Unit((pct(45) - pct(8)) as u16);
    // Heard is the reader's discount for reported speech, taken once: as sure as the base says.
    assert_eq!(report(Certainty::Sure), sure);
    assert_eq!(report(Certainty::Heard), sure);
    // Doubt beyond the report is still taken: a fifth for Think, two fifths for Guess.
    assert_eq!(report(Certainty::Think), Unit(((pct(45) - pct(8)) * 4 / 5) as u16));
    assert_eq!(report(Certainty::Guess), Unit(((pct(45) - pct(8)) * 3 / 5) as u16));
    // A telling said first-hand keeps its two fifths for "Heard": the reader gives it no discount of its own.
    let mut told = read("Bran gave Ilse the bread.");
    told.certainty = Certainty::Heard;
    assert_eq!(normalise(&told, &h).expect("kept").held.confidence, Unit((pct(70) * 3 / 5) as u16));
}

#[test]
fn stock_is_not_a_claim() {
    assert_eq!(refusal("Bran has 3 loaves."), "stock");
    assert_eq!(refusal("The bread costs 2 coins."), "stock");
}

/// A listener who was told the line, through the door of `know`, with the given trust in the teller.
fn told_to_listener(text: &str, trust: i8) -> Minds {
    let k = known;
    let h = Hearing { trust, ..hearing(&k) };
    let mut minds = Minds::new(6);
    let heard = normalise(&read(text), &h).expect("kept");
    minds.hear_held(LISTENER, heard.held, h.now);
    minds
}

fn asked(minds: &Minds, text: &str) -> Option<(Content, Certainty)> {
    let k = known;
    recall_plan(&read(text), &hearing(&k), minds)
}

#[test]
fn persons_are_resolved_when_kept() {
    let k = known;
    let heard = normalise(&read("I gave you the bread yesterday."), &hearing(&k)).expect("kept");
    let view = heard.held.claim.gist();
    // "I" is the one who spoke (the player), "you" the listener (the villager): people, not roles.
    assert_eq!(view.agent, world::Who::Person(SPEAKER));
    assert_eq!(view.patient, world::Who::Person(LISTENER));
    assert_eq!(view.time, world::Moment::Day(9));
}

#[test]
fn recall_speaks_from_the_listeners_side() {
    let minds = told_to_listener("I gave you the bread yesterday.", 0);
    let (c, certainty) = asked(&minds, "Did I give you the bread yesterday?").expect("answered");
    // The asker is "you" to the villager, the villager "me".
    assert_eq!(c.agent, Arg::Addressee);
    assert_eq!(c.patient, Arg::Speaker);
    assert_eq!(c.time, Time::Yesterday);
    assert_eq!(certainty, Certainty::Think);
}

#[test]
fn recall_keeps_the_past_tense() {
    let minds = told_to_listener("I gave you the bread yesterday.", 0);
    // Asked with no day: the answer is still past, and says yesterday as the day told.
    let (c, _) = asked(&minds, "Did I give you the bread?").expect("answered");
    assert_eq!(c.pred, Concept::Give);
    assert_eq!(c.time, Time::Yesterday);
}

#[test]
fn a_questions_past_with_no_day_still_finds_the_dated_memory() {
    let minds = told_to_listener("I gave you the bread yesterday.", 0);
    let r = read("Did I give you the bread?");
    assert!(r.utt.content.as_ref().is_some_and(|c| c.frame.is_some() || c.pred == Concept::Give));
    assert!(recall_plan(&r, &hearing(&known), &minds).is_some());
}

#[test]
fn recall_names_the_third_person() {
    let minds = told_to_listener("Bran gave Ilse the bread yesterday.", 0);
    let (c, _) = asked(&minds, "Did Bran give Ilse the bread yesterday?").expect("answered");
    // Neither is the asker nor the listener: they keep the names the question gave.
    assert_eq!(c.agent, Arg::Name("Bran".into()));
    assert_eq!(c.patient, Arg::Name("Ilse".into()));
    assert_eq!(c.time, Time::Yesterday);
}

#[test]
fn a_held_claim_is_answered() {
    let minds = told_to_listener("Bran gave Ilse the bread yesterday.", 0);
    let (content, certainty) = asked(&minds, "Did Bran give Ilse the bread yesterday?").expect("answered");
    assert_eq!(certainty, Certainty::Think);
    assert_eq!(content.pred, Concept::Give, "the answer says the question's content");
    // Told to someone else, nothing is held by this listener.
    assert!(asked(&Minds::new(6), "Did Bran give Ilse the bread yesterday?").is_none());
}

#[test]
fn a_covering_claim_is_answered() {
    // A telling with a day covers the question with no day ("Did Bran give Ilse the bread?").
    let minds = told_to_listener("Bran gave Ilse the bread yesterday.", 0);
    assert!(asked(&minds, "Did Bran give Ilse the bread?").is_some());
    // A question with another day is not covered: it is "I don't know".
    assert!(asked(&minds, "Did Bran give Ilse the bread today?").is_none());
}

#[test]
fn nothing_held_is_still_dont_know() {
    let minds = told_to_listener("Ilse gave Bran the bread yesterday.", 0);
    assert!(asked(&minds, "Did Bran give Ilse the bread yesterday?").is_none());
    assert!(asked(&Minds::new(6), "Did Bran give Ilse the bread?").is_none());
    // A question that is no claim (an open question) is not recalled here.
    assert!(asked(&minds, "Who gave Ilse the stone?").is_none());
}

#[test]
fn certainty_follows_confidence() {
    let sure = told_to_listener("Bran gave Ilse the bread yesterday.", 100);
    assert_eq!(asked(&sure, "Did Bran give Ilse the bread yesterday?").map(|a| a.1), Some(Certainty::Sure));
    let think = told_to_listener("Bran gave Ilse the bread yesterday.", 0);
    assert_eq!(asked(&think, "Did Bran give Ilse the bread yesterday?").map(|a| a.1), Some(Certainty::Think));
    let guess = told_to_listener("Bran gave Ilse the bread yesterday.", -100);
    assert_eq!(asked(&guess, "Did Bran give Ilse the bread yesterday?").map(|a| a.1), Some(Certainty::Guess));
}

// --- 3S8e: the whole, through the town's own speech (lingua.md 13.7, section 4) ---

// --- taking up a request by speech (docs/lingua.md 22.14) ---

// --- the author knows the request (packet Z3) ---

// --- the deed reported (packet Z4) ---

// --- the meat held out (packet Z5) ---

