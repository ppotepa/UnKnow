//! What an affront or a kindness does to the one it is said to: the one table of feeling, bond, belief and turning away.
//! A milder game is a change of these numbers only. A line is told apart by its meaning (act, event, roles, tense),
//! never by its words.

use kernel::{GameTime, PersonId, PlaceId, Unit};
use know::claim::Claim;
use know::Held;
use lingua::mcl::edit::{self, Val};
use lingua::mcl::gist::Gist;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Node, NodeId, Op, Role, Tense};
use overmind::affect::Social;
use world::About;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Insult,
    Threat,
    Accusation,
    Praise,
    Thanks,
    Apology,
    /// A lie the hearer has seen through.
    LieFound,
}

impl Kind {
    /// Whether the line is against the hearer: it is then no fact about the world to keep.
    pub(crate) fn affront(self) -> bool {
        matches!(self, Kind::Insult | Kind::Threat | Kind::Accusation)
    }
}

/// What one person took from another.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Felt {
    pub who: PersonId,
    pub by: PersonId,
    pub kind: Kind,
}

/// What a kind does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Row {
    pub social: Social,
    /// How strongly it is felt.
    pub percent: u8,
    /// The deed the hearer holds as its own belief, by its name in the legend.
    pub held: Option<&'static str>,
    /// How long the hearer turns away, in game seconds.
    pub shun: u64,
}

pub(crate) const fn row(kind: Kind) -> Row {
    let (social, percent, held, shun) = match kind {
        Kind::Insult => (Social::Insult, 60, Some("Insult"), 0),
        Kind::Threat => (Social::Threat, 100, Some("Threaten"), GameTime::DAY),
        Kind::Accusation => (Social::Insult, 40, None, 0),
        Kind::Praise => (Social::Praise, 60, None, 0),
        Kind::Thanks => (Social::Praise, 20, None, 0),
        Kind::Apology => (Social::Apology, 100, None, 0),
        Kind::LieFound => (Social::Lie, 80, None, 0),
    };
    Row { social, percent, held, shun }
}

// Where a reply turns, by character and bond.
pub(crate) const FEARFUL_NEUROTICISM: u8 = 60;
pub(crate) const BOLD_RISK: u8 = 60;
pub(crate) const SHORT_PATIENCE: u8 = 35;
pub(crate) const DEFENDS_LIKING: i8 = 30;
pub(crate) const DOUBTS_TRUST: i8 = -20;
pub(crate) const TRUSTS_TELLER: i8 = 30;
pub(crate) const DOUBTS_BELOW: u8 = 40;
/// How long one too stirred to talk stays turned away from a visitor who spoke to them, in game seconds.
pub(crate) const STIRRED_SHUN: u64 = GameTime::HOUR;
/// Resentment, in per cent, from which the one resented is greeted coldly.
pub(crate) const COLD_RESENTMENT: i32 = 15;

fn node(m: &Message, id: NodeId) -> Option<&Node> {
    m.nodes.get(usize::from(id.0))
}

/// Whether the one the event is done to is a person, as far as the line says: a boar killed is no wrong.
fn done_to_someone(m: &Message, roles: &[(Role, NodeId)]) -> bool {
    let Some(person) = legend::concept("Person") else { return false };
    roles.iter().filter(|(r, _)| matches!(r, Role::Patient | Role::Theme)).any(|(_, id)| match node(m, *id) {
        Some(Node::En(Ent::Speaker | Ent::Addressee | Ent::Name(_) | Ent::Person(_))) => true,
        Some(Node::En(Ent::Desc { concept, .. })) => lingua::mcl::dict::is_a(*concept, person),
        _ => false,
    })
}

/// Whether the event at `ev` is a deed that harms, with `who` as its doer, said or denied.
fn harm_named(m: &Message, ev: usize, who: &Ent) -> bool {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.get(ev) else { return false };
    let doer = roles.iter().find(|(r, _)| *r == Role::Agent).and_then(|(_, id)| node(m, *id));
    let patient = if done_to_someone(m, roles) { world::Who::Someone } else { world::Who::Unknown };
    matches!(doer, Some(Node::En(e)) if e == who) && Gist::new(legend::name_of(*concept)).patient(patient).wrong()
}

