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
