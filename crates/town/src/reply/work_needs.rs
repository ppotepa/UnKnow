//! Work and needs: who needs a hand, what work is posted, what a person needs to eat, and what the town builds and owns.

use super::*;

/// A person as the player may be told of them: by name when the player knows it, else by trade.
pub(in crate::reply) fn person_arg(g: &Ground, tr: &Trade, who: PersonId) -> Option<Np> {
    let p = g.sim.world().people.get(who.index())?;
    if tr.known.is_none_or(|k| k.binary_search(&who.0).is_ok()) {
        return Some(Np::Name(p.name.clone()));
    }
    Some(Np::The(trade_concept(&p.trade)?))
}

/// Who, as the world stands, needs a hand: the one who stays at a place while the other worker keeps
/// away from it, as the board's work section says, else the one who proposed a road still open.
pub(in crate::reply) fn needs_a_hand(me: PersonId, asker: PersonId, g: &Ground, tr: &Trade) -> Option<Np> {
    let (who, _) = answers::offers::hand_needed(me, asker, g)?;
    person_arg(g, tr, who)
}

/// The work the board holds for the asker: what this resident backs as a request (answers/news.rs), else a request
/// another resident they know backs: "Alta needs help."
pub(in crate::reply) fn posted_hands(me: PersonId, asker: PersonId, g: &Ground, tr: &Trade, reg: Register) -> Option<SpeechPlan> {
    let ask = answers::news::Ask { me, asker, now: g.sim.now(), reg: direct(reg), g, mentioned: &[] };
    if let Some(said) = answers::news::request_work(&ask) {
        return Some(said);
    }
    let backer = g.requests.iter().filter(|r| r.open() && !r.beast_gone(g.sim)).find_map(|r| {
        r.backers.iter().map(|b| b.0).find(|&b| b != me && b != asker && g.soc.minds.relation(me, b).familiarity >= crate::culture::KNOWN)
    })?;
    let who = person_arg(g, tr, backer)?;
    Some(Say::new(Act::Assert, Concept::Need).agent(who).thing(Np::Bare(Concept::Help)).register(direct(reg)).plan())
}

/// The one query before "I don't know.": what the open requests answer to the question (answers/query.rs).
#[allow(clippy::too_many_arguments)]
pub(in crate::reply) fn last_resort(me: PersonId, asker: PersonId, now: GameTime, reg: Register, g: &Ground, tr: &Trade, message: Option<&lingua::mcl::Message>, on: bool) -> Option<SpeechPlan> {
    if !on {
        return None;
    }
    let turn = answers::query::answer(&answers::query::Query { me, asker, now, g, tr }, message?, direct(reg))?;
    resting_on(tr, turn.parts[turn.main].basis);
    Some(turn.plan().clone())
}

pub(in crate::reply) fn seeks_work(c: &Content) -> bool {
    c.agent == Arg::Speaker && !c.neg
        && matches!(c.pred, Concept::Need | Concept::Want | Concept::Look | Concept::Find)
        && matches!(c.thing, Arg::Thing { concept: Concept::Work | Concept::Job, .. })
}

/// The first open offer of the town's list of work that this resident may tell, as one line with its place and its pay
/// (answers/offers.rs).
pub(in crate::reply) fn offered_work(me: PersonId, asker: PersonId, g: &Ground, tr: &Trade, reg: Register) -> Option<SpeechPlan> {
    let q = answers::query::Query { me, asker, now: g.sim.now(), g, tr };
    let op = answers::offers::first_posted(&q)?;
    answers::offers::tell_line(&q, &op, direct(reg))
}

