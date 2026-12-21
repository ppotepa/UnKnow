//! The development probe: a tiny text server on 127.0.0.1 that lets an agent (or a person)
//! read what the game shows as structured text and drive the player, without pictures.
//!
//! One line in, zero or more lines out, then `end`. Errors are `err <reason>`. Commands that
//! take time (walking, waiting) are jobs: the frame loop drives one job a frame, so with a
//! window the world keeps going as the player plays, and with `--no-window` frames advance
//! only inside commands, which makes a probed run deterministic.
//!
//! The probe is an adapter (it opens a socket) and is built only with `--features probe`.
//! It reads the same models the side draws (decision 37: only what the character can know),
//! and drives the game through its keys, as `--keys` does.

use town::item_words::{ItemWords, ThingWords};
use crate::bubbles::{self, Mark};
use crate::focus::Holder;
use crate::game::Game;
use crate::hover;
use crate::lines::{Line, Source};
use crate::pointer::{self, Act, Goal as Spot, LeftClick, Word};
use crate::side::{chat, composer, focus as card, say, status};
use crate::windows;
use kernel::{GameTime, PersonId, PlaceId};
use platform::Key;
use sim::Facing;
use std::collections::VecDeque;
use std::fmt::Display;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use town::handle::{self, Stand};
use town::organic::{PerceivedAddress, PerceivedSpeaker, SpeechMode, SpeechTarget};
use world::things::At;
use world::{PlaceKind, Pos};
#[cfg(test)]
use world::Tile;

/// The most frames a `goto` may take.
const GOTO_FRAMES: u32 = 4000;
/// Frames without moving after which a walk is given up.
const STUCK: u32 = 40;
/// The most chat lines `state` lists.
const STATE_LINES: usize = 12;
/// The longest request line taken.
const MAX_LINE: usize = 1 << 16;
/// The `speech` lines a `speech` command lists when it is not told how many.
const SPEECH_LINES: u32 = 10;
/// The most `speech` lines one command may ask for (the game keeps this many records).
const SPEECH_MOST: u32 = 256;

// ---------------------------------------------------------------------------------------
// Options.
// ---------------------------------------------------------------------------------------

/// What `--probe-port N`, `--no-window` and `--probe-log PATH` ask for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Args {
    pub port: Option<u16>,
    pub no_window: bool,
    pub log: Option<String>,
}

impl Args {
    /// Reads the probe's options from the process's arguments. `--no-window` needs a port.
    pub(crate) fn read(args: &[String]) -> Result<Args, String> {
        let mut a = Args::default();
        let mut i = 0;
        while i < args.len() {
            match args[i].as_str() {
                "--no-window" => a.no_window = true,
                "--probe-port" => {
                    let v = args.get(i + 1).ok_or("Missing value for --probe-port")?;
                    a.port = Some(v.parse::<u16>().map_err(|_| format!("Expected --probe-port with a port number, not {v}"))?);
                    i += 1;
                }
                "--probe-log" => {
                    a.log = Some(args.get(i + 1).ok_or("Missing value for --probe-log")?.clone());
                    i += 1;
                }
                _ => {}
            }
            i += 1;
        }
        if a.no_window && a.port.is_none() {
            return Err("--no-window needs --probe-port N".to_string());
        }
        Ok(a)
    }
}

// ---------------------------------------------------------------------------------------
// Words: quoting, tokens and the parser.
// ---------------------------------------------------------------------------------------

/// A value as it is written in a `k=v` pair: quoted when it holds a space, a quote, a
/// backslash or an equals sign, or is empty; `"` and `\` are escaped.
pub(crate) fn value(s: &str) -> String {
    let s: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    if s.is_empty() || s.chars().any(|c| c.is_whitespace() || matches!(c, '"' | '\\' | '=')) {
        format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        s
    }
}

/// One line of a reply: a head word and `k=v` pairs.
struct Row(String);

impl Row {
    fn new(head: &str) -> Row {
        Row(head.to_string())
    }

    fn kv(mut self, k: &str, v: impl Display) -> Row {
        self.0.push(' ');
        self.0.push_str(k);
        self.0.push('=');
        self.0.push_str(&value(&v.to_string()));
        self
    }

    fn done(self) -> String {
        self.0
    }
}

/// Splits a line into words at spaces; a word may be quoted with `"`, inside which `\"` and
/// `\\` stand for themselves, so `name="Wila Woldham"` is one word `name=Wila Woldham`.
pub(crate) fn words(s: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut started = false;
    let mut quoted = false;
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' if quoted => match chars.next() {
                Some(n @ ('"' | '\\')) => cur.push(n),
                Some(n) => {
                    cur.push('\\');
                    cur.push(n);
                }
                None => return Err("a quote is not closed".to_string()),
            },
            '"' => {
                quoted = !quoted;
                started = true;
            }
            c if c.is_whitespace() && !quoted => {
                if started {
                    out.push(std::mem::take(&mut cur));
                    started = false;
                }
            }
            c => {
                cur.push(c);
                started = true;
            }
        }
    }
    if quoted {
        return Err("a quote is not closed".to_string());
    }
    if started {
        out.push(cur);
    }
    Ok(out)
}

/// A direction on the map.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Dir {
    N,
    S,
    E,
    W,
}

impl Dir {
    fn parse(s: &str) -> Option<Dir> {
        match s.to_ascii_lowercase().as_str() {
            "n" | "north" | "up" => Some(Dir::N),
            "s" | "south" | "down" => Some(Dir::S),
            "e" | "east" | "right" => Some(Dir::E),
            "w" | "west" | "left" => Some(Dir::W),
            _ => None,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Dir::N => "n",
            Dir::S => "s",
            Dir::E => "e",
            Dir::W => "w",
        }
    }

    fn key(self) -> Key {
        match self {
            Dir::N => Key::WalkUp,
            Dir::S => Key::WalkDown,
            Dir::E => Key::WalkRight,
            Dir::W => Key::WalkLeft,
        }
    }

    fn facing(self) -> Facing {
        match self {
            Dir::N => Facing::Up,
            Dir::S => Facing::Down,
            Dir::E => Facing::Right,
            Dir::W => Facing::Left,
        }
    }
}

/// Where `goto` is asked to go.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Dest {
    Tile(i32, i32),
    Place(String),
}

/// Where a mouse command points: a world tile (its middle) or a pixel of the screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Point {
    Tile(i32, i32),
    Px(i32, i32),
}

/// One command of the protocol.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Cmd {
    Ping,
    Help,
    State,
    Look,
    Inventory,
    Walk(Dir, u32),
    Goto(Dest),
    Face(Dir),
    Act,
    /// `act NAME`: an action on the object in reach, by its word (`fell`, `open`, `sleep`).
    Do(String),
    /// `grant axe`: the probe puts an axe in the player's hands, to try felling.
    Grant,
    Examine,
    /// The journal page, newest first, one `entry` row each.
    Journal,
    /// The book's requests page, one `request` row each (packet 7G8).
    Requests,
    Close,
    Key(String, u32),
    Type(String),
    Say(String),
    Call(String),
    Whisper(String),
    WaitMinutes(u32),
    WaitFrames(u32),
    WaitReply(u32),
    Step(u32),
    Research(u32),
    Speech(u32),
    Hover(Point),
    Click(Point),
    RClick(Point),
    /// Carry an item of the open page of the book to the figure or the world.
    Drag(String, bool),
    Choose(u32),
    Shot(String),
    Quit,
}

/// A number given as `name=N` or as a bare word in `rest`.
fn number(rest: &[String], name: &str) -> Result<Option<u32>, String> {
    let prefix = format!("{name}=");
    for w in rest {
        let text = w.strip_prefix(&prefix).or_else(|| w.chars().all(|c| c.is_ascii_digit()).then_some(w.as_str()));
        if let Some(t) = text {
            return t.parse::<u32>().map(Some).map_err(|_| format!("{name} must be a whole number, not {t}"));
        }
    }
    Ok(None)
}

/// The point of a mouse command: `tile=x,y` or `at=px,py` among its words.
fn point(rest: &str, head: &str) -> Result<Point, String> {
    let pair = |v: &str| -> Option<(i32, i32)> {
        let (x, y) = v.split_once(',')?;
        Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
    };
    for w in words(rest)? {
        if let Some(v) = w.strip_prefix("tile=") {
            return pair(v).map(|(x, y)| Point::Tile(x, y)).ok_or_else(|| format!("{head} tile must be x,y, not {v}"));
        }
        if let Some(v) = w.strip_prefix("at=") {
            return pair(v).map(|(x, y)| Point::Px(x, y)).ok_or_else(|| format!("{head} at must be px,py, not {v}"));
        }
    }
    Err(format!("{head} needs tile=x,y or at=px,py"))
}

