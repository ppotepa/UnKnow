//! The files of the chat lab and the comparison of two talks: `/save`, `/load`, `/export` and `/compare`
//! (docs/lingua.md section 17.1). A file holds lines; a suite is written in the format of `dialogs/scenario.rs`.

use super::command::{parse, Class, Command};
use super::session::{first_name, folded, rebuild, Entry, Event, Scene, Session};
use crate::dialogs::play;

/// Whether a line of the log is one that is said to someone.
fn is_said(cmd: &Command) -> bool {
    matches!(cmd, Command::Say(_) | Command::Open(_) | Command::Whisper(_) | Command::To { .. })
}

impl Session {
    /// The file commands, and `/compare`, which builds a second session without changing this one.
    pub(crate) fn file_op(&mut self, cmd: &Command, out: &mut Vec<Event>) {
        match cmd {
            Command::Save(path) => self.save(path, out),
            Command::Load(path) => self.load(path, out),
            Command::Export(path) => self.export(path, out),
            Command::MemDir(dir) => {
                self.memdir = Some(std::path::PathBuf::from(dir));
                out.push(Event::Info(format!("memory files go to {dir}")));
            }
            Command::Compare(line) => self.compare(line, out),
            other => out.push(Event::Err(format!("not a file command: {other:?}"))),
        }
    }

    /// Writes the base scene as command lines, then the log, one line each.
    fn save(&self, path: &str, out: &mut Vec<Event>) {
        let mut lines = self.base.lines();
        lines.extend(self.log.iter().map(|e| e.line.clone()));
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        match std::fs::write(path, text) {
            Ok(()) => out.push(Event::Info(format!("saved {} lines to {path}", lines.len()))),
            Err(e) => out.push(Event::Err(format!("{path}: {e}"))),
        }
    }

