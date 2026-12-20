//! The looks of the chat lab: what the town holds, who is who, what the last line did, and the lists the screen
//! offers (docs/lingua.md section 17.1). A look changes nothing and is not logged.

use kernel::PersonId;
use lingua::english::graph::verdict::{question, Slip, SlipKind, Verdict};
use lingua::english::graph::{self, View};
use lingua::english::LanguageContext;
use town::features::Organic;
use town::speech::Reach;
use world::{Gist, Moment, Site, Stance, Stuff, Who};

use super::command::{Command, Leader, HELP};
use super::session::{first_name, Event, Session};
use crate::dialogs::play;

impl Session {
    /// Answers a look: events only; nothing changes and nothing is logged.
    pub(crate) fn look(&self, cmd: &Command, out: &mut Vec<Event>) {
        match cmd {
            Command::Who => self.who_lines(out),
            Command::People => {
                let people = &self.town.sim.world().people;
                out.extend(people.iter().map(|p| Event::Info(format!("{} {} ({})", p.id.0, first_name(&p.name), p.trade))));
            }
            Command::Why => match &self.why {
                Some(keys) => out.extend(keys.iter().map(|(key, value)| Event::Why { key: key.clone(), value: value.clone() })),
                None => out.push(Event::Err("nothing said yet".into())),
            },
            Command::Heard => match &self.last_heard {
                Some(heard) => self.heard_lines(heard, out),
                None => out.push(Event::Err("nothing said yet".into())),
            },
            // The town does not expose a way to raise the boar trouble or to post the request (the functions named
            // here would have to be public), so the lab says so and changes nothing.
            Command::Trouble(_) => out.push(Event::Info(
                "trouble boar: not exposed by town; Sim::trouble_day (crates/sim/src/lib.rs) is private and no public function raises the boar trouble (it would have to be public)".into(),
            )),
            Command::Request(_) => out.push(Event::Info(
                "request kill-boar: not exposed by town; Life::post_request (crates/town/src/request.rs) is pub(crate) (it would have to be public)".into(),
            )),
            Command::Memory => self.memory_lines(out),
            Command::Mem(who) => self.mem_lines(who.as_deref(), out),
            Command::Focus => self.focus_lines(out),
            Command::Status => out.extend(self.status().into_iter().map(|e| match e {
                Event::Status { key, value } => Event::Info(format!("{key}: {value}")),
                other => other,
            })),
            Command::Digest => {
                for (key, value) in [
                    ("tick", self.town.sim.now().0.to_string()),
                    ("world_hash", format!("{:016x}", self.town.sim.world().hash())),
                    ("town_hash", format!("{:016x}", self.town.hash())),
                ] {
                    out.push(Event::Why { key: key.into(), value });
                }
            }
            Command::Help => out.extend(HELP.iter().map(|(name, args, help)| Event::Cmd {
                name: name.to_string(),
                args: args.to_string(),
                help: help.to_string(),
            })),
            Command::Choices(name) => out.extend(self.choices(name)),
            Command::Settings => out.extend(self.settings()),
            Command::Parse(text) => parse_lines(text, out),
            Command::Expect(text) => expect_lines(text, out),
            Command::Row { head } => {
                if *head {
                    out.push(Event::Info(ROW_HEAD.join("\t")));
                }
                match self.last_row() {
                    Some(row) => out.push(Event::Info(row.join("\t"))),
                    None if *head => {}
                    None => out.push(Event::Err("nothing said yet".into())),
                }
            }
            other => out.push(Event::Err(format!("not a look: {other:?}"))),
        }
    }

    /// The resident as the transcript describes them, then the others standing by.
    fn who_lines(&self, out: &mut Vec<Event>) {
        out.extend(play::describe(&self.town, self.who, self.visitor).into_iter().map(Event::Info));
        let people = &self.town.sim.world().people;
        for (id, _) in &self.by {
            let p = &people[id.index()];
            out.push(Event::Info(format!("standing by: {} ({})", p.name, p.trade)));
        }
    }

    /// `/heard`: the people the last line reached, one line each with how they reached them (the town's route chose them).
    fn heard_lines(&self, heard: &[(PersonId, Reach)], out: &mut Vec<Event>) {
        if heard.is_empty() {
            out.push(Event::Info("heard: nobody".into()));
            return;
        }
        for (who, reach) in heard {
            let name = self.person_label(*who);
            out.push(Event::Info(format!("heard {name} {}", format!("{reach:?}").to_lowercase())));
        }
    }