/// Reads one request line.
pub(crate) fn parse(line: &str) -> Result<Cmd, String> {
    let line = line.trim_end_matches(['\r', '\n']);
    let line = line.trim_start();
    let (head, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    let head = head.to_ascii_lowercase();
    // What follows verbatim: the text of a line to say, a place's name, a path.
    let text = || {
        let t = rest.strip_prefix(' ').unwrap_or(rest);
        match t.strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
            Some(inner) if t.len() >= 2 => words(&format!("\"{inner}\"")).map(|w| w.concat()),
            _ => Ok(t.to_string()),
        }
    };
    let need = |t: String, what: &str| if t.trim().is_empty() { Err(format!("{head} needs {what}")) } else { Ok(t) };
    match head.as_str() {
        "" => Err("empty request".to_string()),
        "ping" => Ok(Cmd::Ping),
        "help" => Ok(Cmd::Help),
        "state" => Ok(Cmd::State),
        "look" => Ok(Cmd::Look),
        "inventory" | "inv" => Ok(Cmd::Inventory),
        "act" if rest.trim().is_empty() => Ok(Cmd::Act),
        "act" => Ok(Cmd::Do(words(rest)?.first().cloned().unwrap_or_default())),
        "grant" if rest.trim().eq_ignore_ascii_case("axe") => Ok(Cmd::Grant),
        "grant" => Err("grant needs: axe".to_string()),
        "examine" => Ok(Cmd::Examine),
        "journal" => Ok(Cmd::Journal),
        "requests" => Ok(Cmd::Requests),
        "close" => Ok(Cmd::Close),
        "quit" => Ok(Cmd::Quit),
        "walk" => {
            let w = words(rest)?;
            let dir = w.first().and_then(|d| Dir::parse(d)).ok_or("walk needs a direction: n, s, e or w")?;
            let tiles = number(&w[1..], "tiles")?.unwrap_or(1);
            if !(1..=500).contains(&tiles) {
                return Err("tiles must be from 1 to 500".to_string());
            }
            Ok(Cmd::Walk(dir, tiles))
        }
        "face" => {
            let w = words(rest)?;
            Ok(Cmd::Face(w.first().and_then(|d| Dir::parse(d)).ok_or("face needs a direction: n, s, e or w")?))
        }
        "goto" => {
            let t = need(text()?, "a place or x,y")?;
            let t = t.trim();
            let tile = t.split_once(',').and_then(|(x, y)| Some((x.trim().parse::<i32>().ok()?, y.trim().parse::<i32>().ok()?)));
            Ok(Cmd::Goto(match tile {
                Some((x, y)) => Dest::Tile(x, y),
                None => Dest::Place(t.to_string()),
            }))
        }
        "key" => {
            let w = words(rest)?;
            let name = w.first().ok_or("key needs a key name")?.clone();
            let frames = number(&w[1..], "frames")?.unwrap_or(1);
            if !(1..=600).contains(&frames) {
                return Err("frames must be from 1 to 600".to_string());
            }
            if crate::parse_keys(&name).is_empty() {
                return Err(format!("unknown key {name}"));
            }
            Ok(Cmd::Key(name, frames))
        }
        "type" => Ok(Cmd::Type(need(text()?, "text")?)),
        "say" => Ok(Cmd::Say(need(text()?, "text")?)),
        "call" => Ok(Cmd::Call(need(text()?, "text")?)),
        "whisper" => {
            let rest = need(text()?, "NAME TEXT")?;
            match say::slash::parse(&format!("/w {rest}")) {
                Ok(_) => Ok(Cmd::Whisper(rest)),
                Err(_) => Err("whisper needs a name and text: whisper NAME TEXT (quote a name with spaces)".to_string()),
            }
        }
        "wait" => {
            let w = words(rest)?;
            if w.first().is_some_and(|x| x.eq_ignore_ascii_case("reply")) {
                let secs = number(&w[1..], "secs")?.unwrap_or(10);
                return Ok(Cmd::WaitReply(secs.clamp(1, 3600)));
            }
            if let Some(n) = number(&w, "minutes")?.filter(|_| w.iter().any(|x| x.starts_with("minutes="))) {
                return Ok(Cmd::WaitMinutes(n.min(24 * 60)));
            }
            match number(&w, "frames")? {
                Some(n) if w.iter().any(|x| x.starts_with("frames=")) => Ok(Cmd::WaitFrames(n.min(1_000_000))),
                _ => Err("wait needs minutes=N, frames=N or reply secs=N".to_string()),
            }
        }
        "step" => {
            let w = words(rest)?;
            Ok(Cmd::Step(number(&w, "frames")?.ok_or("step needs frames=N")?.min(1_000_000)))
        }
        "research" => {
            let w = words(rest)?;
            Ok(Cmd::Research(number(&w, "id")?.ok_or("research needs id=N")?))
        }
        "speech" => {
            let w = words(rest)?;
            let n = number(&w, "n")?.unwrap_or(SPEECH_LINES);
            if !(1..=SPEECH_MOST).contains(&n) {
                return Err(format!("speech n must be from 1 to {SPEECH_MOST}"));
            }
            Ok(Cmd::Speech(n))
        }
        "hover" => Ok(Cmd::Hover(point(rest, "hover")?)),
        "click" => Ok(Cmd::Click(point(rest, "click")?)),
        "rclick" => Ok(Cmd::RClick(point(rest, "rclick")?)),
        "drag" => {
            let w = words(rest)?;
            let find = |k: &str| w.iter().find_map(|x| x.strip_prefix(k).map(str::to_string));
            let item = find("item=").ok_or("drag needs item=NAME, an item on the open page of the book")?;
            match find("to=").as_deref() {
                Some("figure") => Ok(Cmd::Drag(item, true)),
                Some("world") => Ok(Cmd::Drag(item, false)),
                _ => Err("drag needs to=figure or to=world".to_string()),
            }
        }
        "choose" => {
            let w = words(rest)?;
            Ok(Cmd::Choose(number(&w, "n")?.ok_or("choose needs n: the row's number, from 1")?))
        }
        "shot" => Ok(Cmd::Shot(need(text()?, "a path")?.trim().to_string())),
        other => Err(format!("unknown command {other}")),
    }
}

// ---------------------------------------------------------------------------------------
// What the game shows, as text.
// ---------------------------------------------------------------------------------------

fn clock(second: u32) -> String {
    format!("{:02}:{:02}", second / 3600, second % 3600 / 60)
}

/// The name of the place the player is in: their room's, else the town's.
fn here_name(g: &Game) -> String {
    let world = g.sim.world();
    g.room_place().map_or_else(|| world.name.clone(), |p| world.place(p).name.clone())
}

fn person_row(g: &Game, who: PersonId) -> String {
    let world = g.sim.world();
    let body = &g.sim.bodies()[who.index()];
    let at = g.tile_of(who);
    let row = Row::new("person").kv("id", who.0);
    let row = if g.known.recognised(who) { row.kv("name", &world.person(who).name) } else { row.kv("desc", g.known.describe(world, who)) };
    row.kv("x", at.x)
        .kv("y", at.y)
        .kv("dist", at.steps_to(g.player_tile()))
        .kv("activity", format!("{:?}", body.activity).to_lowercase())
        .kv("action", crate::figures::action_of(g, who, body.moving && g.room.is_none()).name())
        .kv("expression", format!("{:?}", g.sim.tension(who).expression()).to_lowercase())
        .done()
}

/// One `person` line for each person the player can see, then one `thing` line for each
/// thing in sight (with the living world on).
pub(crate) fn look(g: &Game) -> Vec<String> {
    let mut out = Vec::new();
    for i in 0..g.player.0 {
        let who = PersonId(i);
        if g.with_player(who) {
            out.push(person_row(g, who));
        }
    }
    // The beasts of the wild near enough to see, with what each does.
    if g.room.is_none() {
        for (i, b) in g.beasts.iter().enumerate() {
            let pose = crate::beasts::pose_of(g, i);
            let dist = b.at.steps_to(g.player_tile());
            if (b.alive || pose == crate::beasts::BeastPose::Dead) && dist <= 12 {
                out.push(Row::new("beast").kv("id", i).kv("kind", if b.beast == overmind::Beast::Boar { "boar" } else { "squirrel" }).kv("x", b.at.x).kv("y", b.at.y).kv("dist", dist).kv("action", pose.name()).done());
            }
        }
    }
    let Some(living) = g.life.living() else { return out };
    let things = &living.things;
    let stand = Stand { who: g.player, place: g.room_place(), tile: g.player_tile() };
    for (id, _) in handle::visible(things, &stand, &[]) {
        let Some(t) = things.get(id) else { continue };
        let at = match things.root(id) {
            At::Room(_, p) | At::Tile(p) => p,
            At::Held(w) if w == g.player => g.player_tile(),
            At::Held(w) if w.index() < g.sim.bodies().len() => g.tile_of(w),
            _ => continue,
        };
        let mut row = Row::new("thing").kv("id", id.0).kv("kind", t.kind.name()).kv("qty", t.qty).kv("x", at.x).kv("y", at.y);
        // Inside a building a thing's x and y are room tiles, the same the room is drawn in.
        if let At::Room(pl, _) = things.root(id) {
            row = row.kv("room", &g.sim.world().place(pl).name);
        }
        match t.at {
            At::On(s) => row = row.kv("on", s.0),
            At::In(s) => row = row.kv("in", s.0),
            At::Held(w) => row = row.kv("held", w.0),
            _ => {}
        }
        out.push(row.done());
    }
    out
}

fn chat_row(minute: u16, who: &str, text: &str, src: &str) -> String {
    Row::new("line").kv("t", clock(u32::from(minute) * 60)).kv("who", who).kv("text", text).kv("src", src).done()
}

/// A line of the record, as `line` text, with the words as they were said.
fn record_row(g: &Game, l: &Line) -> String {
    let who = l.speaker.map_or_else(String::new, |p| chat::speaker(g, p));
    let src = match l.source {
        Source::Heard => "heard",
        Source::Said => "said",
        Source::Read => "read",
        Source::Saw => "saw",
        Source::TooFar => "toofar",
        Source::Hint => "hint",
    };
    let text = if l.source == Source::TooFar { "(too far to hear)" } else { l.text.as_str() };
    Row::new("line").kv("t", clock(l.second)).kv("who", who).kv("text", text).kv("src", src).done()
}

/// The organic records the player perceived, oldest first, each as a `speech` line. Own lines
/// are the words as sent; another's are the words as heard, from whom the player took them and
/// to whom. Never the original words, never a person's internal id: the research view has those.
fn perceived_speech(g: &Game) -> Vec<String> {
    let player = g.player;
    let chat = g.life.chat();
    let mut out = Vec::new();
    for em in chat.emissions() {
        let heard = if em.speaker == player { None } else { chat.heard_log().iter().rev().find(|h| h.speech == em.id && h.listener == player) };
        // The projection decides what the player perceived: nothing, when they heard none of it.
        if bubbles::project(player, em, heard, false).line.is_none() {
            continue;
        }
        let (from, text, to) = match heard {
            Some(h) => (perceived_speaker(g, &h.perceived_speaker), h.perceived_surface.clone(), perceived_address(&h.perceived_address)),
            None => (chat::speaker(g, player), em.surface.clone(), sent_to(em.target)),
        };
        out.push(
            Row::new("speech")
                .kv("id", em.id.0)
                .kv("at", clock((em.at.0 % GameTime::DAY) as u32))
                .kv("from", from)
                .kv("to", to)
                .kv("volume", format!("{:?}", em.volume).to_lowercase())
                .kv("text", text)
                .done(),
        );
    }
    out
}

