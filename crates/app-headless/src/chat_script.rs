//! `--script FILE`: a visitor stands in the town and says lines into space.
//!
//! Each line is `HH:MM say|whisper|call [to NAME] TEXT` or `HH:MM goto PLACE`.
//! `HH:MM` is a time on the first day; `+N HH:MM` is the time N days after the
//! first day, so `+2 08:30 say Good morning.` is 08:30 on the third day. Times
//! must not go back: a line earlier than the line before it is an error that
//! gives its line number. The visitor is a stranger with a few coins who obeys
//! the same hearing rules as everyone: a line reaches whoever can hear it,
//! replies come after their deadlines in game time, and everything heard is
//! printed with its time. Lines starting with `#` are comments.

use kernel::{GameTime, PersonId};
use town::handle::Stand;
use town::speech::{Delivery, Reach, Utter, Volume};
use town::Ctx;
use world::Pos;

use crate::{Tally, Town};

/// Coins the visitor carries.
const PURSE: u32 = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cmd {
    Speak { at: u64, volume: Volume, to: Option<String>, text: String },
    Goto { at: u64, place: String },
}

impl Cmd {
    fn at(&self) -> u64 {
        match self {
            Cmd::Speak { at, .. } | Cmd::Goto { at, .. } => *at,
        }
    }
}

fn clock(word: &str) -> Option<u64> {
    let (h, m) = word.split_once(':')?;
    let (h, m): (u64, u64) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 3600 + m * 60)
}

/// Reads the time at the start of a line, `HH:MM` (day 0) or `+N HH:MM`, and returns it in game
/// seconds from the start of the first day, with the rest of the line.
fn when(line: &str) -> Result<(u64, &str), String> {
    let (first, rest) = line.split_once(char::is_whitespace).ok_or_else(|| format!("no command in {line:?}"))?;
    let Some(days) = first.strip_prefix('+') else {
        let at = clock(first).ok_or_else(|| format!("bad time {first:?}"))?;
        return Ok((at, rest));
    };
    let days: u64 = days.parse().map_err(|_| format!("bad day count {first:?}; write +N HH:MM"))?;
    let (time, rest) = rest.trim_start().split_once(char::is_whitespace).ok_or_else(|| format!("no command after {first:?}"))?;
    let at = clock(time).ok_or_else(|| format!("bad time {time:?}"))?;
    let base = days.checked_mul(GameTime::DAY).ok_or_else(|| format!("day count {first:?} is too large"))?;
    Ok((base + at, rest))
}

/// A script time for a message: `HH:MM` on the first day, `+N HH:MM` after it.
fn when_text(at: u64) -> String {
    let (days, secs) = (at / GameTime::DAY, at % GameTime::DAY);
    let clock = format!("{:02}:{:02}", secs / 3600, secs % 3600 / 60);
    if days == 0 { clock } else { format!("+{days} {clock}") }
}

/// Reads one line of a script. `names` are the townsfolk's full names, so that
/// `to Vana Dray Hello` is told from `to Vana Hello`.
pub fn parse(line: &str, names: &[String]) -> Result<Option<Cmd>, String> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return Ok(None);
    }
    let (at, rest) = when(line)?;
    let rest = rest.trim_start();
    let (verb, rest) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    let rest = rest.trim();
    let volume = match verb {
        "say" => Volume::Say,
        "whisper" => Volume::Whisper,
        "call" => Volume::Call,
        "goto" => {
            return if rest.is_empty() { Err("goto needs a place".into()) } else { Ok(Some(Cmd::Goto { at, place: rest.to_string() })) };
        }
        other => return Err(format!("unknown command {other:?}")),
    };
    let lower = rest.to_lowercase();
    if let Some(after) = lower.strip_prefix("to ") {
        let skip = rest.len() - after.len();
        let tail = &rest[skip..];
        let name = names
            .iter()
            .filter(|n| {
                let l = n.to_lowercase();
                after == l || after.starts_with(&format!("{l} "))
            })
            .max_by_key(|n| n.len())
            .cloned()
            .or_else(|| tail.split_whitespace().next().map(str::to_string))
            .ok_or("to needs a name")?;
        let text = tail[name.len().min(tail.len())..].trim().to_string();
        if text.is_empty() {
            return Err(format!("nothing to say to {name}"));
        }
        return Ok(Some(Cmd::Speak { at, volume, to: Some(name), text }));
    }
    if rest.is_empty() {
        return Err("nothing to say".into());
    }
    Ok(Some(Cmd::Speak { at, volume, to: None, text: rest.to_string() }))
}

