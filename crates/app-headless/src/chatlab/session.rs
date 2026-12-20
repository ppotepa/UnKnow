//! A session of the chat lab: a town built from a scene, and the lines said to its people (docs/lingua.md
//! section 17). A line becomes events: what the villagers said that the visitor heard, notes and refusals.
//! The session is its lines: a scene or live line that was not refused is kept in the log, and every change of
//! the scene or undo rebuilds the town from the scene and says the live lines again.

use know::state::Stability;
use town::admit::{self, Holder};
use town::item_words::ThingWords;
use kernel::{GameTime, Hash64, PersonId, Unit};
use town::handle::Stand;
use town::motive;
use town::speech::{DeedOutcome, FamilyModes, Kept, Reach, Utter, Volume};
use town::Ctx;
use world::things::{At, Owner};
use world::{rooms, Pos};

use super::command::{parse, Class, Command, Leader};
use crate::dialogs::play::{self, PATIENCE, PURSE};
use crate::dialogs::scenario::{Edits, Scenario, Sel, Wait};
use crate::leader_run::Kind;
use crate::{Tally, Town};

/// The reason of the ledger's entries that `/coins` writes: a laboratory edit, not a reason of the town.
const WHY_LAB: u32 = 0x5055_00F0;

/// What a line of the session brought, for the screen or the transcript.
#[allow(dead_code)] // Why, Cmd, Opt and Choice are for the looks, which come in a later batch
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Say { who: String, text: String },
    Info(String),
    Err(String),
    Why { key: String, value: String },
    Status { key: String, value: String },
    Cmd { name: String, args: String, help: String },
    Opt { key: String, value: String, choices: Vec<String> },
    Choice { value: String, label: String },
}

/// The scene a town is born in: what `/seed`, `/cast`, `/trait` and the other scene commands set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scene {
    pub seed: u64,
    /// The town of the game's size (`/town small`).
    pub small: bool,
    pub profile: String,
    pub families: FamilyModes,
    pub time: u64,
    pub place: Option<String>,
    pub cast: String,
    pub others: Vec<(String, i32)>,
    pub traits: Vec<(String, u8)>,
    pub leader: Option<Leader>,
    pub switches: Vec<(String, bool)>,
}

impl Default for Scene {
    fn default() -> Self {
        Scene {
            seed: 1,
            small: false,
            profile: "full".into(),
            families: FamilyModes::default(),
            time: 10 * 3600,
            place: None,
            cast: "keeper".into(),
            others: Vec::new(),
            traits: Vec::new(),
            leader: None,
            switches: Vec::new(),
        }
    }
}

impl Scene {
    /// The scene as command lines, only what differs from `Scene::default()`; reading them in order makes the scene.
    pub fn lines(&self) -> Vec<String> {
        let d = Scene::default();
        let mut out = Vec::new();
        if self.seed != d.seed {
            out.push(format!("/seed {}", self.seed));
        }
        if self.small {
            out.push("/town small".into());
        }
        if self.profile != d.profile {
            out.push(format!("/profile {}", self.profile));
        }
        if self.families != d.families {
            out.push(format!("/families {}", self.families));
        }
        if self.time != d.time {
            let day = self.time / GameTime::DAY;
            let time = self.time % GameTime::DAY;
            let prefix = if day == 0 { String::new() } else { format!("+{day} ") };
            out.push(format!("/time {prefix}{:02}:{:02}", time / 3600, time % 3600 / 60));
        }
        if let Some(place) = &self.place {
            out.push(format!("/place {place}"));
        }
        if self.cast != d.cast {
            out.push(format!("/cast {}", self.cast));
        }
        for (sel, at) in &self.others {
            out.push(format!("/add {sel} at {at}"));
        }
        if !self.traits.is_empty() {
            let pairs: Vec<String> = self.traits.iter().map(|(k, v)| format!("{k}={v}")).collect();
            out.push(format!("/trait {}", pairs.join(" ")));
        }
        match self.leader {
            Some(Leader::Calm) => out.push("/leader calm".into()),
            Some(Leader::Neurotic) => out.push("/leader neurotic".into()),
            Some(Leader::Off) => out.push("/leader none".into()),
            None => {}
        }
        for (name, on) in &self.switches {
            out.push(format!("/switch {name} {}", if *on { "on" } else { "off" }));
        }
        out
    }

    /// Folds a Scene-class command into the scene. Err for a command of another class.
    pub fn change(&mut self, c: &Command) -> Result<(), String> {
        if c.class() != Class::Scene {
            return Err(format!("{c:?} is not a scene line"));
        }
        match c {
            Command::Seed(n) => self.seed = *n,
            Command::Town(small) => self.small = *small,
            Command::Profile(name) => self.profile = name.clone(),
            Command::Families(modes) => self.families = *modes,
            Command::Time(t) => self.time = *t,
            Command::Place(p) => self.place = p.clone(),
            Command::Cast(word) => self.cast = word.clone(),
            Command::Add { sel, at } => {
                if self.others.len() >= 2 {
                    return Err("at most two others stand by".into());
                }
                self.others.push((sel.clone(), *at));
            }
            Command::Remove(name) => {
                let at = self
                    .others
                    .iter()
                    .position(|(sel, _)| sel.eq_ignore_ascii_case(name))
                    .ok_or_else(|| format!("no one standing by is {name:?}"))?;
                self.others.remove(at);
            }
            Command::Trait(pairs) => {
                for (name, v) in pairs {
                    replace(&mut self.traits, name, *v);
                }
            }
            Command::Leader(l) => self.leader = Some(*l),
            Command::Switch { name, on } => replace(&mut self.switches, name, *on),
            _ => return Err(format!("{c:?} is not a scene line")),
        }
        Ok(())
    }
}

/// Sets the pair of that name, or adds it when there is none.
fn replace<T>(list: &mut Vec<(String, T)>, name: &str, value: T) {
    match list.iter_mut().find(|(n, _)| n == name) {
        Some(pair) => pair.1 = value,
        None => list.push((name.to_string(), value)),
    }
}

/// The selector a word names in `world`: a number is a person's id; a trade is the first of that trade;
/// otherwise the first resident with that first name.
fn selector(world: &world::World, word: &str, seed: u64) -> Result<Sel, String> {
    if let Ok(n) = word.parse::<u32>() {
        return if world.people.iter().any(|p| p.id.0 == n) {
            Ok(Sel::Id(n))
        } else {
            Err(format!("nobody has the id {n} in the town of seed {seed}"))
        };
    }
    if let Some(p) = world.people.iter().find(|p| p.trade.eq_ignore_ascii_case(word)) {
        return Ok(Sel::Role(p.trade.clone()));
    }
    if let Some(p) = world.people.iter().find(|p| first_name(&p.name).eq_ignore_ascii_case(word)) {
        return Ok(Sel::Id(p.id.0));
    }
    Err(format!("nobody matches {word:?} in the town of seed {seed}"))
}

/// The person a selector finds in `world`, the same way `play::setup` finds the resident.
fn person_of(world: &world::World, sel: &Sel) -> Option<PersonId> {
    match sel {
        Sel::Id(n) => world.people.iter().find(|p| p.id.0 == *n).map(|p| p.id),
        Sel::Role(r) => world.people.iter().find(|p| &p.trade == r).map(|p| p.id),
    }
}

pub(crate) fn first_name(name: &str) -> String {
    name.split_whitespace().next().unwrap_or("someone").to_string()
}

/// The clock of a game second: `d1 10:00` for the first day of the session, which began on game day `day0`.
fn clock_text(now: u64, day0: u64) -> String {
    let in_day = now % GameTime::DAY;
    format!("d{} {:02}:{:02}", now / GameTime::DAY - day0 + 1, in_day / 3600, in_day % 3600 / 60)
}