/// Who the player took the speaker of a heard line to be: a known name, a description, or no one seen.
fn perceived_speaker(g: &Game, who: &PerceivedSpeaker) -> String {
    match who {
        PerceivedSpeaker::Known(p) => chat::speaker(g, *p),
        PerceivedSpeaker::Seen(description) => description.clone(),
        PerceivedSpeaker::Unseen => "someone unseen".to_string(),
    }
}

/// Whom the player took a heard line to be for.
fn perceived_address(a: &PerceivedAddress) -> &'static str {
    match a {
        PerceivedAddress::ToMe => "me",
        PerceivedAddress::ToOther(_) => "other",
        PerceivedAddress::Open => "open",
        PerceivedAddress::Unknown => "unknown",
    }
}

/// Whom the player's own line was for, as sent. A line said to oneself has no listener to name.
fn sent_to(t: SpeechTarget) -> &'static str {
    match t {
        SpeechTarget::Person(_) => "other",
        SpeechTarget::Open | SpeechTarget::Group(_) => "open",
        SpeechTarget::SelfTalk => "unknown",
    }
}

/// One `bubble` line for each bubble standing over a head: the perceived speaker, and the kind.
fn bubble_rows(g: &Game) -> Vec<String> {
    g.hearing
        .speech
        .bubbles
        .iter()
        .map(|b| {
            let kind = match (&b.mark, b.whisper) {
                (_, true) => "whisper",
                (Mark::Words(_), false) => "text",
                (Mark::Talking, false) => "marker",
            };
            Row::new("bubble").kv("id", b.id.0).kv("over", chat::speaker(g, b.who)).kv("kind", kind).done()
        })
        .collect()
}

/// The research view of organic speech: every record with its speaker, target and place, and
/// every delivery to a listener, clarity included. Only with `--research`.
fn research_rows(g: &Game) -> Vec<String> {
    let chat = g.life.chat();
    let mut out = Vec::new();
    for em in chat.emissions() {
        let mut row = Row::new("emit")
            .kv("id", em.id.0)
            .kv("speaker", em.speaker.0)
            .kv("target", format!("{:?}", em.target))
            .kv("place", format!("{},{}", em.place.tile.x, em.place.tile.y));
        if let Some(room) = em.place.room {
            row = row.kv("room", format!("{room:?}"));
        }
        out.push(row.kv("text", &em.surface).done());
    }
    for h in chat.heard_log() {
        out.push(Row::new("delivery").kv("id", h.speech.0).kv("listener", h.listener.0).kv("clarity", h.clarity.0).done());
    }
    out
}

/// The organic lines of `state`: the last few records the player perceived, the bubbles standing,
/// and, with `--research`, every record. Nothing at all in the old mode.
fn speech_view(g: &Game) -> Vec<String> {
    if g.life.speech_mode() != SpeechMode::Organic {
        return Vec::new();
    }
    let perceived = perceived_speech(g);
    let mut out = perceived[perceived.len().saturating_sub(STATE_LINES)..].to_vec();
    out.extend(bubble_rows(g));
    if g.research.is_some() {
        out.extend(research_rows(g));
    }
    out
}

/// The last `n` player-view `speech` lines, oldest first. `err` in the old mode.
fn speech_reply(g: &Game, n: u32) -> Result<Vec<String>, String> {
    if g.life.speech_mode() != SpeechMode::Organic {
        return Err("speech is off; start with --speech organic".to_string());
    }
    let lines = perceived_speech(g);
    Ok(lines[lines.len().saturating_sub(n as usize)..].to_vec())
}

/// The card of what is in the ring, as one line.
fn card_row(g: &Game) -> String {
    let c = card::model(g);
    let offers: Vec<String> = c.offers.iter().map(|(k, w)| format!("{k} {w}")).collect();
    Row::new("card").kv("title", &c.title).kv("offers", offers.join("|")).kv("text", c.lines.join(" | ")).done()
}

/// Everything the player is shown, as structured text, in the order of the protocol.
/// The commands, one per line, for an agent that does not remember the protocol.
pub(crate) fn help() -> Vec<String> {
    [
        "help                       this list",
        "ping                       pong",
        "state                      time, player, focus, people and things in view, the chat lines",
        "look                       only the people and things in view",
        "inventory | inv            what the player carries (items, things in hand, coins, purse)",
        "walk n|s|e|w [tiles=N]     walk; reports moved or blocked",
        "goto PLACE|KIND|X,Y        walk a planned path (inn, workshop, store, farm, square, well, shrine, home)",
        "requests  the book's requests page, as `request n=N text=\"...\"`",
        "journal   the journal page, newest first, as `entry n=N text=\"...\"`",
        "face DIR | act | examine   face, act on the nearest target, list what lies on the tables ahead",
        "act NAME                   do an action of the object in reach: look, fell, open, close, sleep, sit, drink, warm, put, take (state lists them as `action`)",
        "grant axe                  put an axe in the player's hands (a probe aid, to try felling)",
        "close                      press Escape until the world has the keys again (max 4)",
        "key NAME [frames=N]        press a key",
        "type TEXT | say TEXT       type into the chat line, or type and send (/w /to /c /s work)",
        "call TEXT                  say it loudly",
        "whisper NAME TEXT         whisper to a person near (a name in quotes if it has spaces)",
        "wait minutes=N | frames=N | reply secs=N",
        "step frames=N              advance frames (no-window mode)",
        "research ID                the research model of a person (needs --research)",
        "speech [n=N]               the last N organic lines the player perceived (needs --speech organic)",
        "hover tile=X,Y | at=PX,PY  point at a tile (its middle) or a screen pixel; says what is under it",
        "click tile=X,Y | at=PX,PY  a left click there; says the walk or the act it began",
        "rclick tile=X,Y | at=PX,PY a right click; opens the thing's menu and lists its rows",
        "drag item=NAME to=figure|world  carries an item of the book's open page (things or gear) to the figure on the card or the world",
        "choose N                   chooses row N of the open menu (rows count from 1)",
        "shot PATH                  a picture, only when the look matters",
        "quit                       close the game",
    ]
    .iter()
    .map(|l| format!("help {l}"))
    .collect()
}

/// The player's money, from `Life::coins`: the ledger's account when the living world is on (one
/// purse, packet 3S10), else the holdings. `purse` below is the same number read from the ledger.
fn coins_of(g: &Game) -> u32 {
    g.life.coins(&g.soc, g.player)
}

/// What the player carries: the old holdings, the town's things in hand, and the money.
pub(crate) fn inventory(g: &Game) -> Vec<String> {
    let me = g.player.index();
    let mut out = Vec::new();
    for (item, n) in g.soc.goods[me].items() {
        out.push(Row::new("item").kv("kind", item.name()).kv("qty", n).done());
    }
    if let Some(l) = g.life.living() {
        for id in l.things.held_by(g.player) {
            if let Some(t) = l.things.get(id) {
                out.push(Row::new("held").kv("id", id.0).kv("kind", t.kind.name()).kv("qty", t.qty).kv("owner", format!("{:?}", t.owner)).done());
            }
        }
    }
    let mut purse = Row::new("coins").kv("coins", coins_of(g));
    if let Some(l) = g.life.living() {
        purse = purse.kv("purse", l.ledger.coins(town::ledger::Account::Person(g.player)));
    }
    out.push(purse.done());
    out
}

pub(crate) fn state(g: &Game) -> Vec<String> {
    let now = g.sim.now();
    let mut out = vec![Row::new("time").kv("day", status::day_number(g, now.day())).kv("clock", clock((now.0 % GameTime::DAY) as u32)).kv("frame", g.age).done()];
    let at = g.player_tile();
    let me = g.player.index();
    let mut row = Row::new("player")
        .kv("x", at.x)
        .kv("y", at.y)
        .kv("place", here_name(g))
        .kv("inside", u8::from(g.room.is_some()))
        .kv("facing", facing(g.facing).word())
        .kv("action", crate::figures::action_of(g, g.player, g.walked > 0).name())
        .kv("carrying", if crate::figures::carrying_of(g, g.player) { "yes" } else { "no" })
        .kv("health", status::health_word(g.soc.health[me].min(100)))
        .kv("coins", coins_of(g));
    // With the living world on, what the town's ledger holds for the player (trade in the chat moves these).
    if let Some(l) = g.life.living() {
        row = row.kv("purse", l.ledger.coins(town::ledger::Account::Person(g.player)));
    }
    out.push(row.done());
    let part = match g.focus.holder() {
        Holder::World | Holder::Window => "world",
        Holder::Book => "book",
        Holder::Chat => "chat",
        Holder::Composer if say::typing(g) => "line",
        Holder::Composer => "chat",
    };
    out.push(Row::new("focus").kv("part", part).done());
    out.push(hover_line(g));
    out.extend(menu_lines(g));
    out.extend(crate::objects::probe_lines(g));
    out.extend(crate::board_screen::probe_lines(g));
    out.extend(g.task_probe());
    out.extend(trade_lines(g));
    if let Some(l) = g.life.living() {
        out.push(Row::new("terrain").kv("rev", l.terrain.rev()).done());
        for p in g.life.projects().list() {
            out.push(
                Row::new("project")
                    .kv("id", p.id.0)
                    .kv("kind", format!("{:?}", p.kind).split(|c: char| !c.is_alphanumeric()).next().unwrap_or("").to_lowercase())
                    .kv("state", format!("{:?}", p.state))
                    .kv("tiles", format!("{}/{}", p.done, p.plan.len()))
                    .kv("day", p.since_day)
                    .done(),
            );
        }
    }
    out.extend(look(g));
    let c = chat::model(g);
    let lines = &c.opened().lines;
    for l in &lines[lines.len().saturating_sub(STATE_LINES)..] {
        out.push(chat_row(l.minute, &l.speaker, &l.text, &format!("{:?}", l.source).to_lowercase()));
    }
    out.extend(speech_view(g));
    if let Some((text, _)) = &g.toast {
        out.push(Row::new("toast").kv("text", text).done());
    }
    out.push(card_row(g));
    out.push(Row::new("audible").kv("music", if g.audible.music { "on" } else { "off" }).kv("effects", if g.audible.effects { "on" } else { "off" }).kv("volume", g.audible.volume).done());
    if g.say.on {
        let text = g.say.editor.text();
        let cursor = text[..g.say.editor.cursor().min(text.len())].chars().count();
        out.push(Row::new("input").kv("text", text).kv("cursor", cursor).done());
    }
    out
}