/// The same, affirmed.
fn harm_by(m: &Message, ev: usize, who: &Ent) -> bool {
    matches!(m.nodes.get(ev), Some(Node::Ev { attrs, .. }) if !attrs.negative) && harm_named(m, ev, who)
}

/// Whether the event is the listener's concealing, affirmed and going on.
fn hides(m: &Message, ev: usize) -> bool {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.get(ev) else { return false };
    !attrs.negative && legend::name_of(*concept) == "Conceal"
        && roles.iter().any(|(r, id)| *r == Role::Agent && matches!(node(m, *id), Some(Node::En(Ent::Addressee))))
}

/// Whether the event falls on the listener or on what is theirs.
fn at_listener(m: &Message, ev: usize) -> bool {
    let Some(Node::Ev { roles, .. }) = m.nodes.get(ev) else { return false };
    let is_listener = |n: Option<&Node>| matches!(n, Some(Node::En(Ent::Addressee)));
    roles.iter().any(|(r, id)| {
        matches!(r, Role::Patient | Role::Theme | Role::Recipient | Role::Source)
            && match node(m, *id) {
                Some(Node::En(Ent::Desc { of: Some(h), .. })) => is_listener(node(m, *h)),
                other => is_listener(other),
            }
    })
}

fn future(m: &Message, ev: usize) -> bool {
    matches!(m.nodes.get(ev), Some(Node::Ev { attrs, .. }) if matches!(attrs.tense, Some((Tense::Future, _))))
}

/// The one addressed is asked to forgive the one who speaks.
fn asks_pardon(m: &Message) -> bool {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    let is = |role: Role, who: &Ent| roles.iter().any(|(r, id)| *r == role && matches!(node(m, *id), Some(Node::En(e)) if e == who));
    legend::name_of(*concept) == "Forgive" && !attrs.negative && is(Role::Agent, &Ent::Addressee) && is(Role::Patient, &Ent::Speaker)
}

/// Whether any sentence of the line says one is sorry ("I'm sorry, that was rude.").
pub(crate) fn says_sorry(a: &lingua::speech_plan::Analysis, heard: impl Fn(&lingua::speech_plan::Reading) -> Message, by: PersonId, to: PersonId) -> bool {
    a.readings.first().into_iter().chain(a.seq.messages.iter().filter_map(|m| m.reading.as_ref()))
        .any(|r| r.confidence >= 50 && (r.utt.act == lingua::acts::Act::Apologize || classify(&heard(r), by, to) == Some(Kind::Apology)))
}

/// What the line `by` said to `to` is to the one who hears it; none for any other line.
pub(crate) fn classify(m: &Message, by: PersonId, to: PersonId) -> Option<Kind> {
    if by == to {
        return None;
    }
    // A demand under a threat: "Give me your coins or I will hurt you."
    if let Some(Node::Op { op: Op::Or, args }) = m.nodes.first() {
        let threatens = args.iter().map(|a| usize::from(a.0)).any(|ev| harm_by(m, ev, &Ent::Speaker) && future(m, ev) && at_listener(m, ev));
        if threatens {
            return Some(Kind::Threat);
        }
    }
    // "Can you forgive me?"
    if matches!(m.act, MAct::Request | MAct::AskIf) && asks_pardon(m) {
        return Some(Kind::Apology);
    }
    match m.act {
        MAct::Insult => return Some(Kind::Insult),
        MAct::Threaten => return Some(Kind::Threat),
        MAct::Praise => return Some(Kind::Praise),
        MAct::Thank => return Some(Kind::Thanks),
        MAct::Apologise => return Some(Kind::Apology),
        MAct::Assert | MAct::Promise => {}
        _ => return None,
    }
    // The event said, or the one the speaker wishes for.
    let (ev, wished) = match m.nodes.first()? {
        Node::Ev { .. } => (0, false),
        Node::Op { op: Op::Wants, args } if args.len() == 2 && matches!(node(m, args[0]), Some(Node::En(Ent::Speaker))) => (usize::from(args[1].0), true),
        _ => return None,
    };
    let ahead = wished || future(m, ev);
    if ahead && harm_by(m, ev, &Ent::Speaker) && at_listener(m, ev) {
        return Some(Kind::Threat);
    }
    // "You are hiding something.": the one addressed is said to keep a thing back.
    if !ahead && hides(m, ev) {
        return Some(Kind::Accusation);
    }
    if !ahead && harm_by(m, ev, &Ent::Addressee) {
        return Some(Kind::Accusation);
    }
    // Any other harm of the two, denied or aimed elsewhere, is neither praise nor insult.
    if harm_named(m, ev, &Ent::Speaker) || harm_named(m, ev, &Ent::Addressee) {
        return None;
    }
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let of_listener = roles.iter().any(|(r, id)| matches!(r, Role::Agent | Role::Patient | Role::Theme) && matches!(node(m, *id), Some(Node::En(Ent::Addressee))));
    if !of_listener {
        return None;
    }
    crate::answers::statement::listener_side(m).map(|good| if good { Kind::Praise } else { Kind::Insult })
}