/// One line of the session that changed it: a scene or live line that was not refused, with the replies a live
/// line drew (the `Say` events), so that a rebuild can tell what changed.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Entry {
    pub(crate) line: String,
    pub(crate) cmd: Command,
    pub(crate) says: Vec<Event>,
    pub(crate) evidence: Option<ReplayEvidence>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReplayEvidence {
    input: u64,
    chosen: Option<lingua::mcl::Message>,
    earlier: Option<lingua::mcl::Message>,
    reply: Option<lingua::mcl::Message>,
    delivered: Vec<(usize, lingua::mcl::Message)>,
    deeds: Vec<(town::reply::Deed, DeedOutcome)>,
    visitor: Option<Possessions>,
    counterparty: Option<Counterparty>,
    obligations: [i64; 6],
    row: RowText,
}

/// The row of a line said (`inspect::row_of`), kept with the evidence of the line. It tells nothing of what the
/// line did, so two evidences are equal whatever their rows are.
#[derive(Clone, Debug)]
pub(crate) struct RowText(Vec<String>);

impl PartialEq for RowText {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for RowText {}

/// The scene the log's scene lines make of `base`.
pub(crate) fn folded(base: &Scene, entries: &[Entry]) -> Result<Scene, String> {
    let mut scene = base.clone();
    for e in entries {
        if e.cmd.class() == Class::Scene {
            scene.change(&e.cmd)?;
        }
    }
    Ok(scene)
}

/// A session made from `scene` and the log `entries`: the town is built from the scene, then every live line
/// of the log is said again in order. Returns the session, the notes of the replay, and how many of the live
/// lines' replies changed out of how many.
pub(crate) fn rebuild(base: Scene, scene: Scene, entries: Vec<Entry>) -> Result<(Session, Vec<Event>, usize, usize), String> {
    let mut fresh = Session::new(scene)?;
    let mut notes = std::mem::take(&mut fresh.pending);
    let (mut changed, mut total) = (0, 0);
    let mut log = Vec::with_capacity(entries.len());
    for entry in entries {
        if entry.cmd.class() != Class::Live {
            log.push(entry);
            continue;
        }
        total += 1;
        let mut out = Vec::new();
        fresh.live(&entry.line, &entry.cmd, &mut out);
        if let Some(reason) = out.iter().find_map(|e| match e {
            Event::Err(r) => Some(r.clone()),
            _ => None,
        }) {
            notes.push(Event::Info(format!("replay: {}: {reason}", entry.line)));
        }
        let says: Vec<Event> = out.into_iter().filter(|e| matches!(e, Event::Say { .. })).collect();
        let evidence = fresh.evidence.take();
        if says != entry.says || entry.evidence.as_ref().is_some_and(|old| Some(old) != evidence.as_ref()) {
            changed += 1;
        }
        log.push(Entry { says, evidence, ..entry });
    }
    fresh.base = base;
    fresh.log = log;
    Ok((fresh, notes, changed, total))
}

/// Directly observed changes to the visitor, independent of the language
/// and memory systems. A borrowed tool is held but owned by someone else.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Possessions {
    coins: i64,
    held: std::collections::BTreeMap<(world::things::Kind, bool), i64>,
}

impl Possessions {
    fn of(session: &Session) -> Option<Self> {
        let l = session.town.life.living()?;
        let coins = l.ledger.coins(town::ledger::Account::Person(session.visitor));
        let mut held = std::collections::BTreeMap::new();
        for id in l.things.held_by(session.visitor) {
            let t = l.things.get(id)?;
            let owned = t.owner == world::things::Owner::Person(session.visitor);
            *held.entry((t.kind, owned)).or_default() += i64::from(t.qty);
        }
        Some(Self { coins: i64::from(coins), held })
    }

    fn change(self, mut after: Self) -> Self {
        after.coins -= self.coins;
        for (stack, qty) in self.held { *after.held.entry(stack).or_default() -= qty; }
        after.held.retain(|_, qty| *qty != 0);
        after
    }

    fn describe(&self) -> String {
        let mut changes = Vec::new();
        if self.coins != 0 { changes.push(format!("coins {:+}", self.coins)); }
        for (&(kind, owned), &qty) in &self.held {
            let status = if owned { "owned" } else { "held" };
            changes.push(format!("{status} {} {qty:+}", kind.name()));
        }
        if changes.is_empty() { "none".into() } else { changes.join(", ") }
    }
}

/// The two possible sellers keep separate books. Observe the actual
/// balances so an incorrect destination of payment cannot pass as a sale.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Counterparty {
    coins: [i64; 2],
    goods: std::collections::BTreeMap<(usize, world::things::Kind), i64>,
}

impl Counterparty {
    fn of(session: &Session, target: PersonId) -> Option<Self> {
        use town::ledger::Account;
        use world::things::Owner;
        let l = session.town.life.living()?;
        let site = session.town.sim.world().people.get(target.index())?.work;
        let coins = [Account::Person(target), Account::Place(site)].map(|a| i64::from(l.ledger.coins(a)));
        let mut goods = std::collections::BTreeMap::new();
        for id in l.things.ids() {
            let t = l.things.get(id)?;
            let side = match t.owner {
                Owner::Person(p) if p == target => 0,
                Owner::Place(p) if p == site => 1,
                _ => continue,
            };
            *goods.entry((side, t.kind)).or_default() += i64::from(t.qty);
        }
        Some(Self { coins, goods })
    }

    fn change(self, mut after: Self) -> Self {
        for (coins, first) in after.coins.iter_mut().zip(self.coins) { *coins -= first; }
        for (key, qty) in self.goods { *after.goods.entry(key).or_default() -= qty; }
        after.goods.retain(|_, qty| *qty != 0);
        after
    }

    fn describe(&self) -> String {
        let sides = ["resident", "workplace"];
        let mut changes = Vec::new();
        for (label, coins) in sides.iter().zip(self.coins) {
            if coins != 0 { changes.push(format!("{label} coins {coins:+}")); }
        }
        for (&(side, kind), &qty) in &self.goods {
            changes.push(format!("{} {} {qty:+}", sides[side], kind.name()));
        }
        if changes.is_empty() { "none".into() } else { changes.join(", ") }
    }
}

fn obligations(session: &Session) -> [u32; 6] {
    let c = session.town.life.chat().counters();
    [c.loans, c.loans_returned, c.loans_overdue, c.promises, c.promises_kept, c.promises_broken]
}

/// The limit the reader of turns stopped at for `text` heard with `cx`, as `/why` names it: `turns` or `moves` when it
/// stopped at `MAX_TURNS` or `MAX_MOVES` (its truncated mark; the reader's word budget sets the same mark, so `moves`
/// can also mean a line too long to read), `unsupported` when the analysis marks a span it does not support, `none`
/// otherwise. The line is read again with the port the town reads with, for a listener with no records (the town's
/// own call: `read_listener` with `Context::default()`).
fn limit_of(text: &str, cx: &lingua::english::LanguageContext) -> &'static str {
    use lingua::plan::LanguagePort as _;
    let (read, analysis) = lingua::english::port::English::without_settings()
        .read_listener(text, &lingua::mcl::Context::default(), cx);
    if read.truncated {
        if read.turns.len() >= lingua::plan::turn::MAX_TURNS { "turns" } else { "moves" }
    } else if analysis.unsupported.is_some() {
        "unsupported"
    } else {
        "none"
    }
}

pub struct Session {
    /// What the session was made from; the scene is this with the scene lines of the log folded in.
    pub(crate) base: Scene,
    pub(crate) scene: Scene,
    pub(crate) log: Vec<Entry>,
    pub(crate) town: Town,
    /// The game day the session's first line falls on; the clock counts days from it.
    day0: u64,
    pub(crate) who: PersonId,
    pub(crate) visitor: PersonId,
    /// The others standing by, with their tiles from the person spoken with.
    pub(crate) by: Vec<(PersonId, i32)>,
    /// What `play::setup` noted (a place not found, an ignored need); sent with the first answer.
    pending: Vec<Event>,
    /// `/why`: what the last line said did, as key and value, taken when that line was said.
    pub(crate) why: Option<Vec<(String, String)>>,
    /// `/heard`: the people the last line reached and how (the town's deliveries of that line, without those out of range); None before any line.
    pub(crate) last_heard: Option<Vec<(PersonId, Reach)>>,
    /// The MCL of the latest reply to the line being said (set while its reply is heard).
    reply_mcl: Option<lingua::mcl::Message>,
    worded: Vec<(u64, String, lingua::mcl::Message)>,
    reply_parts: Vec<(u64, usize, lingua::mcl::Message)>,
    evidence: Option<ReplayEvidence>,
    /// The folder `/memdir` or `--memdir` names: after every applied line a file per person with records is written there.
    pub(crate) memdir: Option<std::path::PathBuf>,
}