fn facing(f: Facing) -> Dir {
    match f {
        Facing::Up => Dir::N,
        Facing::Down => Dir::S,
        Facing::Left => Dir::W,
        Facing::Right => Dir::E,
    }
}

/// What a command left behind, to be reported: lines that came in, the toast and the card.
struct Baseline {
    lines: usize,
    toast: Option<(String, u64)>,
}

fn baseline(g: &Game) -> Baseline {
    Baseline { lines: g.lines.today().len(), toast: g.toast.clone() }
}

fn report(g: &Game, b: &Baseline) -> Vec<String> {
    let mut out = Vec::new();
    if let Some((text, _)) = g.toast.as_ref().filter(|t| b.toast.as_ref() != Some(t)) {
        out.push(Row::new("toast").kv("text", text).done());
    }
    let today = g.lines.today();
    for l in &today[b.lines.min(today.len())..] {
        out.push(record_row(g, l));
    }
    if g.offer.is_some() || g.conv.is_some() {
        out.push(card_row(g));
    }
    out
}

/// The research model of a person, as lines.
fn research(g: &Game, id: u32) -> Result<Vec<String>, String> {
    use crate::side::research as r;
    if g.research.is_none() {
        return Err("research is off; start with --research".to_string());
    }
    if id as usize >= g.sim.bodies().len() {
        return Err(format!("no person {id}"));
    }
    let who = PersonId(id);
    let mut out = vec![Row::new("research").kv("id", id).kv("name", r::name_of(g, who)).done()];
    if let Some(a) = r::affect_view(g, who) {
        out.push(Row::new("affect").kv("expression", &a.expression).done());
        for b in &a.axes {
            out.push(Row::new("axis").kv("label", &b.label).kv("value", b.value).done());
        }
        for (n, p) in &a.channels {
            out.push(Row::new("channel").kv("name", n).kv("percent", p).done());
        }
    }
    if let Some(m) = r::mind_view(g, who) {
        out.push(Row::new("mind").kv("version", &m.version).kv("decision", &m.decision).kv("pending", m.pending).kv("updates", m.updates).kv("credited", m.credited).done());
        for b in &m.modules {
            out.push(Row::new("module").kv("label", &b.label).kv("value", b.value).done());
        }
        for (u, c) in &m.units {
            out.push(Row::new("unit").kv("name", u).kv("value", c).done());
        }
    }
    let (ledger, projects) = r::town_view(g);
    if let Some(l) = ledger {
        out.push(Row::new("ledger").kv("text", l).done());
    }
    for p in projects {
        out.push(Row::new("project").kv("text", p).done());
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------
// Walking.
// ---------------------------------------------------------------------------------------

/// The walk keys, in the order of `Game::held`.
const WALK: [Key; 4] = [Key::WalkUp, Key::WalkDown, Key::WalkLeft, Key::WalkRight];

/// Presses and releases walk keys until the held ones are `want`.
fn hold(g: &mut Game, down: &mut [bool; 4], want: [bool; 4]) {
    for i in 0..4 {
        if down[i] != want[i] {
            g.key(WALK[i], want[i]);
            down[i] = want[i];
        }
    }
}

/// Lets the world have the keys, with no list of offers open: what a walk needs.
fn prepare(g: &mut Game) -> Result<(), String> {
    if g.offer.is_some() {
        g.key(Key::Cancel, true);
        g.key(Key::Cancel, false);
    }
    if g.busy() {
        return Err("busy: a talk or a window has the keys (send `close`)".to_string());
    }
    g.say.line = false;
    g.focus.give(Holder::World);
    Ok(())
}

/// The tiles of the space the player walks in: the room they are in, else the map.
struct Space<'a> {
    g: &'a Game,
    w: i32,
    h: i32,
}

impl<'a> Space<'a> {
    fn of(g: &'a Game) -> Space<'a> {
        match &g.room {
            Some(r) => Space { g, w: r.w, h: r.h },
            None => Space { g, w: g.sim.world().map.size(), h: g.sim.world().map.size() },
        }
    }

    fn inside(&self, p: Pos) -> bool {
        (0..self.w).contains(&p.x) && (0..self.h).contains(&p.y)
    }

    /// True for a tile the player's feet may stand on, as `Game::blocked` has it.
    fn passable(&self, p: Pos) -> bool {
        if !self.inside(p) {
            return false;
        }
        self.g.standable(p)
    }
}

const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// The shortest path of passable tiles from `from` to the nearest tile `goal` accepts,
/// leaving `from` out. Breadth first, directions in a fixed order: the same map gives the
/// same path.
fn bfs(sp: &Space, from: Pos, goal: &dyn Fn(Pos) -> bool) -> Option<Vec<Pos>> {
    if goal(from) {
        return Some(Vec::new());
    }
    if !sp.inside(from) {
        return None;
    }
    let idx = |p: Pos| (p.y * sp.w + p.x) as usize;
    let mut prev = vec![-2i32; (sp.w * sp.h) as usize];
    prev[idx(from)] = -1;
    let mut queue = VecDeque::from([from]);
    while let Some(cur) = queue.pop_front() {
        for (dx, dy) in DIRS {
            let next = Pos::new(cur.x + dx, cur.y + dy);
            if !sp.passable(next) || prev[idx(next)] != -2 {
                continue;
            }
            prev[idx(next)] = idx(cur) as i32;
            if goal(next) {
                let mut path = vec![next];
                let mut at = idx(next);
                while prev[at] != idx(from) as i32 {
                    at = prev[at] as usize;
                    path.push(Pos::new(at as i32 % sp.w, at as i32 / sp.w));
                }
                path.reverse();
                return Some(path);
            }
            queue.push_back(next);
        }
    }
    None
}

// ---------------------------------------------------------------------------------------
// Jobs: what takes frames.
// ---------------------------------------------------------------------------------------

/// A command that takes some frames. The frame loop calls `drive` once a frame, before the
/// game's step; it sets the keys for the next step and says when it is done.
trait Job {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>>;

    /// The client went away: let go of what was pressed.
    fn cancel(&mut self, g: &mut Game) {
        hold(g, &mut [true; 4], [false; 4]);
    }
}

fn blocked(g: &Game) -> Vec<String> {
    let at = g.player_tile();
    // The protocol's words are `blocked at x= y=`: `at` is a word, not a key.
    let mut out = vec![format!("blocked at x={} y={}", at.x, at.y)];
    if let Some((text, _)) = &g.toast {
        out.push(Row::new("toast").kv("text", text).done());
    }
    out
}

/// `walk`: holds a walk key until the player has gone `tiles` tiles or cannot go on.
struct Walk {
    dir: Dir,
    tiles: u32,
    from: (i32, i32),
    room: Option<PlaceId>,
    down: [bool; 4],
    last: (i32, i32),
    still: u32,
    frames: u32,
    begun: bool,
    /// The most pixels covered while still in the space the walk began in.
    seen: i32,
}

impl Walk {
    fn new(dir: Dir, tiles: u32) -> Walk {
        Walk { dir, tiles, from: (0, 0), room: None, down: [false; 4], last: (0, 0), still: 0, frames: 0, begun: false, seen: 0 }
    }

    fn covered(&self, g: &Game) -> i32 {
        match self.dir {
            Dir::N => self.from.1 - g.y,
            Dir::S => g.y - self.from.1,
            Dir::W => self.from.0 - g.x,
            Dir::E => g.x - self.from.0,
        }
        .max(0)
    }

    /// The tiles the walk has moved from its start tile to the tile of `at`, in its direction.
    fn tiles_to(&self, g: &Game, at: (i32, i32)) -> u32 {
        let (from, to) = (g.tile_at(self.from.0, self.from.1), g.tile_at(at.0, at.1));
        match self.dir {
            Dir::N => from.y - to.y,
            Dir::S => to.y - from.y,
            Dir::W => from.x - to.x,
            Dir::E => to.x - from.x,
        }
        .max(0) as u32
    }

    fn stop(&mut self, g: &mut Game) {
        hold(g, &mut self.down, [false; 4]);
    }
}

impl Job for Walk {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>> {
        if !self.begun {
            self.begun = true;
            if let Err(e) = prepare(g) {
                return Some(vec![format!("err {e}")]);
            }
            (self.from, self.last, self.room) = ((g.x, g.y), (g.x, g.y), g.room_place());
            let mut want = [false; 4];
            want[WALK.iter().position(|&k| k == self.dir.key()).unwrap_or(0)] = true;
            hold(g, &mut self.down, want);
            return None;
        }
        let at = g.player_tile();
        if g.room_place() != self.room {
            self.stop(g);
            // A door jumps the player to the room's pixels, and the step onto the door is not in the
            // pixels seen: the tiles walked are those from the start to the last tile seen, and the door's.
            let tiles = (self.tiles_to(g, self.last) + 1).min(self.tiles);
            let place = Row::new("moved").kv("tiles", tiles).kv("x", at.x).kv("y", at.y).kv("place", here_name(g)).done();
            return Some(vec![place]);
        }
        self.seen = self.covered(g);
        let tiles = (self.seen / g.tile) as u32;
        if self.seen >= self.tiles as i32 * g.tile {
            self.stop(g);
            return Some(vec![format!("moved tiles={} x={} y={}", self.tiles, at.x, at.y)]);
        }
        self.still = if (g.x, g.y) == self.last { self.still + 1 } else { 0 };
        self.last = (g.x, g.y);
        self.frames += 1;
        if self.still >= 6 || self.frames > self.tiles * 40 + 120 {
            self.stop(g);
            let mut out = blocked(g);
            if tiles > 0 {
                out[0].push_str(&format!(" moved={tiles}"));
            }
            return Some(out);
        }
        None
    }
}

/// What `goto` is for.
enum Goal {
    /// A tile of the space the player was in when asked.
    Tile(Pos, bool),
    /// Any of these places, the nearest by path.
    Places(Vec<PlaceId>),
}

/// The tile in front of a place's door for a building, else its entry.
fn stand_for(g: &Game, id: PlaceId) -> Pos {
    let p = g.sim.world().place(id);
    if p.indoor { Pos::new(p.entry.x, p.entry.y + 1) } else { p.entry }
}

/// The places a name or a kind word stands for.
fn places_named(g: &Game, q: &str) -> Vec<PlaceId> {
    let q = q.trim().trim_matches('"').to_ascii_lowercase();
    let world = g.sim.world();
    let named = |exact: bool| -> Vec<PlaceId> {
        world.places.iter().filter(|p| if exact { p.name.to_ascii_lowercase() == q } else { p.name.to_ascii_lowercase().contains(&q) }).map(|p| p.id).collect()
    };
    let kind = match q.as_str() {
        "inn" | "tavern" => Some(PlaceKind::Tavern),
        "workshop" => Some(PlaceKind::Workshop),
        "store" | "shop" => Some(PlaceKind::Store),
        "farm" => Some(PlaceKind::Farm),
        "square" => Some(PlaceKind::Square),
        "well" => Some(PlaceKind::Well),
        "shrine" => Some(PlaceKind::Shrine),
        "home" | "house" => Some(PlaceKind::Home),
        _ => None,
    };
    let exact = named(true);
    if !exact.is_empty() {
        return exact;
    }
    if let Some(k) = kind {
        return world.places.iter().filter(|p| p.kind == k).map(|p| p.id).collect();
    }
    if q.is_empty() { Vec::new() } else { named(false) }
}

#[derive(PartialEq, Eq)]
enum Steer {
    Arrived,
    Moving,
    NoPath,
}

/// `goto`: plans a path with the walk keys' rules and walks it frame by frame.
struct Goto {
    goal: Goal,
    path: Vec<Pos>,
    down: [bool; 4],
    last: (i32, i32),
    still: u32,
    frames: u32,
    tap: u32,
    enter: u32,
    entering: bool,
    begun: bool,
}

impl Goto {
    fn new(goal: Goal) -> Goto {
        Goto { goal, path: Vec::new(), down: [false; 4], last: (0, 0), still: 0, frames: 0, tap: 0, enter: 0, entering: false, begun: false }
    }

    fn release(&mut self, g: &mut Game) {
        hold(g, &mut self.down, [false; 4]);
    }

    fn fail(&mut self, g: &mut Game) -> Option<Vec<String>> {
        self.release(g);
        Some(blocked(g))
    }

    fn arrived(&mut self, g: &mut Game, place: Option<PlaceId>) -> Option<Vec<String>> {
        self.release(g);
        let at = g.player_tile();
        let name = place.map_or_else(|| here_name(g), |p| g.sim.world().place(p).name.clone());
        Some(vec![Row::new("arrived").kv("x", at.x).kv("y", at.y).kv("place", name).done()])
    }

    /// One frame of walking toward the nearest tile `goal` accepts, then to the middle of it.
    fn steer(&mut self, g: &mut Game, goal: &dyn Fn(Pos) -> bool) -> Steer {
        let here = g.player_tile();
        let dead = g.walk_speed();
        let sp = Space::of(g);
        let on_goal = goal(here);
        let target = if on_goal {
            here
        } else {
            while self.path.first() == Some(&here) {
                self.path.remove(0);
            }
            if self.path.first().is_none_or(|p| p.steps_to(here) != 1) {
                match bfs(&sp, here, goal) {
                    Some(p) => self.path = p,
                    None => return Steer::NoPath,
                }
            }
            self.path.first().copied().unwrap_or(here)
        };
        let dx = target.x * g.tile + g.tile / 2 - g.x;
        let dy = target.y * g.tile + g.tile * 3 / 4 - g.y;
        let want = if on_goal { [false, false, dx < -dead, dx > dead] } else { [dy < -dead, dy > dead, dx < -dead, dx > dead] };
        hold(g, &mut self.down, want);
        if on_goal && !want.iter().any(|&w| w) { Steer::Arrived } else { Steer::Moving }
    }
}

impl Job for Goto {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>> {
        if !self.begun {
            self.begun = true;
            if let Err(e) = prepare(g) {
                return Some(vec![format!("err {e}")]);
            }
            self.last = (g.x, g.y);
        }
        self.frames += 1;
        if self.frames > GOTO_FRAMES {
            return self.fail(g);
        }
        if self.down.iter().any(|&d| d) {
            self.still = if (g.x, g.y) == self.last { self.still + 1 } else { 0 };
            if self.still >= STUCK {
                return self.fail(g);
            }
        }
        self.last = (g.x, g.y);
        let here = g.player_tile();
        match &self.goal {
            Goal::Tile(t, in_room) => {
                let t = *t;
                if *in_room != g.room.is_some() {
                    return self.fail(g);
                }
                match self.steer(g, &|p| p == t) {
                    Steer::Arrived => self.arrived(g, None),
                    Steer::NoPath => self.fail(g),
                    Steer::Moving => None,
                }
            }
            Goal::Places(places) => {
                let places = places.clone();
                if let Some(room) = g.room_place() {
                    if places.contains(&room) {
                        return self.arrived(g, Some(room));
                    }
                    // In another building: out through its door first.
                    let door = g.room.as_ref().map(|r| r.door_tile()).unwrap_or(here);
                    if here != door || self.down.iter().any(|&d| d) {
                        return match self.steer(g, &|p| p == door) {
                            Steer::NoPath => self.fail(g),
                            _ => None,
                        };
                    }
                    // At the door: Act opens the list of offers and Act again takes the first, Leave.
                    match self.tap {
                        0 | 2 => g.key(Key::Act, true),
                        1 | 3 => g.key(Key::Act, false),
                        _ => {}
                    }
                    self.tap += 1;
                    return if self.tap > 12 { self.fail(g) } else { None };
                }
                self.tap = 0;
                if self.entering {
                    return self.go_in(g, &places);
                }
                let spots: Vec<Pos> = places.iter().map(|&p| stand_for(g, p)).collect();
                match self.steer(g, &|p| spots.contains(&p)) {
                    Steer::NoPath => self.fail(g),
                    Steer::Moving => None,
                    Steer::Arrived => {
                        let id = places.iter().copied().find(|&p| stand_for(g, p) == here);
                        let door = id.is_some_and(|p| g.sim.world().place(p).indoor && crate::room::hours(g, p).is_some());
                        if door {
                            self.entering = true;
                            self.go_in(g, &places)
                        } else {
                            self.arrived(g, id)
                        }
                    }
                }
            }
        }
    }
}

impl Goto {
    /// Walks up into the door in front of the player until the room opens, or gives up.
    fn go_in(&mut self, g: &mut Game, places: &[PlaceId]) -> Option<Vec<String>> {
        if let Some(room) = g.room_place() {
            return self.arrived(g, Some(room).filter(|r| places.contains(r)).or(Some(room)));
        }
        self.enter += 1;
        if self.enter > 80 {
            return self.fail(g);
        }
        hold(g, &mut self.down, [true, false, false, false]);
        None
    }
}

/// `wait`, `step` and a pause of a key: counts frames.
struct Frames {
    left: u32,
    base: Option<Baseline>,
    head: &'static str,
    n: u32,
}

impl Job for Frames {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>> {
        let base = self.base.get_or_insert_with(|| baseline(g));
        if self.left > 0 {
            self.left -= 1;
            return None;
        }
        let mut out = vec![Row::new(self.head).kv("frames", self.n).done()];
        out.extend(report(g, base).into_iter().filter(|l| !l.starts_with("card")));
        Some(out)
    }
}

/// `wait minutes=N`: until the game's clock has moved on that many minutes.
struct Minutes {
    until: Option<(u64, u64)>,
    minutes: u32,
    frames: u32,
    base: Option<Baseline>,
}

impl Job for Minutes {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>> {
        let now = g.sim.now().0;
        let base = self.base.get_or_insert_with(|| baseline(g));
        let (from, until) = *self.until.get_or_insert((now, now + u64::from(self.minutes) * GameTime::MINUTE));
        // A talk or a window stops the world: do not wait for a clock that cannot move.
        let cap = self.minutes * 60 * 4 + 600;
        if now >= until || self.frames > cap {
            let passed = (now - from) / GameTime::MINUTE;
            let mut out = vec![Row::new("waited").kv("minutes", passed).kv("frames", self.frames).done()];
            out.extend(report(g, base).into_iter().filter(|l| !l.starts_with("card")));
            return Some(out);
        }
        self.frames += 1;
        None
    }
}

/// `wait reply secs=N`: until a line from someone else is heard, or N game seconds pass.
struct Reply {
    secs: u32,
    from: Option<(u64, usize)>,
    frames: u32,
}

impl Job for Reply {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>> {
        let now = g.sim.now().0;
        let (start, seen) = *self.from.get_or_insert((now, g.lines.today().len()));
        let today = g.lines.today();
        let fresh = &today[seen.min(today.len())..];
        let replied = fresh.iter().any(|l| l.source == Source::Heard && l.speaker.is_some_and(|p| p != g.player));
        let timeout = now - start >= u64::from(self.secs) || self.frames > self.secs * 4 + 600;
        if replied || timeout {
            let mut out: Vec<String> = fresh.iter().map(|l| record_row(g, l)).collect();
            if !replied {
                out.insert(0, Row::new("timeout").kv("secs", self.secs).done());
            }
            return Some(out);
        }
        self.frames += 1;
        None
    }
}

/// `act` and `key`: a key pressed, held for some frames, and released.
struct Tap {
    key: Option<Key>,
    hold: u32,
    stage: u32,
    base: Option<Baseline>,
    head: Row,
}

impl Job for Tap {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>> {
        if self.base.is_none() {
            self.base = Some(baseline(g));
            if let Some(k) = self.key {
                // An act is the world's: it takes the keys back from the free line and the
                // book, unless a list of offers or a talk is open and wants them.
                if k == Key::Act && !g.busy() {
                    g.say.line = false;
                    g.focus.give(Holder::World);
                }
                g.key(k, true);
            }
            return None;
        }
        self.stage += 1;
        if self.stage == self.hold {
            if let Some(k) = self.key {
                g.key(k, false);
            }
        }
        if self.stage > self.hold {
            let head = std::mem::replace(&mut self.head, Row::new("")).done();
            let mut out = vec![head];
            out.extend(self.base.as_ref().map(|b| report(g, b)).unwrap_or_default());
            return Some(out);
        }
        None
    }

    fn cancel(&mut self, g: &mut Game) {
        if let Some(k) = self.key {
            g.key(k, false);
        }
    }
}

// ---------------------------------------------------------------------------------------
// The machine: commands to replies.
// ---------------------------------------------------------------------------------------

/// What a request came to.
pub(crate) enum Submit {
    /// An answer, at once.
    Reply(Vec<String>),
    /// A job began; drive it a frame at a time.
    Started,
    /// The game is to close.
    Quit,
}

/// The executor: parses a line, answers it or starts a job, and writes the probe's log. It
/// holds no socket, so tests run it on a `Game` directly.
pub(crate) struct Machine {
    job: Option<Box<dyn Job>>,
    log: Option<std::fs::File>,
    /// The palette setting a `shot` uses.
    palette: usize,
}

impl Machine {
    pub(crate) fn new(palette: usize, log: Option<&str>) -> std::io::Result<Machine> {
        let log = log.map(|p| std::fs::OpenOptions::new().create(true).append(true).open(p)).transpose()?;
        Ok(Machine { job: None, log, palette })
    }

    /// True while a job is running.
    pub(crate) fn busy(&self) -> bool {
        self.job.is_some()
    }

    fn note(&mut self, g: &Game, line: &str) {
        if let Some(f) = self.log.as_mut() {
            let _ = writeln!(f, "frame={} {}", g.age, line.trim_end());
            let _ = f.flush();
        }
    }

    /// Takes one request line.
    pub(crate) fn submit(&mut self, g: &mut Game, line: &str) -> Submit {
        let cmd = match parse(line) {
            Ok(c) => c,
            Err(e) => return Submit::Reply(vec![format!("err {e}")]),
        };
        if self.job.is_some() {
            return Submit::Reply(vec!["err busy: a command is still running".to_string()]);
        }
        if !matches!(cmd, Cmd::Ping | Cmd::Help | Cmd::State | Cmd::Look | Cmd::Inventory | Cmd::Research(_) | Cmd::Speech(_) | Cmd::Shot(_)) {
            self.note(g, line);
        }
        let one = |s: &str| Submit::Reply(vec![s.to_string()]);
        let err = |s: &str| Submit::Reply(vec![format!("err {s}")]);
        let job = |m: &mut Machine, j: Box<dyn Job>| {
            m.job = Some(j);
            Submit::Started
        };
        match cmd {
            Cmd::Ping => one("pong"),
            Cmd::State => Submit::Reply(state(g)),
            Cmd::Look => Submit::Reply(look(g)),
            Cmd::Help => Submit::Reply(help()),
            Cmd::Inventory => Submit::Reply(inventory(g)),
            Cmd::Quit => Submit::Quit,
            Cmd::Research(id) => research(g, id).map_or_else(|e| err(&e), Submit::Reply),
            Cmd::Speech(n) => speech_reply(g, n).map_or_else(|e| err(&e), Submit::Reply),
            Cmd::Hover(p) => hover_cmd(g, p).map_or_else(|e| err(&e), |l| one(&l)),
            Cmd::Click(p) => click_cmd(g, p).map_or_else(|e| err(&e), |l| one(&l)),
            Cmd::RClick(p) => rclick_cmd(g, p).map_or_else(|e| err(&e), Submit::Reply),
            Cmd::Drag(item, to_figure) => drag_cmd(g, &item, to_figure).map_or_else(|e| err(&e), |l| one(&l)),
            Cmd::Choose(n) => choose_cmd(g, n).map_or_else(|e| err(&e), |l| one(&l)),
            Cmd::Shot(path) => take_shot(g, self.palette, &path).map_or_else(|e| err(&e), |l| Submit::Reply(vec![l])),
            Cmd::Walk(dir, tiles) => job(self, Box::new(Walk::new(dir, tiles))),
            Cmd::Face(dir) => {
                g.facing = dir.facing();
                Submit::Reply(vec![format!("facing dir={}", dir.word())])
            }
            Cmd::Goto(dest) => match goal_of(g, &dest) {
                Ok(goal) => job(self, Box::new(Goto::new(goal))),
                Err(e) => err(&e),
            },
            Cmd::Act => job(self, Box::new(Tap { key: Some(Key::Act), hold: 1, stage: 0, base: None, head: Row::new("acted") })),
            Cmd::Do(word) => match crate::objects::do_named(g, &word) {
                Ok(line) => Submit::Reply(vec![format!("acted {line}"), g.toast.as_ref().map_or_else(String::new, |(t, _)| Row::new("toast").kv("text", t).done())].into_iter().filter(|l| !l.is_empty()).collect()),
                Err(e) => err(&e),
            },
            Cmd::Grant => match crate::objects::grant_axe(g) {
                Ok(()) => one("granted axe"),
                Err(e) => err(&e),
            },
            Cmd::Examine => examine(g),
            Cmd::Journal => Submit::Reply(
                g.journal_entries(crate::side::book::UNWRAPPED).iter().enumerate().map(|(i, e)| {
                    let text: Vec<&str> = e.lines.iter().map(|l| l.0.as_str()).collect();
                    Row::new("entry").kv("n", i + 1).kv("text", &text.join(" ")).done()
                }).collect(),
            ),
            Cmd::Requests => Submit::Reply(
                g.request_entries(crate::side::book::UNWRAPPED).iter().enumerate().map(|(i, e)| {
                    let text: Vec<&str> = e.lines.iter().map(|l| l.0.as_str()).collect();
                    Row::new("request").kv("n", i + 1).kv("text", &text.join(" ")).done()
                }).collect(),
            ),
            Cmd::Close => {
                for _ in 0..4 {
                    if !(g.busy() || g.say.line || g.focus.holder() != Holder::World) {
                        break;
                    }
                    g.key(Key::Cancel, true);
                    g.key(Key::Cancel, false);
                }
                if g.busy() || g.say.line || g.focus.holder() != Holder::World {
                    err("could not close: something still has the keys")
                } else {
                    one("closed focus=world")
                }
            }
            Cmd::Key(name, frames) => {
                let (key, _) = crate::parse_keys(&name).into_iter().next().unwrap_or((None, 1));
                match key {
                    None => job(self, Box::new(Frames { left: frames, base: None, head: "waited", n: frames })),
                    Some(k) => job(self, Box::new(Tap { key: Some(k), hold: frames, stage: 0, base: None, head: Row::new("key").kv("name", &name).kv("frames", frames) })),
                }
            }
            Cmd::Type(text) => match type_into(g, &text, None) {
                Ok(()) => Submit::Reply(vec![Row::new("typed").kv("text", g.say.editor.text()).kv("cursor", g.say.editor.text()[..g.say.editor.cursor()].chars().count()).done()]),
                Err(e) => err(&e),
            },
            Cmd::Say(text) => match check_line(g, &text).and_then(|()| type_into(g, &text, Some(false))) {
                Ok(()) => Submit::Reply(vec![Row::new("said").kv("text", &text).done()]),
                Err(e) => err(&e),
            },
            Cmd::Call(text) => match type_into(g, &text, Some(true)) {
                Ok(()) => Submit::Reply(vec![Row::new("called").kv("text", &text).done()]),
                Err(e) => err(&e),
            },
            Cmd::Whisper(rest) => {
                let Ok(p) = say::slash::parse(&format!("/w {rest}")) else { return err("whisper needs a name and text") };
                let name = p.to.clone().unwrap_or_default();
                if !g.say.on {
                    return err("there is no free line; start with --living on");
                }
                if say::slash::resolve(g, &name).is_none() {
                    return err("Nobody near answers to that.");
                }
                match type_into(g, &format!("/w \"{name}\" {}", p.text), Some(false)) {
                    Ok(()) => Submit::Reply(vec![Row::new("whispered").kv("to", &name).kv("text", &p.text).done()]),
                    Err(e) => err(&e),
                }
            }
            Cmd::WaitMinutes(n) => job(self, Box::new(Minutes { until: None, minutes: n, frames: 0, base: None })),
            Cmd::WaitFrames(n) => job(self, Box::new(Frames { left: n, base: None, head: "waited", n })),
            Cmd::Step(n) => job(self, Box::new(Frames { left: n, base: None, head: "stepped", n })),
            Cmd::WaitReply(secs) => job(self, Box::new(Reply { secs, from: None, frames: 0 })),
        }
    }

    /// One frame of the running job, before the game's step: its answer when it is done.
    pub(crate) fn drive(&mut self, g: &mut Game) -> Option<Vec<String>> {
        let done = self.job.as_mut()?.drive(g);
        if done.is_some() {
            self.job = None;
        }
        done
    }

    /// Drops the running job, letting go of its keys.
    pub(crate) fn cancel(&mut self, g: &mut Game) {
        if let Some(mut j) = self.job.take() {
            j.cancel(g);
        }
    }

    /// Runs a request to its answer, stepping the game as often as it needs: time passes
    /// only inside the command. This is the no-window mode's way of working, which the
    /// socket's loop does a frame at a time (`serve_headless`).
    #[cfg(test)]
    pub(crate) fn run(&mut self, g: &mut Game, line: &str) -> Vec<String> {
        match self.submit(g, line) {
            Submit::Reply(v) => v,
            Submit::Quit => vec!["bye".to_string()],
            Submit::Started => loop {
                if let Some(v) = self.drive(g) {
                    return v;
                }
                g.step();
            },
        }
    }
}

fn goal_of(g: &Game, dest: &Dest) -> Result<Goal, String> {
    match dest {
        Dest::Tile(x, y) => {
            let t = Pos::new(*x, *y);
            if !Space::of(g).passable(t) {
                return Err(format!("{x},{y} is not walkable"));
            }
            Ok(Goal::Tile(t, g.room.is_some()))
        }
        // The tile below the board, from which the player meets it.
        Dest::Place(q) if q.eq_ignore_ascii_case("board") => Ok(Goal::Tile(Pos::new(g.board.at.x, g.board.at.y + 1), g.room.is_some())),
        Dest::Place(q) => {
            let found = places_named(g, q);
            if found.is_empty() {
                return Err(format!("unknown place {}", value(q)));
            }
            Ok(Goal::Places(found))
        }
    }
}

/// Puts text into the free line, giving it the keys. With `send` it ends with Enter, and the
/// run key is held for Enter when it is a call (`Some(true)`), as Shift+Enter is.
/// A line that starts with `/` must parse as the typed line does, and its addressee must be near.
fn check_line(g: &Game, text: &str) -> Result<(), String> {
    if !text.starts_with('/') {
        return Ok(());
    }
    match say::slash::parse(text) {
        Err(say::slash::Bad::Unknown(c)) => Err(format!("unknown command {c}; use /w, /c, /s or /to")),
        Err(say::slash::Bad::Empty) => Err("the command needs words (and a name for /w and /to)".to_string()),
        Ok(p) => match &p.to {
            Some(name) if say::slash::resolve(g, name).is_none() => Err("Nobody near answers to that.".to_string()),
            _ => Ok(()),
        },
    }
}

fn type_into(g: &mut Game, text: &str, send: Option<bool>) -> Result<(), String> {
    if !g.say.on {
        return Err("there is no free line; start with --living on".to_string());
    }
    if composer::talking(g) || g.busy() {
        return Err("busy: a talk or a window has the keys (send `close`)".to_string());
    }
    g.say.line = true;
    g.focus.give(Holder::Composer);
    for c in text.chars() {
        g.typed(c);
    }
    if let Some(call) = send {
        g.set_running(call);
        g.typed('\r');
        g.set_running(false);
    }
    Ok(())
}

/// `examine`: acts on the nearest table, counter or shelf, and lists what is on it.
fn examine(g: &mut Game) -> Submit {
    let err = |s: &str| Submit::Reply(vec![format!("err {s}")]);
    if !g.say.on {
        return err("nothing to examine: the living world is off; start with --living on");
    }
    if g.room.is_none() {
        return err("nothing to examine: not inside a building");
    }
    if g.busy() {
        return err("busy: a talk or a window has the keys (send `close`)");
    }
    let ahead = match facing(g.facing) {
        Dir::N => (0, -1),
        Dir::S => (0, 1),
        Dir::E => (1, 0),
        Dir::W => (-1, 0),
    };
    if !say::examine_ahead(g, ahead) {
        return err("no table, counter or shelf within four tiles ahead");
    }
    let Some((text, _)) = g.toast.clone() else { return err("nothing was said") };
    let mut out = vec![Row::new("examined").kv("text", &text).done()];
    for list in text.split(". ").filter_map(|t| t.strip_prefix("On the ").and_then(|t| t.split_once(": ")).map(|(_, l)| l.trim_end_matches('.'))) {
        for item in list.split(", ") {
            let (kind, qty) = match item.rsplit_once(" x") {
                Some((k, n)) if n.chars().all(|c| c.is_ascii_digit()) && !n.is_empty() => (k, n),
                _ => (item, "1"),
            };
            out.push(Row::new("item").kv("kind", kind).kv("qty", qty).done());
        }
    }
    Submit::Reply(out)
}

/// `shot PATH`: the frame as the shot code writes it.
fn take_shot(g: &mut Game, palette: usize, path: &str) -> Result<String, String> {
    let (w, h) = (g.screen.frame.w.max(64) as usize, g.screen.frame.h.max(64) as usize);
    let mut frame = platform::Frame::new(w, h);
    crate::paint_palette(palette, g, &mut frame);
    crate::draw_frame(&mut frame, g);
    std::fs::write(path, crate::shot::bmp(&frame)).map_err(|e| format!("cannot write {}: {e}", value(path)))?;
    Ok(Row::new("shot").kv("path", path).kv("w", w).kv("h", h).done())
}

// ---------------------------------------------------------------------------------------
// The mouse: hover, click, right click and the menu, as text.
// ---------------------------------------------------------------------------------------

/// The pixel of a point of the screen, in the frame. A tile's pixel is its middle, through the
/// camera the way `to_world` reads a frame pixel back: a frame pixel plus the camera is a world pixel.
fn pixel(g: &Game, p: Point) -> Result<(i32, i32), String> {
    let (x, y, what) = match p {
        Point::Px(x, y) => (x, y, format!("at={x},{y}")),
        Point::Tile(tx, ty) => {
            let (cx, cy) = g.camera();
            (tx * g.tile + g.tile / 2 - cx, ty * g.tile + g.tile / 2 - cy, format!("tile={tx},{ty}"))
        }
    };
    if g.screen.world.contains(x, y) { Ok((x, y)) } else { Err(format!("{what} is not on the screen")) }
}

/// The world tile under a frame pixel of the world, if it is in the world.
fn tile_at(g: &Game, x: i32, y: i32) -> Option<Pos> {
    g.to_world(x, y).map(|(wx, wy)| Pos::new(wx.div_euclid(g.tile), wy.div_euclid(g.tile)))
}

/// The kind word of a goal, as the probe writes it.
fn goal_kind(goal: Spot) -> &'static str {
    match goal {
        Spot::Person(_) => "person",
        Spot::Beast(_) => "beast",
        Spot::Door(_) => "door",
        Spot::Board => "board",
        Spot::Exit => "exit",
        Spot::Thing(_) => "thing",
        Spot::Tile(_) => "tile",
    }
}

/// The name of a goal, as its card gives it (the label of the pointer's mark).
fn goal_name(g: &Game, goal: Spot) -> String {
    hover::under(g, goal).map_or_else(String::new, |(label, _)| label)
}

/// What the pointer is over, as `hover <kind> <name>`, or `hover none`.
fn hover_line(g: &Game) -> String {
    match hover::hovered(g) {
        Some(goal) => format!("hover {} {}", goal_kind(goal), value(&goal_name(g, goal))),
        None => "hover none".to_string(),
    }
}

/// Why a row of the menu cannot be done now: the pointer's own rule.
fn why_not(g: &Game, goal: Spot, act: Act) -> String {
    g.why_not(goal, act).unwrap_or_else(|| "That cannot be done just now.".to_string())
}

/// The open menu, as `menu <kind> <name>` and one `row <n> <label> <ok|dimmed: reason>` a row, from 1.
fn menu_lines(g: &Game) -> Vec<String> {
    let Some(m) = &g.pointer.menu else { return Vec::new() };
    let mut out = vec![format!("menu {} {}", goal_kind(m.goal), value(&goal_name(g, m.goal)))];
    for (i, (act, can)) in m.rows.iter().enumerate() {
        let how = if *can { "ok".to_string() } else { format!("dimmed: {}", why_not(g, m.goal, *act)) };
        out.push(format!("row {} {} {how}", i + 1, value(act.label())));
    }
    out
}

/// The trade window's rows while it is open at its wares or its bid, as `trade n=N label="..."`
/// from 1: the buy and sell rows with their prices (`buy bread (2)  8c`, `sell knife  9c`), or the
/// bid rows of a bargain. Nothing when no trade window is open.
fn trade_lines(g: &Game) -> Vec<String> {
    let trading = g.conv.as_ref().is_some_and(|c| matches!(c.stage, crate::converse::Stage::Wares | crate::converse::Stage::Bid));
    if !trading || windows::state(g) != Some(windows::Win::Trade) {
        return Vec::new();
    }
    g.menu().iter().enumerate().map(|(i, row)| Row::new("trade").kv("n", i + 1).kv("label", &row.label).done()).collect()
}

/// What a left click on a goal does on arrival, as the pointer does it with no act chosen: the
/// list of offers, else a chat, else a look at a thing, else nothing.
fn left_act(g: &Game, goal: Spot) -> &'static str {
    match g.left_click_act(goal) {
        LeftClick::List(_) => "list",
        LeftClick::Chat => "chat",
        LeftClick::Look => "look",
        LeftClick::Nothing => "none",
    }
}