fn stamp(t: GameTime) -> String {
    format!("{:02}:{:02}:{:02}", t.hour(), t.minute(), t.second_of_day() % 60)
}

/// The visitor in the town and what has been printed since. Every printed line is kept in
/// `log` too, in order, so that two runs can be compared line by line; `echo` also prints it.
pub struct Stage {
    stand: Stand,
    visitor: PersonId,
    folk: Vec<(PersonId, String)>,
    names: Vec<String>,
    /// The game second at which the day the stage opened on began.
    pub day_start: u64,
    pub log: Vec<String>,
    pub echo: bool,
}

impl Cmd {
    /// The same command with its time counted from `base` instead of from midnight.
    pub fn shifted(self, base: u64) -> Cmd {
        match self {
            Cmd::Speak { at, volume, to, text } => Cmd::Speak { at: at + base, volume, to, text },
            Cmd::Goto { at, place } => Cmd::Goto { at: at + base, place },
        }
    }

    /// The game second the command is due, counted from the start of the run.
    pub fn due(&self) -> u64 {
        self.at()
    }
}

/// Reads a whole script into commands whose times are counted from the first day's midnight.
/// A line whose time is earlier than the line before it is an error.
pub fn parse_script(text: &str, names: &[String], path: &str) -> std::io::Result<Vec<Cmd>> {
    let mut cmds: Vec<Cmd> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let fail = |e: String| std::io::Error::other(format!("{path}:{}: {e}", n + 1));
        let Some(c) = parse(line, names).map_err(fail)? else {
            continue;
        };
        if let Some(prev) = cmds.last() {
            if c.at() < prev.at() {
                return Err(fail(format!("time {} is earlier than the {} of the line before", when_text(c.at()), when_text(prev.at()))));
            }
        }
        cmds.push(c);
    }
    Ok(cmds)
}

impl Stage {
    /// Puts a visitor with a purse at the tavern (or the first place) of a living town.
    pub fn open(town: &mut Town, label: &str, echo: bool) -> Stage {
        let people = town.sim.world().people.clone();
        let names: Vec<String> = people.iter().map(|p| p.name.clone()).collect();
        let folk = people.iter().map(|p| (p.id, p.name.clone())).collect();
        let visitor = PersonId(people.len() as u32);
        let start = town
            .sim
            .world()
            .places
            .iter()
            .find(|p| p.kind == world::PlaceKind::Tavern)
            .or_else(|| town.sim.world().places.first())
            .map(|p| p.name.clone())
            .unwrap_or_default();
        let mut stand = Stand { who: visitor, place: None, tile: Pos::new(0, 0) };
        stand_at(town, &mut stand, &start);
        town.life.set_visitors(vec![stand], PURSE);
        let day_start = town.sim.now().day() * GameTime::DAY;
        let mut stage = Stage { stand, visitor, folk, names, day_start, log: Vec::new(), echo };
        stage.line(format!("script {label}: the visitor (person {}) stands at {start}", visitor.0));
        let here = present(town, &stand, &stage.names);
        stage.line(format!("present: {here}"));
        stage
    }

    /// The names of the townsfolk, as a script addresses them.
    pub fn names(&self) -> &[String] {
        &self.names
    }

    fn line(&mut self, s: String) {
        if self.echo {
            println!("{s}");
        }
        self.log.push(s);
    }

    /// Lets time pass to the command's moment (never back), then carries it out.
    pub fn apply(&mut self, town: &mut Town, cmd: &Cmd) {
        let target = cmd.at();
        self.flow(town, target.max(town.sim.now().0));
        match cmd {
            Cmd::Goto { place, .. } => {
                if stand_at(town, &mut self.stand, place) {
                    town.life.set_visitors(vec![self.stand], PURSE);
                    let s = format!("[{}] the visitor goes to {place}; present: {}", stamp(town.sim.now()), present(town, &self.stand, &self.names));
                    self.line(s);
                } else {
                    let s = format!("[{}] the visitor finds no place called {place:?}", stamp(town.sim.now()));
                    self.line(s);
                }
            }
            Cmd::Speak { volume, to, text, .. } => {
                let to = to.as_ref().and_then(|n| {
                    let n = n.to_lowercase();
                    self.folk.iter().find(|p| p.1.to_lowercase() == n).or_else(|| self.folk.iter().find(|p| p.1.to_lowercase().split_whitespace().next() == Some(n.as_str()))).map(|p| p.0)
                });
                let id = town.life.next_line_id();
                let u = Utter { id, speaker: self.visitor, from: self.stand, text: text.clone(), volume: *volume, to };
                let now = town.sim.now();
                let deliveries = {
                    let mut cx = Ctx { sim: &mut town.sim, soc: &mut town.soc, board: &mut town.board };
                    town.life.say(u, &mut cx)
                };
                self.line(format!("[{}] visitor {:?}: {text:?}", stamp(now), volume));
                self.show(&deliveries);
            }
        }
    }