    /// A person as a report names them: the visitor is `you` (they are not among the residents), a resident by
    /// first name, anyone else by a stable `person N`.
    fn person_label(&self, who: PersonId) -> String {
        if who == self.visitor {
            return "you".to_string();
        }
        match self.town.sim.world().people.get(who.index()) {
            Some(p) => first_name(&p.name),
            None => format!("person {}", who.0),
        }
    }

    /// What the resident holds: the claim, how sure they are, and who told it. At most thirty.
    fn memory_lines(&self, out: &mut Vec<Event>) {
        let held = self.town.soc.minds.all_held(self.who);
        if held.is_empty() {
            out.push(Event::Info("remembers nothing".into()));
            return;
        }
        let world = self.town.sim.world();
        for h in held.iter().take(30) {
            let claim = if h.claim.is_wide() { h.claim.message().spell() } else { narrow_text(h.claim.gist(), world) };
            let teller = h.teller.map_or("own".to_string(), |t| self.person_label(t));
            let percent = u32::from(h.confidence.0) * 100 / 65_535;
            out.push(Event::Info(format!("{claim} ({percent}%, from {teller})")));
        }
        if held.len() > 30 {
            out.push(Event::Info(format!("and {} more", held.len() - 30)));
        }
    }

    /// The records of the memory of events of a person (the one spoken with, or NAME), newest last:
    /// `kind HH:MM-HH:MM xN ev  message`, with the ids of the message written as names.
    fn mem_lines(&self, who: Option<&str>, out: &mut Vec<Event>) {
        let world = self.town.sim.world();
        let id = match who {
            None => self.who,
            Some(name) => match world.people.iter().find(|p| first_name(&p.name).eq_ignore_ascii_case(name)) {
                Some(p) => p.id,
                None => {
                    out.push(Event::Err(format!("nobody is named {name:?}")));
                    return;
                }
            },
        };
        if !self.town.life.organic().memory {
            out.push(Event::Info("the memory of events is off; /switch memory on".into()));
            return;
        }
        let mut held = self.town.life.chat().memory().of(id);
        if held.is_empty() {
            out.push(Event::Info("no records".into()));
            return;
        }
        held.sort_by_key(|m| (m.day, m.last, m.first, m.fp));
        for m in held {
            let at = |t: u16| format!("{:02}:{:02}", t / 60, t % 60);
            let text = name_mcl(&m.msg.spell(), world);
            out.push(Event::Info(format!("{} {}-{} x{} {}  {text}", m.kind.name(), at(m.first), at(m.last), m.n, m.ev.name())));
        }
    }

    /// The mentions of the thread with the person spoken with, newest first.
    fn focus_lines(&self, out: &mut Vec<Event>) {
        let mentions = self.town.life.chat().thread_of(self.who, self.visitor).map_or(Vec::new(), |t| t.2);
        if mentions.is_empty() {
            out.push(Event::Info("no focus".into()));
            return;
        }
        out.extend(mentions.iter().map(|m| Event::Info(play::mention_text(m))));
    }

