//! Friends and kin, asked by the word: "Who are your friends?", "Do you have friends?", "Do you have a brother?", "Who is
//! your husband?". The kin is read from the household the world holds (`world::Bio::kin`); the friends are the people the
//! resident likes (`Minds::relation`), told as `people::tells` lets it tell the asker. A narrower word of kin (husband,
//! brother, son) is the kin the word is a kind of: by the dictionary's kind relation for a concept, by the world's files
//! for an entry. The answer says the word of the kin's sex ("I have a wife."), and a narrow question is met only by kin
//! of that sex: a sister is no brother. Where the sexes differ or no person is known, the neutral word stands.
use lingua::acts::Act;
use crate::answers::Said;
use lingua::concepts::Concept;
use lingua::mcl::{NodeId, dict, legend, Act as MAct, Ent, Message, Node, Role, Tense};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;
use world::{Kin, Sex, World};
use worldgraph::graph;

use crate::answers::me::{Matter, Me};
use crate::answers::own::{refuse_kin, Ask};
use crate::answers::people::{tells, Tells, LIKED_AT, OPEN_AT};

/// The kin of the household with the legend's name of its kind, the feature the world's files give the words of it, and
/// the word the answer says. No relation joins `world::Kin` to a concept, so the table is here.
const KINDS: [(Kin, &str, &str, Concept); 4] = [
    (Kin::Spouse, "Spouse", "kin:spouse", Concept::Spouse),
    (Kin::Child, "Child", "kin:child", Concept::Child),
    (Kin::Parent, "Parent", "kin:parent", Concept::Parent),
    (Kin::Sibling, "Sibling", "kin:sibling", Concept::Sibling),
];

/// The word for one of the kin, by their sex.
pub(crate) fn kin_word(kind: Kin, sex: Sex) -> Concept {
    match (kind, sex) {
        (Kin::Spouse, Sex::Man) => Concept::Husband,
        (Kin::Spouse, Sex::Woman) => Concept::Wife,
        (Kin::Child, Sex::Man) => Concept::Son,
        (Kin::Child, Sex::Woman) => Concept::Daughter,
        (Kin::Parent, Sex::Man) => Concept::Father,
        (Kin::Parent, Sex::Woman) => Concept::Mother,
        (Kin::Sibling, Sex::Man) => Concept::Brother,
        (Kin::Sibling, Sex::Woman) => Concept::Sister,
    }
}

/// The word for these kin: that of the sex they share, the neutral one when they differ or none is known.
pub(crate) fn kin_word_for(world: &World, kind: Kin, who: impl Iterator<Item = kernel::PersonId>) -> Concept {
    let mut sexes = who.filter_map(|p| world.people.get(p.index()).map(|p| p.sex));
    match sexes.next() {
        Some(sex) if sexes.all(|other| other == sex) => kin_word(kind, sex),
        _ => match kind {
            Kin::Spouse => Concept::Spouse,
            Kin::Child => Concept::Child,
            Kin::Parent => Concept::Parent,
            Kin::Sibling => Concept::Sibling,
        },
    }
}

/// The sex a narrow word of kin asks for: a brother is a man. None for a word that asks none.
fn sex_named(n: &Node) -> Option<Sex> {
    let Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) = n else { return None };
    match legend::name_of(*concept) {
        "Husband" | "Son" | "Father" | "Brother" => Some(Sex::Man),
        "Wife" | "Daughter" | "Mother" | "Sister" => Some(Sex::Woman),
        _ => None,
    }
}

/// The kin a node of the line names: a concept the dictionary puts under the kin, or an entry of the world's files that has it.
pub(super) fn kin_of(n: &Node) -> Option<usize> {
    match n {
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => {
            // the dictionary puts a son and a daughter under a person only
            KINDS.iter().position(|(_, name, ..)| legend::concept(name).is_some_and(|k| dict::is_a(*concept, k)))
                .or_else(|| matches!(legend::name_of(*concept), "Son" | "Daughter").then_some(1))
        }
        Node::En(Ent::Entry(key)) => {
            let g = graph();
            let node = g.by_key(*key)?;
            KINDS.iter().position(|(_, _, feature, _)| g.w(node, feature) > 0)
        }
        _ => None,
    }
}

