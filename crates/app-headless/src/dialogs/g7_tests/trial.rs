//! One arm of the G7 experiment, built, run and read through typed fields only (card B01A).
//!
//! A line is typed to the person who would hold the leader's office, in a town built the way a profile builds it; the line
//! goes through `route`, the reader and the hearing; the next 06:00 runs the town's morning and the leader's. Nothing in the
//! scene is set by hand: no claim is inserted, no measure moved, no threshold changed. The arm differs from its control only
//! in what `Spec` says (the line, the office, where the speaker stands and to whom).
//!
//! What is kept: for every person, the held claims before the line, after the answer window and before the target morning,
//! matched by claim (`delta`); for the addressed and the others, the delivery, the reading and what the hearing kept or
//! refused (`Kept`); for the morning, the leader's Food reports of that day, the cause that outranks the telling, and the
//! tasks made that day; for the days after, the deliveries and wages. No reader here looks at wording.

use super::delta::{diff, Delta};
use crate::leader_run::Kind;
use crate::{Tally, Town};
use kernel::PersonId;
use know::Held;
use lingua::acts::Act;
use lingua::marks::Certainty;
use lingua::mcl::{Ent, Message, Node, Role};
use overmind::picture::Measure;
use town::chain::cause::{Cause as ChainCause, Decision, Selected};
use town::chain::Event;
use town::ledger::{Account, Entry};
use town::speech::{Delivery, Kept, Reach, Utter, Volume};
use town::treasury::WHY_WAGE;
use town::Ctx;
use world::things::Owner;
use world::Evidence;

/// The line typed at 09:00, or none.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Line {
    NoBread,
    Bread,
    Silence,
}

impl Line {
    pub(super) fn text(self) -> Option<&'static str> {
        match self {
            Line::NoBread => Some("I have no bread."),
            Line::Bread => Some("I have bread."),
            Line::Silence => None,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Line::NoBread => "no-bread",
            Line::Bread => "bread",
            Line::Silence => "silence",
        }
    }
}

/// Who holds the office on the day: as the profile built the town, none, or the kind named.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Office {
    AsBuilt,
    Off,
    Is(Kind),
}

/// Where the speaker stands and to whom the line is said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Where {
    /// Beside the clerk, the line said to the clerk.
    Beside,
    /// The clerk's place, this many tiles along from the clerk's tile, the line still said to the clerk.
    Away(i32),
    /// Beside the resident farthest from the clerk (another place first), the line said to that resident.
    Elsewhere,
}

/// One arm. Everything not named here is the same in every arm: world size, 09:00, the visitor, a directed `Say`.
#[derive(Clone, Debug)]
pub(super) struct Spec {
    pub seed: u64,
    pub profile: &'static str,
    pub small: bool,
    pub office: Office,
    pub line: Line,
    pub at: Where,
    /// Mornings to run after the line (1 reads the first, 06:05 of the next day).
    pub mornings: u32,
    /// A question put after the last morning to the clerk and to one who took no part.
    pub question: Option<&'static str>,
}

/// The small `dev-talk` town, as `uknown-headless --profile dev-talk` builds it, and the default arm (D-R5-4). Its hearing is
/// narrow: "I have no bread." is a `Have` with no count, so the stock guard of `hear.rs` does not catch it, but `Have` is not one
/// of the narrow claim concepts (`mcl::codes::verb_info`), so `know::Gist::of` refuses it at the claim stage as `concept` and no
/// telling of a shortage is held. The G7 tests read this arm as the control that names that refusal, beside [`ADMITTING`].
pub(super) const DIAGNOSTIC: &str = "dev-talk";

/// The small town with the wide hearing switched on (`dev-talk+wide-memory`): the claim of a stock is held, which is what the
/// paired arm needs to see a telling reach the clerk's memory, the leader's report and the task. Never the default.
pub(super) const ADMITTING: &str = "dev-talk+wide-memory";

impl Spec {
    /// The small diagnostic, narrow hearing: the calm leader's office at the clerk, beside the clerk, one morning.
    pub(super) fn new(seed: u64, line: Line) -> Spec {
        Spec { seed, profile: DIAGNOSTIC, small: true, office: Office::Is(Kind::Calm), line, at: Where::Beside, mornings: 1, question: None }
    }

