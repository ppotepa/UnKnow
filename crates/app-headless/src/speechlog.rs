//! `--speech-log PATH`: the organic speech records of a headless run, written as text at the
//! end of each day, for `trace speech PATH` to check. Read-only: nothing here changes the
//! town or its hash, and with `--speech old` the file stays empty.
//!
//! One record per line, in this order of writing (each id once, emissions before deliveries):
//!
//! - `emit id=N at=S speaker=W target=T volume=V place=X,Y,R text="..."`
//! - `heard id=N listener=W clarity=C speaker_seen=P address=A text="..."`
//!
//! `W` is `pN` for a resident or `visitor` for the visitor. `T` is also `open`, `self` or `gN`.
//! `V` is `whisper`, `say` or `call`. `R` is the room's place number, or `-` outdoors.
//! `P` is `pN` (known), `seen` or `unseen`; the description of a seen speaker is not kept.
//! `A` is `me`, `open`, `unknown` or `other:P`. `C` is the clarity in 0..=65535.
//! The text is the surface, with `\\`, `\"`, `\n` and `\r` escaped.

use std::fs::File;
use std::io::{self, BufWriter, Write};

use town::organic::{PerceivedAddress, PerceivedSpeaker, SpeechEmission, SpeechTarget};
use town::speech::{Chat, Volume};

use kernel::PersonId;

/// The file being written, and how many records of each kind have been accounted for (written
/// or reported as a gap), counted in the town's monotonic totals.
pub struct SpeechLog {
    out: BufWriter<File>,
    emitted: u64,
    heard: u64,
}

impl SpeechLog {
    /// Creates the file; an existing file is refused.
    pub fn create(path: &str) -> io::Result<SpeechLog> {
        Ok(SpeechLog { out: BufWriter::new(File::create_new(path)?), emitted: 0, heard: 0 })
    }

    /// Writes what is new since the last call: the emissions, then the deliveries of them.
    /// Call it often (every few simulated minutes): the town keeps only its last 256 of each
    /// kind. When records were lost anyway, a `speech-log-gap` line says which (by sequence
    /// number, counted from 1) instead of failing, and the validator reports it.
    pub fn append(&mut self, town: &crate::Town) -> io::Result<()> {
        let chat = town.life.chat();
        let names = Names { chat, people: town.sim.world().people.len() as u32 };
        let (total_emitted, total_heard) = chat.totals();
        let emissions = chat.emissions();
        let (from, fresh) = fresh_part(emissions.len(), total_emitted, self.emitted);
        if let Some((first, last)) = from {
            writeln!(self.out, "speech-log-gap from={first} to={last} kind=emit")?;
        }
        for e in &emissions[fresh..] {
            writeln!(self.out, "{}", emit_line(&names, e)?)?;
        }
        self.emitted = self.emitted.max(total_emitted);

        let heard = chat.heard_log();
        let (from, fresh) = fresh_part(heard.len(), total_heard, self.heard);
        if let Some((first, last)) = from {
            writeln!(self.out, "speech-log-gap from={first} to={last} kind=heard")?;
        }
        for h in &heard[fresh..] {
            writeln!(self.out, "{}", heard_line(&names, h)?)?;
        }
        self.heard = self.heard.max(total_heard);
        Ok(())
    }

    /// Flushes the file, reporting any write error.
    pub fn finish(mut self) -> io::Result<()> {
        self.out.flush()
    }
}

/// Of a kept buffer of `len` records whose newest is number `total`, with `written` numbers
/// already accounted for: the lost range (first, last), if any, and the index where the
/// unwritten records start.
fn fresh_part(len: usize, total: u64, written: u64) -> (Option<(u64, u64)>, usize) {
    let new = total.saturating_sub(written);
    let kept = len as u64;
    if new > kept {
        (Some((written + 1, total - kept)), 0)
    } else {
        (None, (kept - new) as usize)
    }
}

/// Names people as the file does: a resident by number, the visitor by word.
struct Names<'a> {
    chat: &'a Chat,
    people: u32,
}

