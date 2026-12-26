//! What is said of a question that no record answers as it was asked, from the candidates of the one query, best first: another
//! record that answers whole, a record that leaves out a restriction of the question (the part it says nothing of is owned up
//! to), the no of a set that is held whole, and a true thing of the same subject that lacks the very part asked for.
use super::*;

mod judged;
mod minded;

/// The sentences found, each with what it rests on.
pub(crate) struct Near {
    pub plans: Vec<(SpeechPlan, Basis)>,
    /// Whether they answer; else they only lie near, and the caller first says what is not known.
    pub answers: bool,
    /// Whether the first sentence leaves out a restriction of the question, so that it is not to be said without the next.
    pub partial: bool,
}

/// The nearest the one asked can say. `fits` judges a sentence that is to answer: whether it covers the question.
pub(crate) fn near(q: &Query, question: &Message, reg: Register, fits: &dyn Fn(&SpeechPlan) -> bool) -> Option<Near> {
    let question = &ever(question);
    let keep = held::keeps(q, question, false);
    // A record said under a no ("No. Alta Garr is a smith.") is worded by `answer_from` alone.
    let found: Vec<Cand> = candidates(q, question).into_iter().filter(|c| c.found.message.act != MAct::Correct && keep(&c.found)).collect();
    let said = |c: &Cand| said_unasked(q, &c.found, reg).map(|plan| (plan, c.found.basis));
    for c in found.iter().filter(|c| c.cover.asked) {
        let Some((plan, basis)) = said(c).filter(|(plan, _)| fits(plan)) else { continue };
        let open = c.cover.dropped.iter().find_map(|role| not_known_of(q, question, *role, reg)).map(|plan| (plan, Basis::Inferred("nothing-held")));
        return Some(Near { partial: open.is_some(), plans: std::iter::once((plan, basis)).chain(open).collect(), answers: true });
    }
    if let Some(denied) = complete::object_denied(q, question) {
        let plans: Vec<_> = denied.iter().filter_map(|f| said_unasked(q, f, reg).map(|plan| (plan, f.basis))).collect();
        if plans.len() == denied.len() {
            return Some(Near { plans, answers: true, partial: false });
        }
    }
    if let Some(plan) = origin(question, reg).or_else(|| done_by_all(question, reg)) {
        return Some(Near { plans: vec![(plan, Basis::World("kinds"))], answers: true, partial: false });
    }
    let kept = kept_for(question, reg);
    if !kept.is_empty() {
        return Some(Near { plans: kept.into_iter().map(|plan| (plan, Basis::World("kinds"))).collect(), answers: true, partial: false });
    }
    if let Some(plan) = minded::answer(q, question, reg) {
        return Some(Near { plans: vec![(plan, Basis::SelfModel)], answers: true, partial: false });
    }
    if let Some(plan) = judged::of_a_place(q, question, reg) {
        return Some(Near { plans: vec![(plan, Basis::Inferred("places"))], answers: true, partial: false });
    }
    if let Some(plan) = of_character(q, question).and_then(|f| said_unasked(q, &f, reg)) {
        return Some(Near { plans: vec![(plan, Basis::Inferred("people"))], answers: true, partial: false });
    }
    if let Some(plan) = no_hand_needed(q, question).and_then(|f| said_unasked(q, &f, reg)) {
        return Some(Near { plans: vec![(plan, Basis::SelfModel)], answers: true, partial: false });
    }
    if let Some(plan) = nobody_of_a_kind(q, question).and_then(|f| said_unasked(q, &f, reg)) {
        return Some(Near { plans: vec![(plan, Basis::SelfModel)], answers: true, partial: false });
    }
    if let Some(plan) = not_done(q, question).and_then(|f| said_unasked(q, &f, reg)) {
        return Some(Near { plans: vec![(plan, Basis::SelfModel)], answers: true, partial: false });
    }
    if let Some(plan) = preferred(q, question, reg) {
        return Some(Near { plans: vec![(plan, Basis::SelfModel)], answers: true, partial: false });
    }
    // what another did lies beside no question of a deed of the one asked
    let of_oneself = |c: &&Cand| !asks_of_the_one_asked(question) || c.found.message.nodes.iter().any(|n| matches!(n, Node::En(Ent::Person(p)) if *p == q.me.0) || *n == Node::En(Ent::Speaker));
    let beside = found.iter().filter(|c| !c.cover.asked && says_more(question, &c.found.message)).filter(of_oneself).find_map(said)?;
    Some(Near { plans: vec![beside], answers: false, partial: false })
}