    /// Lets game time pass until `until`, a second at a time while a reply waits
    /// and a minute at a time otherwise, printing what is said meanwhile.
    pub fn flow(&mut self, town: &mut Town, until: u64) {
        let mut tally = Tally::default();
        while town.sim.now().0 < until {
            let left = until - town.sim.now().0;
            let step = if town.life.chat().waiting() { 1 } else { left.min(60) };
            town.advance(step as u32, &mut tally).expect("advance without a file");
            let mut cx = Ctx { sim: &mut town.sim, soc: &mut town.soc, board: &mut town.board };
            town.life.tick(&mut cx);
            for (spoken, heard) in town.life.take_speech() {
                let who = self.names.get(spoken.utter.speaker.index()).map_or("someone", |n| n.as_str());
                let s = format!("[{}] {who} ({:?}): {:?}", stamp(town.sim.now()), spoken.plan.utt.act, spoken.utter.text);
                self.line(s);
                self.show(&heard);
            }
        }
    }

    fn show(&mut self, deliveries: &[Delivery]) {
        for d in deliveries.iter().filter(|d| d.reach != Reach::OutOfRange) {
            let who = self.names.get(d.listener.index()).map_or("the visitor", |n| n.as_str());
            let s = format!("    {who}: {:?} heard {:?}", d.reach, d.heard);
            self.line(s);
        }
    }

    /// The closing lines of a script run: a minute more, the chat's counters and the hash.
    pub fn finish(&mut self, town: &mut Town) {
        let end = town.sim.now().0 + 60;
        self.flow(town, end);
        let c = town.life.chat().counters();
        self.line(format!(
            "chat: {} lines, {} replies, {} cancelled, {} sales, {} loans, {} promises ({} kept, {} broken), {} supports, {} words learnt",
            c.lines, c.replies, c.cancelled, c.sales, c.loans, c.promises, c.promises_kept, c.promises_broken, c.supports, c.learnt
        ));
        self.line(format!("state hash {:016x}", town.hash()));
    }
}

/// Runs the script in `path` in a town that has the living world on.
pub fn run(town: &mut Town, path: &str) -> std::io::Result<()> {
    let names: Vec<String> = town.sim.world().people.iter().map(|p| p.name.clone()).collect();
    let text = std::fs::read_to_string(path)?;
    let cmds = parse_script(&text, &names, path)?;
    let mut stage = Stage::open(town, path, true);
    for cmd in cmds {
        stage.apply(town, &cmd.shifted(stage.day_start));
    }
    stage.finish(town);
    Ok(())
}

/// Puts the visitor at a place by name; false when there is none.
fn stand_at(town: &Town, stand: &mut Stand, name: &str) -> bool {
    let lower = name.to_lowercase();
    let places = &town.sim.world().places;
    let kind = match lower.as_str() {
        "inn" | "tavern" => Some(world::PlaceKind::Tavern),
        "workshop" => Some(world::PlaceKind::Workshop),
        "store" | "shop" => Some(world::PlaceKind::Store),
        "farm" => Some(world::PlaceKind::Farm),
        "square" => Some(world::PlaceKind::Square),
        "well" => Some(world::PlaceKind::Well),
        "shrine" => Some(world::PlaceKind::Shrine),
        "home" => Some(world::PlaceKind::Home),
        _ => None,
    };
    let by_name = places.iter().find(|p| p.name.to_lowercase() == lower).or_else(|| places.iter().find(|p| p.name.to_lowercase().contains(&lower)));
    let Some(p) = kind.and_then(|k| places.iter().find(|p| p.kind == k)).or(by_name) else {
        return false;
    };
    let among = town.sim.bodies().iter().position(|b| b.inside == Some(p.id));
    let tile = match among {
        Some(i) => Pos::new(town.sim.bodies()[i].x.div_euclid(256), town.sim.bodies()[i].y.div_euclid(256)),
        None => p.entry,
    };
    *stand = Stand { who: stand.who, place: p.indoor.then_some(p.id), tile };
    true
}