/// `hover`: moves the pointer there and says what is under it.
fn hover_cmd(g: &mut Game, p: Point) -> Result<String, String> {
    let (x, y) = pixel(g, p)?;
    g.word(Word::Move(x, y));
    Ok(hover_line(g))
}

/// `click`: a left click there. Answers the walk it began (`walk to x,y then <act>`) or the act
/// done at once (`act <act>`, `act none`). A click that goes to a window, a talk, an open list
/// or a menu answers `act none`; the state says what it did.
fn click_cmd(g: &mut Game, p: Point) -> Result<String, String> {
    let (x, y) = pixel(g, p)?;
    let tile = tile_at(g, x, y).ok_or("not on the screen")?;
    let goal = if g.busy() || g.offer.is_some() || g.pointer.menu.is_some() { None } else { g.to_world(x, y).map(|(wx, wy)| g.hit(wx, wy)) };
    g.word(Word::Click(x, y));
    let Some(goal) = goal else { return Ok("act none".to_string()) };
    let act = left_act(g, goal);
    if g.pointer.route.is_some() {
        Ok(format!("walk to {},{} then {act}", tile.x, tile.y))
    } else if act == "none" {
        Ok("act none".to_string())
    } else if g.pointer.ended.is_some_and(|e| !e.ok) {
        Ok(format!("act {act} failed"))
    } else {
        Ok(format!("act {act}"))
    }
}

