//! Save and resume of a running headless town, as an input-sourced checkpoint.
//!
//! Scope, plainly: this is not an image of the state. The engine is deterministic, and every piece
//! of state (minds, learner, affect, things, terrain, ledger, projects, conversations) is a pure
//! function of the seed, the options and the inputs. So a save holds only what the run was made
//! from: the format and engine versions, the minds configuration version, the world hash, the
//! parameters (seed, size, people, scenario), every option that changes the run (`--will`,
//! `--learn`, `--affect`, `--living`, `--group-conversations`, whether a visitor stands in the
//! town), the ordered external inputs with their game times (lines the visitor said, gotos), the
//! game time reached, and, as the check, the domain state hash at that time (`Town::hash`) with
//! the ledger and terrain digests and a digest of the printed events, each kept separately.
//!
//! Resume rebuilds the world from these, applies the inputs in order, stops at the saved time and
//! must reach the same hashes. Otherwise the save is rejected with a reason: an unknown format
//! version, a different engine or minds configuration, a changed world, a file edited or cut short
//! (its closing checksum), inputs removed, reordered or changed (the replay reaches another
//! state). Nothing is made up on resume: a resumed run equals the uninterrupted one by
//! construction, and the equality is checked every time.
//!
//! The cost is replay time: resuming day N costs about as much as running N days again. If that
//! grows too long, a full state image is a later option (see `docs/overmind.md`,
//! packets S1 and S2); the measured time to resume a 30-day road save is in the log.
//!
//! The file is text: the line `UKNOWN-SAVE-1`, `key=value` lines, one `in` line per input (tab
//! separated, text escaped), and a last line `end <hash>` whose hash covers every earlier line.

use std::io;

use kernel::{GameTime, Hash64};
use world::{Params, Scenario};

use crate::chat_script::{Cmd, Stage};
use crate::journal::Journal;
use crate::leader_run;
use crate::{RunSetup, Tally, Town};
use town::features::Organic;
use town::living::Without;
use town::speech::Volume;

#[path = "save_parts.rs"] mod parts; // helpers in their own files so that this one does not grow
#[path = "save_publish.rs"] mod publish;
#[cfg(test)] #[path = "save_tests.rs"] mod guard_tests;

/// The first line of a save, which is also its format version.
pub const FORMAT: &str = "UKNOWN-SAVE-1";
/// The game second a run starts at: 06:00 of the first day.
pub const START: u64 = sim::START_DAY * GameTime::DAY + 6 * 3600;
/// Current replay version. Only its immediate predecessor has a checked migration.
pub const ENGINE: &str = "headless-3";

/// Every option that changes a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// `rules`, `net` or `compare`.
    pub will: String,
    /// `off` or `bandit`.
    pub learn: String,
    pub affect: bool,
    /// The living world; on whenever there is a visitor or the road scenario.
    pub living: bool,
    pub group: bool,
    /// The learned social expectations (`--culture on`), moved only by what the people live.
    pub culture: bool,
    /// Whether a visitor stands in the town (the inputs go through it).
    pub visitor: bool,
    /// Organic speech (`--speech organic`); written only when on.
    pub speech: bool,
    pub features: Features,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Features {
    pub memory: bool,
    pub nested: bool,
    pub organic: Organic,
    pub leader: Option<leader_run::Kind>,
    pub leader_change: Option<u32>,
    pub council: Option<usize>,
    pub state: bool,
    pub collective: bool,
    pub attention: bool,
    pub person_reward: bool,
    pub no_talk: bool,
}

impl Features {
    const FLAGS: [&str; 7] = ["memory", "nested", "state-watch", "collective", "attention", "person-reward", "no-talk"];

    fn lines(&self) -> impl Iterator<Item = String> + '_ {
        let flags = [self.memory, self.nested, self.state, self.collective, self.attention, self.person_reward, self.no_talk];
        let organic = self.organic.enabled_names().collect::<Vec<_>>().join(",");
        Self::FLAGS.into_iter().zip(flags).filter(|(_, on)| *on).map(|(key, _)| format!("{key}=on"))
            .chain((!organic.is_empty()).then(|| format!("organic={organic}")))
            .chain(self.leader.map(|kind| format!("leader={}", kind.name())))
            .chain(self.leader_change.map(|day| format!("leader-change={day}")))
            .chain(self.council.map(|size| format!("council={size}")))
    }

    fn from_pairs(kv: &std::collections::BTreeMap<&str, &str>) -> Result<Self, String> {
        let flag = |name| match kv.get(name).copied() {
            None | Some("off") => Ok(false),
            Some("on") => Ok(true),
            Some(value) => Err(format!("bad {name} {value:?}")),
        };
        let [memory, nested, state, collective, attention, person_reward, no_talk] = Self::FLAGS.map(flag);
        let leader_change = kv.get("leader-change").map(|day| day.parse().map_err(|_| "bad leader-change".to_string())).transpose()?;
        let council = kv.get("council").map(|size| size.parse::<usize>().ok().filter(|n| (2..=9).contains(n))
            .ok_or_else(|| "bad council size".to_string())).transpose()?;
        Ok(Self {
            memory: memory?, nested: nested?, state: state?, collective: collective?, attention: attention?,
            person_reward: person_reward?, no_talk: no_talk?,
            organic: kv.get("organic").map_or_else(|| Ok(Organic::default()), |value| Organic::parse(value))?,
            leader: leader_run::parse_kind(kv.get("leader").copied())?, leader_change, council,
        })
    }
}

impl Options {
    /// The minds configuration these options ask for.
    fn minds(&self) -> io::Result<Option<town::minds::Config>> {
        let word = |w: &str, off: &str| if w == off { None } else { Some(w.to_string()) };
        crate::run_options::minds_config(word(&self.will, "rules").as_deref(), word(&self.learn, "off").as_deref())
    }

    /// The identity of the minds configuration, `town-rules-1` when the rules alone choose.
    pub fn minds_version(&self) -> io::Result<String> {
        Ok(self.minds()?.map_or_else(|| "town-rules-1".to_string(), |c| c.version_with(self.affect)))
    }

    /// Applies the stateful options in the order used by ordinary runs and replays.
    pub(crate) fn configure(&self, town: &mut Town, params: &Params, fixture: bool, without: &[Without]) {
        let flags = &self.features;
        if self.affect { town.enable_affect(); }
        if self.living && !fixture { town.enable_living(); town.set_without(without); }
        if self.culture { town.enable_culture(); }
        if self.speech { town.enable_organic_speech(); }
        if flags.state { town.enable_state(); }
        if flags.collective { town.enable_collective(); }
        if flags.memory { town.enable_memory(); }
        if flags.nested { town.life.set_nested(true); }
        town.life.set_organic(flags.organic);
        if flags.attention {
            let centre = i32::from(params.size) / 2;
            town.life.set_attention(Some(world::Pos { x: centre, y: centre }), town::attention::Config::DEFAULT);
        }
        if flags.person_reward { town.enable_person_reward(); }
        if let Some(kind) = flags.leader {
            town.enable_leader(kind, flags.leader_change);
            if let (Some(size), Some(run)) = (flags.council, town.leader.as_mut()) {
                run.council = leader_run::CouncilRun::new(&town.soc, town.sim.world(), size);
                if let Some(council) = &run.council {
                    run.chain.lead.leader.character = council.council.chair.character;
                }
            }
        }
        if flags.no_talk {
            town.life.set_mute(true);
            town.sim.set_contact(false);
            town.sim.set_tidings(false);
        }
    }
}