    /// The paired arm of [`Spec::new`] with the wide hearing: the same town, office, line, place and clock, nothing else changed.
    pub(super) fn wide(seed: u64, line: Line) -> Spec {
        Spec::new(seed, line).profile(ADMITTING, true)
    }

    pub(super) fn office(self, office: Office) -> Spec {
        Spec { office, ..self }
    }

    pub(super) fn at(self, at: Where) -> Spec {
        Spec { at, ..self }
    }

    pub(super) fn mornings(self, mornings: u32) -> Spec {
        Spec { mornings, ..self }
    }

    pub(super) fn profile(self, profile: &'static str, small: bool) -> Spec {
        Spec { profile, small, ..self }
    }

    pub(super) fn ask(self, question: &'static str) -> Spec {
        Spec { question: Some(question), ..self }
    }

    /// The arm's name in a row: the line, the office, the place.
    pub(super) fn arm(&self) -> String {
        let office = match self.office {
            Office::AsBuilt => "office-as-built".to_string(),
            Office::Off => "office-off".to_string(),
            Office::Is(kind) => format!("office-{}", kind.name()),
        };
        let at = match self.at {
            Where::Beside => "beside".to_string(),
            Where::Away(tiles) => format!("away-{tiles}"),
            Where::Elsewhere => "elsewhere".to_string(),
        };
        format!("{}/{office}/{at}", self.line.name())
    }
}

/// What a held claim says of a stock of something: that there is none, or that there is some.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Stock {
    Lacks,
    Has,
}

/// What a message says of a stock, read from its nodes: a `Have` of a thing, negated or counted zero, or not. None for any
/// message that is not a `Have` of a thing (the same reading the leader's chain makes, `chain/shortage.rs`).
pub(super) fn stock_of(m: &Message) -> Option<Stock> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if *concept != lingua::concepts::Concept::Have.mcl() {
        return None;
    }
    let node_of = |role: Role| roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let count = match node_of(Role::Theme)? {
        Node::En(Ent::Desc { count, .. }) => *count,
        Node::En(Ent::Kind(_)) => None,
        _ => return None,
    };
    let zero = roles.iter().any(|(r, id)| *r == Role::Amount && matches!(m.nodes.get(usize::from(id.0)), Some(Node::Nu { n: 0, coins: false })));
    Some(if attrs.negative || count == Some(0) || zero { Stock::Lacks } else { Stock::Has })
}

/// What the hearing did with the line for one listener: kept a claim, or refused it with the reason it gave.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum KeptObs {
    Stored { stock: Option<Stock>, evidence: Evidence, percent: u32, teller: Option<PersonId> },
    Refused(&'static str),
}

fn kept_obs(kept: Kept) -> KeptObs {
    match kept {
        Kept::Stored(heard) => KeptObs::Stored {
            stock: stock_of(heard.held.claim.message()),
            evidence: heard.held.evidence,
            percent: u32::from(heard.held.confidence.0) * 100 / 65_535,
            teller: heard.held.teller,
        },
        // The refusal is the typed `hear::Why` now; the trial keeps its code (one of `hear::REASONS`), as before.
        Kept::Refused(why) => KeptObs::Refused(why.code()),
    }
}

/// What the reader made of the words as heard: how many readings, and the act of the first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Read {
    pub readings: usize,
    pub act: Option<Act>,
}

/// Everything seen of one person for one line.
#[derive(Clone, Debug)]
#[allow(dead_code)] // some fields are read only through `Debug` in the printed rows
pub(super) struct Listener {
    pub who: PersonId,
    /// None when the line did not name them among those it was routed to (or no line was said).
    pub delivery: Option<Delivery>,
    pub read: Option<Read>,
    /// None when the hearing took nothing in.
    pub kept: Option<KeptObs>,
    /// Before the line to the end of the answer window.
    pub line_delta: Delta<Held>,
    /// Before the line to just before the target morning.
    pub day_delta: Delta<Held>,
}

/// What selected the day's Food report: nothing was reported, a measure of the town outranked the telling, or the telling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Cause {
    #[default]
    NoReport,
    Measured,
    Told,
    /// The measure was low and the people said it was not (85): a report with no telling and no hunger behind it.
    Recovery,
}