/// The offer this resident has just told the asker: the first one they may tell, when their last line in the talk
/// was its line or one of its facts (the need, the pay, whom to ask).
pub(in crate::reply) fn offer_in_talk(me: PersonId, asker: PersonId, ctx: &Context, g: &Ground, tr: &Trade, reg: Register) -> Option<crate::opportunity::Opportunity> {
    let q = answers::query::Query { me, asker, now: g.sim.now(), g, tr };
    let op = answers::offers::first_to_tell(&q)?;
    // The opening stays the matter of the talk while the one who needs the help is the newest thing named in it, bar the work,
    // the place of it and the two who talk: a ware priced, a place asked about or another person asked about ends it.
    let named = op.issuer != me && {
        let seen = ctx.referents();
        let ours = |k: RefKind| match k {
            RefKind::Person(p) => p == op.issuer || p == me || p == asker,
            RefKind::Place(p) => Some(p) == op.place,
            // A kind named is a new matter only when it is a ware of the world's item table (a reward or a start is none).
            RefKind::Kind(c) => lingua::concepts::from_mcl(c).is_none_or(|k| kind_of(k).is_none()),
            RefKind::Thing(_) => false,
        };
        seen.iter().filter(|r| r.kind == RefKind::Person(op.issuer)).map(|r| r.turn).max()
            .is_some_and(|since| !seen.iter().any(|r| r.turn > since && !ours(r.kind)))
    };
    let Some(said) = tr.again.and_then(|p| p.utt.content.as_ref()) else { return named.then_some(op) };
    let whole = answers::offers::tell_line(&q, &op, direct(reg)).and_then(|p| p.utt.content);
    // The line the world's hearsay gave is a need of help as well ("Kana Brantham needs help."): it names the opening told; so
    // do the lines of its pay, its place and whom to ask.
    let job = |a: &Arg| matches!(a, Arg::Thing { concept: Concept::Job | Concept::Work, .. });
    let need = said.pred == Concept::Need && matches!(said.thing, Arg::Thing { concept: Concept::Help, .. });
    let fact = matches!(said.pred, Concept::Pay | Concept::Ask) || (said.pred == Concept::Be && job(&said.agent));
    (whole.as_ref() == Some(said) || need || fact || named).then_some(op)
}

/// "I want that job." said after an offer was told. A request is taken up by the engine's own speech operation
/// (`answers::takeup`, as "I will do it" to the one who backs it); a spoken offer is taken through `Life::accept_spoken`
/// (`Deed::TakeOffer`); work the resident does not give, or that cannot be taken, is answered by whom to ask and where.
pub(in crate::reply) fn take_offer(me: PersonId, asker: PersonId, op: &crate::opportunity::Opportunity, g: &Ground, tr: &Trade, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    use crate::opportunity::Origin;
    let now = g.sim.now();
    if op.issuer == me {
        match op.origin {
            Origin::Request(_) => {
                let mut k = Content::new(Concept::Do);
                k.agent = Arg::Speaker;
                let ask = answers::takeup::Ask { me, asker, now, reg: direct(reg), g, again: tr.again };
                let (said, deed) = answers::takeup::reply(&ask, Act::Promise, &k)?;
                return Some((said, deed, 3 + slow));
            }
            Origin::Spoken(_) => {
                if crate::opportunity::can_accept_at(op, asker, now).is_err() {
                    return Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow));
                }
                return Some((plan(Act::Accept, None, Certainty::Sure, reg), Some(Deed::TakeOffer { id: op.id.0 }), 3 + slow));
            }
            _ => {}
        }
    }
    ask_whom(me, asker, op, g, reg, slow)
}

/// Whom to ask about an offer, and where: "You should ask Kana at Sarner Goods." The way to a job one is not given outright.
pub(in crate::reply) fn ask_whom(me: PersonId, asker: PersonId, op: &crate::opportunity::Opportunity, g: &Ground, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let world = g.sim.world();
    let issuer = world.people.get(op.issuer.index())?;
    let who = if op.issuer == asker { Np::Addressee } else if op.issuer == me { Np::Speaker } else { Np::Name(issuer.name.clone()) };
    let mut say = Say::new(Act::Assert, Concept::Ask).agent(Np::Addressee).patient(who).verb_group(None, None, lingua::mcl::Modality::Should);
    if let Some(p) = op.place {
        say = say.place(Np::site(world.place(p).name.clone(), p.0));
    }
    Some((say.certainty(Certainty::Sure).register(direct(reg)).plan(), None, 3 + slow))
}