impl Names<'_> {
    fn who(&self, id: PersonId) -> io::Result<String> {
        if self.chat.visitors().iter().any(|v| v.who == id) {
            Ok("visitor".to_string())
        } else if id.0 < self.people {
            Ok(format!("p{}", id.0))
        } else {
            Err(io::Error::other(format!("speech log: person {} is neither a resident nor the visitor", id.0)))
        }
    }

    fn speaker_seen(&self, who: &PerceivedSpeaker) -> io::Result<String> {
        match who {
            PerceivedSpeaker::Known(p) => self.who(*p),
            PerceivedSpeaker::Seen(_) => Ok("seen".to_string()),
            PerceivedSpeaker::Unseen => Ok("unseen".to_string()),
        }
    }
}

fn emit_line(names: &Names, e: &SpeechEmission) -> io::Result<String> {
    let target = match e.target {
        SpeechTarget::Open => "open".to_string(),
        SpeechTarget::Person(p) => names.who(p)?,
        SpeechTarget::Group(g) => format!("g{g}"),
        SpeechTarget::SelfTalk => "self".to_string(),
    };
    let volume = match e.volume {
        Volume::Whisper => "whisper",
        Volume::Say => "say",
        Volume::Call => "call",
    };
    let room = e.place.room.map_or("-".to_string(), |r| r.0.to_string());
    // Diagnostic (packet 2S9 measure): with UKNOWN_SPEECH_MOTIVE set, the motive of the line is
    // appended after the text. Unset, the record is the same as before.
    let motive = std::env::var_os("UKNOWN_SPEECH_MOTIVE")
        .map(|_| e.motive.map_or_else(|| "none".to_string(), |m| m.label()));
    Ok(format!(
        "emit id={} at={} speaker={} target={target} volume={volume} place={},{},{room} text={}",
        e.id.0,
        e.at.0,
        names.who(e.speaker)?,
        e.place.tile.x,
        e.place.tile.y,
        app_trace::speech_payload(&e.surface, motive.as_deref())
    ))
}

