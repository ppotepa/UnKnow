//! "Do you like the smith?": a trade asked after names the person of it whom the resident knows best, and the answer is
//! what the resident thinks of that person, by the code that answers for a name (`people::reply_with`).
use super::Ask;
use crate::answers::people;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::say::Arg;
use lingua::speech_plan::{Content, SpeechPlan};

/// The person of the trade `c` the resident has met, the best known first (the bar of `people::best_known_of`: some
/// familiarity); none when it knows nobody of it.
fn known_of(a: &Ask, c: Concept) -> Option<String> {
    let world = a.g.sim.world();
    world
        .people
        .iter()
        .filter(|p| p.id != a.me && p.id != a.asker && crate::concepts::eng_of_trade(&p.trade) == Some(c))
        .map(|p| (a.g.soc.minds.relation(a.me, p.id).familiarity, std::cmp::Reverse(p.id), &p.name))
        .filter(|(f, ..)| *f > 0)
        .max_by_key(|(f, r, _)| (*f, *r))
        .map(|(.., name)| name.clone())
}

/// The resident's opinion of the person it knows of the trade `c`, or none when it knows nobody of it.
pub(super) fn opinion_of_trade(a: &Ask, c: Concept) -> Option<SpeechPlan> {
    let name = known_of(a, c)?;
    let mut content = Content::new(Concept::Like);
    content.agent = Arg::Addressee;
    content.patient = Arg::Name(name);
    let asked = people::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
    people::reply_with(&asked, Act::AskIf, &content, None)
}
