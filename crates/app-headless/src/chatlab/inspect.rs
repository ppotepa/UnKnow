//! The looks of the chat lab: what the town holds, who is who, what the last line did, and the lists the screen
//! offers (docs/lingua.md section 17.1). A look changes nothing and is not logged.

use kernel::PersonId;
use lingua::english::graph::verdict::{question, Slip, SlipKind, Verdict};
use lingua::english::graph::{self, View};
use lingua::speech_plan::LanguageContext;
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
            Command::Requests => self.request_lines(out),
            Command::Why => match &self.why {
                Some(keys) => {
                    out.extend(keys.iter().map(|(key, value)| Event::Why { key: key.clone(), value: value.clone() }));
                    self.appraisal_lines(out);
                    self.initiative_lines(out);
                }
                None => out.push(Event::Err("nothing said yet".into())),
            },
            Command::Heard => match &self.last_heard {
                Some(heard) => self.heard_lines(heard, out),
                None => out.push(Event::Err("nothing said yet".into())),
            },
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

    /// One row for each request of the book: id, wish, author, backers with their shares, reward, open or done.
    fn request_lines(&self, out: &mut Vec<Event>) {
        let people = &self.town.sim.world().people;
        let name = |id: PersonId| people.get(id.index()).map_or_else(|| "visitor".to_string(), |p| first_name(&p.name));
        let requests = self.town.life.requests();
        if requests.is_empty() {
            out.push(Event::Info("no requests".into()));
        }
        for r in requests {
            let backers = r.backers.iter().map(|&(who, share)| format!("{} {share}", name(who))).collect::<Vec<_>>().join(", ");
            let state = if r.done.is_some() { "done" } else if r.lapsed { "lapsed" } else { "open" };
            out.push(Event::Info(format!("r{} {} | by {} | backers {backers} | reward {} | {state}", r.id, r.want.message().spell(), name(r.author), r.reward())));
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
    fn appraisal_lines(&self, out: &mut Vec<Event>) {
        use town::motive::appraisal::Update;
        let Some(trace) = self.town.life.appraisal_observations() else { return };
        out.push(Event::Why { key: "appraisals".into(),
            value: format!("retained={} dropped={}", trace.records.len(), trace.dropped) });
        let result: Vec<_> = trace.records.iter().rev().take(8).map(|event| {
            let update = match event.update {
                Update::Disabled => "disabled".into(),
                Update::Missing => "missing".into(),
                Update::Applied { before, after, .. } => format!(
                    "applied valence={}->{} arousal={}->{} control={}->{}",
                    before.valence.0, after.valence.0, before.arousal.0, after.arousal.0,
                    before.control.0, after.control.0
                ),
            };
            format!(
                "at={} event={:?} affected={} target={:?} actor={:?} kind={:?} interest={:?} hunger={:?} {update}",
                event.at.0, event.event, event.who.0, event.target, event.by, event.social, event.interest(), event.hunger
            )
        }).collect();
        out.push(Event::Why { key: "appraisal_events".into(), value: result.join(" | ") });
    }

    fn initiative_lines(&self, out: &mut Vec<Event>) {
        use town::motive::initiative::Fact;
        let Some(trace) = self.town.life.initiative_observations() else { return };
        out.push(Event::Why { key: "initiative".into(), value: format!(
            "looks={} lines={} dropped_looks={} dropped_lines={} dropped_replans={}",
            trace.looks.len(), trace.lines.len(), trace.dropped_looks, trace.dropped_lines, trace.dropped_replans
        ) });
        let result: Vec<_> = trace.looks.iter().rev().take(4).map(|look| {
            let nomination: Vec<_> = look.sources.iter().map(|source| {
                format!("{}:{}", source.name, source.count)
            }).collect();
            let choices: Vec<_> = look.ranked.iter().take(8).map(|alt| format!(
                "{}:{:?}:{:?}:{}", alt.pick.id, alt.pick.kind, alt.status, alt.pick.acting.0
            )).collect();
            format!(
                "who={} at={} skip={:?} people={:?} refused={} sources={} winner={:?} proposal={:?} speech={:?} omitted={} ranked={}",
                look.who.0, look.at.0, look.skip, look.people, look.rules_refused,
                nomination.join(","), look.decision.map(|d| d.winner.id), look.proposal, look.speech,
                look.omitted + look.ranked.len().saturating_sub(8), choices.join(",")
            )
        }).collect();
        out.push(Event::Why { key: "initiative_looks".into(), value: result.join(" | ") });
        let result: Vec<_> = trace.lines.iter().enumerate().rev().take(8).map(|(position, line)| {
            let previous = trace.lines.iter().take(position).rev().find(|past| past.who == line.who);
            let same_fact = previous.filter(|past| line.audible > 0 && past.audible > 0)
                .and_then(|past| line.same_fact(past));
            let same_wording = previous.map(|past| past.wording == line.wording);
            let fact = match &line.fact {
                Some(Fact::Held(id)) if line.audible > 0 => format!("held:{id:016x}"),
                Some(Fact::State(_)) if line.audible > 0 => "state".into(),
                _ => "unknown".into(),
            };
            format!(
                "who={} at={} proposal={:?} speech={} target={:?} audible={} target_reach={:?} target_understood={:?} fact={} wording={:016x} same_fact={same_fact:?} same_wording={same_wording:?}",
                line.who.0, line.at.0, line.proposal, line.speech, line.target,
                line.audible, line.target_reach, line.target_understood, fact, line.wording
            )
        }).collect();
        out.push(Event::Why { key: "initiative_lines".into(), value: result.join(" | ") });
    }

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
fn mark_text(kind: lingua::peel_kinds::Kind, text: &str) -> String {
    let kind = format!("{kind:?}").to_lowercase();
    format!("{kind}:{text}")
}

/// The row of one line said, to see where lines get lost: the line, its core and marks (the words of talk around it),
/// the reader that read it, the construction it is, the act and predicate of the first reading, the family that answered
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
        let named = |text: &str| lingua::english::graph::view(text, &r.cx).construction;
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
mod tests;
