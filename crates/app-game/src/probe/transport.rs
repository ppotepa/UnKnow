//! The socket: one client at a time on 127.0.0.1, polled once a frame, no threads; and the
//! no-window run that steps the game only while a command runs.

use super::machine::{Machine, Submit};
use super::protocol::Args;
use crate::game::Game;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};

/// The longest request line taken.
const MAX_LINE: usize = 1 << 16;

/// What the server needs of a client: bytes both ways, never waiting (the socket is non-blocking).
pub(super) trait Conn: Read + Write {}
impl<T: Read + Write> Conn for T {}

/// How many polls a farewell may stay unsent before the transport gives up on it.
const QUIT_POLLS: u32 = 600;

/// The server: one client at a time on 127.0.0.1, polled once a frame, no threads.
pub(crate) struct Probe {
    m: Machine,
    pub(super) listener: TcpListener,
    client: Option<Box<dyn Conn>>,
    buf: Vec<u8>,
    /// The unsent rest of the reply being written, kept between polls. While it is not empty no new command is taken.
    out: Vec<u8>,
    /// `quit` was taken: the farewell is in `out`, and the game closes once it is sent (or the transport fails).
    quitting: bool,
    /// Polls spent waiting to send the farewell.
    quit_polls: u32,
    /// The transport error that ended a farewell, to be shown once.
    error: Option<String>,
}

/// Where a reply stands after an attempt to send it.
enum Settled {
    /// All sent; carry on.
    Go,
    /// Part is still unsent; the frame goes on and the next poll continues.
    Wait,
    /// The farewell is over, sent or not.
    Quit,
}

