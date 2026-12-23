//! The one door between the town's speech (plans and readings) and MCL (packet 6S1).
//!
//! Everything outside `lingua` that says a line or keeps what was heard reaches the message
//! through these functions and never names `adapt`. The older readers and composers' types
//! (`SpeechPlan`, `Reading`) are still what the town builds and the reader gives; packet 6L5
//! removes them and the adapters, and with them these, whose callers are the town's
//! delivery and hearing paths only. `tests::no_crate_outside_lingua_names_the_adapters` greps the
//! workspace so that a new caller cannot appear.
use super::adapt::{self, Lost};
use super::{Reading, SpeechPlan};
use crate::mcl::Message;

mod values;
pub use self::values::joined_values;
pub(super) use self::values::reducible;

/// The message of what was heard: the reader's best reading as MCL.
pub fn heard(r: &Reading) -> (Message, Lost) {
    if frame_only() {
        if let Some(c) = r.utt.content.as_ref() {
            if c.frame.as_ref().and_then(|f| f.message.as_ref()).is_none() {
                // no frame message: the line has none (an empty message of its act, never the older parser's)
                let mut q = r.clone();
                q.utt.content = None;
                let (m, lost) = adapt::reading_to_mcl(&q);
                return (super::graph::defaults::fill(m), lost);
            }
        }
    }
    let (m, lost) = adapt::reading_to_mcl(r);
    (super::graph::defaults::fill(m), lost)
}

thread_local! {
    static FRAME_ONLY: std::cell::Cell<bool> = std::cell::Cell::new(std::env::var_os("UKNOWN_FRAME_ONLY").is_some());
}

/// The experiment of packet 6L7 (this thread, off by default): what was heard is the frame reader's message only,
/// and a line the frame reader gives no message is left without content. `pin_heard::frame_only_difference` counts
/// what that changes; the switch goes on for good when that is under 5 percent (6L5 then removes the older reader).
pub fn set_frame_only(on: bool) {
    FRAME_ONLY.with(|e| e.set(on));
}

/// Whether [`set_frame_only`] is on.
pub fn frame_only() -> bool {
    FRAME_ONLY.with(|e| e.get())
}

/// The switch of this thread for the meaning a line implies (a time and an aspect, the certainty of a question, one node for
/// the speaker): on by default; see `graph::defaults`.
pub fn set_implied(on: bool) {
    super::graph::defaults::set_implied(on);
}

/// What the composer says of a message as the town's listener would hear it (a measure of packet 6L9: whether the
/// composer says back the message that was read).
pub fn said_back(m: &Message) -> Option<String> {
    super::frame::worded(m)
}

/// The message of a line to be said: the speaker's plan as MCL (`say`'s message).
pub fn said(plan: &SpeechPlan) -> (Message, Lost) {
    adapt::reading_to_mcl(&Reading { utt: plan.utt.clone(), confidence: 100, certainty: plan.certainty })
}

/// Keep all the facts spoken in a single answer. A mixed turn (e.g. a
/// greeting and an offer) cannot be quoted as an assertion of both.
pub fn asserted_together(plans: &[SpeechPlan]) -> Option<Message> {
    use crate::mcl::{Act, Node};
    if !(2..=4).contains(&plans.len()) { return None; }
    let mut parts = Vec::with_capacity(plans.len());
    for plan in plans {
        let (part, lost) = said(plan);
        if !lost.0.is_empty() || part.act != Act::Assert
            || !matches!(part.nodes.first(), Some(Node::Ev { .. } | Node::Op { .. })) {
            return None;
        }
        parts.push(part);
    }
    let joined = super::frame::conjoin(parts)?;
    // The complete report must also fit the depth and node limits.
    super::lead::report_plan(&joined).map(|_| joined)
}