impl Session {
    /// A session of `scene` with no line said yet: the town built from the scene and the clock at its first line.
    pub fn new(scene: Scene) -> Result<Session, String> {
        let world = genesis_world(scene.seed, scene.small);
        let cast = selector(&world, &scene.cast, scene.seed)?;
        let mut others = Vec::new();
        for (word, at) in &scene.others {
            let sel = selector(&world, word, scene.seed)?;
            let id = person_of(&world, &sel).ok_or_else(|| format!("nobody matches {word:?} in the town of seed {}", scene.seed))?;
            others.push((sel, id, *at));
        }
        let sc = Scenario {
            name: "chat".into(),
            category: "chat".into(),
            seed: scene.seed,
            small: scene.small,
            profile: None,
            sel: cast,
            place: scene.place.clone(),
            time: scene.time,
            edits: Edits { traits: scene.traits.clone(), mood: Vec::new(), needs: Vec::new() },
            bystanders: Vec::new(),
            steps: Vec::new(),
        };
        let profile = profile_text(&scene);
        let play::Ready { mut town, who, visitor, notes } = play::setup(&sc, &profile)?;
        town.life.set_family_modes(scene.families);
        match scene.leader {
            Some(Leader::Calm) => town.enable_leader(Kind::Calm, None),
            Some(Leader::Neurotic) => town.enable_leader(Kind::Neurotic, None),
            Some(Leader::Off) => town.leader = None,
            None => {}
        }
        let mut by: Vec<(PersonId, i32)> = Vec::new();
        for (_, id, at) in others {
            if id == who || by.iter().any(|(b, _)| *b == id) {
                return Err(format!("the same person stands by twice or is the one spoken with (seed {})", scene.seed));
            }
            by.push((id, at));
        }
        let day0 = town.sim.now().0 / GameTime::DAY;
        let mut session = Session {
            base: scene.clone(),
            scene,
            log: Vec::new(),
            town,
            day0,
            who,
            visitor,
            by,
            pending: notes.into_iter().map(Event::Info).collect(),
            why: None,
            last_heard: None,
            reply_mcl: None,
            worded: Vec::new(),
            reply_parts: Vec::new(),
            evidence: None,
            memdir: None,
        };
        session.restand();
        Ok(session)
    }

    /// One line; the events it brought (no status).
    pub fn apply(&mut self, line: &str) -> Vec<Event> {
        let mut out = std::mem::take(&mut self.pending);
        let memdir = self.memdir.clone();
        let mut writes = false;
        match parse(line) {
            Err(e) => out.push(Event::Err(e)),
            Ok(None) => {}
            Ok(Some(cmd)) => {
                writes = cmd.class() != Class::Look;
                self.command(line, cmd, &mut out);
            }
        }
        // A rebuild makes a new session: the folder is kept.
        if self.memdir.is_none() {
            self.memdir = memdir;
        }
        if writes {
            if let Some(e) = self.write_memdir() {
                out.push(Event::Info(e));
            }
        }
        out
    }

    /// The row of the last line said that is still in the log (`/row`).
    pub(crate) fn last_row(&self) -> Option<&Vec<String>> {
        self.log.iter().rev().find_map(|e| e.evidence.as_ref().map(|ev| &ev.row.0))
    }

    /// Writes `DIR/ID-FIRSTNAME.mem` for every resident with records, and `DIR/rows.tsv`: the names of the columns
    /// and the row of each line said that is in the log. A note when that fails. Nothing without a folder.
    /// The folder is the picture of the session now: the files of an earlier export that the new one does not
    /// write are removed (`memexport`), so an undone line or a changed cast leaves no file of someone who is gone.
    pub(crate) fn write_memdir(&self) -> Option<String> {
        let dir = self.memdir.as_ref()?;
        let mem = self.town.life.chat().memory();
        let world = self.town.sim.world();
        let day = self.town.sim.now().day() as u32;
        let mut files: Vec<(String, String)> = mem.people().into_iter()
            .filter_map(|id| world.people.get(id.index()).map(|p| (format!("{}-{}.mem", id.0, first_name(&p.name)), mem.file(id, &p.name, day))))
            .collect();
        let mut rows = vec![super::inspect::ROW_HEAD.join("\t")];
        rows.extend(self.log.iter().filter_map(|e| e.evidence.as_ref()).map(|ev| ev.row.0.join("\t")));
        files.push(("rows.tsv".to_string(), rows.iter().map(|r| format!("{r}\n")).collect()));
        super::memexport::write(dir, &files)
    }

    fn attention(&self, target: PersonId) -> (&'static str, String, String) {
        let chat = self.town.life.chat();
        let Some((_, _, mentions, closed)) = chat.thread_of(target, self.visitor) else {
            return ("none", "-".into(), "-".into());
        };
        if closed { return ("closed", "-".into(), "-".into()); }
        let level = chat.engagement_of(target, self.visitor).map_or_else(|| "-".into(), |e| e.to_string());
        let focus = mentions.first().map(play::mention_text).unwrap_or_else(|| "-".into());
        ("open", level, focus)
    }

    /// Status describes only the current conversation, even if an old one is remembered.
    pub fn status(&self) -> Vec<Event> {
        let p = &self.town.sim.world().people[self.who.index()];
        let (thread, listening, focus) = self.attention(self.who);
        let pairs = [
            ("seed", self.scene.seed.to_string()),
            ("profile", self.scene.profile.clone()),
            ("clock", clock_text(self.now(), self.day0)),
            ("place", self.scene.place.clone().unwrap_or_else(|| "any".into())),
            ("cast", format!("{}, {}", p.name, p.trade)),
            ("thread", thread.into()),
            ("listening", listening),
            ("focus", focus),
        ];
        pairs.into_iter().map(|(k, v)| Event::Status { key: k.into(), value: v }).collect()
    }

    /// Routes a parsed line by its class: live lines are said and logged, scene lines rebuild the town,
    /// undo and reset rebuild it from the log; the rest is not yet built.
    fn command(&mut self, line: &str, cmd: Command, out: &mut Vec<Event>) {
        match cmd.class() {
            Class::Live => {
                let before = out.len();
                self.live(line, &cmd, out);
                if !out[before..].iter().any(|e| matches!(e, Event::Err(_))) {
                    let says = out[before..].iter().filter(|e| matches!(e, Event::Say { .. })).cloned().collect();
                    self.log.push(Entry { line: line.trim().to_string(), cmd, says, evidence: self.evidence.take() });
                }
            }
            Class::Scene => self.scene_line(line, &cmd, out),
            Class::Session => match cmd {
                Command::Undo => self.undo(out),
                Command::Reset => self.reset(out),
                Command::Lang(dir) => self.lang(&dir, out),
                other => self.file_op(&other, out),
            },
            Class::Look => self.look(&cmd, out),
        }
    }

    /// `/lang DIR`: reads `DIR/grammar.txt` as the grammar of the chart reader from now on (`lingua::english::graph::load`).
    fn lang(&mut self, dir: &str, out: &mut Vec<Event>) {
        let path = std::path::Path::new(dir).join("grammar.txt");
        let src = match std::fs::read_to_string(&path) {
            Ok(src) => src,
            Err(e) => {
                out.push(Event::Err(format!("{}: {e}", path.display())));
                return;
            }
        };
        match lingua::english::graph::load(&src) {
            Ok(n) => out.push(Event::Info(format!("grammar: {n} constructions"))),
            Err(e) => out.push(Event::Err(e)),
        }
    }