/// A task of the leader as the books show it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)] // some fields are read only through `Debug` in the printed rows
pub(super) struct TaskObs {
    pub id: u32,
    pub deed: String,
    pub budget: u32,
    pub made_on: u32,
}

/// The target morning, as the leader's chain logged it that day.
#[derive(Clone, Debug, Default)]
#[allow(dead_code)] // some fields are read only through `Debug` in the printed rows
pub(super) struct Morning {
    pub day: u32,
    /// Whether a leader ran at all.
    pub office: bool,
    pub food_reports: Vec<u32>,
    pub cause: Cause,
    /// Food tasks made on that day (not earlier ones).
    pub tasks: Vec<TaskObs>,
    pub hungry_share: u32,
    /// The chain's own choice of the Food report: cause, value, whether a telling was outranked.
    pub selected: Selected,
    /// What the leader's act did with Food: nothing believed, calm, blocked by a live task, or a task made.
    pub decision: Option<Decision>,
    /// The belief the decision rested on: the picture's most confident Food report (value, confidence, evidence, age).
    pub believed: Option<overmind::picture::Belief>,
}

/// What happened after the target morning, up to the horizon.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[allow(dead_code)] // some fields are read only through `Debug` in the printed rows
pub(super) struct Later {
    /// (task, hand, day) of each `Done`.
    pub done: Vec<(u32, u32, u32)>,
    /// The quantity of each move between places since the line.
    pub moved: Vec<u16>,
    /// (hand, coins) of each wage paid since the line.
    pub wages: Vec<(u32, u32)>,
    /// (task, hand, wage) still owed at the end.
    pub owed: Vec<(u32, u32, u32)>,
    pub carried: u32,
    pub last_day: u32,
    /// Every try of an errand since the line, as the chain recorded it: the good, what was asked, what moved, from and to
    /// which place, the lack's origin and the ledger entries it wrote (B01D).
    pub deliveries: Vec<town::chain::delivery::Delivery>,
    /// For each delivery, what the ledger holds as moved between places in the entries it wrote (equal to `moved` when the
    /// record and the books agree).
    pub delivery_ledger: Vec<u32>,
    /// The tasks delivered whose wage is still owed (asked again each morning, never delivered again).
    pub awaiting: Vec<u32>,
}

/// A reply spoken in an answer window.
#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code)] // some fields are read only through `Debug` in the printed rows
pub(super) struct Reply {
    pub who: PersonId,
    pub act: Act,
    pub certainty: Certainty,
    pub has_content: bool,
    pub heard_by: Vec<PersonId>,
}

/// What one person answered to the question put after the horizon.
#[derive(Clone, Debug)]
#[allow(dead_code)] // some fields are read only through `Debug` in the printed rows
pub(super) struct Answer {
    pub who: PersonId,
    pub delivery: Option<Delivery>,
    pub replies: Vec<Reply>,
    /// What the asker's question did to the answerer's memory (a question supplies no assertion).
    pub delta: Delta<Held>,
}

/// One arm, run.
#[derive(Clone, Debug)]
#[allow(dead_code)] // some fields are read only through `Debug` in the printed rows
pub(super) struct Obs {
    pub spec: Spec,
    /// The game second of the line.
    pub tick: u64,
    pub line_id: u64,
    pub clerk: PersonId,
    pub recipient: PersonId,
    pub visitor: PersonId,
    /// The kind of leader that ran (`calm`), as the town has it at the morning; None when the office is off.
    pub leader: Option<&'static str>,
    pub organic: town::features::Organic,
    pub speech: town::organic::SpeechMode,
    pub memory: bool,
    /// The speaker's tile distance from the clerk and whether they share a place.
    pub distance: i32,
    pub same_place: bool,
    /// The hash of the whole town just before the line: equal in two arms that differ only after it.
    pub hash_before: u64,
    pub people: u32,
    pub listeners: Vec<Listener>,
    pub board_notes: usize,
    pub morning: Morning,
    pub later: Later,
    /// The clerk's and one outsider's answers to the question, when one was put.
    pub answers: Vec<Answer>,
}

impl Obs {
    pub(super) fn of(&self, who: PersonId) -> &Listener {
        self.listeners.iter().find(|l| l.who == who).expect("every resident is observed")
    }

    pub(super) fn clerk(&self) -> &Listener {
        self.of(self.clerk)
    }
}

