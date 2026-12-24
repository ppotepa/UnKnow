//! Plays one scenario in a town of its own and records every turn.
//!
//! The player's line goes the way the game's chat line goes: `Life::say` with an `Utter` from the
//! player's stand, addressed (as `/to NAME` does) to the resident, then game time passes second by
//! second until the reply is spoken (`chat_script::Stage` does the same). The visitor stands where
//! the resident stands before each line, so a wait never walks the resident out of hearing.

use town::item_words::ThingWords;
use std::collections::BTreeSet;

use kernel::{GameTime, PersonId};
use lingua::acts::Act;
use lingua::say::Arg;
use lingua::speech_plan::{Analysis, Content, Reading};
use lingua::english::LanguageEngine;
use town::handle::Stand;
use town::speech::Volume;
use world::Pos;

use super::scenario::{Aim, Edits, Scenario, Sel, Step, Tag, Wait};
use crate::{Tally, Town};

mod lab;
use lab::Lab;

/// Coins the visitor carries.
pub(crate) const PURSE: u32 = 50;
/// The longest a reply is waited for, in game seconds.
pub(crate) const PATIENCE: u64 = 300;

#[derive(Clone, Debug)]
pub struct AnswerView {
    pub speaker: String,
    pub act: Act,
    pub text: String,
    pub mcl: String,
    pub topics: BTreeSet<String>,
    pub reason: bool,
    pub after: u64,
    pub kind: town::trace::ReplyKind,
}