/// Whether the node is a friend (the kind, singular or plural).
fn is_friend(n: &Node) -> bool {
    matches!(n, Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) if legend::name_of(*concept) == "Friend")
}

/// What a line asks of the one asked: whether it has a kind of person, or who they are.
enum Of {
    /// "Is Alta your friend?": the one the line names, a node of the message.
    One(NodeId),
    /// "Is Lemon your brother?": the one the line names, the kind of kin and the sex the word asks.
    OneKin(NodeId, usize, Option<Sex>),
    Friends,
    /// "Who do you like?": the persons it likes.
    Likes,
    /// "Who is your best friend?": the one it likes best.
    Best,
    /// "Who can I trust?": the one it trusts itself, as its own view.
    Trusted,
    /// "Who don't you like?"
    Dislikes,
    /// "Who should I avoid?": the one it likes least.
    Avoid,
    Kin(usize, Option<Sex>),
    /// "What are their names?": those of its family.
    Names,
    /// "Do you love your family?"
    Dear,
}

/// Whether the node is a family.
fn is_family(n: &Node) -> bool {
    matches!(n, Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) if legend::name_of(*concept) == "Family")
}

fn asked(n: Option<&Node>) -> bool {
    matches!(n, Some(Node::En(Ent::Asked)))
}

/// The kind asked after, and whether the line asks who (not whether).
fn asks(m: &Message) -> Option<(Of, bool)> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if attrs.tense.is_some_and(|(t, _)| t != Tense::Now) {
        return None;
    }
    let neg = attrs.negative;
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    // "my friend" is the asker's: only a kind with no owner, or the addressee's, is asked of the one who answers
    let theirs = |n: &Node| matches!(n, Node::En(Ent::Desc { of: Some(o), .. }) if m.nodes.get(usize::from(o.0)) != Some(&Node::En(Ent::Addressee)));
    let kind = |n: &Node| if theirs(n) { None } else if is_friend(n) { Some(Of::Friends) } else { kin_of(n).map(|which| Of::Kin(which, sex_named(n))) };
    match (m.act, legend::name_of(*concept)) {
        // "Is Alta your friend?"
        (MAct::AskIf, "Be") if !neg && matches!(at(Role::Quality), Some(n) if is_friend(n) && !theirs(n)) => {
            roles.iter().find(|(r, _)| *r == Role::Theme).map(|(_, id)| (Of::One(*id), false))
        }
        // "Is Lemon your brother?"
        (MAct::AskIf, "Be") if !neg && at(Role::Quality).is_some_and(|n| !theirs(n) && kin_of(n).is_some())
            && matches!(at(Role::Theme), Some(Node::En(Ent::Person(_) | Ent::Name(_)))) =>
        {
            let named = at(Role::Quality)?;
            let which = kin_of(named)?;
            roles.iter().find(|(r, _)| *r == Role::Theme).map(|(_, id)| (Of::OneKin(*id, which, sex_named(named)), false))
        }
        // "Do you have friends?", "Do you have a wife?"
        (MAct::AskIf, "Have") if !neg && matches!(at(Role::Agent), Some(Node::En(Ent::Addressee))) => Some((kind(at(Role::Theme)?)?, false)),
        // "How many children do you have?": answered as whether it has any, with the number when more than one
        (MAct::AskWh, "Have") if !neg && asked(at(Role::Amount)) && matches!(at(Role::Agent), Some(Node::En(Ent::Addressee))) => Some((kind(at(Role::Theme)?)?, false)),
        // "What are the names of your family?"
        (MAct::AskWh, "Be") if !neg && asked(at(Role::Quality)) && matches!(at(Role::Theme), Some(Node::En(Ent::Desc { concept, of: Some(whose), .. }))
            if legend::name_of(*concept) == "Name" && m.nodes.get(usize::from(whose.0)).is_some_and(|n| is_family(n) && !theirs(n))) => Some((Of::Names, true)),
        // "What are their names?" of the parent, the children just spoken of
        (MAct::AskWh, "Be") if !neg && asked(at(Role::Quality)) && matches!(at(Role::Theme), Some(Node::En(Ent::Desc { concept, of: Some(whose), .. }))
            if legend::name_of(*concept) == "Name" && m.nodes.get(usize::from(whose.0)).is_some_and(|n| !theirs(n) && kin_of(n).is_some())) =>
        {
            let Some(Node::En(Ent::Desc { of: Some(whose), .. })) = at(Role::Theme) else { return None };
            let named = m.nodes.get(usize::from(whose.0))?;
            Some((Of::Kin(kin_of(named)?, sex_named(named)), true))
        }
        // "Do you love your family?"
        (MAct::AskIf, "Like") if !neg && matches!(at(Role::Agent), Some(Node::En(Ent::Addressee)))
            && at(Role::Patient).or(at(Role::Theme)).is_some_and(|n| is_family(n) && !theirs(n)) => Some((Of::Dear, false)),
        // "Who are your friends?", "Who is your husband?": the kind is the quality of the one asked after.
        (MAct::AskWh, "Be") if !neg && matches!(at(Role::Theme), Some(Node::En(Ent::Asked))) => Some((kind(at(Role::Quality)?)?, true)),
        // the same with the kind as the theme: the friends of the one asked are who is asked
        (MAct::AskWh, "Be") if !neg && asked(at(Role::Quality)) => Some((kind(at(Role::Theme)?)?, true)),
        // "Who are your friends?" as the reader gives it: the friends of the one asked, had, with the person asked after.
        (MAct::AskWh, "Have") if !neg && asked(at(Role::Theme)) && matches!(at(Role::Agent), Some(n) if is_friend(n)) => Some((Of::Friends, true)),
        // "Who is your husband?" as the reader gives it: the kin of the one asked, had, with the person asked after.
        (MAct::AskWh, "Have") if !neg && asked(at(Role::Theme)) && at(Role::Agent).is_some_and(|n| !theirs(n) && kin_of(n).is_some()) => at(Role::Agent).and_then(|n| Some((Of::Kin(kin_of(n)?, sex_named(n)), true))),
        // "Who can I trust?": the ones it would name as friends
        (MAct::AskWh, "Have") if !neg && matches!(at(Role::Agent), Some(Node::En(Ent::Speaker))) && matches!(at(Role::Theme), Some(Node::En(Ent::Desc { concept, of: Some(o), .. }))
            if legend::name_of(*concept) == "Trust" && m.nodes.get(usize::from(o.0)) == Some(&Node::En(Ent::Asked))) => Some((Of::Trusted, true)),
        // "Who is your best friend?"
        (MAct::AskWh, "Be") if !neg && crate::answers::extra::core(m, roles) == 2 && asked(at(Role::Quality)) && matches!(at(Role::Theme), Some(Node::En(Ent::Desc { concept, qualities, of: Some(o), .. }))
            if legend::name_of(*concept) == "Friend" && qualities.iter().any(|q| legend::name_of(*q) == "Best") && m.nodes.get(usize::from(o.0)) == Some(&Node::En(Ent::Addressee))) => Some((Of::Best, true)),
        // "Who do you like?"
        (MAct::AskWh, "Avoid") if !neg && asked(at(Role::Patient)) && matches!(at(Role::Agent), Some(Node::En(Ent::Speaker))) => Some((Of::Avoid, true)),
        (MAct::AskWh, "Like") if !neg && asked(at(Role::Patient)) && matches!(at(Role::Agent), Some(Node::En(Ent::Addressee))) => Some((Of::Likes, true)),
        // "Who don't you like?"
        (MAct::AskWh, "Like") if neg && asked(at(Role::Patient)) && matches!(at(Role::Agent), Some(Node::En(Ent::Addressee))) => Some((Of::Dislikes, true)),
        _ => None,
    }
}