/// The keys of the option lines of a save (and of a run record that carries options).
pub(crate) fn option_key(key: &str) -> bool {
    matches!(key, "scenario" | "will" | "learn" | "affect" | "living" | "group" | "culture" | "without"
        | "visitor" | "speech" | "organic" | "leader" | "leader-change" | "council") || Features::FLAGS.contains(&key)
}

impl Options {
    /// The option lines as a save writes them: `culture` and `without` only when set.
    pub(crate) fn lines(&self, scenario: Scenario, without: &[Without]) -> Vec<String> {
        let mut v = vec![
            format!("scenario={}", match scenario { Scenario::Road => "road", Scenario::Towns => "towns", Scenario::Town => "town" }),
            format!("will={}", self.will),
            format!("learn={}", self.learn),
            format!("affect={}", onoff(self.affect)),
            format!("living={}", onoff(self.living)),
            format!("group={}", onoff(self.group)),
        ];
        if self.culture {
            v.push("culture=on".to_string());
        }
        if !without.is_empty() {
            v.push(format!("without={}", without.iter().map(|w| w.name()).collect::<Vec<_>>().join(",")));
        }
        v.push(format!("visitor={}", onoff(self.visitor)));
        if self.speech {
            v.push("speech=organic".to_string());
        }
        v.extend(self.features.lines());
        v
    }

    /// Reads the option lines back; absent optional settings retain their defaults.
    pub(crate) fn from_pairs(kv: &std::collections::BTreeMap<&str, &str>) -> Result<(Options, Scenario, Vec<Without>), String> {
        let get = |k: &str| kv.get(k).copied().ok_or_else(|| format!("missing {k}"));
        let flag = |k: &str| match get(k)? {
            "on" => Ok(true),
            "off" => Ok(false),
            o => Err(format!("bad {k} {o:?}")),
        };
        let scenario = match get("scenario")? {
            "town" => Scenario::Town,
            "road" => Scenario::Road,
            "towns" => Scenario::Towns,
            o => return Err(format!("unknown scenario {o:?}")),
        };
        let without = match kv.get("without") {
            None => Vec::new(),
            Some(v) => v.split(',').map(|w| Without::parse(w).ok_or_else(|| format!("unknown without {w:?}"))).collect::<Result<Vec<_>, _>>()?,
        };
        let culture = if kv.contains_key("culture") { flag("culture")? } else { false };
        let speech = match kv.get("speech").copied() {
            None | Some("old") => false,
            Some("organic") => true,
            Some(o) => return Err(format!("unknown speech {o:?}")),
        };
        let opts = Options { will: get("will")?.to_string(), learn: get("learn")?.to_string(), affect: flag("affect")?, living: flag("living")?, group: flag("group")?, culture, visitor: flag("visitor")?, speech, features: Features::from_pairs(kv)? };
        Ok((opts, scenario, without))
    }
}

/// One input as a line (with its `in` tag).
pub(crate) fn input_line(c: &Cmd) -> String {
    match c {
        Cmd::Speak { at, volume, to, text } => format!("in\t{at}\t{}\t{}\t{}", verb(*volume), escape(to.as_deref().unwrap_or("")), escape(text)),
        Cmd::Goto { at, place } => format!("in\t{at}\tgoto\t{}", escape(place)),
    }
}

/// Reads the part of an input line after the `in` tag; `i` counts from 0 for the message.
pub(crate) fn parse_input(i: usize, line: &str) -> Result<Cmd, String> {
    let f: Vec<&str> = line.split('\t').collect();
    let at: u64 = f.first().and_then(|a| a.parse().ok()).ok_or_else(|| format!("input {}: bad time", i + 1))?;
    match (f.get(1).copied(), f.len()) {
        (Some("goto"), 3) => Ok(Cmd::Goto { at, place: unescape(f[2])? }),
        (Some(v @ ("say" | "whisper" | "call")), 4) => {
            let volume = match v {
                "say" => Volume::Say,
                "whisper" => Volume::Whisper,
                _ => Volume::Call,
            };
            let to = unescape(f[2])?;
            Ok(Cmd::Speak { at, volume, to: (!to.is_empty()).then_some(to), text: unescape(f[3])? })
        }
        _ => Err(format!("input {}: unreadable", i + 1)),
    }
}

/// A town running from a seed and options, with the inputs given to it so far.
pub struct Session {
    pub town: Town,
    pub stage: Option<Stage>,
    pub params: Params,
    pub opts: Options,
    pub inputs: Vec<Cmd>,
    /// Resources removed at day 0 (`--without`), a paired control.
    pub without: Vec<Without>,
    /// The fixture the town started from (`--fixture`), or none for a generated town.
    pub fixture: Option<String>,
    /// The hash of the world as generated, before anything changed it.
    pub world: u64,
}

/// Reads a `--fixture` word: whether the player stands in it, and whether the farmer is far.
pub fn parse_fixture(word: &str) -> Option<(bool, bool)> {
    match word {
        "flour" | "flour-no-player" | "flour-far" | "flour-far-no-player" => Some((word == "flour" || word == "flour-far", word.starts_with("flour-far"))),
        _ => None,
    }
}

fn events_digest(lines: &[String]) -> (u64, u64) {
    let mut h = Hash64::new();
    for l in lines {
        h.u64(l.len() as u64).bytes(l.as_bytes());
    }
    (lines.len() as u64, h.finish())
}

impl Session {
    /// A town at 06:00 of the first day, its first morning done; `echo` prints the visitor's lines.
    #[cfg(test)]
    pub fn new(params: &Params, opts: &Options, echo: bool) -> io::Result<Session> {
        Session::new_without(params, opts, &[], echo)
    }

    /// Like `new`, with the resources of `without` taken away at day 0 (needs the living world).
    pub fn new_without(params: &Params, opts: &Options, without: &[Without], echo: bool) -> io::Result<Session> {
        Session::build(params, opts, without, None, echo)
    }

    /// A town started from a fixture (`flour`, `flour-no-player`, `flour-far`, `flour-far-no-player`),
    /// which carries its own world and living world; the seed is the params' seed.
    pub fn new_fixture(params: &Params, opts: &Options, fixture: &str, echo: bool) -> io::Result<Session> {
        Session::build(params, opts, &[], Some(fixture), echo)
    }

    fn build(params: &Params, opts: &Options, without: &[Without], fixture: Option<&str>, echo: bool) -> io::Result<Session> {
        let mut opts = opts.clone();
        opts.living |= opts.visitor || params.scenario == Scenario::Road;
        let setup = RunSetup { days: 1, capture_choices: true, group_conversations: opts.group, minds: opts.minds()? };
        let mut town = match fixture {
            Some(word) => {
                let (with_player, far) = parse_fixture(word).ok_or_else(|| io::Error::other(format!("unknown fixture {word:?}")))?;
                if opts.visitor || !without.is_empty() {
                    return Err(io::Error::other("a fixture takes neither a visitor nor --without"));
                }
                Town::from_flour(town::fixtures::flour_with(with_player, params.seed, far), params.seed, Journal::off(), None, setup.minds, None, true)
            }
            None => Town::start(params, Journal::off(), None, None, None, setup)?,
        };
        if fixture.is_none() && !opts.living && !without.is_empty() {
            return Err(io::Error::other("--without needs the living world"));
        }
        opts.configure(&mut town, params, fixture.is_some(), without);
        let world = town.sim.world().hash();
        let stage = opts.visitor.then(|| Stage::open(&mut town, "save", echo));
        Ok(Session { town, stage, params: params.clone(), opts, inputs: Vec::new(), without: without.to_vec(), fixture: fixture.map(str::to_string), world })
    }