/// The line of a message: what the speaker says of it in `register`, as the realizer words it
/// (the realizer entry that takes a message; the text of a native line equals the text of its plan,
/// tested in `say::tests`). None when the message stands for no plan the realizer can word.
pub fn realize_message(m: &Message, register: super::Register, cx: &super::LanguageContext, var: super::Variation, phrase: u32) -> Option<super::Realization> {
    let plan = plan_of_message(m, register)?;
    super::realize::realize_composed(&plan, cx, var, phrase)
}

/// The plan of a line the town makes from its message (a message `Say` has no words for, as a duration): the plan the
/// adapter makes of it, which tells the realizer the act, the idioms and the roles it may drop, carrying the message
/// beside it, from which the line is worded.
pub fn plan_of_message(m: &Message, register: super::Register) -> Option<super::SpeechPlan> {
    let mut plan = adapt::mcl_to_plan(m).0?;
    plan.register = register;
    Some(carrying(plan, m))
}

/// The plan of a line a construction read, with its message: the roles stand where the older reader puts them.
pub(super) fn plan_of_heard(m: &Message) -> Option<super::SpeechPlan> {
    let mut plan = carrying(adapt::mcl_to_heard(m)?, m);
    if let (Some(crate::mcl::Node::Ev { attrs, .. }), Some(f)) = (m.nodes.first(), plan.utt.content.as_mut().and_then(|c| c.frame.as_mut())) {
        f.tense = attrs.tense.map(|(t, _)| t);
    }
    Some(plan)
}

fn carrying(mut plan: super::SpeechPlan, m: &Message) -> super::SpeechPlan {
    if let Some(c) = plan.utt.content.as_mut() {
        let f = c.frame.get_or_insert(super::Frame { tense: None, aspect: None, modality: crate::mcl::Modality::None, act: None, message: None });
        f.message = Some(Box::new(m.clone()));
    }
    plan
}

/// A speaker's age as years, with an English surface preference.
pub fn age_plan(years: u8, brief: bool, register: super::Register) -> SpeechPlan {
    use super::{say::{Np, Say}, Act, Concept};
    let mut plan = Say::new(Act::Assert, Concept::Have)
        .agent(Np::Speaker)
        .thing(Np::Bare(Concept::Year))
        .qty(u32::from(years))
        .register(register)
        .plan();
    if let Some(content) = &mut plan.utt.content {
        content.brief_age = brief;
    }
    plan
}

/// Word an exact age assertion using the compatibility clause plan.
pub fn age_plan_for_meaning(message: &Message, brief: bool, register: super::Register) -> Option<SpeechPlan> {
    let mut plan = plan_of_message(message, register)?;
    let content = plan.utt.content.as_mut()?;
    stated_age(content)?;
    content.brief_age = brief;
    Some(plan)
}

/// The separate wording preference carried with a compatible exact age plan.
pub fn age_wording_brevity(plan: &SpeechPlan) -> Option<u8> {
    let c = plan.utt.content.as_ref()?;
    if plan.utt.act != super::Act::Assert || plan.certainty != super::Certainty::Sure {
        return None;
    }
    stated_age(c)?;
    Some(u8::from(c.brief_age))
}

/// Bridge a legacy age plan when the speaker has no native message.
pub fn age_wording_request(plan: &SpeechPlan) -> Option<(Message, u8)> {
    let brevity = age_wording_brevity(plan)?;
    let (message, lost) = said(plan);
    lost.0.is_empty().then_some((message, brevity))
}

/// A present age query for an explicit speaker or addressee.
pub(super) fn age_query(subject: &str, copula: &str) -> Option<Reading> {
    use super::{say::{Np, Say}, Act, Concept, Wh};
    let subject = match (subject, copula) {
        ("i", "am") => Np::Speaker,
        ("you", "are") => Np::Addressee,
        _ => return None,
    };
    let plan = Say::new(Act::AskWh(Wh::HowMany), Concept::Have)
        .agent(subject)
        .thing(Np::Bare(Concept::Year))
        .plan();
    Some(Reading { utt: plan.utt, confidence: 90, certainty: plan.certainty })
}