/// The people it counts as friends, the most liked first: those it likes from the bar `LIKED_AT` (at most three).
pub(super) fn liked(a: &Ask) -> Vec<kernel::PersonId> {
    let world = a.g.sim.world();
    let mut known: Vec<(i8, kernel::PersonId)> = world.people.iter()
        .filter(|p| p.id != a.me && p.id != a.asker)
        .map(|p| (a.g.soc.minds.relation(a.me, p.id), p.id))
        .filter(|(r, _)| r.familiarity > 0 && r.liking >= LIKED_AT)
        .map(|(r, p)| (r.liking, p))
        .collect();
    known.sort_unstable_by_key(|&(liking, p)| (std::cmp::Reverse(liking), p));
    known.into_iter().take(3).map(|(_, p)| p).collect()
}

fn best(a: &Ask, me: &Me) -> Option<SpeechPlan> {
    if me.keeps(Matter::People) || tells(a.g.soc.minds.relation(a.me, a.asker).trust) != Tells::Openly {
        return Some(refuse_kin(a));
    }
    let first = *liked(a).first()?;
    let name = a.g.sim.world().people.get(first.index())?.name.clone();
    Some(Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Name(name)).register(a.reg).said())
}

/// The one it trusts most, from the bar of open trust, said as its own view; not known when it trusts none so far.
fn trusted(a: &Ask, me: &Me) -> Option<SpeechPlan> {
    if me.keeps(Matter::People) || tells(a.g.soc.minds.relation(a.me, a.asker).trust) != Tells::Openly {
        return Some(refuse_kin(a));
    }
    let world = a.g.sim.world();
    let best = world.people.iter().filter(|p| p.id != a.me && p.id != a.asker)
        .map(|p| (a.g.soc.minds.relation(a.me, p.id), p))
        .filter(|(r, _)| r.familiarity > 0 && r.trust >= OPEN_AT)
        .max_by_key(|(r, p)| (r.trust, std::cmp::Reverse(p.id)))?;
    Some(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Trust)).owner(Np::Name(best.1.name.clone())).register(a.reg).said())
}

