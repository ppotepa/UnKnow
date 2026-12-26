//! What the asker told this resident, given back; thanks, forgiveness and the resident's own state.

use super::*;

/// "You are welcome": the answer to thanks, warmer or shorter by the register.
pub(in crate::reply) fn welcome(reg: Register) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::HelpV).agent(Np::Speaker).patient(Np::Addressee).register(reg).plan()
}

/// "No harm done": the answer to an apology.
pub(in crate::reply) fn forgive(reg: Register) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::Be).agent(Np::Dummy).quality(lingua::marks::Quality::Fine).register(reg).plan()
}

/// How `me` is, said from what is true of them now: an empty stomach first, then the late hour,
/// then a troubled mind; else well.
/// The fact of `kind` the asker told and that is held (5 per cent or more), the newest.
/// A state ("I am tired") is never answered from here: it lapses after a day (decision 307) and these answers have no clock.
pub(in crate::reply) fn held(facts: &[crate::player_facts::Fact], kind: crate::player_facts::Kind) -> Option<&crate::player_facts::Fact> {
    if kind == crate::player_facts::Kind::State {
        return None;
    }
    facts.iter().filter(|f| f.said.kind == kind && f.percent >= 5).max_by_key(|f| f.acquired)
}

/// How sure a told thing is said: one held under 30 per cent is a guess.
fn doubt(f: &crate::player_facts::Fact) -> Certainty {
    if f.percent >= 30 { Certainty::Sure } else { Certainty::Guess }
}

/// "I don't know your name.": the not-knowing of a thing the asker has not told, naming it.
pub(in crate::reply) fn not_told(slot: Concept, reg: Register) -> SpeechPlan {
    let say = Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::Det(slot, lingua::marks::Det::Your, None)).no();
    answers::Said::said(say.register(direct(reg)))
}

/// "I don't know what you killed.", "I don't know where you sold the bread.", "I don't know if you met Jola.": a deed
/// asked of that nothing held answers, the not-knowing naming the slot that was asked. `thing` is what the question
/// says the deed was done to, with the role it has there. A question the language cannot say back is "I don't know.".
pub(in crate::reply) fn not_done(deed: Concept, act: Act, asked: Option<lingua::mcl::Role>, thing: Option<(lingua::mcl::Role, Concept)>, reg: Register) -> SpeechPlan {
    let say = |act| Say::new(act, deed).agent(Np::Addressee);
    let done_to = |s: Say| match thing {
        Some((lingua::mcl::Role::Patient, c)) => s.patient(Np::The(c)),
        Some((_, c)) => s.thing(Np::The(c)),
        None => s,
    };
    let question = match (act, asked) {
        (Act::AskIf, _) => done_to(say(Act::AskIf)),
        (_, Some(lingua::mcl::Role::Place)) => done_to(say(Act::AskWh(Wh::Where))).place(Np::Asked),
        _ => say(Act::AskWh(Wh::What)).thing(Np::Asked),
    };
    question.verb_group(Some(lingua::mcl::Tense::Past), None, lingua::mcl::Modality::None).register(direct(reg))
        .not_known().unwrap_or_else(|| plan(Act::Assert, None, Certainty::DontKnow, reg))
}

/// "Your name is Ada.", from the name the asker told; "I don't know." when none was told.
pub(in crate::reply) fn told_name(facts: &[crate::player_facts::Fact], reg: Register, dk: impl Fn(Register) -> SpeechPlan) -> SpeechPlan {
    match held(facts, crate::player_facts::Kind::Name) {
        Some(f) => answers::Said::said(Say::new(Act::Assert, Concept::Name).owner(Np::Addressee).thing(Np::Name(f.said.text.clone())).certainty(doubt(f)).register(direct(reg))),
        None => dk(reg),
    }
}

/// "You are a cook.", from the trade the asker told, or the clause they told of their work said back ("You bake
/// bread."); "I don't know." when none was told.
pub(in crate::reply) fn told_trade(facts: &[crate::player_facts::Fact], reg: Register, dk: impl Fn(Register) -> SpeechPlan) -> SpeechPlan {
    let Some(f) = held(facts, crate::player_facts::Kind::Trade) else { return dk(reg) };
    match f.said.concept {
        Some(trade) => answers::Said::said(Say::new(Act::Assert, Concept::Be).agent(Np::Addressee).thing(Np::A(trade)).certainty(doubt(f)).register(direct(reg))),
        None => crate::player_facts::said_back(&f.said, direct(reg)).unwrap_or_else(|| dk(reg)),
    }
}

