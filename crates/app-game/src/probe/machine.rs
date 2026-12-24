//! The machine: one request line to its reply. It parses the line into a typed `Cmd`, answers a
//! query at once or starts a job for the frame loop, and writes the probe's log. It holds no
//! socket, so tests run it on a `Game` directly.

use super::control::{check_line, type_into, Frames, Job, Minutes, Reply, Tap};
use super::mouse::{choose_cmd, click_cmd, drag_cmd, hover_cmd, rclick_cmd};
use super::protocol::{facing, help, parse, value, Cmd, Dir, Row};
use super::state::{inventory, look, research, speech_reply, state};
use super::walk::{goal_of, Goto, Walk};
use crate::focus::Holder;
use crate::game::Game;
use crate::side::say;
use platform::Key;
use std::io::Write;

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
            Cmd::State => {
                // the camera and what the pointer is over are read from the picture of this moment
                crate::view::settle(g);
                Submit::Reply(state(g))
            }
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

/// `examine`: acts on the nearest table, counter or shelf, and lists what is on it.
fn examine(g: &mut Game) -> Submit {
    let err = |s: &str| Submit::Reply(vec![format!("err {s}")]);
    if !g.say.on {
        return err("nothing to examine: the living world is off; start with --living on");
    }
    if !g.indoors() {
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
    // the picture of this moment, not the dark before it
    crate::view::still(&mut frame, g);
    std::fs::write(path, crate::shot::bmp(&frame)).map_err(|e| format!("cannot write {}: {e}", value(path)))?;
    Ok(Row::new("shot").kv("path", path).kv("w", w).kv("h", h).done())
}