/// "Do you have friends?" says whether it has any, and names the one it likes most when it tells the asker openly; "Who are
/// your friends?" is refused to one it does not tell.
fn friends(a: &Ask, me: &Me, who: bool) -> Option<SpeechPlan> {
    if who && me.keeps(Matter::People) {
        return Some(refuse_kin(a));
    }
    let openly = tells(a.g.soc.minds.relation(a.me, a.asker).trust) == Tells::Openly;
    if who && !openly {
        return Some(refuse_kin(a));
    }
    let world = a.g.sim.world();
    let held = liked(a);
    let say = match held.first() {
        Some(p) if openly => Say::new(Act::Assert, Concept::Be).agent(Np::Name(world.people[p.index()].name.clone())).thing(Np::A(Concept::Friend)).owner(Np::Speaker),
        Some(_) => Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Friend)),
        None => Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Friend)).no(),
    };
    Some(say.register(a.reg).said())
}

/// "Who do you like?": the one it likes most, or that it likes nobody it knows; refused to one it does not tell.
fn likes(a: &Ask, me: &Me) -> Option<SpeechPlan> {
    if me.keeps(Matter::People) || tells(a.g.soc.minds.relation(a.me, a.asker).trust) != Tells::Openly {
        // whom one likes is private, what one likes is not: the things are told to anyone
        if let Some(&thing) = a.g.sim.world().bio(a.me).and_then(|b| b.likes.iter().flatten().next()) {
            let thing = crate::answers::own::liking_concept(thing);
            return Some(Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Bare(thing)).register(a.reg).said());
        }
        return Some(refuse_kin(a));
    }
    let world = a.g.sim.world();
    let say = match liked(a).first() {
        Some(p) => Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Name(world.people[p.index()].name.clone())),
        None => Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Bare(Concept::Person)).no(),
    };
    Some(say.register(a.reg).said())
}