/// A present occupation query for an explicit speaker or addressee.
pub(super) fn occupation_query(subject: &str) -> Option<Reading> {
    use super::{say::{Np, Say}, Act, Concept, Wh};
    let subject = match subject {
        "i" => Np::Speaker,
        "you" => Np::Addressee,
        _ => return None,
    };
    let plan = Say::new(Act::AskWh(Wh::What), Concept::Do).agent(subject).thing(Np::Asked).plan();
    Some(Reading { utt: plan.utt, confidence: 90, certainty: plan.certainty })
}

/// A present question about a person's family or child.
pub(super) fn kinship_query(subject: &str, relation: &str) -> Option<Reading> {
    use super::{say::{Np, Say}, Act, Concept};
    let subject = match subject {
        "i" => Np::Speaker,
        "you" => Np::Addressee,
        _ => return None,
    };
    let relation = match relation {
        "family" => Concept::Family,
        "child" => Concept::Child,
        _ => return None,
    };
    let plan = Say::new(Act::AskIf, Concept::Have).agent(subject).thing(Np::A(relation)).plan();
    Some(Reading { utt: plan.utt, confidence: 90, certainty: plan.certainty })
}

fn fixed_question(act: super::Act, content: super::Content, confidence: u8) -> Reading {
    let mut reading = super::read::question_reading((act, content));
    reading.confidence = confidence;
    reading
}

/// A present question about whether the addressee sells a named thing.
pub(super) fn sell_query(item: super::Concept) -> Reading {
    use super::{Act, Arg, Concept, Content, Det};
    let mut content = Content::new(Concept::Sell);
    content.agent = Arg::Addressee;
    content.thing = Arg::Thing { concept: item, det: Det::Bare, referent: None };
    fixed_question(Act::AskIf, content, 92)
}

/// A question about the current time of day with a dummy subject.
pub(super) fn late_query() -> Reading {
    use super::{Act, Arg, Concept, Content, Quality};
    let mut content = Content::new(Concept::Be);
    content.agent = Arg::Third(2);
    content.thing = Arg::Unknown;
    content.quality = Some(Quality::Late);
    fixed_question(Act::AskIf, content, 92)
}

/// A question asking for the addressee's name.
pub(super) fn who_are_you_query() -> Reading {
    use super::{Act, Arg, Concept, Content, Wh};
    let mut content = Content::new(Concept::Name);
    content.owner = Arg::Addressee;
    content.thing = Arg::Asked;
    content.frame = super::frame::name_frame(true);
    fixed_question(Act::AskWh(Wh::Who), content, 92)
}

/// A question about a place where the speaker can or may sleep.
pub(super) fn sleep_place_query(auxiliary: &str) -> Option<Reading> {
    use crate::mcl::{Modality, Tense};
    use super::{say::{Np, Say}, Act, Concept, Wh};
    let modal = match auxiliary {
        "can" | "could" => Modality::Can,
        "may" => Modality::May,
        _ => return None,
    };
    let plan = Say::new(Act::AskWh(Wh::Where), Concept::Sleep)
        .agent(Np::Speaker)
        .place(Np::Asked)
        .verb_group(Some(Tense::Now), None, modal)
        .plan();
    Some(Reading { utt: plan.utt, confidence: 92, certainty: plan.certainty })
}

/// A question about a place in the addressee's routine.
pub(super) fn personal_place_query(verb: &str) -> Option<Reading> {
    use super::{say::{Np, Say}, Act, Concept, Wh};
    let predicate = match verb {
        "work" => Concept::WorkV,
        "sleep" => Concept::Sleep,
        "live" => return super::moves::residence(None).readings.into_iter().next(),
        _ => return None,
    };
    let plan = Say::new(Act::AskWh(Wh::Where), predicate)
        .agent(Np::Addressee).place(Np::Asked).plan();
    Some(Reading { utt: plan.utt, confidence: 90, certainty: plan.certainty })
}