    /// Says one live line; it is not logged here.
    fn live(&mut self, line: &str, cmd: &Command, out: &mut Vec<Event>) {
        self.evidence = None;
        match cmd {
            Command::Say(text) => self.say_line(text, self.who, Volume::Say, out),
            Command::Whisper(text) => self.say_line(text, self.who, Volume::Whisper, out),
            Command::To { name, text } => match self.named(name) {
                Some(target) => self.say_line(text, target, Volume::Say, out),
                None => out.push(Event::Err(format!("no one standing by or spoken with is named {name:?}"))),
            },
            Command::Wait(w) => self.wait(*w, out),
            Command::Mood(pairs) => match self.set_mood(pairs) {
                Ok(()) => out.push(Event::Info("mood set".into())),
                Err(e) => out.push(Event::Err(e)),
            },
            Command::Hunger(v) => match self.town.life.living_mut() {
                Some(living) => {
                    living.set_hunger(self.who, *v);
                    out.push(Event::Info("hunger set".into()));
                }
                None => out.push(Event::Err("hunger needs the living world, and the living world is off".into())),
            },
            Command::Coins { amount, name } => self.coins(*amount, name.as_deref(), out),
            Command::Believe { good, amount, name } => self.believe(*good, *amount, name.as_deref(), out),
            Command::Stock { good, amount } => self.stock(*good, *amount, out),
            Command::Knows { text, from } => self.knows(text, from.as_deref(), out),
            _ => out.push(Event::Err(format!("not a live line: {}", line.trim()))),
        }
    }

    /// `/knows "TEXT" [from SEL]`: the teller (the visitor when left out) says TEXT to the person spoken with,
    /// who keeps it or refuses it by the ordinary hearing.
    fn knows(&mut self, text: &str, from: Option<&str>, out: &mut Vec<Event>) {
        let teller = match from {
            None => self.visitor,
            Some(word) => {
                let world = self.town.sim.world();
                let found = selector(world, word, self.scene.seed).and_then(|sel| person_of(world, &sel).ok_or_else(|| format!("nobody matches {word:?}")));
                match found {
                    Ok(id) => id,
                    Err(e) => {
                        out.push(Event::Err(e));
                        return;
                    }
                }
            }
        };
        if teller == self.who {
            out.push(Event::Err("the teller is the person spoken with".into()));
            return;
        }
        self.restand();
        let base = play::stand_of(&self.town, self.who, self.visitor);
        let mut placed: Vec<Stand> = self.by.iter().map(|(b, d)| Stand { who: *b, place: base.place, tile: Pos::new(base.tile.x + d, base.tile.y) }).collect();
        let teller_stand = if teller == self.visitor {
            base
        } else {
            let stand = Stand { who: teller, place: base.place, tile: Pos::new(base.tile.x - 1, base.tile.y) };
            placed.push(stand);
            stand
        };
        self.town.life.place_residents(placed);
        // The person keeps what a visitor tells them, and what a resident says to anyone else is kept only by
        // overhearing: a resident's line to the person is not kept at all. So a resident tells the visitor with
        // the person beside them, and the person's own hearing decides.
        let to = if teller == self.visitor { self.who } else { self.visitor };
        let (_, kept) = self.say_from(teller, teller_stand, text, to, self.who, Volume::Say, out);
        self.restand();
        out.push(Event::Info(format!("kept: {kept}")));
    }

    /// Sets the tension of the person spoken with: anxiety, irritability or suspicion, in percent.
    fn set_mood(&mut self, pairs: &[(String, u8)]) -> Result<(), String> {
        let mut t = self.town.sim.tension(self.who);
        for (k, v) in pairs {
            let u = Unit::from_percent(*v);
            match k.as_str() {
                "anxiety" => t.anxiety = u,
                "irritability" => t.irritability = u,
                "suspicion" => t.suspicion = u,
                _ => return Err(format!("unknown mood {k:?}; use anxiety, irritability or suspicion")),
            }
        }
        self.town.sim.set_tension(self.who, t);
        Ok(())
    }

    /// The resident a laboratory line names: NAME when one is given (a selector of the town), else the person spoken with.
    fn resident_of(&self, name: Option<&str>) -> Result<PersonId, String> {
        let Some(word) = name else { return Ok(self.who) };
        let world = self.town.sim.world();
        let sel = selector(world, word, self.scene.seed)?;
        person_of(world, &sel).ok_or_else(|| format!("nobody matches {word:?}"))
    }

    /// `/coins N [NAME]`: the purse of the resident becomes N. The ledger takes the difference as a mint or a sink
    /// with the laboratory's reason, so its entries still add up to what its accounts hold. The one purse is the
    /// ledger once the holdings have been taken in (`one_purse`), which is why that settling comes first.
    fn coins(&mut self, amount: u32, name: Option<&str>, out: &mut Vec<Event>) {
        let who = match self.resident_of(name) {
            Ok(id) => id,
            Err(e) => {
                out.push(Event::Err(e));
                return;
            }
        };
        let said = first_name(&self.town.sim.world().people[who.index()].name);
        self.town.life.one_purse(&mut self.town.soc);
        let Some(living) = self.town.life.living_mut() else {
            out.push(Event::Err("coins needs the living world, and the living world is off".into()));
            return;
        };
        let account = town::ledger::Account::Person(who);
        let have = living.ledger.coins(account);
        let done = match amount.cmp(&have) {
            std::cmp::Ordering::Greater => {
                living.ledger.mint(account, amount - have, WHY_LAB);
                Ok(())
            }
            std::cmp::Ordering::Less => living.ledger.sink(account, have - amount, WHY_LAB),
            std::cmp::Ordering::Equal => Ok(()),
        };
        match done {
            Ok(()) => out.push(Event::Info(format!("coins of {said}: {}", living.ledger.coins(account)))),
            Err(e) => out.push(Event::Err(format!("the ledger refused the change: {e:?}"))),
        }
    }

    /// `/believe GOOD N [NAME]`: the resident believes the workplace holds N of GOOD, as it does when it sees the shelf
    /// (`motive::perceive` observes under the same key). Only the belief changes; the true stock is left as it is.
    fn believe(&mut self, good: world::things::Kind, amount: u16, name: Option<&str>, out: &mut Vec<Event>) {
        let who = match self.resident_of(name) {
            Ok(id) => id,
            Err(e) => {
                out.push(Event::Err(e));
                return;
            }
        };
        let world = self.town.sim.world();
        let said = first_name(&world.people[who.index()].name);
        let place = world.people[who.index()].work;
        let key = motive::place_key(good, place);
        let now = self.town.sim.now();
        self.town.soc.minds.observe_state(who, key, i32::from(amount), now, now, Stability::Mutable);
        self.town.soc.minds.resolve_reports(who, key, now);
        let held = self.town.soc.minds.state(who, key, now).and_then(|v| v.value).map_or_else(|| "no number".to_string(), |v| v.to_string());
        out.push(Event::Info(format!("{said} believes the workplace holds {good:?}: {held}")));
    }

    /// `/stock GOOD N`: the true stock of GOOD at the workplace of the resident becomes N. More is an import owned by
    /// the workplace (`Ledger::import` books it); less discards lots there (`Ledger::discard` books the loss). What the
    /// residents believe is not changed: they see the stock when they look.
    fn stock(&mut self, good: world::things::Kind, amount: u16, out: &mut Vec<Event>) {
        let place = self.town.sim.world().people[self.who.index()].work;
        let world = self.town.sim.world();
        let Some(living) = self.town.life.living_mut() else {
            out.push(Event::Err("stock needs the living world, and the living world is off".into()));
            return;
        };
        let want = i32::from(amount);
        let have = admit::world_stock(&living.things, good, Holder::Place(place));
        let done = if want > have {
            let here = living.things.ids().into_iter().find_map(|id| match living.things.root(id) {
                At::Room(r, pos) if r == place && living.things.get(id).is_some_and(|t| t.owner == Owner::Place(place)) => Some(pos),
                _ => None,
            });
            let Some(pos) = here.or_else(|| rooms::lay(world, place).spots.first().copied()) else {
                out.push(Event::Err("the workplace has no room tile to put goods on".into()));
                return;
            };
            living.ledger.import(&mut living.things, good, (want - have) as u16, At::Room(place, pos), Owner::Place(place)).map(|_| ())
        } else {
            let mut left = have - want;
            let mut result = Ok(());
            for id in living.things.ids() {
                if left == 0 {
                    break;
                }
                let Some(t) = living.things.get(id) else { continue };
                if t.kind != good || !matches!(living.things.root(id), At::Room(r, _) if r == place) {
                    continue;
                }
                let take = i32::from(t.qty).min(left) as u16;
                if let Err(e) = living.ledger.discard(&mut living.things, id, take) {
                    result = Err(e);
                    break;
                }
                left -= i32::from(take);
            }
            result
        };
        match done {
            Ok(()) => {
                let now = admit::world_stock(&living.things, good, Holder::Place(place));
                out.push(Event::Info(format!("stock of {good:?} at the workplace: now {now}")));
            }
            Err(e) => out.push(Event::Err(format!("the ledger refused the change: {e:?}"))),
        }
    }