/// A work-seeker hears who needs a hand, or receives a short answer when no work is known.
pub(crate) fn work_step(me: PersonId, asker: PersonId, g: &Ground, tr: &Trade, reg: Register) -> Option<SpeechPlan> {
    if let Some(said) = offered_work(me, asker, g, tr, reg) {
        return Some(said);
    }
    if tr.intent && asker.index() >= g.sim.bodies().len() {
        if let Some(said) = posted_hands(me, asker, g, tr, reg) {
            return Some(said);
        }
    }
    if let Some(who) = needs_a_hand(me, asker, g, tr) {
        return Some(Say::new(Act::Assert, Concept::Need).agent(who).thing(Np::Bare(Concept::Help)).register(direct(reg)).plan());
    }
    if tr.intent && asker.index() >= g.sim.bodies().len() {
        // A posting is public: a request still open is named though no one here backs it or is known (RAPORT A5).
        let ask = answers::news::Ask { me, asker, now: g.sim.now(), reg: direct(reg), g, mentioned: &[] };
        if let Some(posted) = answers::notice::board_line(&ask) {
            return Some(posted);
        }
        return Some(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Work)).no().register(direct(reg)).plan());
    }
    let world = g.sim.world();
    let farmer = world.people.iter().find(|p| p.id != me && p.id != asker && trade_concept(&p.trade) == Some(Concept::Farmer))?;
    let who = person_arg(g, tr, farmer.id)?;
    Some(Say::new(Act::Request, Concept::Ask).agent(Np::Addressee).patient(who).register(reg).plan())
}

/// A hungry player is told where the bread is and, when `me` sells it, its price.
pub(in crate::reply) fn food_step(me: PersonId, asker: PersonId, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Vec<SpeechPlan> {
    let world = g.sim.world();
    let Some(inn) = world.places.iter().find(|p| p.kind == world::PlaceKind::Tavern).map(|p| p.id) else { return Vec::new() };
    let Some(l) = g.living else { return Vec::new() };
    if !stock_claim::loaf_for_sale(l, world, inn) {
        return Vec::new();
    }
    let mut out = vec![Say::new(Act::Assert, Concept::Have).agent(Np::The(Concept::Inn)).thing(Np::Bare(Concept::Bread)).register(direct(reg)).plan()];
    let mut ask = Content::new(Concept::Cost);
    ask.thing = Arg::Thing { concept: Concept::Bread, det: Det::Bare, referent: None };
    if !own_things(g, me, Kind::Loaf).is_empty() {
        if let Some((p, _, _)) = price(me, asker, &ask, ctx, g, reg, slow, tr.quote()) {
            out.push(p);
        }
    }
    out
}

pub(in crate::reply) fn whose(me: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let unsure = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    let Arg::Thing { concept, .. } = c.agent else { return Some((unsure(reg), None, 3 + slow)) };
    let found = kind_of(concept).and_then(|k| seen_of(me, k, g).first().copied());
    let (Some(id), Some(l)) = (found, g.living) else { return Some((unsure(reg), None, 3 + slow)) };
    ctx.mention(RefKind::Thing(id.0));
    let t = l.things.get(id)?;
    let mut say = Say::new(Act::Assert, Concept::Own).thing(the(concept, Some(id)));
    match t.owner {
        Owner::Person(p) if p == me => say = say.agent(Np::Speaker),
        Owner::Person(p) if household(g, me, p) => {
            let name = g.sim.world().people.get(p.index())?.name.clone();
            say = say.agent(Np::Name(name));
        }
        // Whose a thing is, is not shown to anyone outside the owner's household.
        _ => return Some((unsure(reg), None, 3 + slow)),
    }
    Some((answers::Said::said(say.register(direct(reg))), None, 3 + slow))
}

/// "I don't have one": a plain no for a thing of a kind nobody here keeps.
pub(in crate::reply) fn no_have(concept: Concept, reg: Register) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(concept)).no().register(direct(reg)).plan()
}