    /// The game second now.
    pub fn now(&self) -> u64 {
        self.town.sim.now().0
    }

    /// Gives the town an input at its time (never back in time); needs a visitor.
    pub fn input(&mut self, cmd: Cmd) {
        let stage = self.stage.as_mut().expect("inputs need a visitor");
        stage.apply(&mut self.town, &cmd);
        self.inputs.push(cmd);
    }

    /// Lets game time pass to `to`, a second at a time while a reply waits when there is a visitor.
    pub fn advance_to(&mut self, to: u64) {
        match self.stage.as_mut() {
            Some(stage) => stage.flow(&mut self.town, to),
            None => {
                let now = self.town.sim.now().0;
                // A jump longer than a u32 of seconds goes in pieces; a short one is one piece, as before.
                for step in parts::time_chunks(to.saturating_sub(now)) {
                    self.town.advance(step, &mut Tally::default()).expect("advance without a file");
                }
            }
        }
    }

    /// Every printed event in order: what the visitor and the town said, then the decisions taken.
    pub fn events(&self) -> Vec<String> {
        let mut v = self.stage.as_ref().map(|s| s.log.clone()).unwrap_or_default();
        v.extend(self.town.captured_choices.iter().cloned());
        v
    }

    /// The checkpoint of this moment.
    pub fn save(&self) -> Save {
        let (ledger, terrain) = match self.town.life.living() {
            Some(l) => {
                let (mut a, mut b) = (Hash64::new(), Hash64::new());
                l.ledger.digest(&mut a);
                l.terrain.digest(&mut b);
                (a.finish(), b.finish())
            }
            None => (0, 0),
        };
        Save {
            engine: ENGINE.to_string(),
            minds: self.opts.minds_version().unwrap_or_default(),
            world: self.world,
            params: self.params.clone(),
            opts: self.opts.clone(),
            at: self.now(),
            state: self.town.hash(),
            ledger,
            terrain,
            events: events_digest(&self.events()),
            inputs: self.inputs.clone(),
            without: self.without.clone(),
            fixture: self.fixture.clone(),
        }
    }
}

/// What a save holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Save {
    pub engine: String,
    pub minds: String,
    pub world: u64,
    pub params: Params,
    pub opts: Options,
    pub at: u64,
    pub state: u64,
    pub ledger: u64,
    pub terrain: u64,
    /// How many events were printed, and a digest of them.
    pub events: (u64, u64),
    pub inputs: Vec<Cmd>,
    pub without: Vec<Without>,
    /// `fixture=flour` (and its variants) in the file; absent for a generated town.
    pub fixture: Option<String>,
}

fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\t' => o.push_str("\\t"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            c => o.push(c),
        }
    }
    o
}

fn unescape(s: &str) -> Result<String, String> {
    let mut o = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            o.push(c);
            continue;
        }
        match it.next() {
            Some('\\') => o.push('\\'),
            Some('t') => o.push('\t'),
            Some('n') => o.push('\n'),
            Some('r') => o.push('\r'),
            _ => return Err(format!("bad escape in {s:?}")),
        }
    }
    Ok(o)
}

fn verb(v: Volume) -> &'static str {
    match v {
        Volume::Say => "say",
        Volume::Whisper => "whisper",
        Volume::Call => "call",
    }
}

fn onoff(b: bool) -> &'static str {
    if b { "on" } else { "off" }
}

fn checksum(body: &str) -> u64 {
    let mut h = Hash64::new();
    h.u64(body.len() as u64).bytes(body.as_bytes());
    h.finish()
}

impl Save {
    /// The file's text.
    pub fn encode(&self) -> String {
        let mut s = String::new();
        let mut put = |line: String| {
            s.push_str(&line);
            s.push('\n');
        };
        put(FORMAT.to_string());
        put(format!("engine={}", self.engine));
        put(format!("minds={}", self.minds));
        put(format!("world={:016x}", self.world));
        put(format!("seed={}", self.params.seed));
        put(format!("size={}", self.params.size));
        put(format!("people={}", self.params.people));
        for line in self.opts.lines(self.params.scenario, &self.without) {
            put(line);
        }
        if let Some(f) = &self.fixture {
            put(format!("fixture={f}"));
        }
        put(format!("at={}", self.at));
        put(format!("state={:016x}", self.state));
        put(format!("ledger={:016x}", self.ledger));
        put(format!("terrain={:016x}", self.terrain));
        put(format!("events={}:{:016x}", self.events.0, self.events.1));
        put(format!("inputs={}", self.inputs.len()));
        for c in &self.inputs {
            put(input_line(c));
        }
        let sum = checksum(&s);
        s.push_str(&format!("end {sum:016x}\n"));
        s
    }

    /// Reads a save, refusing one that is of another version, cut short or edited.
    pub fn decode(text: &str) -> Result<Save, String> {
        let first = text.lines().next().unwrap_or("");
        if first != FORMAT {
            return Err(if first.starts_with("UKNOWN-SAVE-") { format!("unsupported save version {first:?}; this build reads {FORMAT}") } else { "not a save file (no UKNOWN-SAVE header)".to_string() });
        }
        let body_end = text.trim_end_matches('\n').rfind('\n').map_or(0, |i| i + 1);
        let (body, last) = text.split_at(body_end);
        let Some(sum) = last.trim_end_matches('\n').strip_prefix("end ") else {
            return Err("truncated save: there is no end line".to_string());
        };
        let mut kv = std::collections::BTreeMap::new();
        let mut raw: Vec<&str> = Vec::new();
        for line in body.lines().skip(1) {
            if let Some(rest) = line.strip_prefix("in\t") {
                raw.push(rest);
            } else if let Some((k, v)) = line.split_once('=') {
                // The encoder writes each key once; a repeat would silently replace the earlier value.
                if kv.insert(k, v).is_some() {
                    return Err(format!("duplicate key {k:?}"));
                }
            } else {
                return Err(format!("unreadable line {line:?}"));
            }
        }
        let get = |k: &str| kv.get(k).copied().ok_or_else(|| format!("truncated save: missing {k}"));
        let want: usize = get("inputs")?.parse().map_err(|_| "bad inputs count".to_string())?;
        if want != raw.len() {
            return Err(format!("truncated or edited save: it says {want} inputs and holds {}", raw.len()));
        }
        let given = u64::from_str_radix(sum, 16).map_err(|_| "bad end line".to_string())?;
        if given != checksum(body) {
            return Err("checksum mismatch: the save was edited, reordered or damaged".to_string());
        }
        let hex = |k: &str| get(k).and_then(|v| u64::from_str_radix(v, 16).map_err(|_| format!("bad {k}")));
        let num = |k: &str| get(k).and_then(|v| v.parse::<u64>().map_err(|_| format!("bad {k}")));
        let (opts, scenario, without) = Options::from_pairs(&kv).map_err(|e| if e.starts_with("missing ") { format!("truncated save: {e}") } else { e })?;
        let events = {
            let (n, d) = get("events")?.split_once(':').ok_or("bad events")?;
            (n.parse::<u64>().map_err(|_| "bad events")?, u64::from_str_radix(d, 16).map_err(|_| "bad events")?)
        };
        let mut inputs: Vec<Cmd> = Vec::new();
        for (i, line) in raw.iter().enumerate() {
            let cmd = parse_input(i, line)?;
            if let Some(prev) = inputs.last() {
                if cmd.due() < prev.due() {
                    return Err(format!("inputs out of order: input {} is at {} before input {} at {}", i + 1, cmd.due(), i, prev.due()));
                }
            }
            inputs.push(cmd);
        }
        let fixture = match kv.get("fixture").copied() {
            None => None,
            Some(f) if parse_fixture(f).is_some() => Some(f.to_string()),
            Some(f) => return Err(format!("unknown fixture {f:?}")),
        };
        Ok(Save {
            fixture,
            without,
            engine: get("engine")?.to_string(),
            minds: get("minds")?.to_string(),
            world: hex("world")?,
            params: Params { seed: num("seed")?, size: parts::narrow_u16("size", num("size")?)?, people: parts::narrow_u16("people", num("people")?)?, scenario },
            opts,
            at: num("at")?,
            state: hex("state")?,
            ledger: hex("ledger")?,
            terrain: hex("terrain")?,
            events,
            inputs,
        })
    }
}