pub use crate::turn_parts::DirectQuestion;

/// A truth question keeps its proposition in the frame and never becomes an assertion at hearing.
pub fn truth_question(turns: &crate::plan::TurnReadings, text: &str) -> Option<super::Analysis> {
    if !super::turns::asks_truth(text) {
        return None;
    }
    let reading = turns.only().and_then(|turn| {
        let [mv] = turn.moves.as_slice() else { return None };
        if mv.meaning.act != crate::mcl::Act::AskIf || !mv.slots.is_empty() || turn.confidence < 50 {
            return None;
        }
        let plan = plan_of_message(&mv.meaning, super::Register::Plain)?;
        Some(Reading { utt: plan.utt, confidence: turn.confidence, certainty: plan.certainty })
    });
    Some(reading.map_or_else(super::moves::fragment, super::Analysis::from_reading))
}

/// Admits only a whole, unambiguous reading of a migrated direct question.
pub fn direct_question(
    language: &dyn crate::plan::LanguagePort, text: &str, context: &crate::mcl::Context,
) -> Option<DirectQuestion> {
    let result = language.read_direct(text, context);
    let [candidate] = result.candidates.as_slice() else { return None };
    let start = text.len() - text.trim_start().len();
    if !result.gaps.is_empty() || candidate.source != (start..text.trim_end().len())
        || candidate.confidence < 50 || candidate.confidence > 100
        || candidate.meaning.validate().is_err()
    {
        return None;
    }
    let meaning = super::graph::defaults::fill(candidate.meaning.canonical());
    bind_direct_question(&meaning, candidate.confidence)
        .or_else(|| plain_direct_question(&meaning, candidate.confidence))
}

/// A question of the families of events (`questions.rs`) as the reading of a line no older reader gave a clear
/// meaning. The message is kept whole in the reading; the older content beside it is what the plan can carry.
/// None when the line is no such question, may be two of them, or has a phrase the message cannot say ("alongside
/// John"): an answer that passes over it would answer another question.
pub fn family_question(text: &str) -> Option<super::Analysis> {
    let mut found = super::questions::read(text);
    if found.len() != 1 || !found[0].unsaid.is_empty() {
        return None;
    }
    let meaning = found.remove(0).message;
    let plan = adapt::mcl_to_plan(&meaning).0;
    let act = plan.as_ref().map_or_else(|| match meaning.act {
        crate::mcl::Act::AskIf => super::Act::AskIf,
        _ => super::Act::AskWh(super::Wh::What),
    }, |plan| plan.utt.act);
    let root = meaning.nodes.iter().find_map(|node| match node {
        crate::mcl::Node::Ev { concept, .. } => crate::concepts::from_mcl(*concept),
        _ => None,
    });
    let mut content = plan.and_then(|plan| plan.utt.content).unwrap_or_else(|| super::Content::new(root.unwrap_or(super::Concept::Do)));
    content.frame
        .get_or_insert(super::Frame { tense: None, aspect: None, modality: crate::mcl::Modality::None, act: None, message: None })
        .message = Some(Box::new(meaning));
    let reading = Reading {
        utt: super::Utterance { act, content: Some(content), cue: None },
        confidence: 80,
        certainty: super::Certainty::Sure,
    };
    Some(super::Analysis::from_reading(reading))
}

pub(super) fn plain_direct_question(meaning: &Message, confidence: u8) -> Option<DirectQuestion> {
    if !matches!(meaning.act, crate::mcl::Act::AskIf | crate::mcl::Act::AskWh) {
        return None;
    }
    let (plan, lost) = adapt::mcl_to_plan(meaning);
    let plan = plan?;
    let reading = Reading { utt: plan.utt, certainty: plan.certainty, confidence };
    if !lost.0.is_empty() || reading.utt.content.is_none() || heard(&reading).0.canonical() != *meaning {
        return None;
    }
    Some(DirectQuestion { analysis: super::Analysis::from_reading(reading), form: None })
}