    /// Replaces the session with the lines of a file, on the default scene. A bad file changes nothing.
    fn load(&mut self, path: &str, out: &mut Vec<Event>) {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => {
                out.push(Event::Err(format!("{path}: {e}")));
                return;
            }
        };
        let mut entries = Vec::new();
        for (n, raw) in text.lines().enumerate() {
            let line = raw.trim();
            match parse(line) {
                Ok(None) => {}
                Ok(Some(cmd)) if matches!(cmd.class(), Class::Scene | Class::Live) => {
                    entries.push(Entry { line: line.to_string(), cmd, says: Vec::new(), evidence: None });
                }
                Ok(Some(_)) => {
                    out.push(Event::Err(format!("{path}: line {}: not a scene or talk line: {line}", n + 1)));
                    return;
                }
                Err(e) => {
                    out.push(Event::Err(format!("{path}: line {}: {e}", n + 1)));
                    return;
                }
            }
        }
        let base = Scene::default();
        let built = folded(&base, &entries).and_then(|scene| rebuild(base.clone(), scene, entries));
        match built {
            Ok((fresh, notes, _, _)) => {
                let count = fresh.log.len();
                *self = fresh;
                out.extend(notes);
                out.push(Event::Info(format!("loaded {count} lines from {path}")));
            }
            Err(e) => out.push(Event::Err(e)),
        }
    }

    /// Writes a suite of one scenario that says the said lines in order. A line the format cannot carry is written
    /// as a comment and named in an `Info`.
    fn export(&self, path: &str, out: &mut Vec<Event>) {
        let (text, skipped) = match self.suite_text() {
            Ok(v) => v,
            Err(e) => {
                out.push(Event::Err(e));
                return;
            }
        };
        match std::fs::write(path, text) {
            Ok(()) => {
                for line in skipped {
                    out.push(Event::Info(format!("not carried by the format: {line}")));
                }
                out.push(Event::Info(format!("exported to {path}")));
            }
            Err(e) => out.push(Event::Err(format!("{path}: {e}"))),
        }
    }

    /// The suite text and the lines it could not carry.
    fn suite_text(&self) -> Result<(String, Vec<String>), String> {
        let world = self.town.sim.world();
        let s = &self.scene;
        let mut header = vec![
            "suite talk".to_string(),
            "scenario talk-1".to_string(),
            format!("seed {}", s.seed),
            format!("profile {}", s.profile),
            format!("resident id {}", self.who.0),
        ];
        if s.small {
            header.push("town small".to_string());
        }
        if s.lived > 0 {
            header.push(format!("lived {}", s.lived));
        }
        if let Some(place) = &s.place {
            header.push(format!("place {place}"));
        }
        header.push(format!("time {:02}:{:02}", s.time / 3600, s.time % 3600 / 60));
        for (k, v) in &s.traits {
            header.push(format!("trait {k}={v}"));
        }
        for ((_, at), (id, _)) in s.others.iter().zip(&self.by) {
            header.push(format!("bystander id {} at {at}", id.0));
        }
        let mut body = Vec::new();
        let mut skipped = Vec::new();
        let mut said = false;
        for line in s.lines().into_iter().filter(|l| l.starts_with("/leader") || l.starts_with("/switch")) {
            skipped.push(line);
        }
        for e in &self.log {
            match &e.cmd {
                Command::Say(text) => body.push(format!("say {text}")),
                Command::Whisper(text) => body.push(format!("whisper {text}")),
                Command::To { name, text } => {
                    let first = |id: &kernel::PersonId| first_name(&world.people[id.index()].name);
                    if first(&self.who).eq_ignore_ascii_case(name) {
                        body.push(format!("say {text}"));
                    } else if let Some(k) = self.by.iter().position(|(id, _)| first(id).eq_ignore_ascii_case(name)) {
                        body.push(format!("ask{} {text}", k + 1));
                    } else {
                        skipped.push(e.line.clone());
                        continue;
                    }
                }
                Command::Wait(w) => body.push(match w {
                    crate::dialogs::scenario::Wait::Secs(n) => format!("wait {}", play::span_text(*n)),
                    crate::dialogs::scenario::Wait::NextDay => "wait next day".to_string(),
                }),
                Command::Mood(_) if !said => header.push(format!("mood {}", e.line.trim_start_matches("/mood ").trim())),
                Command::Hunger(v) if !said => header.push(format!("need hunger={v}")),
                Command::Open(_) | Command::Mood(_) | Command::Hunger(_) | Command::Coins { .. } | Command::Believe { .. } | Command::Stock { .. } | Command::Offer { .. } | Command::Knows { .. } => {
                    skipped.push(e.line.clone());
                    continue;
                }
                _ => continue,
            }
            if is_said(&e.cmd) {
                said = true;
            }
        }
        if !said {
            return Err("no line is said, so there is nothing to export".into());
        }
        let mut lines = header;
        lines.extend(body);
        lines.extend(skipped.iter().map(|l| format!("# not carried: {l}")));
        lines.push("end".into());
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        Ok((text, skipped))
    }

    /// Plays the session again with `line` added, and reports for each said line whose replies differ.
    /// A scene line is appended to the log; a live line goes in before the first said line. This session is not
    /// changed.
    fn compare(&self, line: &str, out: &mut Vec<Event>) {
        let cmd = match parse(line) {
            Ok(Some(c)) => c,
            _ => {
                out.push(Event::Err("usage: /compare LINE".into()));
                return;
            }
        };
        let mut entries: Vec<Entry> = self.log.clone();
        let inserted = if cmd.class() == Class::Scene {
            entries.push(Entry { line: line.trim().to_string(), cmd, says: Vec::new(), evidence: None });
            None
        } else {
            let at = entries.iter().position(|e| is_said(&e.cmd)).unwrap_or(entries.len());
            entries.insert(at, Entry { line: line.trim().to_string(), cmd, says: Vec::new(), evidence: None });
            Some(at)
        };
        let alt = folded(&self.base, &entries).and_then(|scene| rebuild(self.base.clone(), scene, entries));
        let (alt, _, _, _) = match alt {
            Ok(v) => v,
            Err(e) => {
                out.push(Event::Err(e));
                return;
            }
        };
        let mut differs = false;
        for (i, e) in self.log.iter().enumerate() {
            if !is_said(&e.cmd) {
                continue;
            }
            let j = match inserted {
                Some(at) if i >= at => i + 1,
                _ => i,
            };
            let with = &alt.log[j];
            if e.says == with.says && e.evidence == with.evidence {
                continue;
            }
            differs = true;
            out.push(Event::Info(format!("line: {}", e.line)));
            push_replies(out, "  now", &e.says);
            push_replies(out, &format!("  with {}", line.trim()), &with.says);
            if e.evidence != with.evidence {
                out.push(Event::Info("  decision, delivery or state effects differ".into()));
            }
        }
        if !differs {
            out.push(Event::Info("no reply differs".into()));
        }
    }
}