/// Rebuilds the run from a save, applies its inputs, stops at the saved time and checks that it
/// reaches the same state; otherwise says why the save is rejected.
pub fn resume(save: &Save, echo: bool) -> Result<Session, String> {
    let previous = save.engine == "headless-2";
    if save.engine != ENGINE && !previous {
        return Err(format!("incompatible engine version: the save is from {}, this build is {ENGINE}", save.engine));
    }
    let minds = save.opts.minds_version().map_err(|e| format!("options not understood: {e}"))?;
    if minds != save.minds {
        return Err(format!("incompatible minds configuration: the save has {}, this build makes {minds}", save.minds));
    }
    let rebuilt = match save.fixture.as_deref() {
        Some(f) => Session::new_fixture(&save.params, &save.opts, f, echo),
        None => Session::new_without(&save.params, &save.opts, &save.without, echo),
    };
    let mut s = rebuilt.map_err(|e| format!("cannot rebuild the town: {e}"))?;
    let world = s.world;
    if world != save.world {
        return Err(format!("world mismatch: the save has {:016x}, this build generates {world:016x}", save.world));
    }
    if !save.inputs.is_empty() && s.stage.is_none() {
        return Err("the save holds inputs but no visitor".to_string());
    }
    for cmd in &save.inputs {
        s.input(cmd.clone());
    }
    if s.now() > save.at {
        return Err(format!("inputs run past the saved time: replay is at {} and the save was at {}", s.now(), save.at));
    }
    s.advance_to(save.at);
    let now = save.clone();
    let got = s.save();
    if got.events != now.events {
        return Err(format!("printed events differ: replay gives {} (digest {:016x}), the save says {} (digest {:016x}); inputs changed, removed or reordered", got.events.0, got.events.1, now.events.0, now.events.1));
    }
    let town = &s.town;
    if got.state != now.state && !(previous &&
        town::headless_2_domain_hash(&town.sim, &town.soc, &town.life, &town.board) == now.state) {
        return Err(format!("state hash mismatch: replay reached {:016x}, the save says {:016x}; inputs changed, removed or reordered, or the engine differs", got.state, now.state));
    }
    if got.ledger != now.ledger {
        return Err(format!("ledger digest mismatch: replay {:016x}, save {:016x}", got.ledger, now.ledger));
    }
    if got.terrain != now.terrain {
        return Err(format!("terrain digest mismatch: replay {:016x}, save {:016x}", got.terrain, now.terrain));
    }
    Ok(s)
}

/// `DAY:HH:MM` (also `DAY:HH:MM:SS`) as a game second; day 0 is the day the run starts, at 06:00.
pub fn parse_at(word: &str) -> Result<u64, String> {
    let bad = || format!("bad time {word:?}; use DAY:HH:MM");
    let fields: Vec<u64> = word.split(':').map(|p| p.parse::<u64>().map_err(|_| bad())).collect::<Result<_, _>>()?;
    let (d, h, m, s) = match fields.as_slice() {
        [d, h, m] => (*d, *h, *m, 0),
        [d, h, m, s] => (*d, *h, *m, *s),
        _ => return Err(bad()),
    };
    if h >= 24 || m >= 60 || s >= 60 {
        return Err(bad());
    }
    sim::START_DAY.checked_add(d).and_then(|day| day.checked_mul(GameTime::DAY)).and_then(|t| t.checked_add(h * 3600 + m * 60 + s))
        .ok_or_else(|| format!("bad time {word:?}; the day is too large"))
}

/// `--save-at`: runs to `at` (taking the inputs of `script` that fall due by then), writes the save.
pub fn cli_save(params: &Params, opts: &Options, without: &[Without], script: Option<&str>, fixture: Option<&str>, at: u64, path: &str) -> io::Result<()> {
    if std::path::Path::new(path).try_exists()? {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "use a new save file"));
    }
    let mut s = match fixture {
        Some(word) => Session::new_fixture(params, opts, word, script.is_some())?,
        None => Session::new_without(params, opts, without, script.is_some())?,
    };
    if at < s.now() {
        return Err(io::Error::other("--save-at is before the start of the run"));
    }
    if let Some(file) = script {
        let text = std::fs::read_to_string(file)?;
        let base = s.stage.as_ref().map_or(0, |g| g.day_start);
        let names = s.stage.as_ref().map(|g| g.names().to_vec()).unwrap_or_default();
        for cmd in crate::chat_script::parse_script(&text, &names, file)? {
            let cmd = cmd.shifted(base);
            if cmd.due() <= at {
                s.input(cmd);
            }
        }
    }
    s.advance_to(at);
    let save = s.save();
    // The file appears whole or not at all, and an existing file is never replaced (even one made since the check above).
    publish::publish_new(std::path::Path::new(path), save.encode().as_bytes())?;
    println!("saved {path}: game second {} ({} inputs) state hash {:016x}", save.at, save.inputs.len(), save.state);
    Ok(())
}