fn asks_of_the_one_asked(question: &Message) -> bool {
    event(question).is_some_and(|(_, roles, _)| roles.iter().any(|(r, id)| *r == Role::Agent && node(question, *id) == Some(&Node::En(Ent::Addressee))))
}

/// Keeps the draw of a taste apart from the other draws of the talk.
const TASTE: u64 = 0x7a57e;

/// Whether the one asked is to want one of two things, which is also all that "bread or beer?" said alone is read as.
pub(crate) fn wants_either(m: &Message) -> bool {
    let Some(Node::Op { op: lingua::mcl::Op::Or, args }) = m.nodes.first() else { return false };
    args.iter().all(|id| matches!(node(m, *id), Some(Node::Ev { concept, roles, .. }) if lingua::mcl::legend::name_of(*concept) == "Want"
        && roles.iter().any(|(r, id)| *r == Role::Agent && node(m, *id) == Some(&Node::En(Ent::Addressee)))))
}

/// "I like beer.", to "Which do you like better, beer or cider?": of two things to like or to want the one a person is known to like,
/// else the one their taste falls on, which is the same every time they are asked.
fn preferred(q: &Query, question: &Message, reg: Register) -> Option<SpeechPlan> {
    let Some(Node::Op { op: lingua::mcl::Op::Or, args }) = question.nodes.first() else { return None };
    let things: Vec<&Ent> = args.iter().map(|id| match node(question, *id)? {
        Node::Ev { concept, roles, attrs } if !attrs.negative && matches!(lingua::mcl::legend::name_of(*concept), "Like" | "Want")
            && roles.iter().any(|(r, id)| *r == Role::Agent && node(question, *id) == Some(&Node::En(Ent::Addressee))) =>
            roles.iter().find(|(r, _)| matches!(r, Role::Theme | Role::Patient)).and_then(|(_, id)| match node(question, *id)? {
                Node::En(e @ (Ent::Entry(_) | Ent::Kind(_) | Ent::Desc { of: None, .. })) => Some(e),
                _ => None,
            }),
        _ => None,
    }).collect::<Option<_>>()?;
    if things.len() < 2 || !matches!(question.act, MAct::AskIf | MAct::AskWh) {
        return None;
    }
    let world = q.g.sim.world();
    let held: Vec<_> = world.bio(q.me)?.likes.iter().flatten().map(|&l| super::super::own::liking_concept(l).mcl()).collect();
    let liked = things.iter().position(|e| matches!(e, Ent::Desc { concept, .. } | Ent::Kind(concept) if held.contains(concept)));
    let taste = kernel::rng::draw_below(world.params.seed, kernel::rng::stream::TALK, u64::from(q.me.0), TASTE, 0, things.len() as u32) as usize;
    stated(question, "Like", vec![(Role::Agent, Ent::Speaker), (Role::Theme, things[liked.unwrap_or(taste)].clone())], reg)
}