/// The replies of one talk as `Info` lines: each `Say` as `prefix: who: text`, or `prefix: no reply`.
fn push_replies(out: &mut Vec<Event>, prefix: &str, says: &[Event]) {
    let mut any = false;
    for e in says {
        if let Event::Say { who, text } = e {
            any = true;
            out.push(Event::Info(format!("{prefix}: {who}: {text}")));
        }
    }
    if !any {
        out.push(Event::Info(format!("{prefix}: no reply")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chatlab::session::Scene;
    use crate::dialogs::scenario::{parse_suite, Step};

    fn temp(name: &str) -> String {
        std::env::temp_dir().join(format!("talk-a-{}-{name}", std::process::id())).to_string_lossy().to_string()
    }

    fn is_err(e: &Event) -> bool {
        matches!(e, Event::Err(_))
    }

    #[test]
    fn a_saved_talk_loads_to_the_same_replies() {
        crate::kept_tests::on_kept(|| {
        let path = temp("save.talk");
        let mut a = Session::new(Scene::default()).unwrap();
        a.apply("Hello.");
        a.apply("/trait warmth=95");
        let saved = a.apply(&format!("/save {path}"));
        assert!(saved.iter().any(|e| matches!(e, Event::Info(t) if t.starts_with("saved "))), "{saved:?}");
        let mut b = Session::new(Scene::default()).unwrap();
        let loaded = b.apply(&format!("/load {path}"));
        assert!(!loaded.iter().any(is_err), "{loaded:?}");
        assert_eq!(a.apply("How are you today?"), b.apply("How are you today?"));
        std::fs::remove_file(&path).ok();
        })
    }

    #[test]
    fn an_export_is_a_suite_the_scenario_format_accepts_with_the_said_lines_in_order() {
        crate::kept_tests::on_kept(|| {
        let path = temp("export.txt");
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello.");
        s.apply("/wait 30m");
        s.apply("How are you today?");
        let events = s.apply(&format!("/export {path}"));
        assert!(!events.iter().any(is_err), "{events:?}");
        let text = std::fs::read_to_string(&path).unwrap();
        let suite = parse_suite("talk", &text).unwrap();
        let said: Vec<String> = suite.scenarios[0]
            .steps
            .iter()
            .filter_map(|st| match st {
                Step::Say(t, _) => Some(t.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(said, vec!["Hello.".to_string(), "How are you today?".to_string()]);
        std::fs::remove_file(&path).ok();
        })
    }

    #[test]
    fn a_compare_leaves_the_session_as_it_was_and_says_when_nothing_differs() {
        crate::kept_tests::on_kept(|| {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello.");
        let status = s.status();
        let log_len = s.log.len();
        let events = s.apply("/compare /switch ladder off");
        assert!(!events.iter().any(is_err), "{events:?}");
        assert_eq!(s.status(), status);
        assert_eq!(s.log.len(), log_len);
        let same = s.apply("/compare /seed 1");
        assert!(same.contains(&Event::Info("no reply differs".into())), "{same:?}");
        })
    }

    #[test]
    fn a_knows_line_gives_a_kept_answer_and_is_replayed_after_a_rebuild() {
        crate::kept_tests::on_kept(|| {
        let mut s = Session::new(Scene::default()).unwrap();
        let events = s.apply("/knows \"The bread is dear this week.\"");
        assert!(!events.iter().any(is_err), "{events:?}");
        assert!(events.iter().any(|e| matches!(e, Event::Info(t) if t.starts_with("kept: "))), "{events:?}");
        assert_eq!(s.log.len(), 1, "a knows line is logged");
        let rebuilt = s.apply("/trait warmth=50");
        assert!(!rebuilt.iter().any(|e| matches!(e, Event::Info(t) if t.starts_with("replay: "))), "{rebuilt:?}");
        assert!(s.log.iter().any(|e| matches!(e.cmd, Command::Knows { .. })), "the knows line is kept through the rebuild");
        })
    }

    /// The answer of `/knows`: what the listener made of the line, taken right after it was said.
    fn kept_of(events: &[Event]) -> String {
        events
            .iter()
            .find_map(|e| match e {
                Event::Info(t) if t.starts_with("kept: ") => Some(t.clone()),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no kept answer in {events:?}"))
    }

    #[test]
    fn a_knows_line_from_the_visitor_is_stored_not_not_taken_in() {
        crate::kept_tests::on_kept(|| {
        let mut s = Session::new(Scene::default()).unwrap();
        let events = s.apply("/knows \"Fana is my friend.\"");
        assert_eq!(kept_of(&events), "kept: stored", "{events:?}");
        })
    }

    #[test]
    fn a_knows_line_from_a_resident_is_stored_and_shows_in_memory() {
        crate::kept_tests::on_kept(|| {
        let mut s = Session::new(Scene::default()).unwrap();
        let events = s.apply("/knows \"Alta gave Fana the bread.\" from smith");
        assert_eq!(kept_of(&events), "kept: stored", "{events:?}");
        let memory = s.apply("/memory");
        assert!(
            memory.iter().any(|e| matches!(e, Event::Info(t) if t.starts_with("Give: agent Alta, patient Fana"))),
            "{memory:?}"
        );
        })
    }

    #[test]
    fn heard_after_a_resident_tells_the_visitor_names_the_visitor_and_does_not_panic() {
        crate::kept_tests::on_kept(|| {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("/knows \"Alta gave Fana the bread.\" from smith");
        let first = s.apply("/heard");
        assert!(!first.iter().any(is_err), "{first:?}");
        assert!(first.iter().any(|e| matches!(e, Event::Info(t) if t.starts_with("heard you "))), "{first:?}");
        assert_eq!(s.apply("/heard"), first, "a look twice gives the same lines");
        })
    }

    #[test]
    fn heard_with_the_visitor_or_an_unknown_id_in_the_list_is_named_without_indexing_past_the_residents() {
        crate::kept_tests::on_kept(|| {
        use town::speech::Reach;
        let mut s = Session::new(Scene::default()).unwrap();
        let visitor = s.visitor;
        s.last_heard = Some(vec![(visitor, Reach::Heard), (kernel::PersonId(visitor.0 + 50), Reach::Ignored)]);
        let lines = s.apply("/heard");
        assert_eq!(
            lines,
            vec![Event::Info("heard you heard".into()), Event::Info(format!("heard person {} ignored", visitor.0 + 50))]
        );
        s.last_heard = Some(Vec::new());
        assert_eq!(s.apply("/heard"), vec![Event::Info("heard: nobody".into())]);
        })
    }
}