/// `--resume`: replays the save, then runs on to the end of day `days` (counted from the start).
pub fn cli_resume(path: &str, days: u32) -> io::Result<()> {
    let text = std::fs::read_to_string(path)?;
    let save = Save::decode(&text).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("{path}: {e}")))?;
    let began = std::time::Instant::now();
    let mut s = resume(&save, false).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("{path}: {e}")))?;
    println!("resumed {path}: game second {} state hash {:016x} (replay took {} ms)", s.now(), s.town.hash(), began.elapsed().as_millis());
    let end = START + days as u64 * GameTime::DAY;
    if end > s.now() {
        s.advance_to(end);
    }
    if let Some(l) = s.town.life.living() {
        println!("living: reconcile {}", match l.reconcile() { Ok(()) => "ok".to_string(), Err(e) => e });
    }
    println!("state hash {:016x}", s.town.hash());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(will: &str, learn: &str, affect: bool, visitor: bool) -> Options {
        Options { will: will.into(), learn: learn.into(), affect, living: false, group: false, culture: false, visitor, speech: false, features: Default::default() }
    }

    #[test]
    fn feature_options_round_trip_from_the_shared_replay_header() {
        let mut options = opts("net", "bandit", true, false);
        options.features = Features {
            memory: true, nested: true, organic: Organic::parse("grammar,intent,memory").unwrap(),
            leader: Some(leader_run::Kind::Neurotic), leader_change: Some(2), council: Some(4),
            state: true, collective: true, attention: true, person_reward: true, no_talk: true,
        };
        let lines = options.lines(Scenario::Town, &[]);
        let pairs = lines.iter().map(|line| line.split_once('=').unwrap()).collect();
        assert!(lines.iter().all(|line| option_key(line.split_once('=').unwrap().0)));
        assert!(!option_key("state"), "the final state digest has its own field");
        assert_eq!(Options::from_pairs(&pairs).unwrap().0, options);
    }

    fn params(seed: u64, scenario: Scenario) -> Params {
        Params { seed, scenario, ..Params::default() }
    }

    fn at(day: u64, h: u64, m: u64, s: u64) -> u64 {
        (sim::START_DAY + day) * GameTime::DAY + h * 3600 + m * 60 + s
    }

    fn say(at: u64, to: Option<&str>, text: &str) -> Cmd {
        Cmd::Speak { at, volume: Volume::Say, to: to.map(str::to_string), text: text.to_string() }
    }

    /// The uninterrupted run: every input in order, then on to `end`.
    fn straight(p: &Params, o: &Options, inputs: &[Cmd], end: u64) -> (u64, Vec<String>) {
        let mut s = Session::new(p, o, false).unwrap();
        for c in inputs {
            s.input(c.clone());
        }
        s.advance_to(end);
        (s.town.hash(), s.events())
    }

    /// Runs to `when`, saves to a file, reads it back, resumes, runs the rest of the inputs and
    /// on to `end`; the result is the resumed run's final hash and events, and the save's text.
    fn through_a_file(p: &Params, o: &Options, inputs: &[Cmd], when: u64, end: u64, name: &str) -> (u64, Vec<String>, String) {
        let mut a = Session::new(p, o, false).unwrap();
        for c in inputs.iter().filter(|c| c.due() <= when) {
            a.input(c.clone());
        }
        a.advance_to(when);
        let text = a.save().encode();
        let dir = std::path::Path::new("D:/Temp/lw-save");
        let file = if dir.exists() { dir.join(name) } else { std::env::temp_dir().join(name) };
        let _ = std::fs::remove_file(&file);
        std::fs::write(&file, &text).unwrap();
        let read = std::fs::read_to_string(&file).unwrap();
        let _ = std::fs::remove_file(&file);
        let mut b = resume(&Save::decode(&read).unwrap(), false).unwrap();
        for c in inputs.iter().filter(|c| c.due() > when) {
            b.input(c.clone());
        }
        b.advance_to(end);
        (b.town.hash(), b.events(), text)
    }

    fn same_as_uninterrupted(p: &Params, o: &Options, inputs: &[Cmd], when: u64, end: u64, name: &str) {
        let (hash, events) = straight(p, o, inputs, end);
        let (rhash, revents, _) = through_a_file(p, o, inputs, when, end, name);
        assert_eq!(rhash, hash, "{name}: final hash");
        assert_eq!(revents, events, "{name}: ordered printed events");
    }

    #[test]
    fn pre_steal_checkpoint_replays_and_upgrades_without_relaxing_current_checks() {
        // Captured on e9795c0, seed 1, full profile, visitor in the inn.
        let old = Save::decode(r#"UKNOWN-SAVE-1
engine=headless-2
minds=town-net-2/P64/bandit/max20/hash5f0d4652
world=c4ec30862ba436f0
seed=1
size=96
people=30
scenario=town
will=net
learn=bandit
affect=on
living=on
group=off
visitor=on
speech=organic
memory=on
nested=on
organic=overhear,episodes,turns,native-vocab,idiolect,ladder,repair,deceit,presume,infer,wide-memory,focus,listening,synonyms,memory,grammar,intent,canon,norms,learning,basis,worldgraph,peel
leader=neurotic
at=5227440
state=f537faec97c3be6e
ledger=8ae1b0edd9fa3a10
terrain=f6b6ab59a44b02f4
events=78:01b3d46211a7234b
inputs=3
in	5227200	goto	inn
in	5227260	say		How much is bread?
in	5227320	say		I'll take the bread.
end 3e9336ecd6072d59
"#).unwrap();
        let upgraded = resume(&old, false).unwrap().save();
        assert_eq!(upgraded.engine, ENGINE);
        assert_ne!(upgraded.state, old.state);
        // 3082f3d already spoke Steal while still writing headless-2.
        let mut transitional = old.clone();
        transitional.state = 0xd84d2358f4e08a16;
        assert_eq!(resume(&transitional, false).unwrap().save().encode(), upgraded.encode());
        assert_eq!(upgraded.ledger, old.ledger);
        assert_eq!(upgraded.events, old.events);
        let decoded = Save::decode(&upgraded.encode()).unwrap();
        assert_eq!(resume(&decoded, false).unwrap().save().encode(), upgraded.encode());
        let mut bad = old.clone();
        bad.state ^= 1;
        assert!(matches!(resume(&bad, false), Err(e) if e.contains("state hash mismatch")));
        bad = old.clone();
        bad.engine = ENGINE.to_string();
        assert!(matches!(resume(&bad, false), Err(e) if e.contains("state hash mismatch")));
        bad = old;
        bad.ledger ^= 1;
        assert!(matches!(resume(&bad, false), Err(e) if e.contains("ledger digest mismatch")));
    }

    #[test]
    fn save_at_an_idle_boundary_resumes_to_the_same_world() {
        for (seed, o) in [(3, opts("rules", "off", false, false)), (4, opts("rules", "off", true, false))] {
            same_as_uninterrupted(&params(seed, Scenario::Town), &o, &[], at(2, 6, 0, 0), at(5, 6, 0, 0), "idle.save");
        }
        let mut o = opts("rules", "off", false, false);
        o.group = true;
        same_as_uninterrupted(&params(5, Scenario::Town), &o, &[], at(2, 6, 0, 0), at(4, 6, 0, 0), "group.save");
    }

    #[test]
    fn a_delivered_repair_survives_save_and_accepts_one_completion() {
        let mut o = opts("rules", "off", false, true);
        o.living = true;
        o.speech = true;
        o.features.organic = Organic::parse("turns,native-vocab,focus,repair,ladder,grammar,intent").unwrap();
        for seed in 1..=12 {
            let p = params(seed, Scenario::Town);
            let mut s = Session::new(&p, &o, false).unwrap();
            let start = at(0, 12, 0, 0);
            s.advance_to(start);
            let tavern = s.town.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).map(|p| p.id);
            let Some(who) = s.town.sim.bodies().iter().position(|b| b.inside.is_some() && b.inside == tavern) else { continue };
            let name = s.town.sim.world().people[who].name.clone();
            let host = kernel::PersonId(who as u32);
            let visitor = kernel::PersonId(s.town.sim.world().people.len() as u32);
            let open = |s: &Session| s.town.life.chat().has_open_question(host, visitor);
            s.input(say(start, Some(&name), "I want"));
            s.advance_to(start + 14);
            if !open(&s) { continue; }
            let saved = Save::decode(&s.save().encode()).unwrap();
            let mut loaded = resume(&saved, false).unwrap();
            assert!(open(&loaded));
            assert_eq!(trace(&s), trace(&loaded));
            for session in [&mut s, &mut loaded] {
                session.input(say(start + 15, Some(&name), "Bread."));
                session.advance_to(start + 29);
                assert!(!open(session));
            }
            assert_eq!(trace(&s), trace(&loaded));
            return;
        }
        panic!("no resident delivered a repair in the fixture");
    }

    #[test]
    fn save_in_the_middle_of_a_conversation_resumes_to_the_same_world() {
        let o = opts("rules", "off", false, true);
        let mut found = 0;
        for seed in 1..=12u64 {
            for (h, m) in [(7, 30), (12, 0), (19, 30)] {
                let p = params(seed, Scenario::Town);
                // Who is in the inn (where the visitor starts) at that time, to be spoken to.
                let mut look = Session::new(&p, &o, false).unwrap();
                look.advance_to(at(0, h, m, 0));
                let tavern = look.town.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).map(|p| p.id);
                let Some(who) = look.town.sim.bodies().iter().position(|b| b.inside.is_some() && b.inside == tavern) else { continue };
                let name = look.town.sim.world().people[who].name.clone();
                let inputs = vec![
                    say(at(0, h, m, 0), Some(&name), "Good day. Do you have any bread?"),
                    say(at(0, h, m, 30), Some(&name), "Would you sell me a loaf?"),
                    say(at(0, h + 1, m, 0), None, "Thank you, friends."),
                ];
                // One second after the first line: a reply is waiting for its deadline.
                let when = at(0, h, m, 1);
                let mut probe = Session::new(&p, &o, false).unwrap();
                probe.input(inputs[0].clone());
                probe.advance_to(when);
                if !probe.town.life.chat().waiting() {
                    continue;
                }
                found += 1;
                same_as_uninterrupted(&p, &o, &inputs, when, at(1, 6, 0, 0), "talk.save");
                // The save holds the first input only; the later ones come after the resume.
                assert_eq!(probe.save().inputs.len(), 1);
            }
            if found >= 2 {
                return;
            }
        }
        panic!("no seed and moment found with a reply waiting");
    }

    #[test]
    fn organic_speech_is_recorded_and_old_saves_read_as_old() {
        let p = params(1, Scenario::Town);
        let mut o = opts("rules", "off", false, true);
        o.speech = true;
        let lines = o.lines(Scenario::Town, &[]);
        assert!(lines.iter().any(|l| l == "speech=organic"));
        let kv: std::collections::BTreeMap<&str, &str> = lines.iter().filter_map(|l| l.split_once('=')).collect();
        assert!(Options::from_pairs(&kv).unwrap().0.speech);
        // Without the line (every save written before) the speech is the old one.
        let old = opts("rules", "off", false, true).lines(Scenario::Town, &[]);
        assert!(!old.iter().any(|l| l.starts_with("speech=")));
        let kv: std::collections::BTreeMap<&str, &str> = old.iter().filter_map(|l| l.split_once('=')).collect();
        assert!(!Options::from_pairs(&kv).unwrap().0.speech);
        // The mode is part of the state, and a save with it resumes to the same world.
        same_as_uninterrupted(&p, &o, &[], at(2, 6, 0, 0), at(4, 6, 0, 0), "speech-organic.save");
    }

    #[test]
    fn save_of_two_towns_names_the_scenario_and_resumes_to_the_same_world() {
        let p = params(1, Scenario::Towns);
        let o = opts("rules", "off", false, false);
        same_as_uninterrupted(&p, &o, &[], at(2, 6, 0, 0), at(4, 6, 0, 0), "towns.save");
        let mut s = Session::new(&p, &o, false).unwrap();
        s.advance_to(at(2, 6, 0, 0));
        let text = s.save().encode();
        assert!(text.contains("\nscenario=towns\n"));
        assert_eq!(Save::decode(&text).unwrap().params.scenario, Scenario::Towns);
    }

    #[test]
    fn save_with_the_culture_on_resumes_to_the_same_world_and_records_the_option() {
        let p = params(1, Scenario::Road);
        let mut o = opts("rules", "off", false, false);
        o.culture = true;
        // At a morning (idle) and in the middle of a day.
        same_as_uninterrupted(&p, &o, &[], at(3, 6, 0, 0), at(9, 6, 0, 0), "culture-idle.save");
        same_as_uninterrupted(&p, &o, &[], at(4, 14, 20, 0), at(9, 6, 0, 0), "culture-mid.save");
        let mut s = Session::new(&p, &o, false).unwrap();
        s.advance_to(at(2, 6, 0, 0));
        let save = s.save();
        assert!(save.encode().contains("\nculture=on\n"));
        assert!(Save::decode(&save.encode()).unwrap().opts.culture);
        // The culture is part of the state: the same run with it off is another world.
        let off = straight(&p, &opts("rules", "off", false, false), &[], at(9, 6, 0, 0)).0;
        let on = straight(&p, &o, &[], at(9, 6, 0, 0)).0;
        assert_ne!(on, off);
    }

    #[test]
    fn save_in_the_middle_of_a_project_resumes_to_the_same_world() {
        // Seed 1 of the road: find the first morning on which a project is Working (the crew
        // finishes fast now, so the day is searched for rather than assumed).
        let p = params(1, Scenario::Road);
        let o = opts("rules", "off", false, false);
        let mut day = None;
        for d in 1..=8 {
            let mut probe = Session::new(&p, &o, false).unwrap();
            probe.advance_to(at(d, 6, 0, 0));
            if probe.town.life.projects().list().iter().any(|p| format!("{:?}", p.state) == "Working") {
                day = Some(d);
                break;
            }
        }
        let day = day.expect("a road project is Working on some morning of the first eight days");
        let when = at(day, 6, 0, 0);
        same_as_uninterrupted(&p, &o, &[], when, at(day + 5, 6, 0, 0), "road.save");
        // And with a visitor in the town who speaks while the road is built.
        let v = opts("rules", "off", false, true);
        let inputs = vec![say(at(day, 12, 0, 0), None, "How goes the road?"), say(at(day + 1, 12, 0, 0), None, "Is the road finished?")];
        same_as_uninterrupted(&p, &v, &inputs, at(day, 12, 0, 2), at(day + 3, 6, 0, 0), "road-talk.save");
    }

    #[test]
    fn save_before_and_after_learning_resumes_to_the_same_world() {
        // Plans end and are credited each day; the bandit learns from them. Saves a little
        // before the first day's credits, between days, and after several days of learning.
        let p = params(2, Scenario::Town);
        for (will, affect) in [("net", false), ("net", true), ("compare", false)] {
            let o = opts(will, "bandit", affect, false);
            for when in [at(0, 20, 0, 0), at(1, 6, 0, 0), at(3, 6, 0, 0)] {
                same_as_uninterrupted(&p, &o, &[], when, at(5, 6, 0, 0), "learn.save");
            }
        }
        // The learner is part of what is saved: bandit and off do not agree.
        let on = straight(&p, &opts("net", "bandit", false, false), &[], at(5, 6, 0, 0)).0;
        let off = straight(&p, &opts("net", "off", false, false), &[], at(5, 6, 0, 0)).0;
        assert_ne!(on, off);
    }

    /// A save with three inputs at distinct times, to tamper with.
    fn sample() -> (Save, String) {
        let o = opts("rules", "off", false, true);
        let mut s = Session::new(&params(1, Scenario::Town), &o, false).unwrap();
        for c in [say(at(0, 7, 30, 0), None, "Good day. Any news?"), say(at(0, 7, 40, 0), None, "Who sells bread\there?"), say(at(0, 8, 0, 0), None, "Thank you.")] {
            s.input(c);
        }
        s.advance_to(at(0, 9, 0, 0));
        let save = s.save();
        let text = save.encode();
        (save, text)
    }

    fn rejected(text: &str) -> String {
        match Save::decode(text) {
            Err(e) => e,
            Ok(save) => match resume(&save, false) {
                Err(e) => e,
                Ok(_) => panic!("a tampered save was accepted"),
            },
        }
    }

    #[test]
    fn a_save_round_trips_and_resumes() {
        let (save, text) = sample();
        assert_eq!(Save::decode(&text).unwrap(), save);
        assert!(resume(&save, false).is_ok());
        assert!(text.starts_with("UKNOWN-SAVE-1\n") && text.lines().last().unwrap().starts_with("end "));
        assert_eq!(save.inputs.len(), 3);
        // A tab and a newline inside a line survive the file.
        let mut odd = save.clone();
        odd.inputs[0] = say(odd.inputs[0].due(), Some("Vana"), "a\tb\nc\\d");
        assert_eq!(Save::decode(&odd.encode()).unwrap(), odd);
    }

    #[test]
    fn a_tampered_save_is_rejected_with_a_reason() {
        let (_, text) = sample();
        let lines: Vec<&str> = text.lines().collect();
        let first_in = lines.iter().position(|l| l.starts_with("in\t")).unwrap();
        let join = |v: &[&str]| format!("{}\n", v.join("\n"));

        // One input changed, the checksum left alone.
        let mut v = lines.clone();
        let edited = v[first_in + 1].replace("bread", "beer");
        v[first_in + 1] = &edited;
        assert!(rejected(&join(&v)).contains("checksum mismatch"));
        // One input removed.
        let mut v = lines.clone();
        v.remove(first_in + 1);
        assert!(rejected(&join(&v)).contains("it says 3 inputs and holds 2"));
        // Two swapped.
        let mut v = lines.clone();
        v.swap(first_in, first_in + 2);
        assert!(rejected(&join(&v)).contains("checksum mismatch"));
        // The hash line changed.
        let mut v = lines.clone();
        let last = v.len() - 1;
        let mut bad = v[last].to_string();
        bad.pop();
        bad.push(if v[last].ends_with('0') { '1' } else { '0' });
        v[last] = &bad;
        assert!(rejected(&join(&v)).contains("checksum mismatch"));
        // An unknown version.
        let mut v = lines.clone();
        v[0] = "UKNOWN-SAVE-2";
        assert!(rejected(&join(&v)).contains("unsupported save version"));
        assert!(rejected("hello\n").contains("not a save file"));
        // Cut short: the end line is missing.
        assert!(rejected(&join(&lines[..lines.len() - 1])).contains("no end line") || rejected(&join(&lines[..lines.len() - 1])).contains("truncated"));
        assert!(rejected(&join(&lines[..first_in + 1])).contains("truncated"));
    }

    #[test]
    fn a_forged_checksum_does_not_hide_a_changed_history() {
        let (save, _) = sample();
        // One input changed, the checksum made again: the replay reaches another world.
        let mut a = save.clone();
        a.inputs[1] = say(a.inputs[1].due(), None, "Who sells wine here?");
        let e = rejected(&a.encode());
        assert!(e.contains("printed events differ") || e.contains("state hash mismatch"), "{e}");
        // One removed.
        let mut b = save.clone();
        b.inputs.remove(1);
        let e = rejected(&b.encode());
        assert!(e.contains("printed events differ") || e.contains("state hash mismatch"), "{e}");
        // Two swapped: the times are out of order.
        let mut c = save.clone();
        c.inputs.swap(0, 2);
        assert!(rejected(&c.encode()).contains("inputs out of order"));
        // Two swapped with their times kept in place: the lines differ.
        let mut d = save.clone();
        let (t0, t1) = (d.inputs[0].due(), d.inputs[1].due());
        let (x, y) = (d.inputs[1].clone(), d.inputs[0].clone());
        d.inputs[0] = shifted(x, t0);
        d.inputs[1] = shifted(y, t1);
        let e = rejected(&d.encode());
        assert!(e.contains("printed events differ") || e.contains("state hash mismatch"), "{e}");
        // Truncated at the end: the later inputs are gone and so is their effect.
        let mut f = save.clone();
        f.inputs.truncate(1);
        let e = rejected(&f.encode());
        assert!(e.contains("printed events differ") || e.contains("state hash mismatch"), "{e}");
        // A different engine, minds configuration or world.
        let mut g = save.clone();
        g.engine = "headless-0".into();
        assert!(rejected(&g.encode()).contains("incompatible engine version"));
        // A save of before 4L1a (its digests were taken over the frame's bytes) is refused too.
        g.engine = "headless-1".into();
        assert!(rejected(&g.encode()).contains("incompatible engine version"));
        let mut h = save.clone();
        h.minds = "town-net-1/P64/bandit/max20/hash00000000".into();
        assert!(rejected(&h.encode()).contains("incompatible minds configuration"));
        let mut i = save.clone();
        i.world ^= 1;
        assert!(rejected(&i.encode()).contains("world mismatch"));
        let mut j = save.clone();
        j.state ^= 1;
        assert!(rejected(&j.encode()).contains("state hash mismatch"));
    }

    fn shifted(c: Cmd, at: u64) -> Cmd {
        match c {
            Cmd::Speak { volume, to, text, .. } => Cmd::Speak { at, volume, to, text },
            Cmd::Goto { place, .. } => Cmd::Goto { at, place },
        }
    }

    #[test]
    fn the_time_option_reads_a_day_and_a_clock() {
        assert_eq!(parse_at("2:06:00").unwrap(), at(2, 6, 0, 0));
        assert_eq!(parse_at("0:07:30:15").unwrap(), at(0, 7, 30, 15));
        assert!(parse_at("2:25:00").is_err() && parse_at("soon").is_err() && parse_at("2:06").is_err());
        assert_eq!(START, at(0, 6, 0, 0));
    }

    #[test]
    fn a_save_with_without_resumes_to_the_uninterrupted_run_and_old_saves_load() {
        let p = params(1, Scenario::Road);
        let o = opts("rules", "off", false, false);
        let list = [Without::Axe, Without::Spade];
        let (when, end) = (at(5, 12, 0, 0), at(9, 6, 0, 0));
        let mut whole = Session::new_without(&p, &o, &list, false).unwrap();
        whole.advance_to(end);
        let mut a = Session::new_without(&p, &o, &list, false).unwrap();
        a.advance_to(when);
        let text = a.save().encode();
        assert!(text.contains("\nwithout=axe,spade\n"));
        let mut b = resume(&Save::decode(&text).unwrap(), false).unwrap();
        assert_eq!(b.without, list);
        b.advance_to(end);
        assert_eq!(b.town.hash(), whole.town.hash());
        // A save without the line is an ordinary run.
        let plain = Session::new(&p, &o, false).unwrap().save().encode();
        assert!(!plain.contains("without="));
        assert!(Save::decode(&plain).unwrap().without.is_empty());
    }

    // ---- Organic speech and learning: a save in the middle of a line, a prediction, a sale ----

    fn organic_net() -> Options {
        let mut o = opts("net", "bandit", false, false);
        o.speech = true;
        o.living = true;
        o
    }

    /// What a run leaves that a replay must reproduce: hash, printed events, the speech log
    /// (emissions and what was heard), and every resolution and open prediction of every resident.
    fn trace(s: &Session) -> (u64, Vec<String>, Vec<String>, Vec<String>) {
        let chat = s.town.life.chat();
        let mut speech: Vec<String> = chat.emissions().iter().map(|e| format!("{e:?}")).collect();
        speech.extend(chat.heard_log().iter().map(|h| format!("{h:?}")));
        let mut learning = Vec::new();
        if let Some(m) = s.town.life.minds() {
            for i in 0..s.town.sim.world().people.len() as u32 {
                if let Some(p) = m.predictor(kernel::PersonId(i)) {
                    learning.extend(p.log().iter().map(|r| format!("{i} {r:?}")));
                    learning.extend(p.open_predictions().iter().map(|r| format!("{i} open {r:?}")));
                }
            }
        }
        (s.town.hash(), s.events(), speech, learning)
    }

    fn resolved_total(s: &Session) -> usize {
        let Some(m) = s.town.life.minds() else { return 0 };
        (0..s.town.sim.world().people.len() as u32).filter_map(|i| m.predictor(kernel::PersonId(i))).map(|p| p.log().len()).sum()
    }

    /// The first whole minute from `from` (up to `until`) at which `hit` holds of a fresh run.
    fn find_minute(mk: &dyn Fn() -> Session, from: u64, until: u64, hit: &dyn Fn(&Session) -> bool) -> Option<u64> {
        let mut s = mk();
        let mut t = from.max(s.now());
        s.advance_to(t);
        while t <= until {
            if hit(&s) {
                return Some(t);
            }
            t += 60;
            s.advance_to(t);
        }
        None
    }

    /// Straight run to `end`, and a run saved at `when`, written, read, resumed and run to `end`;
    /// the traces must be equal. Returns the straight trace and the resumed one's learning count
    /// after the save.
    fn organic_resume_equals_straight(mk: &dyn Fn() -> Session, when: u64, end: u64) -> (Session, usize) {
        let mut a = mk();
        a.advance_to(end);
        let mut b = mk();
        b.advance_to(when);
        let before = resolved_total(&b);
        let text = b.save().encode();
        let save = Save::decode(&text).unwrap();
        assert_eq!(save.encode(), text, "the save reads back to itself");
        let mut r = resume(&save, false).unwrap();
        assert_eq!(trace(&r), trace(&b), "the replay reaches the saved moment");
        r.advance_to(end);
        let (ta, tr) = (trace(&a), trace(&r));
        assert_eq!(tr.0, ta.0, "final hash");
        assert_eq!(tr.1, ta.1, "ordered printed events");
        assert_eq!(tr.2, ta.2, "speech log");
        assert_eq!(tr.3, ta.3, "resolutions and updates");
        let after = resolved_total(&r) - before;
        (a, after)
    }

    #[test]
    fn t36_save_with_pending_reply_resumes_once() {
        let o = organic_net();
        for seed in 1..=6u64 {
            let p = params(seed, Scenario::Town);
            let mk = || Session::new(&p, &o, false).unwrap();
            let pending = |s: &Session| !s.town.life.chat().motives().scheduler().active().is_empty();
            let Some(when) = find_minute(&mk, at(0, 6, 0, 0), at(2, 6, 0, 0), &pending) else { continue };
            let (a, _) = organic_resume_equals_straight(&mk, when, at(3, 6, 0, 0));
            assert!(!a.town.life.chat().emissions().is_empty(), "the run speaks");
            // Nothing doubled: no speech id is emitted twice.
            let ids: Vec<u64> = a.town.life.chat().emissions().iter().map(|e| e.id.0).collect();
            let mut u = ids.clone();
            u.dedup();
            assert_eq!(ids, u);
            return;
        }
        panic!("no seed and minute found with a line pending");
    }

    #[test]
    fn t36_save_with_open_prediction_resumes_once() {
        let o = organic_net();
        // A prediction opens when a resident's line is taken up; the flour fixture has the sale,
        // so it is searched first, then the generated towns.
        let open = |s: &Session| s.town.life.minds().is_some_and(|m| (0..s.town.sim.world().people.len() as u32).any(|i| !m.open_predictions(kernel::PersonId(i)).is_empty()));
        let mut worlds: Vec<(Params, Option<&str>)> = [201u64, 202, 203].iter().flat_map(|&s| ["flour", "flour-far"].map(|f| (params(s, Scenario::Town), Some(f)))).collect();
        worlds.extend((1..=6u64).map(|s| (params(s, Scenario::Town), None)));
        for (p, fixture) in worlds {
            let mk = || match fixture {
                Some(f) => Session::new_fixture(&p, &o, f, false).unwrap(),
                None => Session::new(&p, &o, false).unwrap(),
            };
            let from = mk().now();
            let Some(when) = find_minute(&mk, from, from + 2 * GameTime::DAY, &open) else { continue };
            let (a, after) = organic_resume_equals_straight(&mk, when, from + 3 * GameTime::DAY);
            assert!(resolved_total(&a) >= after);
            // The resolutions after the save are the straight run's own: exactly once each.
            let log = trace(&a).3;
            let mut u = log.clone();
            u.sort();
            u.dedup();
            assert_eq!(log.len(), u.len(), "no resolution twice");
            eprintln!("open prediction at {when} ({fixture:?} seed {}): {after} resolved after the save, {} in all", p.seed, resolved_total(&a));
            return;
        }
        panic!("no seed and minute found with a prediction open");
    }

    #[test]
    fn t36_save_mid_sale() {
        let mut o = organic_net();
        o.features.organic.turns = true;
        let p = params(201, Scenario::Town);
        let mk = || Session::new_fixture(&p, &o, "flour", false).unwrap();
        // The fixture is at noon of the second day. Save at every few minutes of the first hour
        // (before, during and after the sale), and at the first moment a line is pending.
        let start = mk().now();
        let end = start + 4 * 3600;
        let pending = |s: &Session| !s.town.life.chat().motives().scheduler().active().is_empty();
        let mut whens: Vec<u64> = find_minute(&mk, start, end, &pending).into_iter().collect();
        assert!(!whens.is_empty(), "a line is pending at some minute of the sale");
        whens.extend([start + 5 * 60, start + 15 * 60, start + 45 * 60]);
        for when in whens {
            organic_resume_equals_straight(&mk, when, end);
        }
        // The fixture is part of the save, and a save of it names it.
        let mut s = mk();
        s.advance_to(start + 600);
        let text = s.save().encode();
        assert!(text.contains("\nfixture=flour\n"));
        assert_eq!(Save::decode(&text).unwrap().fixture.as_deref(), Some("flour"));
        // A generated town is not the fixture: the resumed run does not accept the other world.
        let edited = text.replace("fixture=flour\n", "");
        assert!(Save::decode(&edited).is_err(), "removing the line breaks the checksum");
    }

    /// A save taken after a sale, read and resumed, holds the same receipts and the same count of sales as the run that
    /// was never interrupted: the sale was applied once, and replaying its line does not apply it again. The receipts
    /// grow by one record per deed; each costs 17 bytes of the hash (`Chat::hash_into`).
    #[test]
    fn t36_save_after_a_sale_resumes_with_the_sale_applied_once() {
        let mut o = organic_net();
        o.features.organic.turns = true;
        let p = params(201, Scenario::Town);
        let mk = || Session::new_fixture(&p, &o, "flour", false).unwrap();
        let start = mk().now();
        let end = start + 4 * 3600;
        let sold = |s: &Session| s.town.life.chat().counters().sales > 0;
        let Some(when) = find_minute(&mk, start, end, &sold) else { panic!("the flour fixture makes no sale in four hours") };
        let sales_at = |s: &Session| (s.town.life.chat().counters().sales, s.town.life.chat().receipt_count());
        let mut a = mk();
        a.advance_to(end);
        let mut b = mk();
        b.advance_to(when);
        let at_save = sales_at(&b);
        let text = b.save().encode();
        let mut r = resume(&Save::decode(&text).unwrap(), false).unwrap();
        assert_eq!(sales_at(&r), at_save, "the replay reaches the saved moment with the same sale and receipts");
        r.advance_to(end);
        assert_eq!(sales_at(&r), sales_at(&a), "the resumed run ends with the straight run's sales and receipts");
        assert_eq!(r.town.hash(), a.town.hash());
        let (sales, receipts) = sales_at(&a);
        eprintln!("receipts: {receipts} records for {sales} sale(s); {} bytes of hash; DeedTrace is {} bytes in memory",
            17 * receipts, std::mem::size_of::<town::speech::DeedTrace>());
        assert!(receipts >= sales as usize, "every sale has its receipt");
    }
}