/// "Who don't you like?": the one it likes least, told and refused as a liking is.
fn dislikes(a: &Ask, me: &Me) -> Option<SpeechPlan> {
    if me.keeps(Matter::People) || tells(a.g.soc.minds.relation(a.me, a.asker).trust) != Tells::Openly {
        return Some(refuse_kin(a));
    }
    let world = a.g.sim.world();
    let least = world.people.iter()
        .filter(|p| p.id != a.me && p.id != a.asker)
        .map(|p| (a.g.soc.minds.relation(a.me, p.id), p.id))
        .filter(|(r, _)| r.familiarity > 0 && r.liking <= -LIKED_AT)
        .map(|(r, p)| (r.liking, p))
        .min();
    let say = match least {
        Some((_, p)) => Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Name(world.people[p.index()].name.clone())).negated(true),
        None => Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Bare(Concept::Person)),
    };
    Some(say.register(a.reg).said())
}

/// The one it holds against, said as its own dislike; with none, not known.
fn avoid(a: &Ask, me: &Me) -> Option<SpeechPlan> {
    let world = a.g.sim.world();
    let least = world.people.iter()
        .filter(|p| p.id != a.me && p.id != a.asker)
        .map(|p| (a.g.soc.minds.relation(a.me, p.id), p.id))
        .filter(|(r, _)| r.familiarity > 0 && r.liking <= -LIKED_AT)
        .map(|(r, p)| (r.liking, p))
        .min();
    // what is held of another is kept back from one it does not tell; with nothing held it is not known
    if least.is_some() && (me.keeps(Matter::People) || tells(a.g.soc.minds.relation(a.me, a.asker).trust) != Tells::Openly) {
        return Some(crate::answers::nonanswer::not_told(a.me, a.asker, a.g));
    }
    Some(match least {
        Some((_, p)) => Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Name(world.people[p.index()].name.clone())).negated(true).register(a.reg).said(),
        None => crate::answers::nonanswer::not_known(None, a.reg),
    })
}

fn kin(a: &Ask, which: usize, only: Option<Sex>, who: bool) -> Option<SpeechPlan> {
    let world = a.g.sim.world();
    let Some(bio) = world.bio(a.me) else { return Some(refuse_kin(a)) };
    let (kind, _, _, neutral) = KINDS[which];
    let asked = only.map_or(neutral, |sex| kin_word(kind, sex));
    let held: Vec<kernel::PersonId> =
        bio.kin.iter().filter(|(p, k)| *k == kind && only.is_none_or(|sex| world.people[p.index()].sex == sex)).map(|(p, _)| *p).collect();
    // A name is one person's; a count is of all of them.
    let word = match held.first() {
        Some(&first) if who => kin_word(kind, world.people[first.index()].sex),
        Some(_) => kin_word_for(world, kind, held.iter().copied()),
        None => asked,
    };
    let say = match (held.first(), who) {
        (Some(p), true) => Say::new(Act::Assert, Concept::Be).agent(Np::Name(world.people[p.index()].name.clone())).thing(Np::A(word)).owner(Np::Speaker),
        (Some(_), false) if held.len() > 1 => Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(word)).qty(u32::try_from(held.len()).unwrap_or(u32::MAX)),
        (Some(_), false) => Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::A(word)),
        (None, false) if kind == Kin::Parent && super::ties::elder(a).is_some() => {
            let have = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::A(word));
            if super::ties::elder(a).is_some_and(|e| e.dead) { have.verb_group(Some(lingua::mcl::Tense::Past), None, lingua::mcl::Modality::None) } else { have }
        }
        // Everyone has parents, so a household without one says nothing of who: what is held of them answers.
        (None, true) if matches!(kind, Kin::Parent | Kin::Sibling) => return None,
        (None, _) if kind == Kin::Spouse => Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::A(word)).no(),
        (None, _) => Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(word)).no(),
    };
    Some(say.register(a.reg).said())
}

