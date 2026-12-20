//! The protocol: the options, the quoting of values, the words of a line, the typed commands and the
//! parser that reads a request line into one, and the help text.

use crate::side::say;
use platform::Key;
use sim::Facing;
use std::fmt::Display;

/// The `speech` lines a `speech` command lists when it is not told how many.
const SPEECH_LINES: u32 = 10;
/// The most `speech` lines one command may ask for (the game keeps this many records).
const SPEECH_MOST: u32 = 256;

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
pub(super) struct Row(String);

impl Row {
    pub(super) fn new(head: &str) -> Row {
        Row(head.to_string())
    }

    pub(super) fn kv(mut self, k: &str, v: impl Display) -> Row {
        self.0.push(' ');
        self.0.push_str(k);
        self.0.push('=');
        self.0.push_str(&value(&v.to_string()));
        self
    }

    pub(super) fn done(self) -> String {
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
    pub(super) fn parse(s: &str) -> Option<Dir> {
        match s.to_ascii_lowercase().as_str() {
            "n" | "north" | "up" => Some(Dir::N),
            "s" | "south" | "down" => Some(Dir::S),
            "e" | "east" | "right" => Some(Dir::E),
            "w" | "west" | "left" => Some(Dir::W),
            _ => None,
        }
    }

    pub(super) fn word(self) -> &'static str {
        match self {
            Dir::N => "n",
            Dir::S => "s",
            Dir::E => "e",
            Dir::W => "w",
        }
    }

    pub(super) fn key(self) -> Key {
        match self {
            Dir::N => Key::WalkUp,
            Dir::S => Key::WalkDown,
            Dir::E => Key::WalkRight,
            Dir::W => Key::WalkLeft,
        }
    }

    pub(super) fn facing(self) -> Facing {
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

pub(super) fn facing(f: Facing) -> Dir {
    match f {
        Facing::Up => Dir::N,
        Facing::Down => Dir::S,
        Facing::Left => Dir::W,
        Facing::Right => Dir::E,
    }
}
