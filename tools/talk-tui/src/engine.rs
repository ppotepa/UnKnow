//! The engine the screen talks to. The real one is `uknown-headless chat --serve`
//! (docs/lingua.md 17.2), run as a child process by `ProcessEngine`; `FakeEngine` answers the
//! same way without the game, so the screen can be built and tested first.

use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::protocol::{self, Event};

const STOPPED: &str = "the engine stopped";
const TIMED_OUT: &str = "the engine timed out waiting for a complete response";
const RESPONSE_LIMIT: Duration = Duration::from_secs(30);
type Cancel = Arc<dyn Fn() + Send + Sync>;

pub trait Engine {
    /// The events sent on start, without the final `done`.
    fn hello(&mut self) -> Result<Vec<Event>, String>;
    /// Sends one line; returns the answer's events, without the final `done`.
    fn send(&mut self, line: &str) -> Result<Vec<Event>, String>;

    fn cancel_handle(&self) -> Option<Cancel> {
        None
    }
}

/// Reads lines until `done` and returns the events before it. Lines that do not parse are
/// skipped; a closed channel is an error.
pub fn read_block(lines: &Receiver<String>) -> Result<Vec<Event>, String> {
    read_block_for(lines, RESPONSE_LIMIT)
}

fn read_block_for(lines: &Receiver<String>, limit: Duration) -> Result<Vec<Event>, String> {
    let deadline = Instant::now() + limit;
    let mut events = Vec::new();
    loop {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or_else(|| TIMED_OUT.to_string())?;
        let line = lines.recv_timeout(remaining).map_err(|reason| match reason {
            RecvTimeoutError::Timeout => TIMED_OUT.to_string(),
            RecvTimeoutError::Disconnected => STOPPED.to_string(),
        })?;
        match protocol::parse(&line) {
            Some(Event::Done) => return Ok(events),
            Some(event) => events.push(event),
            None => {}
        }
    }
}

/// Where the engine program is: `--engine` if given, else the environment variable, else the
/// program beside this one. The first one given is used; Err names it when the file is not there.
pub fn engine_path(
    argument: Option<&str>,
    environment: Option<&str>,
    sibling: &Path,
    exists: impl Fn(&Path) -> bool,
) -> Result<PathBuf, String> {
    let (source, path) = match (argument, environment) {
        (Some(path), _) => ("--engine", PathBuf::from(path)),
        (None, Some(path)) => ("UKNOWN_HEADLESS", PathBuf::from(path)),
        (None, None) => ("beside this program", sibling.to_path_buf()),
    };
    if exists(&path) {
        Ok(path)
    } else {
        Err(format!(
            "uknown-headless not found at {} (from {source})",
            path.display()
        ))
    }
}

/// `uknown-headless chat --serve [--scene FILE]` as a child process: lines in on stdin, events
/// out of stdout.
pub struct ProcessEngine {
    child: Arc<Mutex<Option<Child>>>,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
}

impl ProcessEngine {
    pub fn start(program: &Path, scene: Option<&Path>) -> io::Result<ProcessEngine> {
        let mut command = Command::new(program);
        command.arg("chat").arg("--serve");
        if let Some(scene) = scene {
            command.arg("--scene").arg(scene);
        }
        Self::spawn(command)
    }

    fn spawn(mut command: Command) -> io::Result<ProcessEngine> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let stdin = child.stdin.take();
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("the engine has no stdout"))?;
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(ProcessEngine {
            child: Arc::new(Mutex::new(Some(child))),
            stdin,
            lines,
        })
    }
}

impl Engine for ProcessEngine {
    fn cancel_handle(&self) -> Option<Cancel> {
        let child = Arc::clone(&self.child);
        Some(Arc::new(move || {
            if let Ok(mut guard) = child.lock() {
                if let Some(child) = guard.as_mut() {
                    let _ = child.kill();
                }
            }
        }))
    }

    fn hello(&mut self) -> Result<Vec<Event>, String> {
        read_block(&self.lines)
    }

    fn send(&mut self, line: &str) -> Result<Vec<Event>, String> {
        let stdin = self
            .stdin
            .as_mut()
            .ok_or_else(|| STOPPED.to_string())?;
        stdin
            .write_all(line.as_bytes())
            .and_then(|_| stdin.write_all(b"\n"))
            .and_then(|_| stdin.flush())
            .map_err(|_| STOPPED.to_string())?;
        read_block(&self.lines)
    }
}