/// "Fas Harlley is my sibling.": the kin of the household by name, the nearest kind first.
fn names(a: &Ask) -> Option<SpeechPlan> {
    let bio = a.g.sim.world().bio(a.me)?;
    let which = KINDS.iter().position(|(kind, ..)| bio.kin.iter().any(|(_, k)| k == kind))?;
    kin(a, which, None, true)
}

/// "I like my family.", from how it stands toward its kin.
fn dear(a: &Ask) -> Option<SpeechPlan> {
    let held: Vec<i32> = a.g.sim.world().bio(a.me).map(|bio| bio.kin.iter().map(|(p, _)| i32::from(a.g.soc.minds.relation(a.me, *p).liking)).collect()).unwrap_or_default();
    if held.is_empty() {
        return Some(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::A(Concept::Family)).no().register(a.reg).said());
    }
    let neg = if held.iter().sum::<i32>() < 0 { " neg" } else { "" };
    let m = Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Like agent:n1 theme:n2 t:now a:state{neg} | n1 En speaker | n2 En D Family of:n1 given")).ok()?;
    crate::speech::default_tongue().plan_of(&m, a.reg)
}

/// The person a node of the line points at or names.
fn person(a: &Ask, m: &Message, id: NodeId) -> Option<kernel::PersonId> {
    match m.nodes.get(usize::from(id.0))? {
        Node::En(Ent::Person(p)) => Some(kernel::PersonId(*p)),
        Node::En(Ent::Name(k)) => {
            let name = m.names.get(usize::from(*k))?;
            a.g.sim.world().people.iter().find(|p| p.name == *name || p.name.split_whitespace().next() == Some(name.as_str())).map(|p| p.id)
        }
        _ => None,
    }
}

/// "Lemon Marler is my parent.", or that the one named is no such kin; refused as other matters of kin are.
fn one_kin(a: &Ask, m: &Message, id: NodeId, which: usize, only: Option<Sex>) -> Option<SpeechPlan> {
    let world = a.g.sim.world();
    let p = person(a, m, id)?;
    let Some(bio) = world.bio(a.me) else { return Some(refuse_kin(a)) };
    let person = world.people.get(p.index())?;
    let is = Say::new(Act::Assert, Concept::Be).agent(Np::Name(person.name.clone())).owner(Np::Speaker);
    let kin = bio.kin.iter().find(|(q, _)| *q == p).map(|(_, k)| *k).filter(|_| only.is_none_or(|sex| sex == person.sex));
    let say = match kin {
        Some(kind) => is.thing(Np::A(kin_word(kind, person.sex))),
        None => is.thing(Np::A(only.map_or(KINDS[which].3, |sex| kin_word(KINDS[which].0, sex)))).no(),
    };
    Some(say.register(a.reg).said())
}

fn one(a: &Ask, m: &Message, id: NodeId) -> Option<SpeechPlan> {
    let world = a.g.sim.world();
    let p = person(a, m, id)?;
    let name = Np::Name(world.people.get(p.index())?.name.clone());
    let openly = tells(a.g.soc.minds.relation(a.me, a.asker).trust) == Tells::Openly;
    let say = if openly && liked(a).contains(&p) {
        Say::new(Act::Assert, Concept::Be).agent(name).thing(Np::A(Concept::Friend)).owner(Np::Speaker)
    } else {
        let known = a.g.soc.minds.relation(a.me, p).familiarity > 0;
        Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(name).negated(!known)
    };
    Some(say.register(a.reg).said())
}
/// The answer to a question of this file's, or none when the line is not one.
pub(crate) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let (what, who) = asks(m)?;
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    match what {
        Of::One(id) => one(a, m, id),
        Of::OneKin(id, which, only) => one_kin(a, m, id, which, only),
        Of::Friends => friends(a, &me, who),
        Of::Trusted => trusted(a, &me),
        Of::Best => best(a, &me),
        Of::Likes => likes(a, &me),
        Of::Dislikes => dislikes(a, &me),
        Of::Avoid => avoid(a, &me),
        Of::Kin(which, only) => kin(a, which, only, who),
        Of::Names => names(a),
        Of::Dear => dear(a),
    }
}

