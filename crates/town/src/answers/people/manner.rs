//! What a person is like, as one who knows them says it: the one or two sides of their character that stand out most
//! ("Kan Garr is friendly and brave."). One who is careful with the asker says only what is no reproach.
use super::*;
use crate::answers::selfmodel::traits;
use lingua::mcl::Message;

/// From this familiarity on a resident knows what another is like.
const KNOWS_WELL: u8 = 15;

/// "Kan Garr is friendly and brave.": none when the resident does not know them well, or nothing stands out. One who likes them
/// speaks of the good first, one who does not of the bad; nothing that is a reproach is told unless `openly`.
pub(super) fn manner(a: &Ask, who: PersonId, openly: bool) -> Option<SpeechPlan> {
    let bond = a.g.soc.minds.relation(a.me, who);
    if bond.familiarity < KNOWS_WELL {
        return None;
    }
    let p = a.g.sim.world().people.get(who.index())?;
    let mut held = traits::seen(traits::whose(a.g, who)?);
    held.retain(|&(_, reproach)| !reproach || openly);
    match bond.liking {
        l if l >= LIKED_AT => held.sort_by_key(|&(_, reproach)| reproach),
        l if l <= -LIKED_AT => held.sort_by_key(|&(_, reproach)| !reproach),
        _ => {}
    }
    let is: Vec<Message> = held.iter().take(2).filter_map(|(quality, ..)| {
        let mut m = Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En name:0 | n2 En D {quality} | names X")).ok()?;
        *m.names.first_mut()? = p.name.clone();
        Some(m)
    }).collect();
    let tongue = crate::speech::default_tongue();
    let both = if is.len() > 1 { tongue.joined_values(&is).and_then(|m| tongue.plan_of(&m, a.reg).filter(|p| tongue.preserves_plan(&m, p))) } else { None };
    both.or_else(|| tongue.plan_of(is.first()?, a.reg))
}

/// Whether the message says a quality of a named person ("Faric Marlham is honest."). Such a sentence keeps its verb however
/// short the speaker is: the short form of a clause drops the copula, which of a person reads as a name with a word after it
/// ("Faric Marlham honest.").
#[cfg_attr(not(test), allow(dead_code))] // called by the manner of a reply (`speech/realize.rs`)
pub(crate) fn keeps_verb(m: &Message) -> bool {
    m.nodes.iter().any(|n| {
        let lingua::mcl::Node::Ev { concept, roles, .. } = n else { return false };
        let theme = roles.iter().find(|x| x.0 == Role::Theme).and_then(|x| m.nodes.get(usize::from(x.1.0)));
        lingua::mcl::legend::name_of(*concept) == "Be"
            && roles.iter().any(|x| x.0 == Role::Quality)
            && matches!(theme, Some(lingua::mcl::Node::En(Ent::Name(_) | Ent::Person(_))))
    })
}
