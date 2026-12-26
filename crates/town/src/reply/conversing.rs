//! The answers a dialogue kind carries before any reading: the trade response, the ground of a dialogue and its turn. Split out of `reply.rs` (card D09).

use super::*;

/// A surface variation never creates a price, commitment or stock report.
/// Use only the actual plan and a standing offer between the two speakers.
pub(super) fn trade_response(dialogue: Dialogue, heard: &Analysis, plan: &SpeechPlan, g: &Ground, tr: &Trade)
    -> Option<lingua::response::Response> {
    use lingua::response::Response as R;
    let c = plan.utt.content.as_ref()?;
    let [r] = heard.sentences.as_slice() else { return None };
    match (plan.utt.act, c.pred) {
        (Act::Offer, Concept::Buy) if c.agent == Arg::Speaker && !c.neg => {
            let Arg::Thing { concept: item, .. } = c.thing else { return None };
            Some(R::Bid { item, qty: c.qty, coins: c.coins? })
        }
        (Act::AskWh(Wh::What), Concept::Sell) if c.agent == Arg::Addressee && c.thing == Arg::Asked => Some(R::AskGoods),
        (Act::Assert, Concept::Buy) if c.agent == Arg::Speaker && c.neg && is_thing(&c.thing, Concept::Thing) => Some(R::NotBuying),
        (Act::Assert, Concept::Sell) if c.agent == Arg::Speaker && is_thing(&c.thing, Concept::Thing) && matches!(c.place, Arg::Name(_)) => {
            let Arg::Name(site) = &c.place else { return None };
            let id = g.sim.world().places.iter().find(|p| p.name == *site)?.id.0;
            Some(R::GoodsAt { site: site.clone(), id, mine: !c.neg })
        }
        (Act::Assert, Concept::Buy) if c.agent == Arg::Speaker && c.neg
            && matches!(r.utt.act, Act::Offer | Act::AskIf | Act::AskWh(Wh::HowMuch)) => {
            let Arg::Thing { concept, .. } = c.thing else { return None };
            Some(R::NoBid { item: concept, question: r.utt.act, lot: r.utt.content.as_ref()?.coins.is_some() })
        }
        (Act::Assert, Concept::Have) if c.agent == Arg::Speaker && c.neg => {
            let Arg::Thing { concept, .. } = c.thing else { return None };
            if kind_of(concept).is_none() { return None; }
            match (r.utt.act, r.utt.content.as_ref()?.pred) {
                (Act::AskWh(Wh::HowMuch), Concept::Cost) => Some(R::NoPrice(concept)),
                (Act::AskIf, Concept::Sell) => Some(R::SoldOut(concept)),
                _ => None,
            }
        }
        (Act::Assert, Concept::Sell) if c.agent == Arg::Speaker && c.neg &&
            matches!(c.thing, Arg::Thing { concept: Concept::Thing, referent: None, .. }) =>
            Some(R::NoWares { explain: false }),
        (Act::Assert, Concept::Sell) if !c.neg && c.link.as_ref()?.op == lingua::mcl::Op::And => {
            let link = c.link.as_ref()?;
            let items = std::iter::once(c).chain(&link.others).map(|part| {
                if part.pred != Concept::Sell || part.agent != Arg::Speaker || part.neg
                    || part.qty.is_some() || part.coins.is_some() { return None; }
                match part.thing { Arg::Thing { concept, det: Det::Bare, .. } => Some(concept), _ => None }
            }).collect::<Option<Vec<_>>>()?;
            Some(R::Wares { items, invitation: matches!(dialogue, Dialogue::Invite { .. }) })
        }
        (Act::Assert, Concept::Cost) if !c.neg => {
            let counter = r.utt.act == Act::Propose && r.utt.content.as_ref()?.pred == Concept::Pay;
            if !counter && !(r.utt.act == Act::Refuse && r.utt.content.as_ref()?.pred == Concept::Buy) { return None; }
            let q = g.quote?;
            let Arg::Thing { referent: Some(id), .. } = c.thing else { return None };
            if q.thing.0 != id || u32::from(q.qty) != c.qty.unwrap_or(1) || q.coins != c.coins? { return None; }
            let ask = standing(q.me, q.asker, &q, g, tr.stock())?.2?;
            (q.coins == floor_of(ask)).then_some(R::LastPrice { coins: q.coins, counter })
        }
        _ => None,
    }
}