/// "I didn't go to the mill yesterday.", "I don't remember that I danced at the inn.": a deed of one's own that no record and no belief
/// gives, whole or in part, was not done. Of a day of this week one knows it, and it is said back denied; of any time before, or of
/// "ever", one only does not remember it, and the no is of the remembering; but a wrong one never did is never forgotten. Never of a deed
/// held or kept back (`held::answer` refuses it), and never of a state.
fn not_done(q: &Query, question: &Message) -> Option<Found> {
    let (concept, roles, attrs) = event(question)?;
    let mine = roles.iter().any(|(r, id)| *r == Role::Agent && node(question, *id) == Some(&Node::En(Ent::Addressee)));
    if question.act != MAct::AskIf || !mine || attrs.negative || attrs.modality != Modality::None || tense(attrs) != Tense::Past
        || lingua::mcl::implied::is_state(concept) {
        return None;
    }
    let same = |m: &Message| event(m).is_some_and(|(c, _, _)| semantic::event_agrees(concept, c));
    if candidates(q, question).iter().any(|c| same(&c.found.message)) || held::kept_back(q, question) {
        return None;
    }
    let of_late = roles.iter().find(|(r, _)| *r == Role::Time).and_then(|(_, id)| node(question, *id)).is_some_and(|n| {
        let Node::En(Ent::Desc { concept, count: None, .. }) = n else { return false };
        matches!(lingua::mcl::legend::name_of(*concept), "Today" | "Yesterday" | "Week" | "Morning" | "Afternoon" | "Evening" | "Night")
    });
    let denied = denied(q, question)?;
    let mut deed = world::Gist::new(lingua::mcl::legend::name_of(concept));
    deed.patient = world::Who::Someone;
    let wrong = world::About::wrong(&deed);
    // "Have you ever insulted anyone?": a wrong done to nobody at all is denied with the plain no of `deeds::denied`
    if wrong && !of_late && roles.iter().any(|(r, id)| matches!(r, Role::Patient | Role::Theme) && matches!(node(question, *id),
        Some(Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: false })) if qualities.is_empty() && matches!(lingua::mcl::legend::name_of(*concept), "Person" | "Thing"))) {
        return None;
    }
    if of_late || wrong {
        return Some(denied);
    }
    // the deed becomes the clause of the remembering: every node moves up by two
    let up = |id: NodeId| NodeId(id.0 + 2);
    let mut nodes = vec![
        Node::Ev { concept: lingua::mcl::legend::concept("Remember")?, roles: vec![(Role::Agent, NodeId(1)), (Role::Topic, NodeId(2))],
            attrs: lingua::mcl::Attrs { negative: true, ..lingua::mcl::Attrs::NONE } },
        Node::En(Ent::Person(q.me.0)),
    ];
    for node in &denied.message.nodes {
        let mut node = node.clone();
        match &mut node {
            Node::Ev { roles, attrs, .. } => {
                attrs.negative = false;
                attrs.tense = Some((Tense::Past, None));
                attrs.aspect = None;
                roles.iter_mut().for_each(|(_, id)| *id = up(*id));
            }
            Node::En(Ent::Desc { of: Some(of), .. }) => *of = up(*of),
            Node::En(_) | Node::Nu { .. } => {}
            _ => return None,
        }
        nodes.push(node);
    }
    let message = Message { nodes, ..denied.message }.canonical();
    message.validate().ok()?;
    Some(Found { message, ..denied })
}

/// "I don't know a healer.", to "Do you know a good healer?": of people of a kind one knows those one has met, by their trade.
fn nobody_of_a_kind(q: &Query, question: &Message) -> Option<Found> {
    let (concept, roles, attrs) = event(question)?;
    if question.act != MAct::AskIf || attrs.negative || tense(attrs) == Tense::Past || lingua::mcl::legend::name_of(concept) != "Know" || !asks_of_the_one_asked(question) {
        return None;
    }
    let Node::En(who) = node(question, roles.iter().find(|(r, _)| matches!(r, Role::Topic | Role::Patient | Role::Theme))?.1)? else { return None };
    if matches!(who, Ent::Desc { given: true, .. }) {
        return None;
    }
    let (kind, _) = super::super::restated::kind_of(who)?;
    let files = worldgraph::graph();
    let met = |p: &world::Person| p.id != q.me && q.g.soc.minds.relation(q.me, p.id).familiarity > 0;
    let one = q.g.sim.world().people.iter().filter(|p| met(p)).any(|p| crate::graph_view::trade_entry(&p.trade).is_some_and(|t| files.under(t, &files.node(kind).id)));
    (files.node(kind).dom == "person" && files.node(kind).parent.is_some() && !one).then(|| denied(q, question)).flatten()
}

/// "I don't need help.": whom one needs for a work of one's own, one knows.
fn no_hand_needed(q: &Query, question: &Message) -> Option<Found> {
    use super::super::selfmodel;
    let need = super::super::restated::hand_needed(question)?;
    let short = selfmodel::facts(q.me, q.asker, q.now, q.g).iter().any(|m| event(m).is_some_and(|(c, roles, a)| {
        !a.negative && c == Concept::Need.mcl() && roles.iter().any(|(r, id)| *r == Role::Theme
            && matches!(node(m, *id), Some(Node::En(Ent::Desc { concept, .. })) if *concept == Concept::Help.mcl()))
    }));
    (!short && !selfmodel::private(q.me, q.asker, q.now, q.g)).then(|| denied(q, &need)).flatten()
}