fn bind_direct_question(meaning: &Message, confidence: u8) -> Option<DirectQuestion> {
    use super::dialogue::{Form, Goods, Route};
    use crate::mcl::{Ent, Node, Role};
    for (act, name) in [(super::Act::Greet, "greet"), (super::Act::Thank, "thank"), (super::Act::Farewell, "farewell")] {
        let mut analysis = super::moves::courtesy(act);
        let Some(reading) = analysis.readings.first_mut() else { continue };
        if heard(reading).0.canonical() == *meaning {
            reading.confidence = confidence;
            return Some(DirectQuestion { analysis, form: Some((name.to_owned(), Form::Courtesy(act))) });
        }
    }
    let age = [("i", "am"), ("you", "are")].into_iter().find_map(|(subject, copula)| {
        let mut reading = age_query(subject, copula)?;
        if heard(&reading).0.canonical() != *meaning {
            return None;
        }
        reading.confidence = confidence;
        Some(DirectQuestion { analysis: super::Analysis::from_reading(reading), form: None })
    });
    if age.is_some() {
        return age;
    }
    let mut occupation = occupation_query("you")?;
    if heard(&occupation).0.canonical() == *meaning {
        occupation.confidence = confidence;
        return Some(DirectQuestion { analysis: super::Analysis::from_reading(occupation), form: None });
    }
    for relation in ["family", "child"] {
        let mut reading = kinship_query("you", relation)?;
        if heard(&reading).0.canonical() == *meaning {
            reading.confidence = confidence;
            return Some(DirectQuestion { analysis: super::Analysis::from_reading(reading), form: None });
        }
    }
    for verb in ["work", "live", "sleep"] {
        let mut reading = personal_place_query(verb)?;
        if heard(&reading).0.canonical() == *meaning {
            reading.confidence = confidence;
            return Some(DirectQuestion { analysis: super::Analysis::from_reading(reading), form: None });
        }
    }
    let mut previous = super::moves::previous_words();
    if let Some(reading) = previous.readings.first_mut() {
        if heard(reading).0.canonical() == *meaning {
            reading.confidence = confidence;
            return Some(DirectQuestion {
                analysis: previous,
                form: Some(("report-answer".to_owned(), Form::ReportAnswer)),
            });
        }
    }
    let Node::Ev { concept: event, roles, .. } = meaning.nodes.first()? else { return None };
    let (_, theme) = roles.iter().find(|(role, _)| *role == Role::Theme)?;
    let Node::En(Ent::Desc { concept, .. }) = meaning.nodes.get(usize::from(theme.0))? else { return None };
    use crate::mcl::legend::{self, Class};
    let class = legend::get(*concept)?.class;
    if matches!(class, Class::Thing | Class::Material | Class::Animal) {
        let (label, action) = match (legend::name_of(*event), meaning.act) {
            ("Have", crate::mcl::Act::AskIf) => ("stock-available", Goods::Available),
            ("Have", crate::mcl::Act::AskWh) => ("stock-count", Goods::Stock),
            ("Cost", crate::mcl::Act::AskWh) => ("ask-price", Goods::Price),
            _ => return None,
        };
        let item = crate::concepts::from_mcl(*concept)?;
        let mut reading = super::moves::goods(action, item, None, None).readings.into_iter().next()?;
        if heard(&reading).0.canonical() != *meaning {
            return None;
        }
        reading.confidence = confidence;
        return Some(DirectQuestion { analysis: super::Analysis::from_reading(reading),
            form: Some((label.into(), Form::Goods { action, item: Some(item), count: None })) });
    }
    if class != Class::Place {
        return None;
    }
    let destination = crate::concepts::from_mcl(*concept)?;
    let query = Route::Location;
    let mut reading = super::moves::route(query, destination).readings.into_iter().next()?;
    if heard(&reading).0.canonical() != *meaning {
        return None;
    }
    reading.confidence = confidence;
    Some(DirectQuestion { analysis: super::Analysis::from_reading(reading),
        form: Some(("locate-place".into(), Form::Route { query, destination: Some(destination) })) })
}

