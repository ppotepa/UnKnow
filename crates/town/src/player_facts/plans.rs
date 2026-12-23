use super::{state_quality, Kind, Said};
use lingua::say::{Np, Say};
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Det, Quality};
use lingua::say::Arg;
use lingua::speech_plan::SpeechPlan;
use lingua::mcl::Modality;

/// The noun group of a person the line is about; `None` when `who` names no one, since a clause about "someone" would
/// assert a fact of nobody.
fn who_np(who: &Arg) -> Option<Np> {
    Some(match who {
        Arg::Speaker => Np::Speaker,
        Arg::Addressee => Np::Addressee,
        Arg::Name(n) => Np::Name(n.clone()),
        Arg::Thing { concept, det, referent } => Np::Det(*concept, *det, *referent),
        _ => return None,
    })
}

/// A fact as a clause about `who`: "you are a smith", "Ada needs work", "your home is Oakfield", said as
/// heard. `to_them` says the one spoken to is the one it is about. Made with `Say` (6L5: the line has its own message).
/// `None` when the fact cannot be said as it was held: no one is named as its subject, or a kin fact names the person the
/// speaker is kin to ("I am Mira's brother"), which "has a brother" would turn the other way round.
pub fn heard_plan(f: &Said, who: &Arg, to_them: bool) -> Option<SpeechPlan> {
    let who = who_np(who)?;
    let said = |event: Concept| Say::new(Act::Assert, event).certainty(Certainty::Heard);
    let s = match f.kind {
        Kind::Name => said(Concept::Name).owner(who).thing(Np::Name(f.text.clone())),
        Kind::Origin => said(Concept::Be).agent(Np::Det(Concept::Home, if to_them { Det::Your } else { Det::His }, None)).owner(who).thing(super::origin_np(f)?),
        Kind::Trade => said(Concept::Be).agent(who).thing(Np::A(f.concept?)),
        Kind::Need => said(Concept::Need).agent(who).thing(Np::Bare(f.concept?)),
        Kind::Promise => said(f.pred?).agent(who).thing(Np::Bare(f.concept?)).time(f.time.clone()),
        Kind::Arrival => said(Concept::Be).agent(who).quality(Quality::New),
        Kind::State => said(Concept::Be).agent(who).quality(state_quality(&f.text)?),
        Kind::Purpose => said(Concept::Look).agent(who).thing(match f.concept {
            Some(c) => Np::Bare(c),
            None => Np::Name(f.text.clone()),
        }),
        Kind::Kin if !f.text.is_empty() => return None,
        Kind::Kin => said(Concept::Have).agent(who).thing(Np::A(f.concept?)),
        Kind::Friend => said(Concept::Know).agent(who).patient(Np::Name(f.text.clone())),
        // As `age_plan` words the speaker's years: "has 47 years", with the number.
        Kind::Age => said(Concept::Have).agent(who).thing(Np::Bare(Concept::Year)).qty(f.text.parse().ok()?),
        Kind::Skill => said(f.pred?).agent(who).verb_group(None, None, Modality::Can),
        Kind::Plan => said(f.pred?).agent(who).time(f.time.clone()),
        // a deed is passed on as a held claim, not as a fact of the visitor
        Kind::Deed | Kind::About => return None,
        Kind::Like => said(Concept::Like).agent(who).thing(Np::Bare(f.concept?)).negated(f.text == "not"),
    };
    Some(s.plan())
}

/// The open question for a kind: "What do you do?", "Where do you live?", "What do you need?", "What are you
/// looking for?", "How old are you?".
pub fn question_plan(kind: Kind) -> Option<SpeechPlan> {
    if kind == Kind::Age {
        return Some(Say::new(Act::AskWh(Wh::HowMany), Concept::Have).agent(Np::Addressee).thing(Np::Bare(Concept::Year)).plan());
    }
    let (pred, wh) = match kind {
        Kind::Trade => (Concept::Do, Wh::What),
        Kind::Origin => (Concept::Live, Wh::Where),
        Kind::Need => (Concept::Need, Wh::What),
        // "Why did you come?" is not built: the wording has no role for a why-question (`fix_question`).
        Kind::Purpose => (Concept::Look, Wh::What),
        _ => return None,
    };
    let s = Say::new(Act::AskWh(wh), pred).agent(Np::Addressee);
    Some(match kind {
        Kind::Origin => s.place(Np::Asked),
        _ => s.thing(Np::Asked),
    }
    .plan())
}