    /// The choices of one setting or command argument, for the screen to offer; nothing for a name not listed.
    pub(crate) fn choices(&self, name: &str) -> Vec<Event> {
        let world = self.town.sim.world();
        let mut pairs: Vec<(String, String)> = Vec::new();
        match name {
            "cast" | "add" => {
                let mut trades: Vec<&str> = Vec::new();
                for p in &world.people {
                    if !trades.contains(&p.trade.as_str()) {
                        trades.push(&p.trade);
                    }
                }
                pairs.extend(trades.iter().map(|t| (t.to_string(), t.to_string())));
                pairs.extend(world.people.iter().map(|p| {
                    let first = first_name(&p.name);
                    (first.clone(), format!("{first}, {}", p.trade))
                }));
            }
            "remove" => {
                for ((sel, _), (id, _)) in self.scene.others.iter().zip(&self.by) {
                    let p = &world.people[id.index()];
                    pairs.push((sel.clone(), format!("{}, {}", first_name(&p.name), p.trade)));
                }
            }
            "mem" => pairs.extend(world.people.iter().map(|p| {
                let first = first_name(&p.name);
                (first.clone(), format!("{first}, {}", p.trade))
            })),
            "to" => {
                let mut names = vec![self.who];
                names.extend(self.by.iter().map(|(id, _)| *id));
                for id in names {
                    let first = first_name(&world.people[id.index()].name);
                    pairs.push((format!("{first} "), first));
                }
            }
            "place" => {
                pairs.push(("any".into(), "any".into()));
                let mut kinds: Vec<String> = Vec::new();
                for p in &world.places {
                    let kind = format!("{:?}", p.kind).to_lowercase();
                    if !kinds.contains(&kind) {
                        kinds.push(kind);
                    }
                }
                pairs.extend(kinds.into_iter().map(|k| (k.clone(), k)));
            }
            "trait" => pairs.extend(play::trait_names().into_iter().map(|n| (format!("{n}="), format!("{n}=")))),
            "mood" => pairs.extend(["anxiety", "irritability", "suspicion"].map(|n| (format!("{n}="), format!("{n}=")))),
            "leader" => pairs.extend(["calm", "neurotic", "none"].map(|n| (n.to_string(), n.to_string()))),
            "switch" => {
                for n in Organic::NAMES {
                    pairs.push((format!("{n} on"), format!("{n} on")));
                    pairs.push((format!("{n} off"), format!("{n} off")));
                }
            }
            "profile" => pairs.extend(town::profile::PROFILES.iter().map(|p| (p.name.to_string(), p.name.to_string()))),
            "wait" => pairs.extend(["30m", "2h", "1d", "next day"].map(|w| (w.to_string(), w.to_string()))),
            "load" => {
                if let Ok(dir) = std::fs::read_dir(".") {
                    let mut files: Vec<String> = dir
                        .filter_map(|e| e.ok())
                        .map(|e| e.file_name().to_string_lossy().to_string())
                        .filter(|n| n.ends_with(".talk"))
                        .collect();
                    files.sort();
                    pairs.extend(files.into_iter().map(|f| (f.clone(), f)));
                }
            }
            _ => {}
        }
        pairs.into_iter().map(|(value, label)| Event::Choice { value, label }).collect()
    }

    /// The settings of the scene, as the build will have them: the switches as the town holds them now.
    pub(crate) fn settings(&self) -> Vec<Event> {
        let s = &self.scene;
        let leader = match s.leader {
            Some(Leader::Calm) => "calm",
            Some(Leader::Neurotic) => "neurotic",
            Some(Leader::Off) => "none",
            None if s.profile == "full" => "neurotic",
            None => "none",
        };
        let profiles: Vec<String> = town::profile::PROFILES.iter().map(|p| p.name.to_string()).collect();
        let time = format!("{:02}:{:02}", s.time / 3600, s.time % 3600 / 60);
        let mut out = vec![
            opt("seed", s.seed.to_string(), Vec::new()),
            opt("profile", s.profile.clone(), profiles),
            opt("time", time, Vec::new()),
            opt("place", s.place.clone().unwrap_or_else(|| "any".into()), Vec::new()),
            opt("leader", leader.into(), words(&["calm", "neurotic", "none"])),
        ];
        let organic = self.town.life.organic();
        for name in Organic::NAMES {
            let value = if switch_on(&organic, name) { "on" } else { "off" };
            out.push(opt(&format!("switch {name}"), value.into(), words(&["on", "off"])));
        }
        out
    }
}

/// A narrow claim in words: `Attack: agent Nela, patient Bran, place The Ember Plow, day 56`. What is empty
/// (no thing, an unknown part, the plain fact) is left out.
fn narrow_text(g: &Gist, world: &world::World) -> String {
    let mut parts = Vec::new();
    if let Some(a) = who_text(&g.agent, world) {
        parts.push(format!("agent {a}"));
    }
    if let Some(p) = who_text(&g.patient, world) {
        parts.push(format!("patient {p}"));
    }
    if g.thing != Stuff::None {
        parts.push(format!("thing {:?}", g.thing));
    }
    if let Some(s) = site_text(&g.place, world) {
        parts.push(s);
    }
    if let Some(m) = moment_text(&g.time) {
        parts.push(m);
    }
    if g.mode != Stance::Fact {
        parts.push(format!("mode {:?}", g.mode));
    }
    let text = if parts.is_empty() { g.verb.to_string() } else { format!("{}: {}", g.verb, parts.join(", ")) };
    name_ids(&text, world)
}