#[derive(Clone, Debug)]
pub struct ReadView {
    pub choice: Option<String>,
    pub act: Act,
    pub pred: String,
    pub conf: u8,
    pub unknown: usize,
    pub class_only: usize,
    pub missing: Vec<String>,
    pub ambiguous: bool,
    pub unsupported: bool,
    /// "frame" (the frame reader's message stands), "old" (the older parser's content only) "act-only" (an act with no content, a greeting) or "none" (no reading).
    pub kind: &'static str,
    pub mcl: String,
    pub topics: BTreeSet<String>,
    pub sentences: usize,
    pub unknown_words: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct CtxView {
    pub conv: bool,
    pub refs: usize,
    pub last: String,
    pub mentions: Vec<String>,
    pub knows: usize,
    pub says: usize,
}

impl CtxView {
    pub fn empty(&self) -> bool {
        self.refs == 0 && self.last == "-" && self.mentions.is_empty()
    }
}

#[derive(Clone, Debug)]
pub struct ControlView {
    pub act: Act,
    pub conf: u8,
    pub missing: Vec<String>,
    pub topics: BTreeSet<String>,
    pub some: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Say,
    Wait,
    /// The resident speaks to a bystander (two residents talk); the player only stands by.
    Aside,
}

#[derive(Clone, Debug)]
pub struct Turn {
    pub n: usize,
    pub kind: Kind,
    pub tag: Tag,
    /// The player's line, or the wait as written.
    pub line: String,
    /// "d1 10:04:12": the day and clock when the line was said (a wait: when it ended).
    pub clock: String,
    pub at: u64,
    pub place: String,
    pub reach: String,
    /// Game seconds from sending the line until the last reply was spoken (or until the wait was given up).
    pub waited: u64,
    /// No reply came within the patience: the turn is logged as NO REPLY and the next line goes out.
    pub timeout: bool,
    pub answers: Vec<AnswerView>,
    /// Lines of others that reached the player meanwhile (speaker, text).
    pub others: Vec<(String, String)>,
    pub read: Option<ReadView>,
    pub ctx: Option<CtxView>,
    pub control: Option<ControlView>,
    pub kept: String,
    /// Who says the line: "you", "you (whispering)", "you (to Bran)", or a resident's name.
    pub voice: String,
    /// What the bystanders made of the lines of this turn (and the replies to it): what they overheard and what they hold newly.
    pub bystander: Vec<String>,
    pub facts_new: Vec<String>,
    pub facts_all: Vec<String>,
    /// A thread with this resident was open before the line (a reply within ten minutes, no farewell).
    pub thread_expected: bool,
    pub thread_after: String,
    /// Indicator cells, filled by `judge`.
    pub cells: Vec<super::judge::Cell>,
    #[allow(dead_code)] // kept for the lab output
    pub notes: Vec<String>,
    /// What each stage of the pipeline made of the line (`town::trace`): stage name and text, as `/why` shows them.
    pub stages: Vec<(String, String)>,
}

#[derive(Clone, Debug)]
pub struct Played {
    pub scenario: Scenario,
    pub profile: String,
    pub resident: String,
    pub resident_id: u32,
    /// The full description of the resident when the first line goes out (`describe`).
    pub describe: Vec<String>,
    /// The bystanders as the header describes them: name and trade, id, distance, then `describe`.
    pub bystanders: Vec<(String, u32, i32, Vec<String>)>,
    /// The resident as the oracles of the organic-speech lab read them.
    pub facts: super::oracle::Facts,
    pub notes: Vec<String>,
    pub turns: Vec<Turn>,
}

fn stamp(t: u64) -> String {
    let (d, s) = (t / GameTime::DAY, t % GameTime::DAY);
    format!("d{} {:02}:{:02}:{:02}", d + 1, s / 3600, s % 3600 / 60, s % 60)
}

pub(super) fn topics_of(c: &Content, out: &mut BTreeSet<String>) {
    let p = format!("{:?}", c.pred);
    if !matches!(p.as_str(), "Be" | "Do" | "Have") {
        out.insert(p);
    }
    for a in [&c.agent, &c.patient, &c.thing, &c.owner, &c.place] {
        if let Arg::Thing { concept, .. } = a {
            out.insert(format!("{concept:?}"));
        }
    }
    if let Some(r) = &c.reason {
        topics_of(r, out);
    }
}

fn reading_topics(a: &Analysis) -> BTreeSet<String> {
    let mut t = BTreeSet::new();
    for r in a.sentences.iter().chain(a.readings.first()) {
        if let Some(c) = &r.utt.content {
            topics_of(c, &mut t);
        }
    }
    t
}

fn describe_last(u: &Option<lingua::speech_plan::Utterance>) -> String {
    match u {
        None => "-".into(),
        Some(u) => format!("{:?} {}", u.act, u.content.as_ref().map_or("-".to_string(), |c| format!("{:?}", c.pred))),
    }
}

pub(crate) fn mention_text(m: &lingua::mentions::Mention) -> String {
    let mut s = format!("{:?}", m.concept);
    if let Some(n) = &m.name {
        s.push_str(&format!("({n})"));
    }
    if let Some(c) = m.coins {
        s.push_str(&format!(" {c}c"));
    }
    s
}

pub(crate) fn read_view(a: &Analysis, text: &str) -> ReadView {
    let r: Option<&Reading> = a.readings.first();
    let (mcl, kind) = match r {
        None => ("-".to_string(), "none"),
        Some(r) => {
            let kind = match r.utt.content.as_ref() {
                Some(c) if c.frame.as_ref().is_some_and(|f| f.message.is_some()) => "frame",
                Some(_) => "old",
                None => "act-only",
            };
            (lingua::english::speech::heard(r).0.spell(), kind)
        }
    };
    ReadView {
        choice: None,
        act: r.map_or(Act::Exclaim, |r| r.utt.act),
        pred: r.and_then(|r| r.utt.content.as_ref()).map_or("-".into(), |c| format!("{:?}", c.pred)),
        conf: r.map_or(0, |r| r.confidence),
        unknown: a.unknown.len(),
        class_only: a.class_only.len(),
        missing: a.missing.iter().map(|m| format!("{m:?}")).collect(),
        ambiguous: a.ambiguous_ref,
        unsupported: a.unsupported.is_some(),
        kind: if r.is_none() { "none" } else { kind },
        mcl,
        topics: reading_topics(a),
        sentences: a.sentences.len(),
        unknown_words: a.unknown.iter().filter_map(|&(s, e)| text.get(s..e)).map(str::to_string).collect(),
    }
}

fn pick(town: &Town, sel: &Sel) -> Option<PersonId> {
    let people = &town.sim.world().people;
    match sel {
        Sel::Id(i) => people.iter().find(|p| p.id.0 == *i).map(|p| p.id),
        Sel::Role(r) if r == ELDER => elder(people).map(|i| people[i].id),
        Sel::Role(r) => people.iter().find(|p| &p.trade == r).map(|p| p.id),
        Sel::Name(n) => people.iter().find(|p| named(p, n)).map(|p| p.id),
    }
}

/// Whether `name`, in lower case, is the person's full name or first word.
pub(crate) fn named(p: &world::Person, name: &str) -> bool {
    p.name.to_lowercase() == name || p.name.split_whitespace().next().is_some_and(|first| first.to_lowercase() == name)
}

/// Where the boar lairs when a laboratory raises the trouble: the world's lair, else the first farm.
pub(crate) fn lair_of(w: &world::World) -> Option<Pos> {
    w.lair.or_else(|| w.places.iter().find(|p| p.kind == world::PlaceKind::Farm).map(|p| p.corner))
}

/// The role that names the oldest person of the town (the lowest id among equals), for the scenarios of what the old remember.
const ELDER: &str = "elder";

fn elder(people: &[world::Person]) -> Option<usize> {
    people.iter().enumerate().max_by_key(|(_, p)| (p.age, std::cmp::Reverse(p.id.0))).map(|(i, _)| i)
}

fn pick_world(w: &world::World, sel: &Sel) -> Option<usize> {
    match sel {
        Sel::Id(i) => w.people.iter().position(|p| p.id.0 == *i),
        Sel::Role(r) if r == ELDER => elder(&w.people),
        Sel::Role(r) => w.people.iter().position(|p| &p.trade == r),
        Sel::Name(n) => w.people.iter().position(|p| named(p, n)),
    }
}

pub fn apply_trait_edits(w: &mut world::World, sel: &Sel, e: &Edits) {
    let Some(i) = pick_world(w, sel) else { return };
    let p = &mut w.people[i];
    for (k, v) in &e.traits {
        let u = kernel::Unit::from_percent(*v);
        match k.as_str() {
            "openness" => p.temperament.openness = u,
            "discipline" => p.temperament.discipline = u,
            "sociability" => p.temperament.sociability = u,
            "warmth" => p.temperament.warmth = u,
            "neuroticism" => p.temperament.neuroticism = u,
            _ => {
                let mut vals = p.character.values();
                if let Some(at) = world::character::NAMES.iter().position(|n| n == k || n.split_whitespace().last() == Some(k.as_str())) {
                    vals[at] = *v;
                    p.character = world::Character::from_values(vals);
                }
            }
        }
    }
}

/// The names the trait overrides may use, for the error of a wrong one.
pub fn trait_names() -> Vec<String> {
    let mut v: Vec<String> = ["openness", "discipline", "sociability", "warmth", "neuroticism"].iter().map(|s| s.to_string()).collect();
    v.extend(world::character::NAMES.iter().map(|n| n.split_whitespace().last().unwrap_or(n).to_string()));
    v
}

fn place_name(town: &Town, id: Option<kernel::PlaceId>, tile: Pos) -> String {
    match id.and_then(|id| town.sim.world().places.iter().find(|p| p.id == id)) {
        Some(p) => p.name.clone(),
        None => format!("outdoors at {},{}", tile.x, tile.y),
    }
}

pub(crate) fn stand_of(town: &Town, who: PersonId, visitor: PersonId) -> Stand {
    let b = &town.sim.bodies()[who.index()];
    Stand { who: visitor, place: b.inside, tile: Pos::new(b.x.div_euclid(256), b.y.div_euclid(256)) }
}

fn in_place_kind(town: &Town, who: PersonId, want: &str) -> bool {
    let b = &town.sim.bodies()[who.index()];
    let Some(p) = b.inside.and_then(|id| town.sim.world().places.iter().find(|p| p.id == id)) else { return false };
    let kind = format!("{:?}", p.kind).to_lowercase();
    let want = match want {
        "inn" => "tavern",
        "shop" => "store",
        w => w,
    };
    kind == want || p.name.to_lowercase().contains(want)
}

pub(crate) fn span_text(s: u64) -> String {
    if s % 86_400 == 0 {
        format!("{}d", s / 86_400)
    } else if s % 3600 == 0 {
        format!("{}h", s / 3600)
    } else if s % 60 == 0 {
        format!("{}m", s / 60)
    } else {
        format!("{s}s")
    }
}

/// A town made ready for a scenario: the resident chosen, the clock at the first line, the edits applied.
pub struct Ready {
    pub town: Town,
    pub who: PersonId,
    pub visitor: PersonId,
    pub notes: Vec<String>,
}

/// Builds the scenario's town and brings it to the hour of the first line (no line is said).
pub fn setup(sc: &Scenario, profile: &str) -> Result<Ready, String> {
    let sel = sc.sel.clone();
    let edits = sc.edits.clone();
    let edit = move |w: &mut world::World| apply_trait_edits(w, &sel, &edits);
    for (k, _) in &sc.edits.traits {
        if !trait_names().contains(k) {
            return Err(format!("scenario {}: unknown trait {k:?}; use {}", sc.name, trait_names().join(", ")));
        }
    }
    let mut town = super::build_town(profile, sc.seed, sc.small, sc.lived, Some(&edit))?;
    let who = pick(&town, &sc.sel).ok_or_else(|| format!("scenario {}: nobody matches {:?} in the town of seed {}", sc.name, sc.sel, sc.seed))?;
    let visitor = PersonId(town.sim.world().people.len() as u32);
    let mut notes = Vec::new();
    let mut tally = Tally::default();
    if sc.lived > 0 { town.live_unseen(sc.lived, &mut tally).map_err(|e| e.to_string())?; }
    // To the hour of the first line, then (with a place) forward until the resident is there.
    let day0 = town.sim.now().0 / GameTime::DAY * GameTime::DAY;
    let first = day0 + sc.time;
    while town.sim.now().0 < first {
        let left = first - town.sim.now().0;
        town.advance(left.min(60) as u32, &mut tally).map_err(|e| e.to_string())?;
    }
    if let Some(want) = &sc.place {
        let limit = town.sim.now().0 + 2 * GameTime::DAY;
        while !in_place_kind(&town, who, want) && town.sim.now().0 < limit {
            town.advance(600, &mut tally).map_err(|e| e.to_string())?;
        }
        if !in_place_kind(&town, who, want) {
            notes.push(format!("the resident was not found in a place called {want:?} within two days; spoken to where they stand"));
        }
    }
    town.life.set_lab(true);
    // Overrides that live outside the world: mood, hunger.
    for (k, v) in &sc.edits.mood {
        let mut t = town.sim.tension(who);
        let u = kernel::Unit::from_percent(*v);
        match k.as_str() {
            "anxiety" => t.anxiety = u,
            "irritability" => t.irritability = u,
            "suspicion" => t.suspicion = u,
            _ => return Err(format!("scenario {}: unknown mood {k:?}; use anxiety, irritability or suspicion", sc.name)),
        }
        town.sim.set_tension(who, t);
    }
    for (k, v) in &sc.edits.needs {
        match (k.as_str(), town.life.living_mut()) {
            ("hunger", Some(l)) => l.set_hunger(who, *v),
            ("hunger", None) => notes.push("need hunger ignored: the living world is off".into()),
            _ => return Err(format!("scenario {}: unknown need {k:?}; use hunger", sc.name)),
        }
    }
    Ok(Ready { town, who, visitor, notes })
}

/// Plays a scenario on a profile in a town of its own. Same scenario, same profile, same text.
pub fn play(sc: &Scenario, profile: &str) -> Result<Played, String> {
    let Ready { mut town, who, visitor, mut notes } = setup(sc, profile)?;
    let names = town.sim.world().people[who.index()].name.clone();
    let trade = town.sim.world().people[who.index()].trade.clone();
    let stand = stand_of(&town, who, visitor);
    let mut by: Vec<(PersonId, i32)> = Vec::new();
    for b in &sc.bystanders {
        let people = &town.sim.world().people;
        let found = match &b.sel {
            Sel::Id(i) => people.iter().find(|p| p.id.0 == *i).map(|p| p.id),
            Sel::Role(r) => people.iter().find(|p| &p.trade == r && p.id != who && !by.iter().any(|(x, _)| *x == p.id)).map(|p| p.id),
            Sel::Name(n) => people.iter().find(|p| named(p, n)).map(|p| p.id),
        };
        match found {
            Some(id) if id != who && !by.iter().any(|(x, _)| *x == id) => by.push((id, b.at)),
            _ => return Err(format!("scenario {}: nobody matches the bystander {:?} (other than the resident) in the town of seed {}", sc.name, b.sel, sc.seed)),
        }
    }
    let held_seen = by.iter().map(|(b, _)| town.soc.minds.all_held(*b).iter().map(|h| format!("{:?}", h.claim)).collect()).collect();
    let mut lab = Lab { town: &mut town, visitor, who, who_name: names.clone(), stand, turns: Vec::new(), last_reply_at: None, last_closed: false, last_answer_text: None, facts_seen: Vec::new(), by, held_seen, focus: who };
    lab.restand();
    let header = describe(lab.town, who, visitor);
    let facts = super::oracle::Facts::of(lab.town, who, visitor);
    let bystanders: Vec<(String, u32, i32, Vec<String>)> = lab
        .by
        .iter()
        .map(|(b, d)| {
            let p = &lab.town.sim.world().people[b.index()];
            (format!("{} ({})", p.name, p.trade), b.0, *d, describe(lab.town, *b, visitor))
        })
        .collect();
    let by_ids: Vec<PersonId> = lab.by.iter().map(|(b, _)| *b).collect();
    let _ = &lab.who_name;
    for step in &sc.steps {
        match step {
            Step::Say(text, tag) => lab.say(text, *tag),
            Step::Aimed(Aim::Whisper, text) => lab.say_aimed(text, Tag::Plain, Volume::Whisper, who),
            Step::Aimed(Aim::Ask(k), text) => lab.say_aimed(text, Tag::Plain, Volume::Say, by_ids[*k]),
            Step::Aimed(Aim::Between, text) => lab.between(text),
            Step::Wait(w) => lab.wait(*w, sc.time)?,
            Step::Trouble(severity) => {
                if !lab.trouble(*severity) {
                    notes.push("trouble boar ignored: no lair and no farm, or a trouble is already on".into());
                }
            }
            Step::Request(coins) => {
                if !lab.request(*coins) {
                    notes.push("request kill-boar ignored: no trouble".into());
                }
            }
            Step::Purse(coins) => {
                if !lab.purse(*coins) {
                    notes.push("purse ignored: the living world is off or the ledger refused".into());
                }
            }
        }
    }
    let turns = std::mem::take(&mut lab.turns);
    Ok(Played { scenario: sc.clone(), profile: profile.to_string(), resident: format!("{names} ({trade})"), resident_id: who.0, describe: header, bystanders, facts, notes, turns })
}

/// The resident as the transcript's header describes them, so that answers can be judged against it:
/// who they are, traits, mood, needs, what they carry and what they know of the town.
pub fn describe(town: &Town, who: PersonId, player: PersonId) -> Vec<String> {
    let w = town.sim.world();
    let p = &w.people[who.index()];
    let place = |id: kernel::PlaceId| w.places.iter().find(|x| x.id == id).map_or("?".to_string(), |x| format!("{} ({:?})", x.name, x.kind));
    let mut o = Vec::new();
    let t = &p.temperament;
    let pc = |u: kernel::Unit| u32::from(u.0) * 100 / 65_535;
    o.push(format!("person: {} id {} trade {} age {}", p.name, p.id.0, p.trade, p.age));
    o.push(format!("temperament: openness {} discipline {} sociability {} warmth {} neuroticism {} (percent)", pc(t.openness), pc(t.discipline), pc(t.sociability), pc(t.warmth), pc(t.neuroticism)));
    let ch = p.character.values();
    o.push(format!("character: {}", world::character::NAMES.iter().zip(ch).map(|(n, v)| format!("{n} {v}")).collect::<Vec<_>>().join(", ")));
    let tn = town.sim.tension(who);
    o.push(format!("mood: anxiety {} irritability {} suspicion {} (percent)", pc(tn.anxiety), pc(tn.irritability), pc(tn.suspicion)));
    o.push(format!("home: {}; work: {}", place(p.home), place(p.work)));
    if let Some(l) = town.life.living() {
        o.push(format!("needs: hunger {} (0 fed, 100 starving)", l.hunger(who)));
        let mut held: std::collections::BTreeMap<&'static str, u32> = Default::default();
        for id in l.things.held_by(who) {
            if let Some(th) = l.things.get(id) {
                *held.entry(th.kind.name()).or_default() += u32::from(th.qty);
            }
        }
        let coins = l.ledger.coins(town::ledger::Account::Person(who));
        o.push(format!("carries: {}; coins {coins}", if held.is_empty() { "nothing".to_string() } else { held.iter().map(|(k, n)| format!("{k} x{n}")).collect::<Vec<_>>().join(", ") }));
    }
    let known: Vec<String> = w
        .people
        .iter()
        .filter(|q| q.id != who)
        .filter_map(|q| {
            let r = town.soc.minds.relation(who, q.id);
            (r.familiarity > 0).then(|| format!("{} ({}) familiarity {} liking {} trust {}", q.name, q.trade, r.familiarity, r.liking, r.trust))
        })
        .collect();
    o.push(format!("relations: {} people known{}", known.len(), if known.is_empty() { String::new() } else { format!(": {}", known.iter().take(8).cloned().collect::<Vec<_>>().join("; ")) }));
    let held = town.soc.minds.all_held(who);
    o.push(format!("beliefs: {} held{}", held.len(), if held.is_empty() { String::new() } else { format!(", first {}: {}", held.len().min(8), held.iter().take(8).map(|h| format!("{:?} at {}%", h.claim, u32::from(h.confidence.0) * 100 / 65_535)).collect::<Vec<_>>().join("; ")) }));
    let places: Vec<String> = w.places.iter().map(|x| format!("{} ({:?})", x.name, x.kind)).collect();
    o.push(format!("places in town: {}", places.join(", ")));
    let r = town.soc.minds.relation(who, player);
    o.push(format!("of the player: familiarity {} liking {} trust {}", r.familiarity, r.liking, r.trust));
    o
}