/// [`classify`], with what the switch `appraise` adds: a likeness to a thing ("You look like a sack of turnips.") is an
/// insult.
pub(crate) fn classify_with(m: &Message, by: PersonId, to: PersonId, appraise: bool) -> Option<Kind> {
    classify(m, by, to).or_else(|| (appraise && by != to && likened_to_a_thing(m)).then_some(Kind::Insult))
}

/// The one addressed is said to look like a thing or a stuff: no person, and no beast, which may be named in praise.
fn likened_to_a_thing(m: &Message) -> bool {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    let role = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| node(m, *id));
    m.act == MAct::Assert && !attrs.negative && legend::name_of(*concept) == "Resemble"
        && matches!(role(Role::Agent), Some(Node::En(Ent::Addressee)))
        && match role(Role::Theme) {
            Some(Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))) =>
                legend::get(*concept).is_some_and(|e| matches!(e.class, legend::Class::Thing | legend::Class::Material)),
            // a word of the world's files: what lies under the lifeless there
            Some(Node::En(Ent::Entry(key))) => {
                let graph = worldgraph::graph();
                graph.by_key(*key).zip(graph.by_name("object")).is_some_and(|(n, lifeless)| graph.is_under(n, lifeless))
            }
            _ => false,
        }
}

/// The deed `by` did to `to`, as the belief the one it was done to holds.
fn deed_claim(event: &str, by: PersonId, to: PersonId, place: Option<PlaceId>, day: u32) -> Option<Claim> {
    legend::concept(event)?;
    let m = edit::event(event);
    let m = edit::with_role(&m, Role::Agent, &edit::person(by.0));
    let m = edit::with_role(&m, Role::Patient, &edit::person(to.0));
    let m = edit::with_role(&m, Role::Place, &place.map_or(Val::Absent, |p| edit::place(p.0)));
    let m = edit::with_role(&m, Role::Time, &edit::day(day));
    Claim::try_from_message_wide(&m).ok()
}

/// Moves the feeling and the bond, and writes the belief of an insult or a threat. The claim is given back when it is new,
/// to be weighed.
pub(crate) fn apply(cx: &mut crate::Ctx, f: &Felt, place: Option<PlaceId>) -> Option<Claim> {
    // The visitor is a person of the society with no body in the simulation: the bond moves, no tension is kept.
    let bodied = f.who.index() < cx.sim.bodies().len();
    let row = row(f.kind);
    if cx.soc.affect_on() {
        cx.soc.set_clock(cx.sim.now());
        let before = if bodied { cx.sim.tension(f.who) } else { world::Tension::default() };
        let after = cx.soc.feel_social(f.who, row.social, Some(f.by), Unit::from_percent(row.percent), before);
        if bodied {
            cx.sim.set_tension(f.who, after);
        }
    }
    // Without the feelings a lie found out still costs liking and trust.
    if !cx.soc.affect_on() && f.kind == Kind::LieFound {
        cx.soc.minds.adjust(f.who, f.by, 0, -15, -40);
    }
    let claim = deed_claim(row.held?, f.by, f.who, place, cx.sim.now().day() as u32)?;
    let new = cx.soc.minds.held(f.who, &claim).is_none();
    let held = Held { claim: claim.clone(), confidence: Unit::from_percent(100), evidence: world::Evidence::Own, teller: None, via: None, hops: 0, acquired: cx.sim.now(), worn: 0 };
    cx.soc.minds.learn_held(f.who, held);
    new.then_some(claim)
}