/// A bare first-person assertion of age, without a time or qualification.
pub(super) fn stated_age(clause: &super::Content) -> Option<u8> {
    use super::{Arg, Concept, Det, Time};

    if clause.pred != Concept::Have || clause.agent != Arg::Speaker || clause.neg
        || clause.ongoing || clause.reason.is_some() || clause.link.is_some()
        || clause.coins.is_some() || clause.quality.is_some()
        || clause.patient != Arg::None || clause.place != Arg::None
        || clause.owner != Arg::None || clause.source != Arg::None
        || !matches!(clause.time, Time::None | Time::Now)
        || !matches!(clause.thing, Arg::Thing { concept: Concept::Year, det: Det::Bare, referent: None })
        || clause.frame.as_ref().is_some_and(|frame|
            frame.tense.is_some_and(|tense| tense != crate::mcl::Tense::Now)
                || frame.modality != crate::mcl::Modality::None)
    {
        return None;
    }
    u8::try_from(clause.qty?).ok()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    #[test]
    fn both_age_wordings_carry_the_same_measure() {
        use crate::english::{Engine, LanguageContext, LanguageEngine, Register};
        let cx = LanguageContext::everything();
        let short = super::age_plan(47, true, Register::Plain);
        let long = super::age_plan(47, false, Register::Plain);
        let (meaning, loss) = super::said(&short);
        assert!(loss.0.is_empty());
        assert!(meaning.names.is_empty() && meaning.validate().is_ok());
        assert_eq!(super::said(&long).0, meaning);
        assert!(meaning.spell().contains("Year"));
        assert_eq!(Engine.realize(&short, &cx).text, "I am 47.");
        assert_eq!(Engine.realize(&long, &cx).text, "I am 47 years old.");
    }

    #[test]
    fn ordinary_port_questions_round_trip_without_an_english_surface() {
        use super::{direct_question, heard};
        use crate::english::{say::{Np, Say}, Act, Concept, Reading};
        use crate::mcl::{Context, Manner, Message};
        use crate::plan::{Candidate, LanguagePort, Readings, Wording};

        struct Alternate(Candidate);
        impl LanguagePort for Alternate {
            fn read(&self, _: &str, _: &Context) -> Readings {
                Readings { candidates: vec![self.0.clone()], gaps: Vec::new() }
            }
            fn word(&self, _: &Message, _: &Context, _: Manner) -> Option<Wording> {
                None
            }
        }

        let plan = Say::new(Act::AskIf, Concept::Like)
            .agent(Np::Addressee).thing(Np::Bare(Concept::Bread)).plan();
        let meaning = heard(&Reading { utt: plan.utt, certainty: plan.certainty, confidence: 90 }).0.canonical();
        let surface = "  Ena kora? ";
        let context = Context::default();
        let mut adapter = Alternate(Candidate { source: 2..11, meaning: meaning.clone(), confidence: 76 });
        let chosen = direct_question(&adapter, surface, &context).unwrap();
        assert!(chosen.form.is_none());
        assert_eq!(chosen.analysis.readings[0].confidence, 76);
        assert_eq!(heard(&chosen.analysis.readings[0]).0.canonical(), meaning);

        adapter.0.source.end -= 1;
        assert!(direct_question(&adapter, surface, &context).is_none());
        adapter.0.source.end += 1;
        adapter.0.meaning.act = crate::mcl::Act::Request;
        assert!(direct_question(&adapter, surface, &context).is_none());
    }

    #[test]
    fn projected_question_helpers_preserve_the_standalone_readings() {
        use crate::english::{Engine, LanguageContext, LanguageEngine};

        let cases = [
            (
                "Do you sell bread?", super::sell_query(crate::english::Concept::Bread), &[][..],
                "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Sell agent:n1 theme:n2 t:now | n1 En addressee | n2 En D Bread",
            ),
            (
                "Is it late?", super::late_query(), &["pronoun"][..],
                "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En unknown | n2 En D Late",
            ),
            (
                "Who are you?", super::who_are_you_query(), &[][..],
                "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En asked | n2 En addressee",
            ),
        ];
        for (line, reading, expected_loss, expected) in cases {
            let standalone = Engine.analyze(line, &LanguageContext::everything());
            assert_eq!(standalone.readings, [reading.clone()], "{line}");
            let (meaning, lost) = super::heard(&reading);
            assert_eq!(lost.0, expected_loss, "{line}");
            assert_eq!(meaning, crate::mcl::Message::parse(expected).unwrap());
        }
    }

    #[test]
    fn a_group_preserves_both_names_and_rejects_mixed_or_oversized_answers() {
        use super::asserted_together;
        use crate::english::{Act, Certainty, Concept, lead, say::{Np, Say}};
        use crate::mcl::{Ent, Node, Op};
        let lives = |name: &str| Say::new(Act::Assert, Concept::Live).agent(Np::Name(name.into())).place(Np::The(Concept::Town));
        let a = lives("Wina");
        let b = lives("Alta");
        let m = asserted_together(&[a.plan(), b.plan()]).unwrap();
        let quoted = lead::report_plan(&m).unwrap();
        let (report, _) = super::said(&quoted);
        assert!(report.validate().is_ok());
        assert!(matches!(report.nodes.first(), Some(Node::Op { op: Op::Says, .. })));
        let mut names: Vec<_> = report.nodes.iter().filter_map(|n| match n {
            Node::En(Ent::Name(k)) => Some(report.names[*k as usize].as_str()),
            _ => None,
        }).collect();
        names.sort();
        assert_eq!(names, ["Alta", "Wina"]);
        let pair = a.clone().link(Op::And, vec![b.clone()], None).plan();
        let repeated = asserted_together(&[pair.clone(), pair.clone(), pair.clone(), pair]).unwrap();
        assert_eq!(repeated.names.len(), 2);
        let mut one = a.message();
        let mut other = b.message();
        one.speaker = Ent::Name(0);
        other.speaker = Ent::Name(0);
        assert!(one.validate().is_ok() && other.validate().is_ok());
        assert!(crate::english::frame::conjoin(vec![one.clone(), other.clone()]).is_none());
        other.names.push("Wina".into());
        other.speaker = Ent::Name(1);
        assert!(crate::english::frame::conjoin(vec![one, other]).is_some());
        assert!(asserted_together(&[a.plan(), Say::bare(Act::Greet).plan()]).is_none());
        assert!(asserted_together(&[a.plan(), b.clone().certainty(Certainty::Think).plan()]).is_none());
        let group = a.link(Op::And, vec![b, lives("Yora"), lives("Bedre")], None);
        let fifth = lives("Kana");
        assert_eq!(group.message().names.len(), 4);
        assert!(asserted_together(&[group.plan(), fifth.plan()]).is_none());
        assert!(asserted_together(&[group.plan(), group.plan(), group.plan()]).is_none());
    }

    fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut es: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        es.sort();
        for p in es {
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|e| e == "rs") {
                out.push(p);
            }
        }
    }

    #[test]
    fn no_crate_outside_lingua_names_the_adapters() {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut files = Vec::new();
        walk(&crates, &mut files);
        let lingua = Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize().unwrap();
        let mut found = Vec::new();
        for f in files {
            if f.canonicalize().is_ok_and(|c| c.starts_with(&lingua)) {
                continue;
            }
            let text = std::fs::read_to_string(&f).unwrap_or_default();
            if text.contains("adapt::") || text.contains("english::adapt") {
                found.push(f.display().to_string());
            }
        }
        assert!(found.is_empty(), "callers of the adapters outside lingua: {found:?}");
    }
}

