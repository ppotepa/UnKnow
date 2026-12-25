//! The four non-answers, one constructor each. The caller sets the basis: `Inferred("nothing-held")` where nothing is
//! held (the certainty says it otherwise), `Inferred("telling")` for not told, `Inferred("word")` for a word not
//! understood, none for a line not followed.

use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Register};
use lingua::response::Response;
use lingua::say::{Arg, Np, Say};
use lingua::speech_plan::{Analysis, Content, LanguageContext, SpeechPlan};
use lingua::mcl::{Ent, Message, Node, Role};

use kernel::PersonId;

use super::Said;
use crate::speech::Ground;

/// "I don't know.", with the question said back where the language carries it.
pub(crate) fn not_known(question: Option<Say>, reg: Register) -> SpeechPlan {
    question.and_then(|q| q.register(reg).not_known()).filter(reads_back)
        .unwrap_or_else(|| Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(reg).said())
}

/// Who and what a clause is about: its event, whether it is denied, and what fills each role. None for a message whose
/// root is no event (a question said back with its question word).
fn gist(m: &Message) -> Option<(lingua::mcl::Concept, bool, Vec<(Role, &Node)>)> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let mut filled: Vec<(Role, &Node)> = roles
        .iter()
        .filter(|(role, _)| !matches!(role, Role::Time))
        .filter_map(|(role, id)| Some((if *role == Role::Patient { Role::Theme } else { *role }, m.nodes.get(usize::from(id.0))?)))
        .collect();
    let mut concept = *concept;
    // "Yora is afraid of the boar" is read as the boar frightening Yora: one thing said.
    let afraid = |n: &Node| matches!(n, Node::En(Ent::Desc { concept, .. }) if lingua::mcl::legend::name_of(*concept) == "Afraid");
    if lingua::mcl::legend::name_of(concept) == "Feel" && filled.iter().any(|(r, n)| *r == Role::Quality && afraid(n)) && filled.iter().any(|(r, _)| *r == Role::Theme) {
        concept = lingua::mcl::legend::concept("Frighten")?;
        filled.retain(|(r, _)| *r != Role::Quality);
        for (role, _) in &mut filled {
            *role = match *role {
                Role::Agent => Role::Theme,
                Role::Theme => Role::Agent,
                other => other,
            };
        }
    }
    filled.sort_by_key(|(role, _)| *role as u8);
    Some((concept, attrs.negative, filled))
}

/// Whether the words of a doubt ("I don't know if ...") read back as what they are meant to say. A clause the language
/// has no words for comes out as another sentence, and the bare "I don't know." is said instead.
fn reads_back(plan: &SpeechPlan) -> bool {
    let tongue = crate::speech::default_tongue();
    let meant = tongue.said(plan).0;
    let Some(want) = gist(&meant) else { return true };
    let cx = LanguageContext::everything();
    let text = tongue.realize(plan, &cx).text;
    let same = |line: &str| tongue.analyze(line, &cx).readings.first().is_some_and(|r| gist(&tongue.heard(r).0).as_ref() == Some(&want));
    // The reader does not follow every clause under "if": the clause then has to read back by itself.
    same(&text) || text.split_once(" if ").is_some_and(|(_, clause)| {
        let mut letters = clause.chars();
        letters.next().is_some_and(|first| same(&first.to_uppercase().chain(letters).collect::<String>()))
    })
}

/// The question of a line as it is said back under "I don't know", keeping its own open role. The flat content of "Who is
/// the miller?" holds the one asked about as the doer and the open word as the thing: in the clause it is the other way,
/// and said back as it stands it would ask how the miller is.
pub(crate) fn asked_back_as_it_stands(act: Act, c: &Content) -> Say {
    let said = Say::of_content(act, c);
    match &c.agent {
        Arg::Thing { concept, .. } if matches!(act, Act::AskWh(Wh::Who | Wh::What)) && c.pred == Concept::Be && c.thing == Arg::Asked => said.agent(Np::Asked).thing(Np::The(*concept)),
        _ => said,
    }
}

/// "I don't know who hurt Kana.": the question under a not-knowing. An event the flat content has no word for is said back
/// from the message of the question, which keeps it.
pub(crate) fn question_not_known(act: Act, c: &Content) -> Option<SpeechPlan> {
    // A part that was not read is never worded back.
    if c.frame.as_ref().and_then(|f| f.message.as_deref()).is_some_and(has_unread_part) {
        return Some(not_known(None, Register::Plain));
    }
    let exact = c.frame.as_ref().and_then(|f| f.message.as_deref()).filter(|m| c.pred == Concept::Do
        && matches!(m.nodes.first(), Some(lingua::mcl::Node::Ev { concept, .. }) if lingua::mcl::legend::name_of(*concept) != "Do"));
    match (act, exact) {
        (Act::AskWh(wh), Some(m)) => lingua::say::not_known_message(m.clone(), wh, Register::Plain),
        _ => asked_back_as_it_stands(act, c).not_known(),
    }
    .filter(reads_back)
}