/// What the reply to a kind of talk rests on, when the whole group shares one ground (docs/lingua.md 22.16). A part that an
/// arm or an answer function grounded more exactly keeps its own (`Turn::with_basis` fills only the unset ones).
pub(super) fn dialogue_ground(dialogue: Dialogue) -> crate::basis::Basis {
    use crate::basis::Basis as B;
    match dialogue {
        Dialogue::Ordinary => B::Unset,
        Dialogue::Take(_) | Dialogue::Select(_) | Dialogue::Unquoted | Dialogue::Requote { .. } | Dialogue::QuoteDetail { .. } | Dialogue::QuoteSize { .. } | Dialogue::CheckPrice { .. }
        | Dialogue::Payment(_) | Dialogue::DeclineItem(_) | Dialogue::DeliveryOffer { .. } | Dialogue::WhichItem | Dialogue::Prices
        | Dialogue::Withdraw | Dialogue::AskedToBuy | Dialogue::Referral { .. } => B::World("trade"),
        Dialogue::StockReason(_) | Dialogue::WaresReason | Dialogue::Invite { .. } => B::World("stock"),
        Dialogue::RefusalReason(_) | Dialogue::Condition(_) | Dialogue::Personal(..) => B::SelfModel,
        Dialogue::AbsentKin(_) | Dialogue::Kin(..) | Dialogue::Residence(_) => B::World("household"),
        Dialogue::WhichPlace | Dialogue::Route { .. } | Dialogue::Site { .. } => B::World("places"),
        Dialogue::Work(..) => B::World("routine"),
        Dialogue::Notice(_) => B::World("requests"),
        Dialogue::Family(_) => B::Inferred("family"),
        Dialogue::Truth => B::Inferred("truth"),
        Dialogue::Challenge { topic: Some(topic), .. } => B::Held(topic),
        // A set phrase, a question back or a repair states nothing of the world; the day account and the story name the
        // memory they come from in their own arms.
        Dialogue::WhichPeople | Dialogue::WhichRelative(_) | Dialogue::CheckWord(_) | Dialogue::DropWord | Dialogue::WhichReason | Dialogue::Rephrase
        | Dialogue::UnresolvedRecall | Dialogue::WhichQuestion | Dialogue::Lapsed | Dialogue::NotAName | Dialogue::Unclear | Dialogue::Whole | Dialogue::All { .. }
        | Dialogue::Challenge { .. } => B::Formula,
        Dialogue::DayAccount(_) | Dialogue::DayMore(_) | Dialogue::ToldMore | Dialogue::Legend { .. } | Dialogue::Story(_) | Dialogue::StoryOf(_) => B::Unset,
    }
}

/// What is said to a line that points back to a question of the resident's own that lapsed: that it was asked some time ago. A
/// typed plan with no price, no thing and no deed, so nothing it once rested on comes back.
pub fn lapsed_plan(reg: Register) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Ask).agent(Np::Speaker).patient(Np::Addressee).time(Time::Earlier).register(reg).plan()
}