impl Probe {
    /// Listens on 127.0.0.1 at `port` (0 for any free one). No other address is bound.
    pub(crate) fn open(port: u16, log: Option<&str>, palette: usize) -> std::io::Result<Probe> {
        let listener = TcpListener::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port))?;
        listener.set_nonblocking(true)?;
        Ok(Probe { m: Machine::new(palette, log)?, listener, client: None, buf: Vec::new(), out: Vec::new(), quitting: false, quit_polls: 0, error: None })
    }

    pub(crate) fn port(&self) -> u16 {
        self.listener.local_addr().map_or(0, |a| a.port())
    }

    /// True while a command is running, so the game must step. A reply that is still being sent is not a running
    /// command: it makes the game step no further.
    pub(crate) fn busy(&self) -> bool {
        self.m.busy()
    }

    /// The transport error that ended the probe's farewell, once.
    pub(crate) fn take_error(&mut self) -> Option<String> {
        self.error.take()
    }

    fn drop_client(&mut self, g: &mut Game) {
        self.client = None;
        self.buf.clear();
        self.out.clear();
        self.m.cancel(g);
    }

    /// Puts a reply and `end` in the outbox. The outbox is empty when this is called: no command is taken before the
    /// reply of the one before is sent.
    fn queue(&mut self, lines: &[String]) {
        let mut text = lines.join("\n");
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str("end\n");
        self.out.extend_from_slice(text.as_bytes());
    }

    /// Sends what it can of the outbox without waiting. `Err` is a transport failure.
    fn flush(&mut self) -> std::io::Result<bool> {
        let Some(s) = self.client.as_mut() else { return Err(std::io::Error::from(std::io::ErrorKind::NotConnected)) };
        while !self.out.is_empty() {
            match s.write(&self.out) {
                Ok(0) => return Err(std::io::Error::from(std::io::ErrorKind::WriteZero)),
                Ok(n) => {
                    self.out.drain(..n);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return Ok(false),
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        Ok(true)
    }

    /// Settles the outbox before anything else is done this frame.
    fn settle(&mut self, g: &mut Game) -> Settled {
        if self.out.is_empty() && !self.quitting {
            return Settled::Go;
        }
        match self.flush() {
            Ok(true) if self.quitting => Settled::Quit,
            Ok(true) => Settled::Go,
            Ok(false) if self.quitting => {
                self.quit_polls += 1;
                if self.quit_polls > QUIT_POLLS {
                    self.error = Some("probe: the farewell was not sent: the client does not read".to_string());
                    return Settled::Quit;
                }
                Settled::Wait
            }
            Ok(false) => Settled::Wait,
            Err(e) if self.quitting => {
                self.error = Some(format!("probe: the farewell was not sent: {e}"));
                Settled::Quit
            }
            Err(_) => {
                self.drop_client(g);
                Settled::Go
            }
        }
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

    /// One frame's work, before the game's step: finishes the reply being sent, takes a client, runs what it asked, and
    /// drives the running job. It never waits: a reply the client does not take yet stays in the outbox, and the next
    /// poll goes on from where this one stopped. True when the game is to close.
    pub(crate) fn poll(&mut self, g: &mut Game) -> bool {
        if self.client.is_none() && !self.quitting {
            if let Ok((s, from)) = self.listener.accept() {
                if from.ip().is_loopback() && s.set_nonblocking(true).is_ok() {
                    let _ = s.set_nodelay(true);
                    self.client = Some(Box::new(s));
                }
            }
        }
        loop {
            match self.settle(g) {
                Settled::Wait => return false,
                Settled::Quit => return true,
                Settled::Go => {}
            }
            if self.m.busy() {
                match self.m.drive(g) {
                    Some(r) => {
                        self.queue(&r);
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
                self.queue(&["err request line too long".to_string()]);
                continue;
            }
            match self.m.submit(g, &line) {
                Submit::Reply(r) => self.queue(&r),
                Submit::Started => {}
                Submit::Quit => {
                    self.queue(&["bye".to_string()]);
                    self.quitting = true;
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
    if let (Some(record), Some(log)) = (o.record.as_deref(), a.log.as_deref()) {
        crate::journal::separate_all(&[("decision file", record), ("probe log", log)])?;
    }
    let mut probe = Probe::open(a.port.unwrap_or(0), a.log.as_deref(), o.palette)?;
    eprintln!("probe listening on 127.0.0.1:{}", probe.port());
    loop {
        if probe.poll(&mut game) {
            return probe.take_error().map_or(Ok(()), |e| Err(std::io::Error::other(e)));
        }
        if probe.busy() {
            game.step();
        } else {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use world::Params;

    /// What a scripted client's `write` does, one call at a time; once the script is used up everything is taken.
    #[derive(Clone, Copy)]
    enum Step {
        Take(usize),
        Block,
        Fail(std::io::ErrorKind),
    }

    #[derive(Default)]
    struct Shared {
        /// What the client has been sent.
        got: Vec<u8>,
        /// What it says to the probe, taken once.
        said: Vec<u8>,
        script: std::collections::VecDeque<Step>,
        writes: usize,
    }

    struct Scripted(Arc<Mutex<Shared>>);

    impl Read for Scripted {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let mut s = self.0.lock().unwrap();
            if s.said.is_empty() {
                return Err(std::io::ErrorKind::WouldBlock.into());
            }
            let n = s.said.len().min(buf.len());
            buf[..n].copy_from_slice(&s.said[..n]);
            s.said.drain(..n);
            Ok(n)
        }
    }

    impl Write for Scripted {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            let mut s = self.0.lock().unwrap();
            s.writes += 1;
            let n = match s.script.pop_front() {
                Some(Step::Block) => return Err(std::io::ErrorKind::WouldBlock.into()),
                Some(Step::Fail(kind)) => return Err(kind.into()),
                Some(Step::Take(n)) => n.min(buf.len()),
                None => buf.len(),
            };
            s.got.extend_from_slice(&buf[..n]);
            Ok(n)
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn client(said: &str, script: &[Step]) -> (Probe, Arc<Mutex<Shared>>) {
        let shared = Arc::new(Mutex::new(Shared { said: said.as_bytes().to_vec(), script: script.iter().copied().collect(), ..Shared::default() }));
        let mut probe = Probe::open(0, None, 0).unwrap();
        probe.client = Some(Box::new(Scripted(shared.clone())));
        (probe, shared)
    }

    fn game() -> Game {
        Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32)
    }

    fn got(shared: &Arc<Mutex<Shared>>) -> String {
        String::from_utf8(shared.lock().unwrap().got.clone()).unwrap()
    }

    #[test]
    fn a_partial_write_then_would_block_returns_at_once_and_the_reply_arrives_whole_and_once() {
        let (mut probe, shared) = client("ping\n", &[Step::Take(3), Step::Block, Step::Take(2)]);
        let mut g = game();
        let (age, hash) = (g.age, g.hash());
        let began = std::time::Instant::now();
        assert!(!probe.poll(&mut g));
        assert!(began.elapsed() < std::time::Duration::from_millis(500), "no sleeping on a full socket");
        assert_eq!(got(&shared), "pon", "what was taken is not sent again");
        assert!(!probe.busy(), "an unsent reply is not a running command: the game takes no extra step");
        // next poll: the script gives two bytes, then the rest
        assert!(!probe.poll(&mut g));
        assert_eq!(got(&shared), "pong\nend\n", "the same bytes, in order, once");
        assert!(!probe.poll(&mut g));
        assert_eq!(got(&shared), "pong\nend\n");
        assert_eq!((g.age, g.hash()), (age, hash), "the poll itself never steps the game");
    }

    #[test]
    fn no_new_command_is_taken_until_the_reply_before_it_is_sent() {
        let (mut probe, shared) = client("ping\nping\n", &[Step::Take(1), Step::Block, Step::Block]);
        let mut g = game();
        assert!(!probe.poll(&mut g));
        assert_eq!(got(&shared), "p");
        assert!(!probe.poll(&mut g));
        assert_eq!(got(&shared), "p", "still blocked: one command run, the second waits in the buffer");
        assert!(!probe.poll(&mut g));
        // unblocked: the first reply is finished, then the second command runs, once
        assert_eq!(got(&shared), "pong\nend\npong\nend\n");
    }

    #[test]
    fn a_farewell_is_finished_over_several_polls_before_the_game_closes() {
        let (mut probe, shared) = client("quit\n", &[Step::Take(2), Step::Block]);
        let mut g = game();
        assert!(!probe.poll(&mut g), "the farewell is not all sent: the game goes on");
        assert_eq!(got(&shared), "by");
        assert!(probe.poll(&mut g), "now it is sent, and the game closes");
        assert_eq!(got(&shared), "bye\nend\n");
        assert_eq!(probe.take_error(), None);
    }

    #[test]
    fn a_farewell_that_cannot_be_sent_is_reported_not_dropped() {
        let (mut probe, shared) = client("quit\n", &[Step::Fail(std::io::ErrorKind::BrokenPipe)]);
        let mut g = game();
        assert!(probe.poll(&mut g), "a broken connection ends the probe");
        assert!(probe.take_error().is_some_and(|e| e.contains("farewell was not sent")));
        assert_eq!(got(&shared), "");
        // a client that never reads: given up after a bounded number of polls, with an error
        let (mut probe, _) = client("quit\n", &[Step::Block; 700]);
        let mut polls = 0;
        while !probe.poll(&mut g) {
            polls += 1;
            assert!(polls <= QUIT_POLLS + 1, "gave up in time");
        }
        assert!(probe.take_error().is_some());
    }

    #[test]
    fn a_broken_connection_in_the_middle_of_a_reply_drops_the_client_and_keeps_the_game_running() {
        let (mut probe, _) = client("ping\n", &[Step::Fail(std::io::ErrorKind::ConnectionReset)]);
        let mut g = game();
        assert!(!probe.poll(&mut g));
        assert!(probe.client.is_none() && probe.out.is_empty());
    }
}