/// The question said back by the one asked, denied.
fn denied(q: &Query, question: &Message) -> Option<Found> {
    let mut message = crate::memory::bound(question, q.asker, q.me)?;
    message.act = MAct::Assert;
    message.certainty = MCertainty::Sure;
    if let Some(Node::Ev { attrs, .. }) = message.nodes.first_mut() {
        attrs.negative = true;
    }
    Some(Found { message, basis: Basis::SelfModel, certainty: Certainty::Sure })
}

/// "Milk comes from the cow.", to "What is milk made from?" and "Where does milk come from?": the origin the world's files give a
/// kind of thing, its own or that of the kind it is of. What a thing is made of is said before (`kinds`).
fn origin(question: &Message, reg: Register) -> Option<SpeechPlan> {
    let (concept, roles, attrs) = event(question)?;
    let of = match lingua::mcl::legend::name_of(concept) {
        "Make" => Role::Theme,
        "Come" => Role::Agent,
        _ => return None,
    };
    if question.act != MAct::AskWh || asked_role(question) != Some(Role::Source) || attrs.negative || tense(attrs) != Tense::Now {
        return None;
    }
    let thing = match node(question, roles.iter().find(|(r, _)| *r == of)?.1)? {
        Node::En(e) => e,
        _ => return None,
    };
    let (entry, kind) = super::super::restated::kind_of(thing)?;
    let files = worldgraph::graph();
    let tongue = crate::speech::default_tongue();
    files.linked(entry, "comes_from").into_iter().find_map(|from| {
        let source = files.names_of("legend", from).find_map(lingua::mcl::legend::concept)
            .map_or(Ent::Entry(files.key_of(from)), |c| Ent::Desc { concept: c, count: None, qualities: Vec::new(), of: None, given: false });
        let attrs = lingua::mcl::Attrs::NONE;
        let nodes = vec![
            Node::Ev { concept: lingua::mcl::legend::concept("Come")?, roles: vec![(Role::Agent, NodeId(1)), (Role::Source, NodeId(2)), (Role::Goal, NodeId(3))], attrs },
            Node::En(kind.clone()),
            Node::En(source),
            Node::En(Ent::Unknown),
        ];
        let m = Message { act: MAct::Assert, certainty: MCertainty::Sure, nodes, names: Vec::new(), ..question.clone() }.canonical();
        m.validate().ok()?;
        tongue.plan_of(&m, reg).filter(|p| tongue.preserves_plan(&m, p))
    })
}

/// A statement of the world's files said beside the question, or none where the language has no words for it.
fn stated(question: &Message, event: &str, roles: Vec<(Role, Ent)>, reg: Register) -> Option<SpeechPlan> {
    let mut nodes = vec![Node::Ev { concept: lingua::mcl::legend::concept(event)?, roles: Vec::new(), attrs: lingua::mcl::Attrs::NONE }];
    let mut placed = Vec::new();
    for (role, e) in roles {
        placed.push((role, NodeId(u8::try_from(nodes.len()).ok()?)));
        nodes.push(Node::En(e));
    }
    if let Some(Node::Ev { roles, .. }) = nodes.first_mut() {
        *roles = placed;
    }
    let m = Message { act: MAct::Assert, certainty: MCertainty::Sure, nodes, names: Vec::new(), ..question.clone() }.canonical();
    m.validate().ok()?;
    let tongue = crate::speech::default_tongue();
    tongue.plan_of(&m, reg).filter(|p| tongue.preserves_plan(&m, p))
}

/// How an entry of the world's files is said: by the legend's name of it, else as the entry.
fn entry_said(files: &worldgraph::Graph, n: worldgraph::NodeId) -> Ent {
    files.names_of("legend", n).find_map(lingua::mcl::legend::concept).filter(|&c| lingua::mcl::legend::get(c).is_some_and(|e| e.class != lingua::mcl::legend::Class::Event))
        .map_or(Ent::Entry(files.key_of(n)), |c| Ent::Desc { concept: c, count: None, qualities: Vec::new(), of: None, given: false })
}