/// `drag`: presses on the row of an item on the open page of the book, carries the pointer to the
/// character's figure on the card (`to_figure`) or to the middle of the world, and lets go. The
/// book's page must be things or gear (keys I and G). Says where it went; the toast, the
/// holdings and the figure's look say what came of it.
fn drag_cmd(g: &mut Game, name: &str, to_figure: bool) -> Result<String, String> {
    let item = world::items::Item::ALL.into_iter().find(|i| i.name() == name).ok_or_else(|| format!("no item is called {name}"))?;
    crate::side::drag(g, item, to_figure)?;
    Ok(format!("drag {name} to {}", if to_figure { "figure" } else { "world" }))
}

/// `rclick`: a right click there. Opens the menu of what is under the point and lists its rows;
/// an open menu is put away first. `err` when nothing there offers anything.
fn rclick_cmd(g: &mut Game, p: Point) -> Result<Vec<String>, String> {
    if g.busy() {
        return Err("busy: a talk or a window has the keys (send `close`)".to_string());
    }
    let (x, y) = pixel(g, p)?;
    let goal = g.to_world(x, y).map(|(wx, wy)| g.hit(wx, wy)).ok_or("not on the screen")?;
    if g.menu_rows(goal).is_empty() {
        return Err("no menu: nothing there offers anything".to_string());
    }
    g.pointer.menu = None;
    g.word(Word::Move(x, y));
    g.word(Word::RClick);
    let lines = menu_lines(g);
    if lines.is_empty() { Err("no menu opened".to_string()) } else { Ok(lines) }
}