/// How the road goes, said from the town's project state by one who knows of it, in lines the composer words
/// from their own message (6L8; the old realizer's status idiom is gone): "I don't know of a road.", "The road
/// has not been started.", "The road has 12 of its 40 tiles.", "The road is ready.", "The road is not ready,
/// because they don't have a hammer."
pub(in crate::reply) fn status(me: PersonId, c: &Content, g: &Ground, reg: Register) -> SpeechPlan {
    let kind = match &c.thing {
        Arg::Thing { concept, .. } => *concept,
        _ => Concept::Road,
    };
    let seen = g.projects.list().iter().rev().find(|p| {
        let involved = p.proposer == me || p.pledges.iter().any(|pl| pl.who == me);
        involved || matches!(p.state, project::State::Working | project::State::Done | project::State::Stalled(_))
    });
    let Some(p) = seen else {
        return Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::A(kind)).no().register(direct(reg)).plan();
    };
    let (done, all) = (p.done as u32, p.plan.len() as u32);
    let ready = || Say::new(Act::Assert, Concept::Be).agent(Np::The(kind)).quality(lingua::marks::Quality::Ready);
    let say = if let project::State::Stalled(why) = p.state {
        let mut r = Say::new(Act::Assert, Concept::Have).agent(Np::They).no();
        if let project::Stall::NoTool(t) = why {
            if let Some(cn) = concept_of(t) {
                r = r.thing(Np::A(cn));
            }
        }
        ready().no().because(r)
    } else if all > 0 && done >= all {
        ready()
    } else if done == 0 {
        Say::new(Act::Assert, Concept::Start)
            .agent(Np::Unknown)
            .thing(Np::The(kind))
            .verb_group(Some(lingua::mcl::Tense::Now), Some(lingua::mcl::Aspect::Done), lingua::mcl::Modality::None)
            .no()
    } else {
        Say::new(Act::Assert, Concept::Have).agent(Np::The(kind)).thing(Np::Name(format!("{done} of its {all} tiles")))
    };
    say.register(direct(reg)).plan()
}

pub(in crate::reply) fn road(me: PersonId, c: &Content, g: &Ground, reg: Register, slow: u32, player: bool) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let late = 6 + slow;
    let Some(l) = g.living else { return Some((plan(Act::Assert, None, Certainty::DontKnow, reg), None, late)) };
    let world = g.sim.world();
    let p = world.people.get(me.index())?;
    let entry = |id: kernel::PlaceId| world.places.get(id.index()).map(|x| x.entry);
    let trips: Vec<(world::Pos, world::Pos)> =
        if p.home != p.work { entry(p.home).zip(entry(p.work)).into_iter().collect() } else { Vec::new() };
    let needs = project::Projects::needs(&l.terrain, &trips);
    let mut road = Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).register(direct(reg));
    if let Some(n) = np_of(&c.thing) {
        road = road.thing(n);
    }
    // An opinion carries its reason: whether they walk the route themselves.
    let walks = |neg: bool| {
        let mut r = Say::new(Act::Assert, Concept::Go).agent(Np::Speaker).negated(neg);
        let destination = np_of(&c.place).or_else(|| {
            player.then(|| world.places.get(p.work.index()).map(|place| Np::Name(place.name.clone()))).flatten()
        });
        if let Some(n) = destination {
            r = r.place(n);
        }
        r
    };
    let Some(need) = needs.first() else {
        return Some((road.no().because(walks(true)).plan(), None, late));
    };
    let same = |a: world::Pos, b: world::Pos| (a, b) == (need.from, need.to) || (a, b) == (need.to, need.from);
    let open = g.projects.list().iter().find(|pr| {
        let project::Kind::Road { from, to } = pr.kind;
        same(from, to) && !matches!(pr.state, project::State::Done | project::State::Abandoned(_))
    });
    match open {
        Some(_) if !g.projects.norms().cooperates(me) => Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, late)),
        Some(pr) => Some((plan(Act::Accept, None, Certainty::Sure, reg), Some(Deed::Support(pr.id)), late)),
        None => {
            // Agreeing is not pledging: they say they need it, and why.
            Some((road.because(walks(false)).plan(), None, late))
        }
    }
}

/// True when the body of a person is asleep.
pub fn asleep(g: &Ground, who: PersonId) -> bool {
    g.sim.bodies().get(who.index()).is_some_and(|b| b.activity == Activity::Sleep)
}