    /// A scene line: the scene with it folded in, the town rebuilt from it and the log said again. Refused, and
    /// nothing changed, when the new scene cannot be built.
    fn scene_line(&mut self, line: &str, cmd: &Command, out: &mut Vec<Event>) {
        let mut next = self.scene.clone();
        if let Err(e) = next.change(cmd) {
            out.push(Event::Err(e));
            return;
        }
        let mut entries = self.log.clone();
        entries.push(Entry { line: line.trim().to_string(), cmd: cmd.clone(), says: Vec::new(), evidence: None });
        match rebuild(self.base.clone(), next, entries) {
            Ok((fresh, notes, changed, total)) => {
                *self = fresh;
                out.extend(notes);
                out.push(Event::Info(format!("rebuilt; {changed} of {total} replies changed")));
            }
            Err(e) => out.push(Event::Err(e)),
        }
    }

    /// Drops the last line of the log and rebuilds without it.
    fn undo(&mut self, out: &mut Vec<Event>) {
        let Some(last) = self.log.last() else {
            out.push(Event::Err("nothing to undo".into()));
            return;
        };
        let line = last.line.clone();
        let entries = self.log[..self.log.len() - 1].to_vec();
        match folded(&self.base, &entries).and_then(|scene| rebuild(self.base.clone(), scene, entries)) {
            Ok((fresh, notes, _, _)) => {
                *self = fresh;
                out.extend(notes);
                out.push(Event::Info(format!("undone: {line}")));
            }
            Err(e) => out.push(Event::Err(e)),
        }
    }

    /// Empties the log and builds the session of the scene it was made from.
    fn reset(&mut self, out: &mut Vec<Event>) {
        match rebuild(self.base.clone(), self.base.clone(), Vec::new()) {
            Ok((fresh, notes, _, _)) => {
                *self = fresh;
                out.extend(notes);
                out.push(Event::Info("reset".into()));
            }
            Err(e) => out.push(Event::Err(e)),
        }
    }

    fn now(&self) -> u64 {
        self.town.sim.now().0
    }

    /// The person of the cast or of the others, by first name.
    fn named(&self, name: &str) -> Option<PersonId> {
        let people = &self.town.sim.world().people;
        std::iter::once(self.who)
            .chain(self.by.iter().map(|(id, _)| *id))
            .find(|id| first_name(&people[id.index()].name).eq_ignore_ascii_case(name))
    }

    fn restand(&mut self) {
        let stand = play::stand_of(&self.town, self.who, self.visitor);
        self.town.life.set_visitors(vec![stand], PURSE);
        if !self.by.is_empty() {
            let placed = self.by.iter().map(|(b, d)| town::handle::Stand { who: *b, place: stand.place, tile: Pos::new(stand.tile.x + d, stand.tile.y) }).collect();
            self.town.life.place_residents(placed);
        }
    }

    /// Says a line to `target` and plays the time on until the reply is in or the patience is out.
    fn say_line(&mut self, text: &str, target: PersonId, volume: Volume, out: &mut Vec<Event>) {
        self.restand();
        let from = play::stand_of(&self.town, self.who, self.visitor);
        if !self.say_from(self.visitor, from, text, target, target, volume, out).0 {
            out.push(Event::Info("no reply".into()));
        }
    }