fn who_text(w: &Who, world: &world::World) -> Option<String> {
    match w {
        Who::Unknown => None,
        Who::Person(id) => Some(world.people.iter().find(|p| p.id == *id).map_or("someone".to_string(), |p| first_name(&p.name))),
        Who::Town => Some("the town".into()),
        Who::Someone | Who::Unspecified => Some("someone".into()),
        Who::SomeBeast => Some("a beast".into()),
        other => Some(format!("{other:?}")),
    }
}

fn site_text(s: &Site, world: &world::World) -> Option<String> {
    let place = |id: &kernel::PlaceId| world.places.iter().find(|p| p.id == *id).map_or("somewhere".to_string(), |p| p.name.clone());
    match s {
        Site::Unknown => None,
        Site::Outside => Some("outside".into()),
        Site::InTown => Some("in town".into()),
        Site::Wild(n) => Some(format!("in the wild {n}")),
        Site::Near(id) => Some(format!("near {}", place(id))),
        Site::At(id) => Some(format!("place {}", place(id))),
    }
}

fn moment_text(m: &Moment) -> Option<String> {
    match m {
        Moment::Unknown => None,
        Moment::LongAgo => Some("long ago".into()),
        Moment::Lately => Some("lately".into()),
        Moment::About(d) => Some(format!("about day {d}")),
        Moment::Day(d) => Some(format!("day {d}")),
        Moment::ClockHour(hour) => Some(format!("{hour}:00")),
    }
}

/// Writes every id left in a text as the name it stands for: `Person(PersonId(2))` and `PersonId(2)` as the
/// resident's first name, `PlaceId(n)` as the place's name. An id the town does not have keeps its number.
fn name_ids(text: &str, world: &world::World) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        match id_at(rest, world) {
            Some((len, name)) => {
                out.push_str(&name);
                rest = &rest[len..];
            }
            None => {
                out.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    out
}

/// The id written at the start of `rest`, its length in the text and the name it stands for.
fn id_at(rest: &str, world: &world::World) -> Option<(usize, String)> {
    // (marker, the closing brackets after the number, whether a place)
    const FORMS: [(&str, &str, bool); 3] = [("Person(PersonId(", "))", false), ("PersonId(", ")", false), ("PlaceId(", ")", true)];
    for (marker, closing, place) in FORMS {
        let Some(after) = rest.strip_prefix(marker) else { continue };
        let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() || !after[digits.len()..].starts_with(closing) {
            continue;
        }
        let n: u32 = digits.parse().ok()?;
        let name = if place {
            world.places.iter().find(|p| p.id.0 == n).map_or(digits.clone(), |p| p.name.clone())
        } else {
            world.people.iter().find(|p| p.id.0 == n).map_or(digits.clone(), |p| first_name(&p.name))
        };
        return Some((marker.len() + digits.len() + closing.len(), name));
    }
    None
}

/// A spelled MCL message with the world's ids as names: `P3` and `L1` (also after `sp:` and the like) become the
/// first name of the person and the name of the place. An id the town does not have keeps its number.
fn name_mcl(text: &str, world: &world::World) -> String {
    let named = |token: &str| -> Option<String> {
        let (head, id) = token.rsplit_once(':').map_or(("", token), |(h, t)| (h, t));
        let (kind, digits) = id.split_at(id.char_indices().nth(1).map_or(id.len(), |(i, _)| i));
        let n: u32 = digits.parse().ok().filter(|_| !digits.starts_with('+'))?;
        let name = match kind {
            "P" => world.people.iter().find(|p| p.id.0 == n).map(|p| first_name(&p.name))?,
            "L" => world.places.iter().find(|p| p.id.0 == n).map(|p| p.name.clone())?,
            _ => return None,
        };
        Some(if head.is_empty() { name } else { format!("{head}:{name}") })
    };
    text.split(' ').map(|t| named(t).unwrap_or_else(|| t.to_string())).collect::<Vec<_>>().join(" ")
}

fn opt(key: &str, value: String, choices: Vec<String>) -> Event {
    Event::Opt { key: key.to_string(), value, choices }
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| w.to_string()).collect()
}

