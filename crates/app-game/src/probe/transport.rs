//! The socket: one client at a time on 127.0.0.1, polled once a frame, no threads; and the
//! no-window run that steps the game only while a command runs.

use super::machine::{Machine, Submit};
use super::protocol::Args;
use crate::game::Game;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};

/// The longest request line taken.
const MAX_LINE: usize = 1 << 16;

/// The server: one client at a time on 127.0.0.1, polled once a frame, no threads.
pub(crate) struct Probe {
    m: Machine,
    pub(super) listener: TcpListener,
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