/// The person who would hold the office in this town, by the chain's own rule (the same for either leader).
fn clerk_of(town: &Town) -> PersonId {
    town::chain::Chain::new(&town.soc, Kind::Calm.character()).expect("a town with a leader").lead.leader.who
}

/// Seconds from now to `hour:minute` of the game day `day` (counted from the world's first); an hour already past is not
/// moved to another day, so a caller never lands a day late unseen.
fn seconds_until(town: &Town, day: u64, hour: u64, minute: u64) -> u32 {
    let at = day * 86_400 + hour * 3_600 + minute * 60;
    u32::try_from(at.saturating_sub(town.sim.now().0)).expect("less than a few days ahead")
}

/// A person's stand as the town has it now, the visitor's `who`.
fn stand_at(town: &Town, who: PersonId, visitor: PersonId) -> town::handle::Stand {
    crate::dialogs::play::stand_of(town, who, visitor)
}

/// Somebody out of doors `tiles` tiles from `from`: east of it, else west, south or north, on the first ground that
/// can be walked. No building is that wide, so whoever stands away is outside whatever `from` is in.
fn out_from(town: &Town, from: town::handle::Stand, tiles: i32) -> town::handle::Stand {
    let at = from.tile();
    let map = &town.sim.world().map;
    let ways = [(tiles, 0), (-tiles, 0), (0, tiles), (0, -tiles)];
    let tile = ways.iter().map(|&(x, y)| world::Pos::new(at.x + x, at.y + y)).find(|&t| map.walkable(t));
    town::handle::Stand::outdoors(from.who, tile.unwrap_or(world::Pos::new(at.x + tiles, at.y)))
}

/// The resident farthest from `clerk`: in another place first, then by tiles, then the lower id.
fn farthest_from(town: &Town, clerk: PersonId) -> PersonId {
    let at = stand_at(town, clerk, PersonId(u32::MAX));
    (0..town.sim.world().people.len() as u32)
        .map(PersonId)
        .filter(|&p| p != clerk)
        .max_by_key(|&p| {
            let s = stand_at(town, p, PersonId(u32::MAX));
            (s.place != at.place, (s.tile().x - at.tile().x).abs().max((s.tile().y - at.tile().y).abs()), std::cmp::Reverse(p.0))
        })
        .expect("a town with two people")
}

fn held_of_all(town: &Town, people: u32) -> Vec<Vec<Held>> {
    (0..people).map(|i| town.soc.minds.all_held(PersonId(i))).collect()
}

/// What the leader's morning of the day made of Food, read from what the chain itself chose (`Chain::cause_on`, which is
/// `cause::select`, the one place of the rule) and did (`Chain::decision_on`): no copy of the rule is kept here (B01C).
fn morning_of(town: &Town, log_from: usize) -> Morning {
    let day = town.sim.now().day() as u32;
    let Some(run) = town.leader.as_ref() else { return Morning { day, ..Morning::default() } };
    let food_reports: Vec<u32> = run.chain.log.get(log_from..).unwrap_or(&[]).iter()
        .filter_map(|(d, e)| match e {
            Event::Reported(Measure::Food, v) if *d == day => Some(*v),
            _ => None,
        })
        .collect();
    let selected = run.chain.cause_on(day, Measure::Food);
    let cause = match selected.cause {
        ChainCause::NoReport => Cause::NoReport,
        ChainCause::Told => Cause::Told,
        ChainCause::Recovery => Cause::Recovery,
        ChainCause::IdleForLack | ChainCause::Hunger => Cause::Measured,
    };
    debug_assert_eq!(food_reports.is_empty(), selected.value.is_none(), "the log and the chain's choice agree on whether there was a report");
    let tasks = run.chain.lead.leader.tasks().iter()
        .filter(|t| t.cause.measure == Measure::Food && t.made_on == day)
        .map(|t| TaskObs { id: t.id, deed: format!("{:?}", t.deed), budget: t.budget, made_on: t.made_on })
        .collect();
    let (decision, believed) = match run.chain.decision_on(day) {
        Some((d, b)) => (Some(d), b),
        None => (None, None),
    };
    Morning { day, office: true, food_reports, cause, tasks, hungry_share: u32::from(selected.share), selected, decision, believed }
}