/// "You come from Varn." or "You come from a town.", from the place the asker told as home; "I don't know." when none
/// was told, or the last one told was not taken in.
pub(in crate::reply) fn told_origin(facts: &[crate::player_facts::Fact], reg: Register, dk: impl Fn(Register) -> SpeechPlan) -> SpeechPlan {
    let last = facts.iter().filter(|f| crate::player_facts::of_origin(f) && f.percent >= 5).max_by_key(|f| f.acquired);
    // A kind of place with its description is kept as the clause told of it, and said back as told.
    // A way come by that names no place ("I've come a long way.") would be said back as "You come.".
    let placed = last.filter(|f| crate::player_facts::clause_message(&f.said).is_none_or(|m| m.nodes.iter().any(|n| {
        matches!(n, lingua::mcl::Node::Ev { roles, .. } if roles.iter().any(|(r, _)| matches!(r, lingua::mcl::Role::Source | lingua::mcl::Role::Place)))
    })));
    // "I live at the inn." is a home, not where one comes from
    if let Some(home) = last.filter(|f| f.said.pred == Some(Concept::Live)).and_then(|f| crate::player_facts::origin_np(&f.said)) {
        return answers::Said::said(Say::new(Act::Assert, Concept::Live).agent(Np::Addressee).place(home).register(direct(reg)));
    }
    if let Some(back) = placed.and_then(|f| crate::player_facts::said_back(&f.said, direct(reg))) {
        return back;
    }
    // "I am not from here." and "I am new here." name no place: what was told of it is that they are new.
    if last.is_none() && held(facts, crate::player_facts::Kind::Arrival).is_some() {
        return answers::Said::said(Say::new(Act::Assert, Concept::Be).agent(Np::Addressee).quality(lingua::marks::Quality::New).register(direct(reg)));
    }
    let place = last.and_then(|f| crate::player_facts::origin_np(&f.said));
    // where one lives is told with its own event, not as an origin
    let said = place.and_then(|place| match last.and_then(|f| f.said.pred) {
        Some(Concept::Live) => Some(Say::new(Act::Assert, Concept::Live).agent(Np::Addressee).place(place).message()),
        _ => crate::player_facts::coming_from(Np::Addressee, place),
    });
    let plan = said.and_then(|m| crate::speech::default_tongue().plan_of(&m, direct(reg))).map(|mut plan| {
        if let Some(f) = last {
            plan.certainty = doubt(f);
        }
        plan
    });
    plan.unwrap_or_else(|| dk(reg))
}

/// "You want bread.", from the aim of the purpose the asker told (held in `concept`); "I don't know." when none was told.
pub(in crate::reply) fn told_purpose(facts: &[crate::player_facts::Fact], reg: Register, dk: impl Fn(Register) -> SpeechPlan) -> SpeechPlan {
    match held(facts, crate::player_facts::Kind::Purpose).and_then(|f| f.said.concept) {
        Some(aim) => answers::Said::said(Say::new(Act::Assert, Concept::Want).agent(Np::Addressee).thing(Np::Bare(aim)).register(direct(reg))),
        None => dk(reg),
    }
}

/// "You are 30 years old.", from the age the asker told (its digits in `text`); "I don't know." when none was told.
pub(in crate::reply) fn told_age(facts: &[crate::player_facts::Fact], reg: Register, dk: impl Fn(Register) -> SpeechPlan) -> SpeechPlan {
    match held(facts, crate::player_facts::Kind::Age) {
        Some(f) => answers::Said::said(Say::new(Act::Assert, Concept::Be).agent(Np::Addressee).thing(Np::Name(format!("{} years old", f.said.text))).register(direct(reg))),
        None => dk(reg),
    }
}

/// The name a line gives of its speaker ("My name is Anna.", "I am Anna."), checked as `speech::helpers::given_name` does.
pub(in crate::reply) fn given_name_of(r: &Reading) -> Option<String> {
    let c = r.utt.content.as_ref().filter(|c| r.utt.act == Act::Assert && c.pred == Concept::Name && c.owner == Arg::Speaker)?;
    let Arg::Name(n) = &c.thing else { return None };
    let n = n.trim();
    let ok = !n.is_empty() && n.chars().count() <= 24 && n.chars().all(|ch| ch.is_alphabetic() || matches!(ch, '\'' | '-' | ' '));
    ok.then(|| n.to_string())
}

pub(in crate::reply) fn how_i_am(me: PersonId, g: &Ground, now: GameTime, reg: Register) -> SpeechPlan {
    use crate::answers::wellbeing::{self, Level};
    let reg = direct(reg);
    let want = |c: Concept| Say::new(Act::Assert, Concept::Want).agent(Np::Speaker).thing(Np::Bare(c)).register(reg).plan();
    if wellbeing::hunger(me, g) == Level::Hungry {
        want(Concept::Eat)
    } else if wellbeing::rest(me, g, now) == Level::Pressing {
        want(Concept::Sleep)
    } else if g.sim.tension(me).anxiety.0 >= 32_768 {
        Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::Bare(Concept::Help)).register(reg).plan()
    } else {
        let quality = if reg == Register::Curt { lingua::marks::Quality::Fine } else { lingua::marks::Quality::Well };
        Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(quality).register(reg).plan()
    }
}

/// The concept of a person's trade, when the language has a word for it.
pub(in crate::reply) fn trade_concept(trade: &str) -> Option<Concept> {
    Some(match trade {
        "smith" => Concept::Smith,
        "farmer" => Concept::Farmer,
        "carpenter" => Concept::Builder,
        "cook" => Concept::Cook,
        "warden" => Concept::Guard,
        "keeper" => Concept::Trader,
        _ => return None,
    })
}