    /// Says `text` from `speaker`, standing at `from`, to `target`; plays the time on until the reply is in or
    /// the patience is out, and records what the line did for `/why`. Returns whether `target` answered the
    /// visitor, and what `target` made of the line (`stored`, `refused: REASON` or `not taken in`), taken right
    /// after the line is said: the town clears that list on later ticks.
    fn say_from(&mut self, speaker: PersonId, from: Stand, text: &str, to: PersonId, target: PersonId, volume: Volume, out: &mut Vec<Event>) -> (bool, String) {
        let before = Possessions::of(self);
        let seller = Counterparty::of(self, target);
        let commitments = obligations(self);
        self.town.life.take_deed_trace();
        let id = self.town.life.next_line_id();
        let u = Utter { id, speaker, from, text: text.to_string(), volume, to: Some(to) };
        let deliveries = {
            let mut cx = Ctx { sim: &mut self.town.sim, soc: &mut self.town.soc, board: &mut self.town.board };
            self.town.life.say(u, &mut cx)
        };
        self.last_heard = Some(deliveries.iter().filter(|d| d.reach != Reach::OutOfRange).map(|d| (d.listener, d.reach)).collect());
        let traces = self.town.life.take_lab();
        let trace = traces.iter().find(|r| r.listener == target && r.line == id);
        let view = trace.map(|r| play::read_view(&r.analysis, &r.text));
        let chosen = trace.and_then(|r| r.analysis.readings.first())
            .map(|r| lingua::english::speech::heard(r).0);
        let read = view.as_ref().map_or("none".to_string(), |v| format!("{:?}, confidence {}", v.act, v.conf));
        let unknown = view.map_or(Vec::new(), |v| v.unknown_words);
        let kept = match self.town.life.chat().kept_of(target) {
            None => "not taken in".to_string(),
            Some(Kept::Stored(_)) => "stored".to_string(),
            Some(Kept::Refused(reason)) => format!("refused: {reason}"),
        };
        self.reply_mcl = None;
        self.worded.clear();
        self.reply_parts.clear();
        let until = self.now() + PATIENCE;
        let answered = self.flow(until, true, target, Some(id), out);
        let family_traces = self.town.life.take_family_trace();
        let stages = self.town.life.take_trace();
        let family_trace = family_traces.iter().find(|r| r.trigger == id && r.listener == target);
        let visitor = before.zip(Possessions::of(self)).map(|(before, after)| before.change(after));
        let counterparty = seller.zip(Counterparty::of(self, target)).map(|(before, after)| before.change(after));
        let change = visitor.as_ref().map_or_else(|| "unobserved".into(), Possessions::describe);
        let counterpart = counterparty.as_ref().map_or_else(|| "unobserved".into(), Counterparty::describe);
        let current = obligations(self);
        let obligation_delta = std::array::from_fn(|i| i64::from(current[i]) - i64::from(commitments[i]));
        let changes: Vec<_> = ["loan", "returned", "overdue", "promise", "kept", "broken"].into_iter()
            .zip(obligation_delta).filter(|(_, delta)| *delta != 0)
            .map(|(label, delta)| format!("{label} {delta:+}")).collect();
        let (thread, listening, focus) = self.attention(target);
        let open_question = self.town.life.chat().has_open_question(target, speaker);
        let delivered: Vec<_> = std::mem::take(&mut self.reply_parts).into_iter()
            .filter(|(trigger, _, _)| *trigger == id)
            .map(|(_, index, meaning)| (index, meaning))
            .collect();
        let delivered_text: Vec<_> = delivered.iter()
            .map(|(index, meaning)| format!("{id}:{index} {}", meaning.spell())).collect();
        let deeds: Vec<_> = self.town.life.take_deed_trace().into_iter()
            .filter(|d| d.trigger == id && d.actor == target && d.addressee == speaker)
            .map(|d| (d.deed, d.outcome)).collect();
        let volume_id = match volume { Volume::Whisper => 0, Volume::Say => 1, Volume::Call => 2 };
        let input = Hash64::new().u32(speaker.0).u32(to.0).u32(target.0).u8(volume_id).bytes(text.as_bytes()).finish();
        let obligations = if changes.is_empty() { "none".into() } else { changes.join(", ") };
        let reply = self.reply_mcl.take();
        let worded: Vec<_> = self.worded.drain(..).filter(|(trigger, _, _)| *trigger == id).collect();
        let deed_text = if deeds.is_empty() { "none".into() } else {
            deeds.iter().map(|(deed, outcome)| {
                let word = match outcome {
                    DeedOutcome::Queued => "queued",
                    DeedOutcome::Applied => "applied",
                    DeedOutcome::Rejected => "rejected",
                    DeedOutcome::Suppressed => "suppressed",
                };
                format!("{word} {}", describe_deed(deed))
            })
                .collect::<Vec<_>>().join(" | ")
        };
        // The row of the line (`/row`): the family that gave the answer, and what it rests on, as the trace shows them.
        let family = family_trace.and_then(|r| r.outcomes.iter().find_map(|o| {
            let (name, state) = o.fields();
            (state == "answered").then_some(name)
        }));
        let basis = stages.as_ref()
            .and_then(|t| t.stages.iter().find(|(name, _)| *name == "source"))
            .and_then(|(_, value)| value.strip_prefix("basis="))
            .and_then(|value| value.split_whitespace().next());
        let said_text = worded.iter().map(|(_, text, _)| text.as_str()).collect::<Vec<_>>().join(" | ");
        let row = RowText(super::inspect::row_of(text, trace, family, basis, &said_text));
        self.evidence = Some(ReplayEvidence {
            input, chosen: chosen.clone(), earlier: trace.and_then(|trace| trace.earlier.clone()),
            reply: reply.clone(), delivered, deeds,
            visitor, counterparty, obligations: obligation_delta, row,
        });
        let chosen_moves = trace.and_then(|r| r.observed.as_ref()).map_or_else(|| "none".to_string(), |o| {
            if o.moves.is_empty() { "none".to_string() } else { o.moves.join(" || ") }
        });
        let limit = trace.map_or("none", |r| limit_of(&r.text, &r.cx));
        self.why = Some(vec![
            ("read".into(), read),
            ("heard_text".into(), trace.map_or_else(|| "unobserved".into(), |r| r.text.clone())),
            ("reader".into(), trace.map_or("unobserved", |r| r.reader).into()),
            ("chosen".into(), chosen.as_ref().map_or_else(|| "none".into(), |meaning| meaning.spell())),
            ("choice".into(), trace.and_then(|r| r.choice.clone()).unwrap_or_else(|| "none".into())),
            ("choice_schema".into(), "1".into()),
            ("turn_graph".into(), trace.and_then(|r| r.graph.clone()).unwrap_or_else(|| "none".into())),
            ("composition".into(), trace.and_then(|r| r.composition.clone()).unwrap_or_else(|| "none".into())),
            ("child_spans".into(), trace.filter(|r| !r.child_spans.is_empty()).map_or_else(
                || "none".into(),
                |r| r.child_spans.iter().map(|(start, end)| format!("{start}..{end}")).collect::<Vec<_>>().join(","),
            )),
            ("turns".into(), trace.and_then(|r| r.observed.as_ref()).map_or_else(
                || "none".into(), |o| format!("{}: {}", o.verdict.name(), o.moves.join(" // ")))),
            ("families".into(), match family_trace {
                None => "unobserved".into(),
                Some(r) if r.outcomes.is_empty() => "not-asked".into(),
                Some(r) => r.outcomes.iter().map(|outcome| {
                    let (family, state) = outcome.fields();
                    format!("{family}={state}")
                }).collect::<Vec<_>>().join(","),
            }),
            ("earlier".into(), trace.and_then(|r| r.earlier.as_ref()).map_or_else(|| "none".into(), |m| m.spell())),
            ("unknown".into(), if unknown.is_empty() { "none".to_string() } else { unknown.join(", ") }),
            ("verdict".into(), super::inspect::verdict_text(text)),
            ("kept".into(), kept.clone()),
            ("reply".into(), reply.as_ref().map_or_else(|| "none".into(), |meaning| meaning.spell())),
            ("decision_meaning".into(), if worded.is_empty() { "unobserved".into() } else {
                worded.iter().map(|(_, _, meaning)| meaning.spell()).collect::<Vec<_>>().join(" | ")
            }),
            ("worded_text".into(), if worded.is_empty() { "unobserved".into() } else {
                worded.iter().map(|(_, text, _)| text.as_str()).collect::<Vec<_>>().join(" | ")
            }),
            ("input_fingerprint".into(), format!("{input:016x}")),
            ("deeds".into(), deed_text),
            ("open_question".into(), if open_question { "open" } else { "none" }.into()),
            ("delivered_parts".into(), if delivered_text.is_empty() { "none".into() } else { delivered_text.join(" | ") }),
            ("change".into(), change),
            ("counterpart".into(), counterpart),
            ("obligations".into(), obligations),
            ("thread".into(), thread.into()),
            ("listening".into(), listening),
            ("focus".into(), focus),
        ]);
        // What each stage of the pipeline made of the line (`town::trace`), as `stage.<name>`.
        if let (Some(why), Some(stages)) = (self.why.as_mut(), stages) {
            why.extend(stages.stages.into_iter().map(|(name, value)| (format!("stage.{name}"), value)));
        }
        // The last two keys, after the stage keys: every move of the chosen turn plan, and the limit the reader stopped at.
        if let Some(why) = self.why.as_mut() {
            why.push(("chosen_moves".into(), chosen_moves));
            why.push(("limit".into(), limit.to_string()));
        }
        (answered, kept)
    }

    fn wait(&mut self, w: Wait, out: &mut Vec<Event>) {
        let (until, text) = match w {
            Wait::Secs(s) => (self.now() + s, format!("waited {}", play::span_text(s))),
            Wait::NextDay => ((self.now() / GameTime::DAY + 1) * GameTime::DAY + self.scene.time % GameTime::DAY, "waited next day".to_string()),
        };
        self.flow(until, false, self.who, None, out);
        self.town.life.take_deed_trace();
        self.town.life.take_family_trace();
        self.town.life.take_trace();
        self.restand();
        out.push(Event::Info(format!("{text}; now {}", clock_text(self.now(), self.day0))));
    }

    /// Lets game time pass to `until`, a second at a time while a reply waits, a minute at a time otherwise.
    /// Every line the visitor heard becomes a `Say`, in order. True when `target` answered the visitor.
    /// `line` is the line being answered: only a reply to that line counts as its answer (a late reply to an earlier
    /// line is still heard and shown, but is not taken for this one); `None` for no line in particular (`/wait`).
    fn flow(&mut self, until: u64, patient: bool, target: PersonId, line: Option<u64>, out: &mut Vec<Event>) -> bool {
        let mut tally = Tally::default();
        let mut answered = false;
        while self.now() < until {
            let chat = self.town.life.chat();
            let waiting = chat.waiting();
            // Said to someone: the time runs only while a reply is due, so that an owed prompt or leave-taking
            // does not come at once ("Well?"); `/wait` lets them come.
            if patient && !chat.replying_any() {
                break;
            }
            let left = until - self.now();
            let step = if waiting { 1 } else { left.min(60) };
            self.town.advance(step as u32, &mut tally).expect("advance without a file");
            let mut cx = Ctx { sim: &mut self.town.sim, soc: &mut self.town.soc, board: &mut self.town.board };
            self.town.life.tick(&mut cx);
            for (spoken, heard) in self.town.life.take_speech() {
                let speaker = spoken.utter.speaker;
                let answer = speaker == target && spoken.utter.to == Some(self.visitor) && line.is_none_or(|l| spoken.because == l);
                if patient && answer {
                    self.worded.push((spoken.because, spoken.utter.text.clone(), lingua::english::speech::said(&spoken.plan).0));
                }
                let to_me = heard.iter().find(|d| d.listener == self.visitor && d.reach != Reach::OutOfRange);
                let Some(delivery) = to_me.filter(|_| speaker != self.visitor) else {
                    continue;
                };
                if answer {
                    answered = true;
                    self.reply_mcl = Some(lingua::english::speech::said(&spoken.plan).0);
                    self.reply_parts.extend(spoken.delivered_parts.into_iter().map(|(index, meaning)| {
                        (spoken.because, index, meaning)
                    }));
                }
                let who = first_name(&self.town.sim.world().people[speaker.index()].name);
                out.push(Event::Say { who, text: delivery.heard.clone() });
            }
        }
        answered
    }
}