/// An invitation, an objection and a repair are all non-committing.
#[allow(clippy::too_many_arguments)]
pub(super) fn conversation(dialogue: Dialogue, me: PersonId, asker: PersonId, ctx: &Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Turn {
    conversation_turn(dialogue, me, asker, ctx, g, now, bias, tr).with_basis(dialogue_ground(dialogue))
}

impl Quote {
    /// The scope and the numbers the resident can actually state. Never round a unit price.
    pub(crate) fn detail(self, scope: lingua::asked::QuoteAsk) -> Option<(lingua::asked::QuoteAsk, u32, u32)> {
        use lingua::asked::QuoteAsk;
        let qty = u32::from(self.qty);
        if qty == 0 { return None; }
        Some(match scope {
            QuoteAsk::Unit if self.coins.is_multiple_of(qty) => (scope, 1, self.coins / qty),
            QuoteAsk::Unit => (QuoteAsk::Total, qty, self.coins),
            QuoteAsk::Total | QuoteAsk::Quantity => (scope, qty, self.coins),
        })
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn conversation_turn(dialogue: Dialogue, me: PersonId, asker: PersonId, ctx: &Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Turn {
    use lingua::asked::{Kin, Notice, Payment, Personal, Route};
    use lingua::response::Response as R;
    let (grudge, heated) = stance(me, asker, g, tr.suspicion);
    let willing = i16::from(willing_toward(me, asker, g)) + i16::from(bias) - tr.suspicion.clamp(0, 100) as i16 / 2;
    let reg = if heated || grudge || tr.listening.is_some_and(|l| l < 30) { Register::Curt } else { register_for(me, asker, g) };
    let latency = 2 + slowness(me, g);
    let response = match dialogue {
        Dialogue::Ordinary => unreachable!(),
        Dialogue::RefusalReason(LoanGround::Trust) => R::Unfamiliar,
        Dialogue::RefusalReason(LoanGround::Stored) => R::NotCarrying,
        Dialogue::RefusalReason(LoanGround::CoinPolicy) => R::NoCoinLoans,
        Dialogue::RefusalReason(LoanGround::Needed(item)) => {
            let plan = Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::The(item)).register(reg).plan();
            return Turn::one(plan, None, latency);
        }
        Dialogue::RefusalReason(LoanGround::Stated) => {
            if let Some(cause) = stated_cause(tr.again) {
                return Turn::one(Say::of_content(Act::Assert, cause).register(reg).plan(), None, latency);
            }
            R::NoRecord
        }
        _ if grudge => R::Decline,
        Dialogue::WhichPeople => R::WhichPeople,
        Dialogue::WhichRelative(kind) => return Turn::one(lingua::say::which_of(kind, reg), None, latency),
        Dialogue::CheckWord(d) => R::CheckWord(d),
        Dialogue::DropWord => R::Continue,
        Dialogue::WhichReason => R::WhichReason,
        Dialogue::WaresReason if !GOODS.into_iter().any(|k| would_sell(k, me, asker, g, tr)) =>
            R::NoWares { explain: true },
        Dialogue::WaresReason => R::NoRecord,
        Dialogue::StockReason(c) => R::StockReason(c),
        Dialogue::Condition(query) => {
            use lingua::marks::Quality;
            use lingua::asked::Condition;
            let well = |p: &SpeechPlan| p.utt.act == Act::Assert && p.utt.content.as_ref().is_some_and(|c|
                c.agent == Arg::Speaker && c.pred == Concept::Be && !c.neg &&
                matches!(c.quality, Some(Quality::Well | Quality::Fine | Quality::Good)));
            let plan = if answers::me::Me::of(me, asker, now, g).is_some_and(|state| state.health < 60) {
                Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(Quality::Hurt).register(reg).plan()
            } else { how_i_am(me, g, now, reg) };
            let same = tr.again.is_some_and(well);
            let wording = well(&plan) && query != Condition::General;
            let mut answer = Turn::one(plan, None, latency);
            if wording { answer.parts[answer.main].response = Some(R::Well { query, same }.into()); }
            return answer;
        }
        Dialogue::AbsentKin(subject) => R::AbsentKin(subject),
        Dialogue::Residence(asked) => {
            let world = g.sim.world();
            match world.people.get(me.index()).and_then(|p| world.places.get(p.home.index())) {
                Some(home) => R::Residence { home: home.id.0, name: home.name.clone(), asked },
                None => R::NoRecord,
            }
        }
        Dialogue::Work(question, site) => {
            let a = answers::own::Ask { me, asker, now, reg, g };
            if let Some(plans) = answers::work::owners(&a, question, site) {
                return Turn::of(plans, 0, None, latency);
            }
            answers::work::answer(&a, question, site).unwrap_or(R::Decline)
        }
        Dialogue::WhichPlace => R::WhichPlace,
        Dialogue::Route { query, .. } | Dialogue::Site { query, .. } => {
            use answers::place::{self, NEAR, WALK};
            use lingua::response::Range;
            let a = place::Ask { me, asker, now, reg, g };
            let from_home = query == Route::FromHome;
            let (destination, found) = match dialogue {
                Dialogue::Site { id, kind, .. } => (kind, place::route_to(&a, PlaceId(id), from_home)),
                Dialogue::Route { destination, .. } => (destination, place::route(&a, destination, from_home)),
                _ => unreachable!("only a question about a place comes here"),
            };
            if let Some(place) = found {
                let tiles = place.dx.abs().max(place.dy.abs());
                let range = if place.here || tiles == 0 { Range::Here }
                    else if tiles <= NEAR { Range::Near }
                    else if tiles <= WALK { Range::Walk }
                    else { Range::Far };
                R::Route { query, destination, id: place.id.0, name: place.name, dx: place.dx, dy: place.dy, range }
            } else { R::UnknownPlace(destination) }
        }
        Dialogue::Kin(topic, subject) => {
            use answers::own::{self, Household};
            let a = own::Ask { me, asker, now, reg, g };
            let scope = match subject {
                Concept::Spouse => Household::Spouse,
                Concept::Child => Household::Children,
                _ => Household::Family,
            };
            let detail = match topic {
                Kin::Housemates => Some(own::housemates(&a).map_or(R::Decline, R::Housemates)),
                Kin::Partner => own::relative_names(&a, scope).and_then(|names| names.into_iter().next()).map(R::Spouse),
                Kin::FamilyNear => own::family_distance(&a, scope).map(|tiles| {
                    use lingua::response::Range;
                    let range = if tiles <= answers::place::NEAR { Range::Near }
                        else if tiles <= answers::place::WALK { Range::Walk } else { Range::Far };
                    R::FamilyNear(range)
                }),
                Kin::Residence => own::family_homes(&a, scope)
                    .filter(|homes| !homes.is_empty()).map(|homes| R::Relatives { subject, homes }),
                _ => None,
            };
            if let Some(detail) = detail {
                detail
            } else if let Some(plan) = own::household(&a, scope) {
                return Turn::one(plan, None, latency);
            } else { R::Decline }
        }
        Dialogue::CheckPrice { offer, proposed } if Some(offer) == open_quote(g, me, asker) && tr.open == [offer] => {
            if let Some((_, concept, Some(ask))) = standing(me, asker, &offer, g, tr.stock()) {
                let (coins, acceptable) = counter_price(proposed, offer.coins, ask);
                let mut turn = Turn::one(cost_plan(concept, offer.thing, offer.qty, coins, reg), None, latency);
                turn.parts[turn.main].response = Some(R::PriceCheck { coins, acceptable }.into());
                return turn;
            }
            R::Decline
        }
        Dialogue::QuoteDetail { offer, scope } => {
            if tr.open == [offer] && open_quote(g, me, asker) == Some(offer) {
                let item = g.living.and_then(|l| l.things.get(offer.thing)).and_then(|t| concept_of(t.kind));
                if let (Some(item), Some((scope, qty, coins))) = (item, offer.detail(scope)) {
                    // A plain noun carries no stack reference and cannot issue a price.
                    let plan = Say::new(Act::Assert, Concept::Cost).thing(Np::The(item)).qty(qty).coins(coins).register(reg).plan();
                    let mut turn = Turn::one(plan, None, latency);
                    let part = &mut turn.parts[turn.main];
                    let mut response: ExplicitResponse = R::QuoteDetail { scope, qty: u32::from(offer.qty), coins }.into();
                    // A unit share loses the lot it belongs to in an isolated Cost message.
                    // Only the complete lot may be recalled as an independent assertion.
                    response.complete = scope != lingua::asked::QuoteAsk::Unit && part.said.lost.is_empty()
                        && matches!(&part.said.op, lingua::mcl::Operation::Say { message, .. } if message.validate().is_ok());
                    part.response = Some(response);
                    return turn;
                }
            }
            R::WhichItem
        }
        // A later quote, a different customer or lost stock cannot supply the missing item.
        Dialogue::Requote { offer, requested } => {
            if tr.open == [offer] && open_quote(g, me, asker) == Some(offer) {
                if let Some((plan, delay)) = priced_count(offer, requested, g, reg, slowness(me, g), tr.stock()) {
                    return Turn::one(plan, None, delay);
                }
            }
            R::WhichItem
        }
        Dialogue::QuoteSize { offer, requested } if Some(offer) == open_quote(g, me, asker) && tr.open.contains(&offer) => {
            let item = g.living.and_then(|l| l.things.get(offer.thing)).and_then(|t| concept_of(t.kind));
            if let Some(item) = item {
                let actual = u32::from(offer.qty);
                let plan = Say::new(Act::Assert, Concept::Cost).thing(Np::The(item)).qty(actual)
                    .coins(offer.coins).register(reg).plan();
                let mut turn = Turn::one(plan, None, latency);
                turn.parts[turn.main].response = Some(R::QuoteSize { requested, actual }.into());
                return turn;
            }
            R::WhichItem
        }
        // The prices open no offer; with nothing to price, which ware is meant is asked.
        Dialogue::Prices => {
            let plans = price_list(me, asker, g, reg, tr);
            if !plans.is_empty() {
                return Turn::of(plans, 0, None, latency);
            }
            R::WhichItem
        }
        Dialogue::WhichItem | Dialogue::QuoteSize { .. } | Dialogue::CheckPrice { .. } |
        Dialogue::Take(_) | Dialogue::Select(_) | Dialogue::Unquoted => R::WhichItem,
        Dialogue::Payment(Payment::Withdraw) | Dialogue::DeclineItem(_) | Dialogue::Withdraw => R::Agreed,
        Dialogue::DeliveryOffer { interested: true, .. } => R::AwaitDelivery,
        Dialogue::DeliveryOffer { item, interested: false } => R::DeclineDelivery(item),
        Dialogue::Payment(Payment::Repay) => R::NoLoan,
        Dialogue::Payment(Payment::Credit | Payment::Later) => R::CashOnly,
        Dialogue::Payment(Payment::CannotPay) => R::ComeBack,
        Dialogue::DayAccount(_) | Dialogue::DayMore(_) => {
            let ask = answers::own::Ask { me, asker, now, reg, g };
            // Asked to go on, the resident tells what it has not told yet; asked again, it begins again.
            let (day, told) = match dialogue {
                Dialogue::DayMore(day) => (Some(day), tr.told),
                Dialogue::DayAccount(day) => (day, &[][..]),
                _ => unreachable!("only an account of a day comes here"),
            };
            if let (Some(day), Some(memory)) = (day, tr.memory) {
                let mut rows = answers::day::account_with_sources(&ask, memory, day);
                rows.retain(|row| !told.contains(&row.source));
                rows.truncate(PLAN_CAP);
                if !rows.is_empty() {
                    let sources: Vec<u64> = rows.iter().map(|row| row.source).collect();
                    let mut turn = Turn::of(rows.into_iter().map(|row| row.plan).collect(), 0, None, latency);
                    for (part, source) in turn.parts.iter_mut().zip(sources) {
                        part.source = Some(source);
                        part.basis = crate::basis::Basis::Mem(source);
                    }
                    if tr.aside && matches!(dialogue, Dialogue::DayMore(_)) {
                        turn.parts[0].link = Link::Resume;
                    }
                    return turn;
                }
            }
            if told.is_empty() { R::NoRecord } else { R::NothingMore }
        }
        Dialogue::Legend { cursor, another } => {
            let q = answers::query::Query { me, asker, now, g, tr };
            if let Some(turn) = answers::canon::tale(&q, reg, Some((cursor, another))) {
                return turn;
            }
            if another { R::NoRecord } else { R::NothingMore }
        }
        Dialogue::ToldMore => {
            let q = answers::query::Query { me, asker, now, g, tr };
            if let Some(turn) = tr.telling.and_then(|m| answers::telling::more(&q, m, tr.told, reg)) {
                return turn;
            }
            R::NothingMore
        }
        Dialogue::Story(lingua::asked::Story::Stop) => R::Agreed,
        Dialogue::Story(_) | Dialogue::StoryOf(_) => {
            use answers::telling::{about, Answer, Point};
            use lingua::asked::Story;
            let ask = answers::own::Ask { me, asker, now, reg, g };
            let (question, named) = match dialogue {
                Dialogue::Story(question) => (question, None),
                Dialogue::StoryOf(source) => (Story::First, Some(source)),
                _ => unreachable!("only a question about an account comes here"),
            };
            let point = match question {
                Story::Who => Point::Who,
                Story::Why => Point::Why,
                Story::When => Point::When,
                Story::Where => Point::Where,
                Story::First | Story::Last | Story::Next | Story::Another | Story::Again | Story::Stop | Story::About(_) => Point::What,
            };
            let mut kept_back = false;
            let found = tr.memory.and_then(|memory| {
                // "That" is the last thing said that has an answer to this; the first and the last are of the whole story.
                let one = match question {
                    _ if named.is_some() => named,
                    Story::First => tr.told.first().copied(),
                    Story::Last => tr.told.last().copied(),
                    _ => None,
                };
                let these: Vec<u64> = one.map_or_else(|| tr.recent.iter().rev().copied().collect(), |source| vec![source]);
                use crate::trace::{observe_recall as record, RecallEvent::*};
                these.into_iter().find_map(|source| match about(&ask, memory, source, point) {
                    Answer::Told(plan) => {
                        record(tr.trace, || Selected { route: "story", fp: source });
                        Some((source, plan))
                    }
                    Answer::NotTold(why) => {
                        record(tr.trace, || Reason(match why {
                            answers::day::Withheld::Private => "story-private",
                            answers::day::Withheld::Unnamed => "story-unnamed",
                            answers::day::Withheld::Rule => "story-rule",
                        }));
                        kept_back = true;
                        None
                    }
                    Answer::NotKept => { record(tr.trace, || Reason("story-not-kept")); None }
                    Answer::Gone => { record(tr.trace, || Reason("story-gone")); None }
                })
            });
            if let Some((source, plan)) = found {
                let mut turn = Turn::one(plan, None, latency);
                turn.parts[turn.main].source = Some(source);
                turn.parts[turn.main].basis = crate::basis::Basis::Mem(source);
                return turn;
            }
            match question {
                _ if kept_back => R::Decline,
                Story::Why => R::NoReason,
                _ => R::NoRecord,
            }
        }
        Dialogue::Family(question) => {
            use answers::families as family;
            let ask = family::Ask { me, asker, now, heard: tr.heard.unwrap_or(now), reg: direct(reg), g, memory: tr.memory, debts: tr.debts, tr, chain: tr.chain, episodes: tr.episodes, tongue: crate::speech::default_tongue() };
            let found = family::choose(question.answer_family(), &tr.modes, tr.family_trace, || match question {
                Family::Close(whom) => family::acquaintance(&ask, whom),
                Family::Waiting(whom) => family::waiting(&ask, whom),
                Family::WhyLeft => family::why_left(&ask),
                Family::Way { mine, goods } => family::ways(&ask, mine, goods),
                Family::Known(question) => answers::sources::about_last(&ask, question),
                Family::Matter { event, whom } => answers::quarrels::matter(&ask, event, whom),
                Family::TaskOutcome(good) => family::task_outcome(&ask, good),
            });
            match found {
                Some(answer) => {
                    let mut turn = Turn::one(answer.plan, None, latency);
                    turn.parts[turn.main].source = answer.source;
                    // A question about the source keeps the ground of what it is about, so the next one asks about the same thing.
                    if let (Family::Known(_), Some((basis, _))) = (question, tr.said_on) {
                        turn.parts[turn.main].basis = basis;
                    }
                    if answer.basis != crate::basis::Basis::Unset {
                        turn.parts[turn.main].basis = answer.basis;
                    } else if matches!(answer.words, Some(R::NoRecord | R::NoReason)) {
                        turn.parts[turn.main].basis = crate::basis::Basis::Inferred("nothing-held");
                    }
                    turn.parts[turn.main].why = answer.why;
                    turn.parts[turn.main].response = answer.words.map(Into::into);
                    return turn;
                }
                None if matches!(question, Family::Known(_)) => R::WhichClaim,
                None => return Turn::one(answers::nonanswer::not_known(None, reg), None, latency),
            }
        }
        Dialogue::Notice(topic) => {
            let seen = mentioned_kinds(ctx, tr);
            let ask = answers::news::Ask { me, asker, now, reg: direct(reg), g, mentioned: &seen };
            let listed = topic == Notice::NeedWork && offered_work(me, asker, g, tr, reg).is_some();
            // With `memory` the news is told by weight (answers/news/weight.rs).
            if tr.memory.is_some() && matches!(topic, Notice::News | Notice::More | Notice::Today) {
                let persons = tr.memory.map(|_| answers::news::spoken_of(ctx, me, asker));
                if let Some((plan, event)) = answers::news::next_event(&ask, topic == Notice::Today, tr.delivered_news, None, persons.as_deref()) {
                    let mut turn = Turn::one(plan, None, latency);
                    turn.parts[0].event = Some(event);
                    return turn;
                }
            } else if let Some(plan) = answers::news::another(&ask, topic, tr.reports).filter(|_| !listed) {
                return Turn::one(plan, None, latency);
            }
            // "I need work." is answered as news_asked answers it: the posted work, else the one who needs a hand.
            if topic == Notice::NeedWork {
                if let Some(said) = offered_work(me, asker, g, tr, reg) {
                    return Turn::one(said, None, latency);
                }
                if let Some(said) = posted_hands(me, asker, g, tr, reg) {
                    return Turn::one(said, None, latency);
                }
                if let Some(who) = needs_a_hand(me, asker, g, tr) {
                    let said = Say::new(Act::Assert, Concept::Need).agent(who).thing(Np::Bare(Concept::Help)).register(direct(reg)).plan();
                    return Turn::one(said, None, latency);
                }
            }
            match topic {
                Notice::Today => R::NoNewsToday,
                Notice::News if tr.reports.is_empty() => {
                    let none = if tr.memory.is_some() { answers::news::nothing_much(direct(reg)) } else { answers::news::tell(&ask, answers::news::Want::News) };
                    return Turn::one(none, None, latency);
                }
                Notice::News | Notice::More => R::NoMoreNews,
                Notice::OtherHelp => R::NoOtherHelp,
                Notice::Jobs | Notice::NeedWork => R::NoJobs,
                Notice::Hiring => R::NoHiring,
                Notice::HiringHere => R::NoJobHere,
            }
        }
        Dialogue::Personal(Personal::Newcomer, _) => R::Welcome,
        Dialogue::Personal(Personal::Glad, _) => R::Appreciate,
        Dialogue::Personal(Personal::Purpose, Some(item)) => {
            let used = kind_of(item).is_some_and(|kind| !own_things(g, me, kind).is_empty()
                && (needs_tool(me, kind, g) || (kind == Kind::Hammer &&
                    g.sim.world().people.get(me.index()).is_some_and(|p| matches!(p.trade.as_str(), "smith" | "carpenter")))));
            if used { R::ToolUse(item) } else { R::NoRecord }
        }
        Dialogue::Personal(Personal::Purpose, None) => R::WhichItem,
        Dialogue::Personal(topic @ (Personal::Need(_) | Personal::Help), _) => {
            let requested = match topic { Personal::Need(item) => item, _ => None };
            let need = |item| answers::selfmodel::wants::needs(me, item, g, now);
            let found = requested.filter(|&item| need(item)).or_else(||
                requested.is_none().then(|| GOODS.into_iter()
                    .filter_map(concept_of).find(|&item| need(item))).flatten());
            let mut found = found;
            if found.is_none() && topic != Personal::Help {
                use crate::answers::wellbeing::{self, Level};
                let food = wellbeing::hunger(me, g);
                let rest = wellbeing::rest(me, g, now);
                let asks_food = requested.is_none_or(|c| matches!(c, Concept::Meal | Concept::Food));
                let asks_rest = requested.is_none_or(|c| matches!(c, Concept::Sleep | Concept::Rest));
                if asks_food && food == Level::Hungry {
                    found = Some(requested.unwrap_or(Concept::Food));
                } else if asks_rest && rest == Level::Pressing {
                    found = Some(requested.unwrap_or(Concept::Rest));
                } else if asks_food && food == Level::Unknown || asks_rest && rest == Level::Unknown {
                    return Turn::one(answers::nonanswer::not_known(None, reg), None, latency);
                }
            }
            if topic == Personal::Help && found.is_none() {
                if let Some(plan) = answers::news::request_work(&answers::news::Ask { me, asker, now, reg: direct(reg), g, mentioned: &mentioned_kinds(ctx, tr) }) {
                    return Turn::one(plan, None, latency);
                }
                R::NoHelpNeeded
            } else if let Some(item) = found.or(requested) {
                let thing = Np::Bare(item);
                let plan = Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(thing)
                    .negated(found.is_none()).register(direct(reg)).plan();
                return Turn::one(plan, None, latency);
            } else { R::NoNeeds }
        }
        Dialogue::AskedToBuy => {
            let keeper = workplace(g.sim.world(), &g.stands, me).is_some_and(|p| g.stands.iter().any(|s| s.who == asker && s.place == Some(p)));
            return Turn::one(families::choose(AnswerFamily::Exchange, &tr.modes, tr.family_trace, ||
                Some(answers::buying::answer(me, g, now, direct(reg), willing >= 25 || keeper)))
                .unwrap_or_else(|| answers::nonanswer::not_known(None, reg)), None, latency);
        }
        Dialogue::Invite { .. } if willing < 25 => R::Later,
        Dialogue::Invite { barter: false } => return Turn::one(wares(me, asker, None, g, reg, tr), None, latency),
        Dialogue::Invite { barter: true } => {
            if GOODS.into_iter().any(|k| would_sell(k, me, asker, g, tr)) { R::NoBarter } else { R::NoStock }
        }
        Dialogue::Challenge { lied: None, .. } => R::WhichClaim,
        Dialogue::Challenge { lied: Some(true), .. } => R::Decline,
        Dialogue::Challenge { lied: Some(false), topic, .. } if topic != tr.assertion.map(|m| m.fingerprint()) => R::WhichClaim,
        Dialogue::Challenge { lied: Some(false), why, .. } =>
            R::Deny { why, about: tr.assertion.cloned().map(Box::new) },
        Dialogue::Referral { trade, matched: true } => R::Suggestion(trade),
        Dialogue::Referral { trade, matched: false } => R::WhichTrade(trade),
        Dialogue::All { claims: Some(true) } => R::AllClaims,
        Dialogue::All { claims: Some(false) } => R::AllWords,
        Dialogue::All { claims: None } => R::WhichSet,
        Dialogue::Rephrase => R::Continue,
        Dialogue::UnresolvedRecall => R::NoRecord,
        Dialogue::Whole => R::NothingMore,
        Dialogue::WhichQuestion => R::WhichQuestion,
        // "I asked you earlier.": the question was asked and has lapsed. It states no price, makes no offer and does no deed.
        Dialogue::Lapsed => return Turn::one(lapsed_plan(reg), None, latency),
        // "Name." to "What is your name?": "It is not a name." and the question again, as the main part so that it is kept open.
        Dialogue::NotAName => return super::naming::not_a_name(reg, latency),
        Dialogue::Unclear | Dialogue::Truth => return Turn::one(answers::nonanswer::not_followed(None, reg), None, latency),
    };
    // Why nothing is told, for the journal; a grudge declines with the plain refusal.
    let basis = match &response {
        R::Decline => Some(if grudge { "grudge" } else { "telling" }),
        R::CheckWord(_) => Some("word"),
        R::NoRecord | R::NoReason => Some("nothing-held"),
        _ => None,
    };
    let mut turn = if grudge && matches!(response, R::Decline) {
        Turn::one(answers::nonanswer::not_told(me, asker, g), None, latency)
    } else {
        let mut turn = Turn::one(response.plan(reg), None, latency);
        turn.parts[turn.main].response = Some(response.into());
        turn
    };
    if let Some(basis) = basis {
        turn.parts[turn.main].basis = crate::basis::Basis::Inferred(basis);
    }
    turn
}