/// `/parse TEXT`: each word with its classes, then the construction, the verdict and the message the chart gives
/// the line (docs/lingua.md 20.7). Changes nothing.
fn parse_lines(text: &str, out: &mut Vec<Event>) {
    let view = graph::view(text, &LanguageContext::everything());
    for (word, classes) in &view.classes {
        out.push(Event::Info(format!("{word}: {}", classes.join(" "))));
    }
    out.push(Event::Info(format!("construction: {}", view.construction.as_deref().unwrap_or("none"))));
    out.push(Event::Info(format!("verdict: {}", verdict_of(&view, text))));
    out.push(Event::Info(format!("message: {}", view.message.as_deref().unwrap_or("none"))));
    let turns = lingua::english::dialogue::candidates(text);
    let composed = lingua::english::composition::parse(text);
    if let Some(turn) = &composed {
        let incomplete = if turn.is_incomplete() { " (incomplete alternatives)" } else { "" };
        let clauses = turn.questions.iter().map(|q| format!("{}..{} {:?}", q.span.0, q.span.1, &text[q.span.0..q.span.1]))
            .collect::<Vec<_>>().join(" / ");
        out.push(Event::Info(format!("turn: {}{incomplete} {clauses}", turn.name())));
    }
    if view.construction.is_none() && turns.is_empty() && composed.is_none() {
        let mut slots = graph::expect(text);
        slots.extend(lingua::english::dialogue::expect(text));
        if !slots.is_empty() {
            out.push(Event::Info(format!("open slots: {}", slots.join(" "))));
        }
    }
    for candidate in turns {
        let spans = candidate.parse.tree.nodes.iter().filter_map(|n| {
            n.label.as_ref().map(|role| format!("{role}={}..{}", n.from, n.to))
        }).collect::<Vec<_>>().join(" ");
        out.push(Event::Info(format!("turn: {} {:?} {spans}", candidate.name(), candidate.form)));
    }
}

/// `/expect TEXT`: the classes that may come after the words of TEXT, on one line. Changes nothing.
fn expect_lines(text: &str, out: &mut Vec<Event>) {
    let lingua::english::composition::Predictions { paths, terminals, limits, outer_chart } =
        lingua::english::composition::expectations(text);
    let list = if terminals.is_empty() { graph::expect(text) } else { terminals };
    if list.is_empty() && paths.is_empty() {
        out.push(Event::Info("nothing: the line does not start a construction".into()));
    } else if !list.is_empty() {
        out.push(Event::Info(list.join(" ")));
    }
    let turns = lingua::english::dialogue::expect(text);
    if !turns.is_empty() {
        out.push(Event::Info(format!("turn slots: {}", turns.join(" "))));
    }
    if !paths.is_empty() {
        let shown = paths.len().min(24);
        out.push(Event::Info(format!("paths ({shown}/{}): {}", paths.len(), paths[..shown].join(" "))));
    }
    if !limits.is_empty() {
        use lingua::english::composition::ExpectationLimit;
        let names = limits.into_iter().map(|limit| match limit {
            ExpectationLimit::Depth => "depth",
            ExpectationLimit::Visits => "visits",
            ExpectationLimit::Results => "results",
        }).collect::<Vec<_>>();
        out.push(Event::Info(format!("expectation search truncated ({})", names.join(", "))));
    }
    if outer_chart.positions != 0 {
        out.push(Event::Info(format!("outer chart: {} positions, {} items, {} edges",
            outer_chart.positions, outer_chart.items, outer_chart.edges)));
    }
}

/// The verdict of a line in a few words: `correct`, `slip: agreement (better: are)`, `broken: Where is what?`
/// (or `broken: unexpected word`), `unread`. Used by `/parse` and by `/why` for the line said.
pub(crate) fn verdict_text(text: &str) -> String {
    verdict_of(&graph::view(text, &LanguageContext::everything()), text)
}

fn verdict_of(view: &View, text: &str) -> String {
    match &view.verdict {
        Verdict::Correct => "correct".into(),
        Verdict::Slip(slips) => slips.iter().map(slip_text).collect::<Vec<_>>().join("; "),
        Verdict::Broken(t) => format!("broken: {}", question(t, text).unwrap_or_else(|| "unexpected word".into())),
        Verdict::Unread => "unread".into(),
    }
}

fn slip_text(s: &Slip) -> String {
    let kind = match s.kind {
        SlipKind::Agreement => "agreement",
        SlipKind::VerbForm => "verb form",
    };
    format!("slip: {kind} (better: {})", s.better)
}