fn describe_deed(deed: &town::reply::Deed) -> String {
    use town::reply::Deed;
    match deed {
        Deed::Gift { thing, qty } => format!("gift thing={} qty={qty}", thing.0),
        Deed::Sell { thing, qty, coins } => format!("sell thing={} qty={qty} coins={coins}", thing.0),
        Deed::Lend { thing, until_day } => format!("lend thing={} until_day={until_day}", thing.0),
        Deed::Promise { what, due_day } => {
            let plan = lingua::english::say::Say::of_content(lingua::english::Act::Promise, what).plan();
            format!("promise due_day={due_day} {}", lingua::english::speech::said(&plan).0.spell())
        }
        Deed::Support(project) => format!("support project={}", project.0),
        Deed::Leave => "leave".into(),
        Deed::TakeUp { id, ask, answer, reward } => format!("take_up request={id} ask={ask} answer={answer:?} reward={reward}"),
        Deed::Accept { id } => format!("accept request={id}"),
        Deed::TakeMeat => "take_meat".into(),
        Deed::Named => "named".into(),
    }
}

/// The world `build_town` makes for a seed: the same people, traits aside.
fn genesis_world(seed: u64, small: bool) -> world::World {
    let (size, people) = if small { (44, 16) } else { (world::Params::default().size, world::Params::default().people) };
    genesis::generate(&world::Params { seed, size, people, ..world::Params::default() })
}

/// The profile name `build_town` takes: the scene's profile, or with its switches the `profile+switch+...` form
/// (the base set of switches is every one for the full profile, none otherwise).
fn profile_text(scene: &Scene) -> String {
    if scene.switches.is_empty() {
        return scene.profile.clone();
    }
    let mut names: Vec<String> = if scene.profile == "full" {
        town::features::Organic::NAMES.iter().map(|n| n.to_string()).collect()
    } else {
        Vec::new()
    };
    for (name, on) in &scene.switches {
        names.retain(|n| n != name);
        if *on {
            names.push(name.clone());
        }
    }
    if names.is_empty() {
        format!("{}+none", scene.profile)
    } else {
        format!("{}+{}", scene.profile, names.join("+"))
    }
}