/// `choose N`: a click on row N of the open menu, found through the menu's own row rule. Answers
/// the walk it began or the act done, as `click` does, and `err no menu` when none is open.
fn choose_cmd(g: &mut Game, n: u32) -> Result<String, String> {
    let Some(menu) = g.pointer.menu.clone() else { return Err("no menu".to_string()) };
    let rows = menu.rows.len();
    if n == 0 || n as usize > rows {
        return Err(format!("no row {n}: the menu has rows 1 to {rows}"));
    }
    let i = n as usize - 1;
    let (rect, _, _) = pointer::menu_layout(g, &menu);
    let x = rect.0 + rect.2 / 2;
    let y = (rect.1..rect.1 + rect.3).find(|&y| pointer::menu_row(g, &menu, x, y) == Some(i)).ok_or("the row is not on the screen")?;
    let (act, _) = menu.rows[i];
    let tile = tile_at(g, menu.at.0, menu.at.1).ok_or("the menu is not on the screen")?;
    g.word(Word::Click(x, y));
    if g.pointer.route.is_some() {
        Ok(format!("walk to {},{} then {}", tile.x, tile.y, act.label().to_lowercase()))
    } else if g.pointer.ended.is_some_and(|e| !e.ok) {
        Ok(format!("act {} failed", act.label().to_lowercase()))
    } else {
        Ok(format!("act {}", act.label().to_lowercase()))
    }
}