/// The columns of the row of a line said (`/row`, and `rows.tsv` of a memdir).
pub(crate) const ROW_HEAD: [&str; 9] =
    ["line", "core", "marks", "reader", "class", "act and predicate", "answer family", "basis", "answer"];

/// One value of a row: a tab or a line break becomes a space, and what is empty is `-`.
fn cell(text: &str) -> String {
    let text = text.replace(['\t', '\r', '\n'], " ");
    if text.trim().is_empty() { "-".into() } else { text }
}

/// One mark of the words of talk as a row shows it: its kind in lower case, a colon and the words as typed.
fn mark_text(kind: lingua::english::peel::Kind, text: &str) -> String {
    let kind = format!("{kind:?}").to_lowercase();
    format!("{kind}:{text}")
}

/// The row of one line said, to see where lines get lost: the line, its core and marks (the words of talk around it),
/// the reader that read it, its class, the act and predicate of the first reading, the family that answered
/// (`fallback` when an answer came from none, `-` when there was none), what the answer rests on and the answer.
/// `read` is what the listener read, in the context it was read in; none when nothing was observed.
pub(crate) fn row_of(line: &str, read: Option<&town::speech::ReadTrace>, family: Option<&str>, basis: Option<&str>, answer: &str) -> Vec<String> {
    let (mut core, mut marks, mut reader, mut class, mut act) = (String::new(), String::new(), "", String::new(), String::new());
    if let Some(r) = read {
        let names: Vec<&str> = [r.cx.speaker_name.as_deref(), r.cx.addressee_name.as_deref()].into_iter().flatten().collect();
        let peeled = lingua::english::peel::peel(&r.text, &names);
        core = peeled.as_ref().map_or_else(String::new, |p| p.core.clone());
        let found = if r.analysis.marks.is_empty() { peeled.map_or_else(Vec::new, |p| p.marks) } else { r.analysis.marks.clone() };
        marks = found.iter().map(|m| mark_text(m.kind, &m.text)).collect::<Vec<_>>().join("|");
        reader = lingua::english::read::reader_of(&r.text, &r.cx);
        let named = |text: &str| lingua::english::intents::canonical(text).map(|m| m.name);
        class = named(&r.text).or_else(|| if core.is_empty() { None } else { named(&core) }).unwrap_or_default();
        if !r.analysis.readings.is_empty() {
            let view = play::read_view(&r.analysis, &r.text);
            act = format!("{:?} {}", view.act, view.pred);
        }
    }
    let family = family.or(if answer.is_empty() { None } else { Some("fallback") });
    let columns: [&str; 9] =
        [line, core.as_str(), marks.as_str(), reader, class.as_str(), act.as_str(), family.unwrap_or(""), basis.unwrap_or(""), answer];
    columns.iter().map(|v| cell(v)).collect()
}