fn heard_line(names: &Names, h: &town::organic::HeardSpeech) -> io::Result<String> {
    let address = match &h.perceived_address {
        PerceivedAddress::ToMe => "me".to_string(),
        PerceivedAddress::ToOther(s) => format!("other:{}", names.speaker_seen(s)?),
        PerceivedAddress::Open => "open".to_string(),
        PerceivedAddress::Unknown => "unknown".to_string(),
    };
    Ok(format!(
        "heard id={} listener={} clarity={} speaker_seen={} address={address} text={}",
        h.speech.0,
        names.who(h.listener)?,
        h.clarity.0,
        names.speaker_seen(&h.perceived_speaker)?,
        app_trace::speech_payload(&h.perceived_surface, None)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::Journal;
    use world::Params;

    fn town(seed: u64) -> crate::Town {
        let mut town = crate::Town::new(&Params { seed, ..Params::default() }, Journal::off(), None);
        town.enable_living();
        town.set_without(&[]);
        town.enable_organic_speech();
        town
    }

    fn file(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("uknown-speechlog-{}-{name}.txt", std::process::id()))
    }

    #[test]
    fn the_two_day_organic_run_is_written_once_and_keeps_the_hash() {
        let mut plain = town(201);
        plain.run_days(2);
        let mut logged = town(201);
        let path = file("run");
        let _ = std::fs::remove_file(&path);
        let mut log = SpeechLog::create(path.to_str().unwrap()).unwrap();
        // The driver appends after every minute, so nothing outruns the bounded buffers.
        for _ in 0..2 * (kernel::GameTime::DAY / kernel::GameTime::MINUTE) {
            logged.run_days_seconds(kernel::GameTime::MINUTE as u32);
            log.append(&logged).unwrap();
        }
        log.finish().unwrap();
        assert_eq!(plain.hash(), logged.hash(), "the writer must not change the state");
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let emits = text.lines().filter(|l| l.starts_with("emit ")).count();
        let heard = text.lines().filter(|l| l.starts_with("heard ")).count();
        let (all_emits, all_heard) = logged.life.chat().totals();
        assert_eq!(emits as u64, all_emits);
        assert_eq!(heard as u64, all_heard);
        assert!(emits > 0 && heard > 0, "an organic run has speech and listeners");
        assert!(text.lines().all(|l| l.starts_with("emit ") || l.starts_with("heard ")));
        let (report, code) = app_trace::speech::check(&text);
        assert_eq!(code, 0, "{report}");
    }

    #[test]
    fn a_second_append_with_nothing_new_writes_nothing() {
        let mut t = town(201);
        t.run_days_seconds(6 * kernel::GameTime::HOUR as u32);
        let path = file("again");
        let _ = std::fs::remove_file(&path);
        let mut log = SpeechLog::create(path.to_str().unwrap()).unwrap();
        log.append(&t).unwrap();
        log.append(&t).unwrap();
        log.finish().unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let (emits, heard) = t.life.chat().totals();
        assert!(emits + heard <= 2 * 256, "the first six hours fit the buffers");
        assert_eq!(text.lines().count() as u64, emits + heard);
    }

    #[test]
    fn an_existing_file_is_refused() {
        let path = file("exists");
        std::fs::write(&path, "").unwrap();
        let refused = SpeechLog::create(path.to_str().unwrap()).is_err();
        std::fs::remove_file(&path).unwrap();
        assert!(refused);
    }

    #[test]
    fn the_unwritten_part_and_the_gap_follow_the_totals() {
        assert_eq!(fresh_part(10, 10, 0), (None, 0));
        assert_eq!(fresh_part(10, 12, 10), (None, 8));
        assert_eq!(fresh_part(10, 10, 10), (None, 10));
        assert_eq!(fresh_part(256, 300, 10), (Some((11, 44)), 0));
        assert_eq!(fresh_part(0, 0, 0), (None, 0));
    }


    mod slow {
        use super::*;

        /// Six days of town 201, run once for both tests: the state hash, how many lines were said, and what a log first
        /// appended to at the end of them holds.
        fn six_days() -> &'static (u64, u64, String) {
            static RUN: std::sync::OnceLock<(u64, u64, String)> = std::sync::OnceLock::new();
            RUN.get_or_init(|| {
                let mut t = town(201);
                t.run_days(6);
                let (e, _) = t.life.chat().totals();
                let path = file("gap");
                let _ = std::fs::remove_file(&path);
                let mut log = SpeechLog::create(path.to_str().unwrap()).unwrap();
                log.append(&t).unwrap();
                log.finish().unwrap();
                let text = std::fs::read_to_string(&path).unwrap();
                std::fs::remove_file(&path).unwrap();
                (t.hash(), e, text)
            })
        }

        #[test]
        fn busy_day_loses_no_line() {
            // The straight run and the logged one are independent and are made at once (decision 309).
            let straight = std::thread::spawn(|| six_days().0);
            let mut logged = town(201);
            let path = file("busy");
            let _ = std::fs::remove_file(&path);
            let mut log = SpeechLog::create(path.to_str().unwrap()).unwrap();
            for _ in 0..6 * 24 * 60 {
                logged.run_days_seconds(60);
                log.append(&logged).unwrap();
            }
            log.finish().unwrap();
            let plain = straight.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic));
            assert_eq!(plain, logged.hash(), "the log and the minute steps must not change the state");
            let text = std::fs::read_to_string(&path).unwrap();
            std::fs::remove_file(&path).unwrap();
            let (e, h) = logged.life.chat().totals();
            assert!(e > 256, "the run must exceed the kept bound, made {e}");
            assert_eq!(text.lines().filter(|l| l.starts_with("emit ")).count() as u64, e);
            assert_eq!(text.lines().filter(|l| l.starts_with("heard ")).count() as u64, h);
            assert!(!text.contains("speech-log-gap"));
        }

        #[test]
        fn a_late_append_writes_a_gap_line() {
            let (_, e, text) = six_days();
            assert!(*e > 256, "made {e}");
            assert!(text.contains(&format!("speech-log-gap from=1 to={} kind=emit", e - 256)));
        }
    }
}