// ---------------------------------------------------------------------------------------
// The socket.
// ---------------------------------------------------------------------------------------

/// The server: one client at a time on 127.0.0.1, polled once a frame, no threads.
pub(crate) struct Probe {
    m: Machine,
    listener: TcpListener,
    client: Option<TcpStream>,
    buf: Vec<u8>,
}

impl Probe {
    /// Listens on 127.0.0.1 at `port` (0 for any free one). No other address is bound.
    pub(crate) fn open(port: u16, log: Option<&str>, palette: usize) -> std::io::Result<Probe> {
        let listener = TcpListener::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port))?;
        listener.set_nonblocking(true)?;
        Ok(Probe { m: Machine::new(palette, log)?, listener, client: None, buf: Vec::new() })
    }

    pub(crate) fn port(&self) -> u16 {
        self.listener.local_addr().map_or(0, |a| a.port())
    }

    /// True while a command is running, so the game must step.
    pub(crate) fn busy(&self) -> bool {
        self.m.busy()
    }

    fn drop_client(&mut self, g: &mut Game) {
        self.client = None;
        self.buf.clear();
        self.m.cancel(g);
    }

    /// Writes a reply and `end`; false when the client is gone.
    fn send(&mut self, lines: &[String]) -> bool {
        let Some(s) = self.client.as_mut() else { return false };
        let mut text = lines.join("\n");
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str("end\n");
        let mut bytes = text.as_bytes();
        let mut waited = 0;
        while !bytes.is_empty() {
            match s.write(bytes) {
                Ok(0) => return false,
                Ok(n) => bytes = &bytes[n..],
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && waited < 5000 => {
                    waited += 1;
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => return false,
            }
        }
        true
    }

    /// Reads what has come in and gives the next whole line, if there is one.
    fn next_line(&mut self) -> Result<Option<String>, ()> {
        let Some(s) = self.client.as_mut() else { return Ok(None) };
        let mut chunk = [0u8; 4096];
        loop {
            match s.read(&mut chunk) {
                Ok(0) => return Err(()),
                Ok(n) => self.buf.extend_from_slice(&chunk[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => return Err(()),
            }
        }
        match self.buf.iter().position(|&b| b == b'\n') {
            Some(at) => {
                let line: Vec<u8> = self.buf.drain(..=at).collect();
                Ok(Some(String::from_utf8_lossy(&line).trim_end_matches(['\r', '\n']).to_string()))
            }
            None if self.buf.len() > MAX_LINE => {
                self.buf.clear();
                Ok(Some("\u{0}too long".to_string()))
            }
            None => Ok(None),
        }
    }

    /// One frame's work, before the game's step: takes a client, runs what it asked, and
    /// drives the running job. True when the game is to close.
    pub(crate) fn poll(&mut self, g: &mut Game) -> bool {
        if self.client.is_none() {
            if let Ok((s, from)) = self.listener.accept() {
                if from.ip().is_loopback() && s.set_nonblocking(true).is_ok() {
                    let _ = s.set_nodelay(true);
                    self.client = Some(s);
                }
            }
        }
        loop {
            if self.m.busy() {
                match self.m.drive(g) {
                    Some(r) => {
                        if !self.send(&r) {
                            self.drop_client(g);
                        }
                        continue;
                    }
                    None => return false,
                }
            }
            let line = match self.next_line() {
                Ok(Some(l)) => l,
                Ok(None) => return false,
                Err(()) => {
                    self.drop_client(g);
                    return false;
                }
            };
            if line.starts_with('\u{0}') {
                self.send(&["err request line too long".to_string()]);
                continue;
            }
            match self.m.submit(g, &line) {
                Submit::Reply(r) => {
                    if !self.send(&r) {
                        self.drop_client(g);
                    }
                }
                Submit::Started => {}
                Submit::Quit => {
                    self.send(&["bye".to_string()]);
                    return true;
                }
            }
        }
    }
}

/// The no-window run: a game with no window and no clock. It steps only while a command
/// runs, so the same commands give the same game.
pub(crate) fn serve_headless(o: &crate::Options, a: &Args) -> std::io::Result<()> {
    let size = crate::frame_size();
    let mut game = crate::session(o, false);
    game.screen = crate::layout(size);
    crate::feed(&mut game, &o.keys);
    let mut probe = Probe::open(a.port.unwrap_or(0), a.log.as_deref(), o.palette)?;
    eprintln!("probe listening on 127.0.0.1:{}", probe.port());
    loop {
        if probe.poll(&mut game) {
            return Ok(());
        }
        if probe.busy() {
            game.step();
        } else {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
}

#[cfg(test)]
mod trade_rows {
    use super::*;

    /// The game `--seed 1 --living on` starts, built as `serve_headless` builds it.
    fn town() -> Game {
        let o = crate::parse_options(&["--seed", "1", "--living", "on"].map(String::from));
        let mut g = crate::session(&o, false);
        g.screen = crate::layout(crate::frame_size());
        g
    }

    #[test]
    fn probe_lists_the_trade_rows() {
        let mut g = town();
        let mut m = Machine::new(0, None).unwrap();
        for line in ["goto inn", "goto 2,3", "walk n tiles=1", "act", "key Z"] {
            m.run(&mut g, line);
        }
        let state = m.run(&mut g, "state");
        let rows: Vec<&String> = state.iter().filter(|l| l.starts_with("trade ")).collect();
        assert!(!rows.is_empty(), "no trade rows while the trade window is open: {state:?}");
        assert!(rows.iter().any(|l| l.contains("label=\"buy ") && l.contains("c\"")), "no buy row with a price: {rows:?}");
        assert!(rows.iter().any(|l| l.contains("label=\"sell ") && l.contains("c\"")), "no sell row with a price: {rows:?}");
        assert!(rows.iter().enumerate().all(|(i, l)| l.starts_with(&format!("trade n={}", i + 1))), "rows are not numbered from 1: {rows:?}");
        // With the window shut, no trade rows appear.
        m.run(&mut g, "close");
        assert!(m.run(&mut g, "state").iter().all(|l| !l.starts_with("trade ")));
    }
}

#[cfg(test)]
mod tests;