/// Whether the switch of that name is on in the organic talk of the town.
fn switch_on(o: &Organic, name: &str) -> bool {
    o.enabled_names().any(|on| on == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chatlab::session::Scene;

    fn has_error(events: &[Event]) -> bool {
        events.iter().any(|e| matches!(e, Event::Err(_)))
    }

    #[test]
    fn after_hello_why_shows_the_choice_and_the_other_looks_answer() {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello.");
        let why = s.apply("/why");
        let keys: Vec<&str> = why.iter().filter_map(|e| match e {
            Event::Why { key, .. } => Some(key.as_str()),
            _ => None,
        }).collect();
        assert_eq!(keys, [
            "read", "heard_text", "reader", "chosen", "choice", "choice_schema", "turn_graph", "composition", "child_spans",
            "turns", "families", "earlier", "unknown", "verdict", "kept", "reply", "decision_meaning", "worded_text", "input_fingerprint", "deeds", "open_question",
            "delivered_parts", "change", "counterpart", "obligations", "thread", "listening", "focus",
            "stage.read", "stage.construction", "stage.message", "stage.intention", "stage.dialogue", "stage.source", "stage.plan", "stage.text",
            "chosen_moves", "limit", "observer_moves", "used_moves", "tied",
        ]);
        for line in ["/focus", "/memory", "/who"] {
            let events = s.apply(line);
            assert!(!has_error(&events), "{line}: {events:?}");
        }
    }

    #[test]
    fn a_sale_changes_the_visitors_purse_and_goods_once() {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("/cast host");
        for (line, expected, other) in [
            ("How much for two loaves?", "none", "none"),
            ("I'll take both.", "coins -3, owned loaf +2", "resident coins +3, resident loaf -2"),
            ("How much did I pay?", "none", "none"),
        ] {
            s.apply(line);
            let why = s.apply("/why");
            assert!(why.iter().any(|e| matches!(e, Event::Why {key, value} if key == "change" && value == expected)),
                "{line}: {why:?}");
            assert!(why.iter().any(|e| matches!(e, Event::Why {key, value} if key == "counterpart" && value == other)),
                "{line}: {why:?}");
            assert!(why.iter().any(|e| matches!(e, Event::Why {key, value} if key == "obligations" && value == "none")),
                "{line}: {why:?}");
            let has_sale = why.iter().any(|e| matches!(e, Event::Why { key, value }
                if key == "deeds" && value.starts_with("applied sell thing=") && value.ends_with(" qty=2 coins=3")));
            assert_eq!(has_sale, expected != "none", "{line}: {why:?}");
            assert_eq!(why, s.apply("/why"));
        }
    }

    #[test]
    fn why_before_any_line_is_an_error() {
        let mut s = Session::new(Scene::default()).unwrap();
        assert_eq!(s.apply("/why"), vec![Event::Err("nothing said yet".into())]);
    }

    #[test]
    fn settings_have_every_switch_on_and_a_changed_switch_shows_off() {
        let mut s = Session::new(Scene::default()).unwrap();
        let switches = |events: &[Event]| -> Vec<(String, String)> {
            events
                .iter()
                .filter_map(|e| match e {
                    Event::Opt { key, value, .. } if key.starts_with("switch ") => Some((key.clone(), value.clone())),
                    _ => None,
                })
                .collect()
        };
        let before = switches(&s.apply("/settings"));
        let all: Vec<(String, String)> = Organic::NAMES.iter().map(|n| (format!("switch {n}"), "on".to_string())).collect();
        assert_eq!(before, all);
        s.apply("/switch ladder off");
        let after = switches(&s.apply("/settings"));
        assert!(after.contains(&("switch ladder".to_string(), "off".to_string())), "{after:?}");
    }

    #[test]
    fn the_settings_list_the_peel_switch_after_worldgraph_and_it_is_on() {
        let mut s = Session::new(Scene::default()).unwrap();
        let at = |name: &str| Organic::NAMES.iter().position(|n| *n == name).unwrap_or_else(|| panic!("no switch {name}"));
        assert_eq!(at("peel"), at("worldgraph") + 1);
        assert!(s.settings().contains(&opt("switch peel", "on".into(), words(&["on", "off"]))));
        let off = s.apply("/switch peel off");
        assert!(!has_error(&off), "{off:?}");
        assert!(s.settings().contains(&opt("switch peel", "off".into(), words(&["on", "off"]))));
    }

    /// The columns of the row of the last line said, from `/row`.
    fn row_columns(s: &mut Session) -> Vec<String> {
        let events = s.apply("/row");
        let text = events.iter().find_map(|e| match e {
            Event::Info(t) => Some(t.clone()),
            _ => None,
        });
        text.unwrap_or_else(|| panic!("no row in {events:?}")).split('\t').map(str::to_string).collect()
    }

    #[test]
    fn the_row_of_a_line_with_talk_around_it_names_its_core_and_class() {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("So, what do you do then?");
        let row = row_columns(&mut s);
        assert_eq!(row.len(), ROW_HEAD.len());
        assert_eq!(row.len(), 9);
        assert_eq!((row[0].as_str(), row[1].as_str(), row[4].as_str()), ("So, what do you do then?", "What do you do?", "job"), "{row:?}");
        let head = s.apply("/row head");
        assert_eq!(head.first(), Some(&Event::Info(ROW_HEAD.join("\t"))));
        assert_eq!(head.len(), 2, "{head:?}");
    }

    #[test]
    fn no_value_of_a_row_holds_a_tab_or_a_line_break_and_an_empty_one_is_a_dash() {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello\tthere.");
        let row = s.last_row().unwrap().clone();
        assert_eq!(row.len(), 9);
        assert_eq!(row[0], "Hello there.");
        for value in &row {
            assert!(!value.is_empty() && !value.contains(|c: char| matches!(c, '\t' | '\r' | '\n')), "{row:?}");
        }
        assert_eq!(cell("a\tb\r\nc"), "a b  c");
        assert_eq!(cell(""), "-");
        let none = row_of("x\ty", None, None, None, "");
        assert_eq!(none, ["x y", "-", "-", "-", "-", "-", "-", "-", "-"]);
    }

    #[test]
    fn a_row_before_any_line_is_an_error_but_its_head_is_not() {
        let mut s = Session::new(Scene::default()).unwrap();
        assert_eq!(s.apply("/row"), vec![Event::Err("nothing said yet".into())]);
        assert_eq!(s.apply("/row head"), vec![Event::Info(ROW_HEAD.join("\t"))]);
    }

    #[test]
    fn the_cast_choices_contain_the_keeper() {
        let mut s = Session::new(Scene::default()).unwrap();
        let choices = s.apply("/choices cast");
        assert!(choices.contains(&Event::Choice { value: "keeper".into(), label: "keeper".into() }), "{choices:?}");
    }

    #[test]
    fn no_look_changes_the_status_or_the_log() {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello.");
        let status = s.status();
        let log_len = s.log.len();
        for line in ["/who", "/people", "/why", "/memory", "/mem", "/focus", "/status", "/help", "/choices cast", "/settings", "/row", "/row head"] {
            s.apply(line);
        }
        assert_eq!(s.status(), status);
        assert_eq!(s.log.len(), log_len);
    }

    #[test]
    fn listening_is_a_number_after_a_line_in_the_full_profile() {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello.");
        let listening = s
            .status()
            .into_iter()
            .find_map(|e| match e {
                Event::Status { key, value } if key == "listening" => Some(value),
                _ => None,
            })
            .unwrap();
        assert!(listening.parse::<u8>().is_ok(), "listening is {listening:?}");
    }

    #[test]
    fn no_memory_line_of_the_default_scene_names_an_id() {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello.");
        s.apply("I gave the keeper the bread yesterday.");
        let lines: Vec<String> = s
            .apply("/memory")
            .into_iter()
            .filter_map(|e| match e {
                Event::Info(t) => Some(t),
                _ => None,
            })
            .collect();
        for t in &lines {
            assert!(!t.contains("PersonId(") && !t.contains("PlaceId("), "{t}");
        }
        assert!(!lines.is_empty(), "the resident remembers something after the talk");
    }

    #[test]
    fn parse_says_what_the_chart_makes_of_a_line_cut_short() {
        let mut s = Session::new(Scene::default()).unwrap();
        let events = s.apply("/parse Where is");
        assert!(events.iter().any(|e| matches!(e, Event::Info(t) if t.contains("broken: Where is what?"))), "{events:?}");
        assert!(!has_error(&events), "{events:?}");
    }

    #[test]
    fn expect_names_the_classes_that_follow_where() {
        let mut s = Session::new(Scene::default()).unwrap();
        let events = s.apply("/expect Where");
        assert!(events.iter().any(|e| matches!(e, Event::Info(t) if t.split_whitespace().any(|w| w == "COP"))), "{events:?}");
        assert!(!has_error(&events), "{events:?}");
    }

    #[test]
    fn the_chart_looks_change_nothing() {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello.");
        let status = s.status();
        let log_len = s.log.len();
        for line in ["/parse Where is", "/expect Where", "/parse Where did you see"] {
            s.apply(line);
        }
        assert_eq!(s.status(), status);
        assert_eq!(s.log.len(), log_len);
    }

    #[test]
    fn help_lists_every_command_of_the_table() {
        let mut s = Session::new(Scene::default()).unwrap();
        let cmds = s.apply("/help").iter().filter(|e| matches!(e, Event::Cmd { .. })).count();
        assert_eq!(cmds, HELP.len());
    }
    #[test]
    fn digest_reports_domain_state_without_changing_it() {
        let mut session = Session::new(Scene::default()).unwrap();
        let before = session.town.hash();
        let first = session.apply("/digest");
        assert!(first.contains(&Event::Why { key: "town_hash".into(), value: format!("{before:016x}") }));
        assert_eq!(session.town.hash(), before);
        session.apply("/parse Where?");
        session.apply("/expect Where");
        assert_eq!(session.apply("/digest"), first);
        session.apply("/wait 1m");
        assert_ne!(session.apply("/digest"), first);
    }
}