/// "Wool comes from sheep.", to "What are sheep kept for?": a kind of which the files give no use of its own is there for what comes
/// from it, the other side of `comes_from`: the two the files hold strongest.
fn kept_for(question: &Message, reg: Register) -> Vec<SpeechPlan> {
    kept_kind(question).map_or(Vec::new(), |(entry, kind)| {
        let files = worldgraph::graph();
        let mut from: Vec<_> = files.rels.iter().filter(|r| r.b == entry && r.r == "comes_from" && files.words.noun(r.a).is_some()).collect();
        from.sort_by_key(|r| std::cmp::Reverse(r.w));
        from.into_iter().filter_map(|r| stated(question, "Come", vec![(Role::Agent, entry_said(files, r.a)), (Role::Source, kind.clone()), (Role::Goal, Ent::Unknown)], reg)).take(2).collect()
    })
}

/// The kind of thing whose keeping or use is asked the purpose of.
fn kept_kind(question: &Message) -> Option<(worldgraph::NodeId, Ent)> {
    let (concept, roles, attrs) = event(question)?;
    if question.act != MAct::AskWh || !matches!(asked_role(question), Some(Role::Purpose | Role::Cause)) || attrs.negative || tense(attrs) != Tense::Now
        || !matches!(lingua::mcl::legend::name_of(concept), "Use" | "Keep" | "Have" | "Own") {
        return None;
    }
    let Node::En(thing) = node(question, roles.iter().find(|(r, _)| matches!(r, Role::Theme | Role::Patient))?.1)? else { return None };
    super::super::restated::kind_of(thing)
}

/// "Carpenters eat bread.", to "What do carpenters eat?": what people of a trade do as everyone does, by what the entry of the
/// doing puts in the role asked.
fn done_by_all(question: &Message, reg: Register) -> Option<SpeechPlan> {
    let (concept, roles, attrs) = event(question)?;
    let asked = asked_role(question).filter(|r| matches!(r, Role::Theme | Role::Patient))?;
    if question.act != MAct::AskWh || attrs.negative || attrs.modality != Modality::None || tense(attrs) != Tense::Now {
        return None;
    }
    let Node::En(who) = node(question, roles.iter().find(|(r, _)| *r == Role::Agent)?.1)? else { return None };
    let (entry, _) = super::super::restated::kind_of(who)?;
    let files = worldgraph::graph();
    if files.node(entry).dom != "person" || matches!(who, Ent::Desc { given: true, .. }) {
        return None;
    }
    let name = lingua::mcl::legend::name_of(concept);
    let doing = files.by_name(&name.to_lowercase()).filter(|&n| files.node(n).dom == "activity")?;
    let what = files.fixed(doing, "theme").or_else(|| files.fixed(doing, "target"))?;
    let them = match who {
        Ent::Desc { concept, .. } => Ent::Desc { concept: *concept, count: None, qualities: vec![lingua::mcl::legend::concept("Plural")?], of: None, given: false },
        other => other.clone(),
    };
    stated(question, name, vec![(Role::Agent, them), (asked, entry_said(files, what))], reg)
}

/// From this familiarity on a resident knows what another is like (`people::manner`).
const KNOWS_WELL: u8 = 15;