/// The confidence under which a question is not said back.
const SURE: u8 = 90;

/// "I don't know." says the question back only when the reading is sure: after a line read with less, or with a part it
/// could not read, the bare words stand. None where `plan` stands as it is.
pub(crate) fn bare_when_unsure(plan: &SpeechPlan, heard: &Analysis) -> Option<SpeechPlan> {
    let says_back = plan.utt.act == Act::Assert && plan.certainty == Certainty::DontKnow && plan.utt.content.is_some();
    let first = heard.readings.first().filter(|r| matches!(r.utt.act, Act::AskIf | Act::AskWh(_)))?;
    (says_back && (first.confidence < SURE || heard.unsupported.is_some() || !reads_back(plan))).then(|| not_known(None, plan.register))
}

/// Whether the event asked of has a participant the line left unread, or only "something".
fn has_unread_part(m: &Message) -> bool {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return false };
    roles.iter().filter(|(role, _)| !matches!(role, Role::Time | Role::Place)).any(|(_, id)| match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(Ent::Unknown)) => true,
        Some(Node::En(Ent::Desc { concept, qualities, of: None, .. })) => qualities.is_empty() && lingua::mcl::legend::name_of(*concept) == "Thing",
        _ => false,
    })
}

/// "I would rather not say.", with why.
pub(crate) fn not_told(me: PersonId, asker: PersonId, g: &Ground) -> SpeechPlan {
    // Always worded politely, whatever the manner of the speaker.
    Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).because(crate::answers::own::why_not(me, asker, g)).register(Register::Polite).said()
}

/// Whether a plan is a refusal to tell, whatever reason it gives.
pub(crate) fn is_not_told(plan: &SpeechPlan) -> bool {
    plan.utt.act == Act::Refuse && plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Say)
}

/// "What do you mean, X?"
pub(crate) fn word_unknown() -> SpeechPlan {
    Say::new(Act::Clarify, Concept::Be).thing(Np::Asked).plan()
}

/// "Do you mean, ...?" where a nearest line is known, else that the line was not followed.
pub(crate) fn not_followed(nearest: Option<String>, reg: Register) -> SpeechPlan {
    // "What?" alone is no reply: a curt speaker says the plain question.
    let reg = if reg == Register::Curt { Register::Plain } else { reg };
    match nearest {
        Some(line) => Response::Means(line).plan(reg),
        None => Say::bare(Act::Clarify).register(reg).plan(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curt_speaker_still_asks() {
        assert_eq!(not_followed(None, Register::Curt).register, Register::Plain);
    }

    #[test]
    fn a_question_is_said_back_only_after_a_sure_reading() {
        use lingua::speech_plan::{LanguageContext, Reading};
        let back = Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Smith)).certainty(Certainty::DontKnow).said();
        let mut heard = crate::speech::default_tongue().analyze("Where is the smith?", &LanguageContext::everything());
        let first: &mut Reading = heard.readings.first_mut().expect("read");
        first.confidence = 100;
        assert_eq!(bare_when_unsure(&back, &heard), None);
        heard.readings[0].confidence = SURE - 1;
        assert_eq!(bare_when_unsure(&back, &heard), Some(not_known(None, back.register)));
        heard.readings[0].confidence = 100;
        heard.unsupported = Some((0, 5));
        assert_eq!(bare_when_unsure(&back, &heard), Some(not_known(None, back.register)));
    }

    #[test]
    fn a_question_the_words_cannot_carry_gives_the_bare_not_knowing() {
        use lingua::speech_plan::LanguageContext;
        let tongue = crate::speech::default_tongue();
        let cx = LanguageContext::everything();
        let heard = tongue.analyze("Are you afraid of the boar?", &cx);
        let doubt = |src: &str| tongue.plan_of(&Message::parse(src).expect("a message"), Register::Plain).expect("a plan");
        let lost = doubt("mcl1 Assert sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Frighten agent:n1 patient:n2 t:now | n1 En D Boar given | n2 En addressee");
        let bare = bare_when_unsure(&lost, &heard).unwrap_or_else(|| lost.clone());
        let text = tongue.realize(&bare, &cx).text;
        assert!(!text.contains("does"), "{text}");
        // a feeling about someone has its subordinate form
        let felt = doubt("mcl1 Assert sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Feel agent:n1 quality:n2 patient:n3 t:now a:state | n1 En name:0 | n2 En D Afraid | n3 En D Boar given | names Yora");
        assert_eq!(tongue.realize(&felt, &cx).text, "I don't know if Yora is afraid of the boar.");
        assert!(reads_back(&felt));
    }
}