/// Who is in the building the visitor stands in, by name.
fn present(town: &Town, stand: &Stand, names: &[String]) -> String {
    let here: Vec<&str> = town
        .sim
        .bodies()
        .iter()
        .enumerate()
        .filter(|(_, b)| stand.place.is_some() && b.inside == stand.place)
        .map(|(i, _)| names[i].as_str())
        .collect();
    here.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::{Options, Session};

    #[test]
    fn lines_are_read_with_or_without_an_addressee() {
        let names = vec!["Vana Dray".to_string(), "Vana".to_string()];
        assert_eq!(
            parse("07:30 say to Vana Dray Hello there", &names).unwrap(),
            Some(Cmd::Speak { at: 7 * 3600 + 30 * 60, volume: Volume::Say, to: Some("Vana Dray".into()), text: "Hello there".into() })
        );
        assert_eq!(
            parse("07:31 whisper Come closer", &names).unwrap(),
            Some(Cmd::Speak { at: 7 * 3600 + 31 * 60, volume: Volume::Whisper, to: None, text: "Come closer".into() })
        );
        assert_eq!(parse("08:00 goto The Inn", &names).unwrap(), Some(Cmd::Goto { at: 8 * 3600, place: "The Inn".into() }));
        assert_eq!(parse("# nothing", &names).unwrap(), None);
        assert!(parse("25:00 say hi", &names).is_err());
        assert!(parse("07:00 shout hi", &names).is_err());
    }

    #[test]
    fn a_plus_count_of_days_is_read_before_the_clock() {
        let names: Vec<String> = Vec::new();
        let day = GameTime::DAY;
        assert_eq!(
            parse("+2 08:30 say hi", &names).unwrap(),
            Some(Cmd::Speak { at: 2 * day + 8 * 3600 + 30 * 60, volume: Volume::Say, to: None, text: "hi".into() })
        );
        assert_eq!(
            parse("08:30 say hi", &names).unwrap(),
            Some(Cmd::Speak { at: 8 * 3600 + 30 * 60, volume: Volume::Say, to: None, text: "hi".into() })
        );
        assert_eq!(parse("+0 08:30 goto inn", &names).unwrap(), Some(Cmd::Goto { at: 8 * 3600 + 30 * 60, place: "inn".into() }));
        assert!(parse("+x 08:00 say hi", &names).unwrap_err().contains("bad day count"));
        assert!(parse("+-1 08:00 say hi", &names).unwrap_err().contains("bad day count"));
        assert!(parse("+2 25:00 say hi", &names).unwrap_err().contains("bad time"));
        assert!(parse("+2", &names).is_err());
        assert!(parse("+2 08:00", &names).is_err());
    }

    #[test]
    fn a_script_must_not_go_back_in_time() {
        let names: Vec<String> = Vec::new();
        let text = "08:00 say one\n# note\n+1 07:00 say two\n+1 07:00 say three\n+1 09:00 goto inn\n";
        let cmds = parse_script(text, &names, "s.txt").unwrap();
        assert_eq!(cmds.len(), 4);
        let err = parse_script("+1 08:00 say one\n\n08:00 say two\n", &names, "s.txt").unwrap_err().to_string();
        assert!(err.starts_with("s.txt:3: "), "{err}");
        assert!(err.contains("08:00 is earlier than the +1 08:00"), "{err}");
        let err = parse_script("08:00 say ok\n+x 08:00 say bad\n", &names, "s.txt").unwrap_err().to_string();
        assert!(err.starts_with("s.txt:2: ") && err.contains("bad day count"), "{err}");
    }

    #[test]
    fn a_line_on_the_second_day_gets_a_reply() {
        let params = world::Params { seed: 1, ..world::Params::default() };
        let opts = Options { will: "rules".into(), learn: "off".into(), affect: false, living: true, group: false, culture: false, visitor: true, speech: false, features: Default::default() };
        let mut s = Session::new(&params, &opts, false).unwrap();
        let stage = s.stage.as_ref().unwrap();
        let (names, base) = (stage.names().to_vec(), stage.day_start);
        let script = "08:00 say Good day.\n+1 08:30 say Good morning.\n";
        for cmd in parse_script(script, &names, "test").unwrap() {
            s.input(cmd.shifted(base));
        }
        s.advance_to(base + GameTime::DAY + 10 * 3600);
        let log = s.events();
        let at = log.iter().position(|l| l.starts_with("[08:30:00] visitor") && l.contains("Good morning.")).expect("the day +1 line was printed");
        // A townsperson's line is `[stamp] Name (Act): "text"`; the visitor's is `[stamp] visitor ...`.
        let reply = log[at + 1..].iter().find(|l| l.starts_with('[') && !l.split("] ").nth(1).unwrap_or("").starts_with("visitor "));
        assert!(reply.is_some(), "no reply after the day +1 line: {:#?}", &log[at..]);
    }
}