/// "I think Yora trusts people.", "I think Kan is honest.": a side of the character, which one knows of oneself and of those one knows
/// well, asked by its quality or by the trust it shows (whether one trusts is the other side of being suspicious). Of another it is
/// a thought, and what is a reproach is told only to one it is told openly.
fn of_character(q: &Query, question: &Message) -> Option<Found> {
    use super::super::people::{tells, Tells};
    use super::super::selfmodel::traits;
    use lingua::mcl::{dict, legend};
    let (concept, roles, attrs) = event(question)?;
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| match node(question, *id) {
        Some(Node::En(e)) => Some(e),
        _ => None,
    });
    let people = |e: &Ent| matches!(e, Ent::Unknown | Ent::Speaker)
        || matches!(e, Ent::Desc { concept, of: None, .. } if matches!(legend::name_of(*concept), "Person" | "Stranger"));
    let (of, quality) = match legend::name_of(concept) {
        "Rely" if at(Role::Patient).is_none_or(people) => (at(Role::Agent)?, "Suspicious"),
        "Be" | "Feel" => match at(Role::Quality)? {
            Ent::Desc { concept, of: None, .. } | Ent::Kind(concept) => (at(Role::Theme).or_else(|| at(Role::Agent))?, legend::name_of(*concept)),
            _ => return None,
        },
        _ => return None,
    };
    if question.act != MAct::AskIf || attrs.negative || tense(attrs) == Tense::Past {
        return None;
    }
    let whom = match who(q, question, of) {
        Who::Person(p) => PersonId(p),
        Who::Name(name) => crate::hear::met(&q.g.sim.world().people, &q.g.soc.minds, q.me)(&name)?,
        _ => return None,
    };
    let held = traits::traits_of(traits::whose(q.g, whom)?).into_iter().find(|t| t.quality == quality)?;
    if whom != q.me {
        let known = q.g.soc.minds.relation(q.me, whom).familiarity >= KNOWS_WELL;
        // a bad quality held, and a good one lacking, are reproaches
        let bad = legend::concept(quality).zip(legend::concept("Bad")).is_some_and(|(a, b)| dict::is_a(a, b)) || quality == "Suspicious";
        let told = tells(q.g.soc.minds.relation(q.me, q.asker).trust);
        if whom == q.asker || !known || told == Tells::Not || held.holds == bad && told != Tells::Openly {
            return None;
        }
    }
    let mut message = crate::memory::bound(question, q.asker, q.me)?;
    message.act = MAct::Assert;
    let (certainty, says) = if whom == q.me { (Certainty::Sure, MCertainty::Sure) } else { (Certainty::Think, MCertainty::Think) };
    message.certainty = says;
    if let Some(Node::Ev { attrs, .. }) = message.nodes.first_mut() {
        attrs.negative = held.holds == (legend::name_of(concept) == "Rely");
        attrs.tense = None;
    }
    Some(Found { message, basis: Basis::Inferred("people"), certainty })
}

/// Whether the record fills a role the question does not name: what the question itself gives is not said back to it.
fn says_more(question: &Message, record: &Message) -> bool {
    let (Some((_, asked, _)), Some((_, held, _))) = (event(question), event(record)) else { return false };
    held.iter().any(|(role, _)| *role != Role::Time && !asked.iter().any(|(r, _)| r == role))
}

/// "I can't say about farmers.": the part of the question the record says nothing of. None for a part with no name of its own
/// ("here"), for one that is a clause, and for the day of the talk, which a doing said of the present holds for as well.
fn not_known_of(q: &Query, question: &Message, role: Role, reg: Register) -> Option<SpeechPlan> {
    let (_, roles, _) = event(question)?;
    let Node::En(what) = node(question, roles.iter().find(|(r, _)| *r == role)?.1)? else { return None };
    let what = match what {
        Ent::Unknown | Ent::Asked | Ent::Desc { of: Some(_), .. } => return None,
        Ent::Desc { concept, .. } if role == Role::Time && *concept == Concept::Today.mcl() => return None,
        Ent::Speaker => Ent::Addressee,
        Ent::Addressee => Ent::Speaker,
        // People of a kind, whoever they are: "farmers", also where the question reached here without its plural.
        Ent::Desc { concept, count: None, qualities, of: None, given: false }
            if qualities.is_empty() && lingua::mcl::legend::get(*concept).is_some_and(|e| matches!(e.class, lingua::mcl::legend::Class::Person | lingua::mcl::legend::Class::Trade)) =>
            Ent::Desc { concept: *concept, count: None, qualities: vec![lingua::mcl::legend::concept("Plural")?], of: None, given: false },
        other => other.clone(),
    };
    let attrs = lingua::mcl::Attrs { modality: Modality::Can, negative: true, ..lingua::mcl::Attrs::NONE };
    let nodes = vec![
        Node::Ev { concept: Concept::Say.mcl(), roles: vec![(Role::Agent, NodeId(1)), (Role::Topic, NodeId(2))], attrs },
        Node::En(Ent::Speaker),
        Node::En(what),
    ];
    let mut m = Message { act: MAct::Assert, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: MCertainty::Sure, nodes, ..question.clone() };
    held::named(q, &mut m);
    let m = m.canonical();
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, reg)
}

#[cfg(test)]
mod tests;