fn later_of(town: &Town, log_from: usize, deliveries_from: usize, ledger_from: usize) -> Later {
    let mut later = Later { last_day: town.sim.now().day() as u32, ..Later::default() };
    if let Some(run) = town.leader.as_ref() {
        for (day, event) in run.chain.log.get(log_from..).unwrap_or(&[]) {
            if let Event::Done { task, who } = event {
                later.done.push((*task, who.0, *day));
            }
        }
        later.owed = run.chain.treasury.owed.iter().map(|o| (o.0, o.1 .0, o.2)).collect();
        later.carried = run.chain.carried;
        later.deliveries = run.chain.deliveries.get(deliveries_from..).unwrap_or(&[]).to_vec();
        later.awaiting = run.chain.awaiting_wage().to_vec();
    }
    if let Some(living) = town.life.living() {
        later.delivery_ledger = later.deliveries.iter().map(|d| living.ledger.moved_between_places(d.entries.0, d.entries.1)).collect();
        for entry in living.ledger.entries().get(ledger_from..).unwrap_or(&[]) {
            match entry {
                Entry::Moved { qty, from: Owner::Place(_), to: Owner::Place(_), .. } => later.moved.push(*qty),
                Entry::Pay { to: Account::Person(hand), coins, why, .. } if *why == WHY_WAGE => later.wages.push((hand.0, *coins)),
                _ => {}
            }
        }
    }
    later
}

/// Lets the town run a second at a time for `seconds`, as the lab does, and returns what was spoken and who heard it.
fn window(town: &mut Town, seconds: u32, tally: &mut Tally) -> Vec<Reply> {
    let mut replies = Vec::new();
    for _ in 0..seconds {
        town.advance(1, tally).expect("advance");
        let mut cx = Ctx { sim: &mut town.sim, soc: &mut town.soc, board: &mut town.board };
        town.life.tick(&mut cx);
        for (spoken, heard) in town.life.take_speech() {
            replies.push(Reply {
                who: spoken.utter.speaker,
                act: spoken.plan.utt.act,
                certainty: spoken.plan.certainty,
                has_content: spoken.plan.utt.content.is_some(),
                heard_by: heard.iter().filter(|d| d.reach != Reach::OutOfRange).map(|d| d.listener).collect(),
            });
        }
    }
    replies
}

/// Puts the visitor beside `who` and says `text` to them; returns the delivery to them and the replies in the next 30 seconds.
fn put_to(town: &mut Town, who: PersonId, visitor: PersonId, text: &str, tally: &mut Tally) -> Answer {
    let stand = stand_at(town, who, visitor);
    let before = town.soc.minds.all_held(who);
    crate::spot::put_visitor(town, stand, 50);
    let id = town.life.next_line_id();
    let u = Utter { id, speaker: visitor, from: stand, text: text.to_string(), volume: Volume::Say, to: Some(who) };
    let deliveries = {
        let mut cx = Ctx { sim: &mut town.sim, soc: &mut town.soc, board: &mut town.board };
        town.life.say(u, &mut cx)
    };
    let delivery = deliveries.into_iter().find(|d| d.listener == who);
    let replies = window(town, 30, tally);
    let delta = diff(&before, &town.soc.minds.all_held(who));
    Answer { who, delivery, replies, delta }
}