#[cfg(test)]
#[path = "session_late_reply_tests.rs"]
mod late_reply_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn first_person_with_unique_first_name(world: &world::World) -> (u32, String) {
        for p in &world.people {
            let first = first_name(&p.name);
            let count = world.people.iter().filter(|q| first_name(&q.name) == first).count();
            if count == 1 {
                return (p.id.0, first);
            }
        }
        panic!("no unique first name in the town of seed 1");
    }

    fn is_err(e: &Event) -> bool {
        matches!(e, Event::Err(_))
    }

    #[test]
    fn a_small_town_posts_a_request_somebody_backs_by_the_second_morning() {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("/town small");
        assert!(s.scene.small && s.scene.lines().contains(&"/town small".to_string()));
        s.apply("/wait 22h");
        let backed = s.town.life.requests().iter().any(|r| !r.backers.is_empty());
        assert!(backed, "no request is backed by 08:00 of the second day: {:?}", s.town.life.requests().len());
        let mut lab = Session::new(Scene::default()).unwrap();
        lab.apply("/wait 22h");
        assert!(lab.town.life.requests().is_empty(), "the lab's town has no boar");
    }

    #[test]
    fn hello_to_the_default_scene_gets_a_reply() {
        let mut s = Session::new(Scene::default()).unwrap();
        let events = s.apply("Hello.");
        assert!(events.iter().any(|e| matches!(e, Event::Say { .. })), "{events:?}");
    }

    #[test]
    fn the_lab_reports_the_delivered_age_meaning_for_the_current_input() {
        let mut session = Session::new(Scene::default()).unwrap();
        session.apply("Hello.");
        session.apply("How old are you?");
        let delivered = session.why.as_ref().unwrap().iter()
            .find(|(key, _)| key == "delivered_parts").map(|(_, value)| value).unwrap();
        assert!(delivered.contains(":0 mcl1 Assert") && delivered.contains("Year"), "{delivered}");
    }

    #[test]
    fn replay_detects_a_changed_counterparty_effect_with_the_same_words() {
        let mut session = Session::new(Scene::default()).unwrap();
        session.apply("Hello.");
        let entry = session.log.last_mut().unwrap();
        entry.evidence.as_mut().unwrap().counterparty.as_mut().unwrap().coins[0] += 1;
        let old_says = entry.says.clone();

        let (replayed, _, changed, total) =
            rebuild(session.base.clone(), session.scene.clone(), session.log.clone()).unwrap();
        assert_eq!((changed, total), (1, 1));
        assert_eq!(replayed.log[0].says, old_says);
    }

    #[test]
    fn a_memdir_gets_a_row_for_each_line_said_and_an_undone_line_loses_its_row() {
        let dir = std::env::temp_dir().join(format!("uknown-rows-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply(&format!("/memdir {}", dir.display()));
        s.apply("Hello.");
        s.apply("So, what do you do then?");
        let rows = |path: &std::path::Path| -> Vec<String> {
            std::fs::read_to_string(path).unwrap().lines().map(str::to_string).collect()
        };
        let path = dir.join("rows.tsv");
        let both = rows(&path);
        assert_eq!(both.len(), 3, "{both:?}");
        assert_eq!(both[0], crate::chatlab::inspect::ROW_HEAD.join("\t"));
        assert!(both[1].starts_with("Hello.\t") && both[2].starts_with("So, what do you do then?\t"), "{both:?}");
        assert!(both.iter().all(|r| r.split('\t').count() == 9), "{both:?}");
        s.apply("/undo");
        assert_eq!(rows(&path), both[..2].to_vec());
        assert!(s.last_row().is_some_and(|row| row[0] == "Hello."));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn two_evidences_are_equal_whatever_their_rows() {
        assert_eq!(RowText(vec!["a".into()]), RowText(vec!["b".into()]));
    }

    #[test]
    fn the_same_lines_on_two_new_sessions_give_equal_events() {
        let lines = ["Hello.", "/wait 30m", "How is the bread today?"];
        let run = || {
            let mut s = Session::new(Scene::default()).unwrap();
            lines.iter().flat_map(|l| s.apply(l)).collect::<Vec<_>>()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn replay_compares_sale_arguments_and_both_holdings_even_with_equal_words() {
        use town::reply::Deed;
        use world::things::Kind;

        let mut s = Session::new(Scene::default()).unwrap();
        for line in ["/cast host", "How much for two loaves?", "I'll take both."] {
            assert!(!s.apply(line).iter().any(is_err), "{line}");
        }
        let entry = s.log.last().unwrap();
        let evidence = entry.evidence.as_ref().unwrap();
        assert_ne!(evidence.input, 0);
        assert!(evidence.chosen.is_some() && evidence.reply.is_some());
        let price = s.log.iter().find(|entry| entry.line == "How much for two loaves?")
            .and_then(|entry| entry.evidence.as_ref()).unwrap();
        assert_ne!(price.input, evidence.input);
        assert!(price.delivered.iter().any(|(_, meaning)| meaning.spell().contains("Ev Cost")));
        assert!(matches!(evidence.deeds.as_slice(), [(Deed::Sell { qty: 2, coins: 3, .. }, DeedOutcome::Applied)]));
        let visitor = evidence.visitor.as_ref().unwrap();
        assert_eq!((visitor.coins, visitor.held.get(&(Kind::Loaf, true))), (-3, Some(&2)));
        let seller = evidence.counterparty.as_ref().unwrap();
        assert_eq!((seller.coins, seller.goods.get(&(0, Kind::Loaf))), ([3, 0], Some(&-2)));
        assert_eq!(evidence.obligations, [0; 6]);

        let replay = |log| rebuild(s.base.clone(), s.scene.clone(), log).unwrap();
        assert_eq!(replay(s.log.clone()).2, 0);
        let mut different = s.log.clone();
        let evidence = different.last_mut().unwrap().evidence.as_mut().unwrap();
        let (Deed::Sell { coins, .. }, _) = &mut evidence.deeds[0] else { panic!("sale") };
        *coins += 1;
        let (restored, _, changed, _) = replay(different);
        assert_eq!(restored.log.last().unwrap().says, entry.says);
        assert_eq!(changed, 1);
    }

    #[test]
    fn scene_commands_fold_into_the_scene_and_the_rest_is_refused() {
        let mut s = Scene::default();
        s.change(&Command::Seed(7)).unwrap();
        s.change(&Command::Profile("dev-talk".into())).unwrap();
        s.change(&Command::Time(9 * 3600)).unwrap();
        s.change(&Command::Place(Some("tavern".into()))).unwrap();
        s.change(&Command::Place(None)).unwrap();
        s.change(&Command::Cast("smith".into())).unwrap();
        assert_eq!((s.seed, s.profile.as_str(), s.time, s.place.clone(), s.cast.as_str()), (7, "dev-talk", 9 * 3600, None, "smith"));
        s.change(&Command::Add { sel: "cook".into(), at: 2 }).unwrap();
        s.change(&Command::Add { sel: "miller".into(), at: 1 }).unwrap();
        assert!(s.change(&Command::Add { sel: "tailor".into(), at: 1 }).is_err());
        s.change(&Command::Remove("COOK".into())).unwrap();
        assert!(s.change(&Command::Remove("nobody".into())).is_err());
        s.change(&Command::Trait(vec![("warmth".into(), 90)])).unwrap();
        s.change(&Command::Trait(vec![("warmth".into(), 20), ("openness".into(), 5)])).unwrap();
        assert_eq!(s.traits, vec![("warmth".to_string(), 20), ("openness".to_string(), 5)]);
        s.change(&Command::Leader(Leader::Off)).unwrap();
        assert_eq!(s.leader, Some(Leader::Off));
        s.change(&Command::Switch { name: "overhear".into(), on: true }).unwrap();
        s.change(&Command::Switch { name: "overhear".into(), on: false }).unwrap();
        assert_eq!(s.switches, vec![("overhear".to_string(), false)]);
        assert!(s.change(&Command::Who).is_err());
        assert!(s.change(&Command::Hunger(5)).is_err());
    }

    #[test]
    fn a_cast_by_first_name_and_by_id_reach_the_same_person() {
        let world = genesis_world(1, false);
        let (id, first) = first_person_with_unique_first_name(&world);
        let by_id = Session::new(Scene { cast: id.to_string(), ..Scene::default() }).unwrap();
        let by_name = Session::new(Scene { cast: first, ..Scene::default() }).unwrap();
        assert_eq!(by_id.status(), by_name.status());
    }

    #[test]
    fn a_trait_undone_leaves_the_session_as_it_was() {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello.");
        let status = s.status();
        let reply = s.apply("How are you today?");
        let mut t = Session::new(Scene::default()).unwrap();
        t.apply("Hello.");
        t.apply("/trait warmth=95");
        t.apply("/undo");
        assert_eq!(t.status(), status);
        assert_eq!(t.apply("How are you today?"), reply);
    }

    #[test]
    fn a_refused_scene_line_changes_nothing_and_the_next_line_is_answered() {
        let mut s = Session::new(Scene::default()).unwrap();
        let status = s.status();
        let log_len = s.log.len();
        let events = s.apply("/cast nobody_like_this");
        assert!(events.iter().any(is_err), "{events:?}");
        assert_eq!(s.status(), status);
        assert_eq!(s.log.len(), log_len);
        let reply = s.apply("Hello.");
        assert!(reply.iter().any(|e| matches!(e, Event::Say { .. })), "{reply:?}");
    }

    #[test]
    fn a_seed_line_rebuilds_the_town_and_says_how_many_replies_changed() {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello.");
        let events = s.apply("/seed 2");
        assert!(events.iter().any(|e| matches!(e, Event::Info(t) if t.starts_with("rebuilt; "))), "{events:?}");
        assert!(s.status().contains(&Event::Status { key: "seed".into(), value: "2".into() }));
    }

    #[test]
    fn a_mood_is_set_on_the_person_spoken_with_and_survives_a_rebuild() {
        let mut s = Session::new(Scene::default()).unwrap();
        assert!(s.apply("/mood irritability=100").contains(&Event::Info("mood set".into())));
        assert_eq!(s.town.sim.tension(s.who).irritability, Unit::from_percent(100));
        s.apply("/trait warmth=50");
        assert_eq!(s.town.sim.tension(s.who).irritability, Unit::from_percent(100));
    }

    #[test]
    fn a_replay_skips_a_line_to_someone_removed_and_says_so() {
        let world = genesis_world(1, false);
        let smith = world.people.iter().find(|p| p.trade == "smith").unwrap();
        let first = first_name(&smith.name);
        let mut s = Session::new(Scene::default()).unwrap();
        assert!(!s.apply("/add smith").iter().any(is_err));
        s.apply(&format!("/to {first} Hello."));
        let events = s.apply("/remove smith");
        assert!(events.iter().any(|e| matches!(e, Event::Info(t) if t.starts_with("replay: /to "))), "{events:?}");
        assert!(!events.iter().any(is_err), "{events:?}");
    }

    #[test]
    fn undo_on_an_empty_log_is_an_error_and_reset_gives_a_new_session_status() {
        let mut s = Session::new(Scene::default()).unwrap();
        assert!(s.apply("/undo").contains(&Event::Err("nothing to undo".into())));
        let fresh = Session::new(Scene::default()).unwrap().status();
        s.apply("Hello.");
        assert!(s.apply("/reset").contains(&Event::Info("reset".into())));
        assert_eq!(s.status(), fresh);
    }

    /// The value of the `/why` key `key` among `events`, if the look gave it.
    fn why_value(events: &[Event], key: &str) -> Option<String> {
        events.iter().find_map(|e| match e {
            Event::Why { key: k, value } if k.as_str() == key => Some(value.clone()),
            _ => None,
        })
    }

    #[test]
    fn why_lists_every_move_of_a_two_move_line() {
        // Lingua's test `theft_negation_and_reporting_keep_order_scope_and_steal_identity` reads this line as two moves with
        // the full vocabulary. Whether the town's listener reads it the same way is not checked here: no run this round.
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("He took it, but he didn't steal it.");
        let why = s.apply("/why");
        let moves = why_value(&why, "chosen_moves").expect("a chosen_moves key");
        assert_eq!(moves.split(" || ").count(), 2, "{moves}");
        assert!(why_value(&why, "chosen").is_some(), "chosen is kept");
    }

    #[test]
    fn why_says_no_limit_for_a_short_line() {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello.");
        let why = s.apply("/why");
        assert_eq!(why_value(&why, "limit").as_deref(), Some("none"));
    }

    #[test]
    fn heard_lists_the_listeners_or_says_it_cannot() {
        let mut s = Session::new(Scene::default()).unwrap();
        assert!(s.apply("/heard").iter().any(is_err), "nothing said yet is an error");
        s.apply("Hello.");
        let events = s.apply("/heard");
        assert!(!events.iter().any(is_err), "{events:?}");
        let lines: Vec<String> = events.iter().filter_map(|e| match e {
            Event::Info(t) => Some(t.clone()),
            _ => None,
        }).collect();
        assert!(!lines.is_empty(), "{events:?}");
        assert!(lines.iter().all(|t| t.starts_with("heard ")) || lines == ["heard: nobody"], "{lines:?}");
    }

    #[test]
    fn trouble_and_request_say_that_the_town_does_not_expose_them() {
        let mut s = Session::new(Scene::default()).unwrap();
        for line in ["/trouble boar", "/request kill-boar Anna"] {
            let events = s.apply(line);
            assert!(events.iter().any(|e| matches!(e, Event::Info(t) if t.contains("not exposed by town"))), "{line}: {events:?}");
        }
        assert!(s.apply("/trouble wolf").iter().any(is_err));
        assert!(s.apply("/request kill-boar").iter().any(is_err));
    }
}