impl Drop for ProcessEngine {
    /// Reap the owned process on the worker. A stalled engine cannot keep it running.
    fn drop(&mut self) {
        self.stdin.take();
        let child = self.child.lock().ok().and_then(|mut guard| guard.take());
        if let Some(mut child) = child {
            if !matches!(child.try_wait(), Ok(Some(_))) {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}

/// A request for the engine, run on the worker's thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Job {
    Hello,
    Send(String),
}

pub type Answer = Result<Vec<Event>, String>;

/// Runs an engine on its own thread: requests go in one channel, answers come back in another,
/// so the screen stays live while the engine works.
pub struct Worker {
    jobs: Option<Sender<Job>>,
    answers: Receiver<Answer>,
    cancel: Option<Cancel>,
    stopped: bool,
}

impl Worker {
    pub fn start(mut engine: Box<dyn Engine + Send>) -> Worker {
        let (jobs, job_queue) = mpsc::channel::<Job>();
        let (answer_sender, answers) = mpsc::channel::<Answer>();
        let cancel = engine.cancel_handle();
        thread::spawn(move || {
            for job in job_queue {
                let answer = match job {
                    Job::Hello => engine.hello(),
                    Job::Send(line) => engine.send(&line),
                };
                let failed = answer.is_err();
                if answer_sender.send(answer).is_err() || failed {
                    break;
                }
            }
        });
        Worker {
            jobs: Some(jobs),
            answers,
            cancel,
            stopped: false,
        }
    }

    /// Queues a request; Err once the engine has stopped.
    pub fn ask(&mut self, job: Job) -> Result<(), String> {
        let sent = match &self.jobs {
            Some(jobs) => jobs.send(job).is_ok(),
            None => false,
        };
        if sent {
            Ok(())
        } else {
            self.stopped = true;
            Err(STOPPED.to_string())
        }
    }

    /// The next answer, if one has come. When the engine's thread has ended, one error comes
    /// back and then nothing more.
    pub fn try_answer(&mut self) -> Option<Answer> {
        if self.stopped {
            return None;
        }
        match self.answers.try_recv() {
            Ok(answer) => {
                self.stopped = answer.is_err();
                Some(answer)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.stopped = true;
                Some(Err(STOPPED.to_string()))
            }
        }
    }

    pub fn stopped(&self) -> bool {
        self.stopped
    }
}

impl Drop for Worker {
    /// Signal the worker and cancel the child without joining on the UI thread.
    fn drop(&mut self) {
        self.jobs.take();
        if let Some(cancel) = self.cancel.take() {
            cancel();
        }
    }
}

/// The commands of lingua.md 17.1: name with slash, the arguments as written there, a short help.
pub const COMMANDS: &[(&str, &str, &str)] = &[
    ("/to", "NAME TEXT", "say TEXT to a person of the cast"),
    ("/whisper", "TEXT", "whisper TEXT"),
    ("/wait", "30m, 2h, 1d, next day", "let game time pass"),
    ("/seed", "N", "the seed of the town; rebuilds"),
    ("/profile", "NAME", "the game profile; rebuilds"),
    ("/time", "HH:MM", "the clock; rebuilds"),
    ("/place", "WORD", "the place, any clears; rebuilds"),
    ("/cast", "SEL", "the person spoken with; rebuilds"),
    ("/add", "SEL [at N]", "a person standing by, N tiles away; rebuilds"),
    ("/remove", "NAME", "a person standing by is removed; rebuilds"),
    ("/trait", "NAME=V ...", "a temperament or character, 0 to 100, from birth; rebuilds"),
    ("/leader", "calm, neurotic, none", "the leader; rebuilds"),
    ("/switch", "NAME on, off", "an organic speech switch; rebuilds"),
    ("/mood", "NAME=V ...", "anxiety, irritability or suspicion, 0 to 100, from now on"),
    ("/hunger", "V", "hunger, 0 to 100, from now on"),
    ("/knows", "\"TEXT\" [from SEL]", "the visitor, or SEL, tells the person TEXT"),
    ("/who", "", "who is here"),
    ("/people", "", "the people of the town"),
    ("/heard", "", "the people the last line reached, and how"),
    ("/why", "", "why the last line was answered as it was"),
    ("/memory", "", "what the person remembers"),
    ("/focus", "", "the focus of the talk"),
    ("/status", "", "the state of the scene"),
    ("/undo", "", "drops the last line of the session"),
    ("/reset", "", "drops all lines of the session"),
    ("/save", "FILE", "writes the session"),
    ("/load", "FILE", "replaces the session with a file's lines"),
    ("/export", "FILE", "writes a scenario of the dialogs format"),
    ("/compare", "LINE", "replays the session with LINE and shows the replies that differ"),
    ("/help", "", "lists the commands"),
    ("/settings", "", "lists the settings"),
    ("/choices", "NAME", "lists the choices of a setting"),
];

pub struct FakeEngine {
    seed: u32,
    leader: String,
    turns: u32,
    /// Whether `/why` also gives the keys the engine added after the first six (see `why_view`).
    extended: bool,
}

impl FakeEngine {
    pub fn new() -> Self {
        FakeEngine {
            seed: 1,
            leader: "neurotic".to_string(),
            turns: 0,
            extended: false,
        }
    }

    /// A fake whose `/why` answers like the engine after the turn reader's observation: with `chosen_moves`, `limit`,
    /// the observer's and the used moves, the tie count and a key this build does not know.
    #[cfg(test)]
    pub fn with_extended_why() -> Self {
        FakeEngine { extended: true, ..FakeEngine::new() }
    }

    /// The seven status events that end every answer.
    fn status(&self) -> Vec<Event> {
        let status = |key: &str, value: &str| Event::Status {
            key: key.to_string(),
            value: value.to_string(),
        };
        vec![
            status("seed", &self.seed.to_string()),
            status("profile", "full"),
            status("clock", "10:00"),
            status("place", "any"),
            status("cast", "Wina"),
            status("listening", "on"),
            status("focus", "on"),
        ]
    }

    fn answer(&mut self, line: &str) -> Vec<Event> {
        if line.trim().is_empty() || line.starts_with('#') {
            return Vec::new();
        }
        if !line.starts_with('/') {
            self.turns += 1;
            return vec![Event::Say {
                who: "Wina".to_string(),
                text: format!("You said: {}", line),
            }];
        }
        let mut parts = line.splitn(2, ' ');
        let name = parts.next().unwrap_or("");
        let rest = parts.next().unwrap_or("").trim();
        match name {
            "/help" => COMMANDS
                .iter()
                .map(|(name, args, help)| Event::Cmd {
                    name: name.to_string(),
                    args: args.to_string(),
                    help: help.to_string(),
                })
                .collect(),
            "/settings" => self.settings(),
            "/choices" => choices(rest),
            "/why" => self.why(),
            "/seed" => match rest.parse::<u32>() {
                Ok(seed) => {
                    self.seed = seed;
                    vec![Event::Info("rebuilt".to_string())]
                }
                Err(_) => vec![Event::Err("seed takes a number: /seed N".to_string())],
            },
            "/leader" => match rest {
                "calm" | "neurotic" | "none" => {
                    self.leader = rest.to_string();
                    vec![Event::Info("rebuilt".to_string())]
                }
                _ => vec![Event::Err("leader takes calm, neurotic or none".to_string())],
            },
            _ if COMMANDS.iter().any(|(known, _, _)| *known == name) => {
                vec![Event::Info("ok (fake)".to_string())]
            }
            _ => vec![Event::Err(format!("unknown command {}; try /help", name))],
        }
    }

    fn settings(&self) -> Vec<Event> {
        let opt = |key: &str, value: &str, choices: &[&str]| Event::Opt {
            key: key.to_string(),
            value: value.to_string(),
            choices: choices.iter().map(|c| c.to_string()).collect(),
        };
        vec![
            opt("seed", &self.seed.to_string(), &[]),
            opt("profile", "full", &["full", "dev"]),
            opt("time", "10:00", &[]),
            opt("place", "any", &[]),
            opt("leader", &self.leader, &["calm", "neurotic", "none"]),
            opt("switch ladder", "on", &["on", "off"]),
            opt("switch focus", "on", &["on", "off"]),
        ]
    }

    fn why(&self) -> Vec<Event> {
        let why = |key: &str, value: &str| Event::Why {
            key: key.to_string(),
            value: value.to_string(),
        };
        let mut events = vec![
            why("read", "yes"),
            why("unknown", "none"),
            why("kept", "yes"),
            why("reply", &format!("turn {}", self.turns)),
            why("listening", "calm"),
            why("focus", "Wina"),
        ];
        if self.extended {
            events.extend([
                why("chosen_moves", "none"),
                why("limit", "unspecified"),
                why("observer_moves", "mcl1 A || mcl1 B"),
                why("used_moves", "mcl1 B"),
                why("tied", "2"),
                why("a_key_from_the_future", "x"),
            ]);
        }
        events
    }
}

impl Default for FakeEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// The choices of `/choices NAME`; empty for a name the fake does not know.
fn choices(name: &str) -> Vec<Event> {
    let pairs: &[(&str, &str)] = match name {
        "cast" | "add" | "remove" => &[("keeper", "the keeper"), ("smith", "the smith")],
        "leader" => &[("calm", "calm"), ("neurotic", "neurotic"), ("none", "no leader")],
        "trait" => &[("warmth=", "warmth, 0 to 100"), ("gossip=", "gossip, 0 to 100")],
        "switch" => &[("ladder on", "ladder on"), ("ladder off", "ladder off")],
        "wait" => &[("30m", "30 minutes"), ("2h", "2 hours"), ("next day", "until the next day")],
        _ => &[],
    };
    pairs
        .iter()
        .map(|(value, label)| Event::Choice {
            value: value.to_string(),
            label: label.to_string(),
        })
        .collect()
}

impl Engine for FakeEngine {
    fn hello(&mut self) -> Result<Vec<Event>, String> {
        let mut events = vec![Event::Hello(1)];
        events.extend(self.status());
        Ok(events)
    }

    fn send(&mut self, line: &str) -> Result<Vec<Event>, String> {
        let mut events = self.answer(line);
        events.extend(self.status());
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status_value(events: &[Event], wanted: &str) -> Option<String> {
        events.iter().find_map(|event| match event {
            Event::Status { key, value } if key == wanted => Some(value.clone()),
            _ => None,
        })
    }

    #[test]
    fn hello_is_version_and_status() {
        let events = FakeEngine::new().hello().unwrap();
        assert_eq!(events[0], Event::Hello(1));
        assert_eq!(events.len(), 8);
        assert_eq!(status_value(&events, "seed").as_deref(), Some("1"));
    }

    #[test]
    fn every_answer_ends_with_the_seven_status_events() {
        let mut engine = FakeEngine::new();
        for line in ["hello there", "/help", "/nope", "/seed 3"] {
            let events = engine.send(line).unwrap();
            let tail = &events[events.len() - 7..];
            assert!(tail.iter().all(|e| matches!(e, Event::Status { .. })));
        }
    }

    #[test]
    fn plain_text_is_answered_by_wina() {
        let events = FakeEngine::new().send("good morning").unwrap();
        assert_eq!(
            events[0],
            Event::Say {
                who: "Wina".to_string(),
                text: "You said: good morning".to_string(),
            }
        );
    }

    #[test]
    fn help_lists_every_command_of_the_table() {
        let events = FakeEngine::new().send("/help").unwrap();
        let names: Vec<&str> = events
            .iter()
            .filter_map(|event| match event {
                Event::Cmd { name, .. } => Some(name.as_str()),
                _ => None,
            })
            .collect();
        let wanted: Vec<&str> = COMMANDS.iter().map(|(name, _, _)| *name).collect();
        assert_eq!(names, wanted);
    }

    #[test]
    fn seed_shows_in_settings_and_in_status() {
        let mut engine = FakeEngine::new();
        let answer = engine.send("/seed 5").unwrap();
        assert_eq!(answer[0], Event::Info("rebuilt".to_string()));
        assert_eq!(status_value(&answer, "seed").as_deref(), Some("5"));

        let settings = engine.send("/settings").unwrap();
        assert!(settings.contains(&Event::Opt {
            key: "seed".to_string(),
            value: "5".to_string(),
            choices: Vec::new(),
        }));
        assert_eq!(status_value(&settings, "seed").as_deref(), Some("5"));
    }

    #[test]
    fn leader_changes_and_shows_in_settings() {
        let mut engine = FakeEngine::new();
        engine.send("/leader calm").unwrap();
        let settings = engine.send("/settings").unwrap();
        assert!(settings.contains(&Event::Opt {
            key: "leader".to_string(),
            value: "calm".to_string(),
            choices: vec!["calm".to_string(), "neurotic".to_string(), "none".to_string()],
        }));
    }

    #[test]
    fn unknown_command_is_refused() {
        let events = FakeEngine::new().send("/x").unwrap();
        assert_eq!(
            events[0],
            Event::Err("unknown command /x; try /help".to_string())
        );
    }

    #[test]
    fn table_command_is_ok_and_unknown_choices_are_empty() {
        let mut engine = FakeEngine::new();
        assert_eq!(
            engine.send("/who").unwrap()[0],
            Event::Info("ok (fake)".to_string())
        );
        let choices = engine.send("/choices nothing").unwrap();
        assert!(!choices.iter().any(|e| matches!(e, Event::Choice { .. })));
    }

    #[test]
    fn why_has_its_six_keys() {
        let events = FakeEngine::new().send("/why").unwrap();
        let keys: Vec<&str> = events
            .iter()
            .filter_map(|event| match event {
                Event::Why { key, .. } => Some(key.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(keys, ["read", "unknown", "kept", "reply", "listening", "focus"]);
    }

    fn channel_of(lines: &[&str]) -> (Sender<String>, Receiver<String>) {
        let (sender, receiver) = mpsc::channel();
        for line in lines {
            sender.send(line.to_string()).unwrap();
        }
        (sender, receiver)
    }

    #[test]
    fn the_block_skips_junk_and_stops_at_done() {
        let (_sender, lines) = channel_of(&[
            "junk here",
            "hello\t1",
            "",
            "status\tseed\t1",
            "bad\tfields\tall\tover",
            "done",
            "say\tWina\tthis belongs to the next block",
        ]);
        assert_eq!(
            read_block(&lines),
            Ok(vec![
                Event::Hello(1),
                Event::Status {
                    key: "seed".to_string(),
                    value: "1".to_string(),
                },
            ])
        );
        // The line after `done` is still waiting for the next block.
        assert_eq!(
            lines.try_recv(),
            Ok("say\tWina\tthis belongs to the next block".to_string())
        );
    }

    #[test]
    fn a_closed_channel_is_an_error_not_a_block() {
        let (sender, lines) = channel_of(&["say\tWina\tcut off before done"]);
        drop(sender);
        assert_eq!(read_block(&lines), Err("the engine stopped".to_string()));
    }

    #[test]
    fn an_empty_block_is_an_empty_answer() {
        let (_sender, lines) = channel_of(&["done"]);
        assert_eq!(read_block(&lines), Ok(Vec::new()));
    }

    #[test]
    fn a_partial_response_times_out_and_a_fresh_worker_can_respond() {
        struct PartialReply(Receiver<String>);

        impl Engine for PartialReply {
            fn hello(&mut self) -> Answer {
                read_block_for(&self.0, Duration::from_millis(10))
            }

            fn send(&mut self, _: &str) -> Answer {
                unreachable!("no requests follow a failed response")
            }
        }

        let (_sender, lines) = channel_of(&["hello\t1"]);
        let mut failed = Worker::start(Box::new(PartialReply(lines)));
        failed.ask(Job::Hello).unwrap();
        let result = failed.answers.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(result, Err(TIMED_OUT.to_string()));

        let mut fresh = Worker::start(Box::new(FakeEngine::new()));
        fresh.ask(Job::Hello).unwrap();
        let result = fresh.answers.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(result.unwrap().contains(&Event::Hello(1)));
    }

    #[test]
    #[ignore = "runs as a child of the cancellation test"]
    fn process_engine_reply_fixture() {
        let Some(mode) = std::env::var_os("UKNOWN_TUI_REPLY_FIXTURE") else { return };
        println!("
hello	1
done");
        io::stdout().flush().unwrap();
        let mut request = String::new();
        io::stdin().read_line(&mut request).unwrap();
        assert_eq!(request.trim_end(), "Hello.");
        println!("say	Wina	Hello.");
        if mode == "complete" {
            println!("done");
        } else {
            io::stdout().flush().unwrap();
            std::fs::write(mode, b"partial reply").unwrap();
            io::stdin().read_line(&mut request).unwrap();
        }
    }

    #[test]
    fn a_real_child_stalled_mid_reply_is_cancelled_and_a_new_one_replies() {
        struct Tracked {
            engine: Option<ProcessEngine>,
            dropped: Sender<()>,
        }

        impl Engine for Tracked {
            fn hello(&mut self) -> Answer {
                self.engine.as_mut().unwrap().hello()
            }

            fn send(&mut self, line: &str) -> Answer {
                self.engine.as_mut().unwrap().send(line)
            }

            fn cancel_handle(&self) -> Option<Cancel> {
                self.engine.as_ref().unwrap().cancel_handle()
            }
        }

        impl Drop for Tracked {
            fn drop(&mut self) {
                drop(self.engine.take());
                let _ = self.dropped.send(());
            }
        }

        let child = |mode: &std::ffi::OsStr| {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command.args(["--exact", "engine::tests::process_engine_reply_fixture", "--ignored", "--nocapture"]);
            command.env("UKNOWN_TUI_REPLY_FIXTURE", mode);
            ProcessEngine::spawn(command).expect("spawn protocol fixture")
        };
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let marker = std::env::temp_dir().join(format!("uknown-tui-partial-{}-{nonce}", std::process::id()));
        let (dropped, observed) = mpsc::channel();
        let engine = child(marker.as_os_str());
        let child_slot = Arc::clone(&engine.child);
        let mut worker = Worker::start(Box::new(Tracked { engine: Some(engine), dropped }));
        let limit = Duration::from_secs(5);
        worker.ask(Job::Hello).unwrap();
        assert_eq!(worker.answers.recv_timeout(limit).unwrap(), Ok(vec![Event::Hello(1)]));
        worker.ask(Job::Send("Hello.".into())).unwrap();
        let deadline = Instant::now() + limit;
        while !marker.is_file() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        let partial = std::fs::read(&marker);
        let _ = std::fs::remove_file(&marker);
        assert_eq!(partial.unwrap(), b"partial reply");
        assert!(matches!(worker.answers.try_recv(), Err(TryRecvError::Empty)));
        drop(worker);
        observed.recv_timeout(limit).expect("worker reaped the cancelled process");
        assert!(child_slot.lock().unwrap().is_none());

        let mut fresh = Worker::start(Box::new(child(std::ffi::OsStr::new("complete"))));
        fresh.ask(Job::Hello).unwrap();
        assert_eq!(fresh.answers.recv_timeout(limit).unwrap(), Ok(vec![Event::Hello(1)]));
        fresh.ask(Job::Send("Hello.".into())).unwrap();
        assert_eq!(fresh.answers.recv_timeout(limit).unwrap(), Ok(vec![Event::Say {
            who: "Wina".into(), text: "Hello.".into(),
        }]));
    }

    #[test]
    fn the_engine_path_is_the_argument_then_the_environment_then_the_sibling() {
        let sibling = Path::new("D:/bin/uknown-headless.exe");
        let everything = |_: &Path| true;

        let chosen = engine_path(Some("X:/a.exe"), Some("X:/b.exe"), sibling, everything);
        assert_eq!(chosen, Ok(PathBuf::from("X:/a.exe")));

        let chosen = engine_path(None, Some("X:/b.exe"), sibling, everything);
        assert_eq!(chosen, Ok(PathBuf::from("X:/b.exe")));

        let chosen = engine_path(None, None, sibling, everything);
        assert_eq!(chosen, Ok(sibling.to_path_buf()));
    }

    #[test]
    fn a_missing_engine_names_the_place_it_looked_at() {
        let sibling = Path::new("D:/bin/uknown-headless.exe");
        let nothing = |_: &Path| false;

        let error = engine_path(Some("X:/a.exe"), None, sibling, nothing).unwrap_err();
        assert!(error.contains("X:/a.exe"));
        assert!(error.contains("--engine"));

        let error = engine_path(None, Some("X:/b.exe"), sibling, nothing).unwrap_err();
        assert!(error.contains("UKNOWN_HEADLESS"));

        let error = engine_path(None, None, sibling, nothing).unwrap_err();
        assert!(error.contains("D:/bin/uknown-headless.exe"));
        assert!(error.contains("beside this program"));
    }

    /// Needs the built engine: `UKNOWN_HEADLESS=<path to uknown-headless.exe>` and
    /// `cargo test ... -- --ignored`. Not run by the ordinary gate.
    #[test]
    #[ignore]
    fn the_real_engine_says_hello_back() {
        let program = std::env::var("UKNOWN_HEADLESS")
            .expect("set UKNOWN_HEADLESS to the built uknown-headless");
        let mut engine = ProcessEngine::start(Path::new(&program), None).unwrap();
        let hello = engine.hello().unwrap();
        assert!(hello.contains(&Event::Hello(1)));
        let answer = engine.send("Hello.").unwrap();
        assert!(answer.iter().any(|event| matches!(event, Event::Say { .. })));
    }
}