/// Runs one arm. The town is built as `profile` builds it, the office set as the arm says, and the line said at 09:00 of the
/// first day the town is at or before it.
pub(super) fn run(spec: &Spec) -> Obs {
    let mut town = crate::dialogs::build_town(spec.profile, spec.seed, spec.small, 0, None).expect("the town");
    match spec.office {
        Office::AsBuilt => {}
        Office::Off => town.leader = None,
        Office::Is(kind) => town.enable_leader(kind, None),
    }
    let clerk = clerk_of(&town);
    assert!(town.leader.as_ref().is_none_or(|run| run.chain.lead.leader.who == clerk), "the office is held by the prospective clerk");
    let people = town.sim.world().people.len() as u32;
    let visitor = PersonId(people);
    let mut tally = Tally::default();
    let first = town.sim.now().day();
    let nine = if town.sim.now().0 <= first * 86_400 + 9 * 3_600 { first } else { first + 1 };
    let to_nine = seconds_until(&town, nine, 9, 0);
    town.advance(to_nine, &mut tally).expect("advance");

    let clerk_at = stand_at(&town, clerk, visitor);
    let (recipient, mut stand) = match spec.at {
        Where::Elsewhere => {
            let who = farthest_from(&town, clerk);
            (who, stand_at(&town, who, visitor))
        }
        Where::Beside | Where::Away(_) => (clerk, clerk_at),
    };
    if let Where::Away(tiles) = spec.at {
        stand = out_from(&town, clerk_at, tiles);
    }
    let distance = (stand.tile().x - clerk_at.tile().x).abs().max((stand.tile().y - clerk_at.tile().y).abs());
    crate::spot::put_visitor(&mut town, stand, 50);
    town.life.set_lab(true);

    let before = held_of_all(&town, people);
    let hash_before = town.hash();
    let log_from = town.leader.as_ref().map_or(0, |run| run.chain.log.len());
    let deliveries_from = town.leader.as_ref().map_or(0, |run| run.chain.deliveries.len());
    let ledger_from = town.life.living().map_or(0, |l| l.ledger.entries().len());
    let tick = town.sim.now().0;
    // The line number is spent in every arm, so that the arms draw alike.
    let line_id = town.life.next_line_id();
    let mut deliveries = Vec::new();
    if let Some(text) = spec.line.text() {
        let u = Utter { id: line_id, speaker: visitor, from: stand, text: text.to_string(), volume: Volume::Say, to: Some(recipient) };
        let mut cx = Ctx { sim: &mut town.sim, soc: &mut town.soc, board: &mut town.board };
        deliveries = town.life.say(u, &mut cx);
    }
    let kept: Vec<Option<KeptObs>> = (0..people).map(|i| town.life.chat().kept_of(PersonId(i)).map(kept_obs)).collect();
    let reads = town.life.take_lab();
    window(&mut town, 30, &mut tally);
    town.life.take_lab();
    let after_line = held_of_all(&town, people);

    // The eve of the target morning, then the morning itself.
    let to_eve = seconds_until(&town, nine + 1, 5, 59);
    town.advance(to_eve, &mut tally).expect("advance");
    let eve = held_of_all(&town, people);
    let to_morning = seconds_until(&town, nine + 1, 6, 5);
    town.advance(to_morning, &mut tally).expect("advance");
    let morning = morning_of(&town, log_from);
    let board_notes = town.board.notes.len();
    for k in 2..=u64::from(spec.mornings) {
        let to_next = seconds_until(&town, nine + k, 6, 5);
        town.advance(to_next, &mut tally).expect("advance");
    }
    let later = later_of(&town, log_from, deliveries_from, ledger_from);

    let listeners = (0..people)
        .map(|i| {
            let who = PersonId(i);
            let k = i as usize;
            Listener {
                who,
                delivery: deliveries.iter().find(|d| d.listener == who).cloned(),
                read: reads.iter().find(|r| r.listener == who && r.line == line_id).map(|r| Read { readings: r.analysis.readings.len(), act: r.analysis.readings.first().map(|x| x.utt.act) }),
                kept: kept[k].clone(),
                line_delta: diff(&before[k], &after_line[k]),
                day_delta: diff(&before[k], &eve[k]),
            }
        })
        .collect();

    let mut obs = Obs {
        spec: spec.clone(), tick, line_id, clerk, recipient, visitor,
        leader: town.leader.as_ref().map(|run| run.kind.name()),
        organic: town.life.organic(), speech: town.life.speech_mode(), memory: town.soc.minds.lore_on(),
        distance, same_place: stand.place == clerk_at.place, hash_before, people, listeners, board_notes, morning, later, answers: Vec::new(),
    };
    if let Some(question) = spec.question {
        // The outsider took no part: the first resident, not the clerk, who by the morning holds nothing the visitor told and no
        // claim of a shortage from anyone.
        let took_part = |l: &Listener| [&l.line_delta, &l.day_delta].iter().any(|d| d.arrived().any(|h| h.teller == Some(visitor) || stock_of(h.claim.message()) == Some(Stock::Lacks)));
        let outsider = (0..people).map(PersonId).find(|&p| p != clerk && !took_part(obs.of(p)));
        town.life.set_lab(false);
        for who in [Some(clerk), outsider].into_iter().flatten() {
            let answer = put_to(&mut town, who, visitor, question, &mut tally);
            obs.answers.push(answer);
        }
    }
    obs
}
