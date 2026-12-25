//! The text of a save: its encoding with the closing checksum, and its reading back.

use kernel::Hash64;
use town::living::Without;
use world::{Params, Tempo};

use super::input::{input_line, parse_input};
use super::session::parse_fixture;
use super::{parts, Options, FORMAT};
use crate::chat_script::Cmd;

/// What a save holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Save {
    pub engine: String,
    pub minds: String,
    pub world: u64,
    pub params: Params,
    pub opts: Options,
    pub at: u64,
    pub state: u64,
    pub ledger: u64,
    pub terrain: u64,
    /// How many events were printed, and a digest of them.
    pub events: (u64, u64),
    pub inputs: Vec<Cmd>,
    pub without: Vec<Without>,
    /// `fixture=flour` (and its variants) in the file; absent for a generated town.
    pub fixture: Option<String>,
    /// `data=<hex>`: the digest of the world's generated tables (`worldgraph::tables::DATA_ID`) the
    /// run was made with; absent in a save written before the key existed.
    pub data: Option<u64>,
}

pub(super) fn checksum(body: &str) -> u64 {
    let mut h = Hash64::new();
    h.u64(body.len() as u64).bytes(body.as_bytes());
    h.finish()
}

impl Save {
    /// The file's text.
    pub fn encode(&self) -> String {
        let mut s = String::new();
        let mut put = |line: String| {
            s.push_str(&line);
            s.push('\n');
        };
        put(FORMAT.to_string());
        put(format!("engine={}", self.engine));
        put(format!("minds={}", self.minds));
        put(format!("world={:016x}", self.world));
        if let Some(id) = self.data {
            put(format!("data={id:016x}"));
        }
        put(format!("seed={}", self.params.seed));
        put(format!("size={}", self.params.size));
        put(format!("people={}", self.params.people));
        put(format!("tile_cm={}", self.params.tile_cm));
        let t = self.params.tempo;
        put(format!("time_scale={}", t.time_scale));
        put(format!("walk={}", t.walk));
        put(format!("hurry={}", t.hurry));
        put(format!("child={}", t.child));
        put(format!("old={}", t.old));
        put(format!("player_walk={}", t.player_walk));
        put(format!("player_run={}", t.player_run));
        for line in self.opts.lines(self.params.scenario, &self.without) {
            put(line);
        }
        if let Some(f) = &self.fixture {
            put(format!("fixture={f}"));
        }
        put(format!("at={}", self.at));
        put(format!("state={:016x}", self.state));
        put(format!("ledger={:016x}", self.ledger));
        put(format!("terrain={:016x}", self.terrain));
        put(format!("events={}:{:016x}", self.events.0, self.events.1));
        put(format!("inputs={}", self.inputs.len()));
        for c in &self.inputs {
            put(input_line(c));
        }
        let sum = checksum(&s);
        s.push_str(&format!("end {sum:016x}\n"));
        s
    }

    /// Reads a save, refusing one that is of another version, cut short or edited.
    pub fn decode(text: &str) -> Result<Save, String> {
        let first = text.lines().next().unwrap_or("");
        if first != FORMAT {
            return Err(if first.starts_with("UKNOWN-SAVE-") { format!("unsupported save version {first:?}; this build reads {FORMAT}") } else { "not a save file (no UKNOWN-SAVE header)".to_string() });
        }
        let body_end = text.trim_end_matches('\n').rfind('\n').map_or(0, |i| i + 1);
        let (body, last) = text.split_at(body_end);
        let Some(sum) = last.trim_end_matches('\n').strip_prefix("end ") else {
            return Err("truncated save: there is no end line".to_string());
        };
        let mut kv = std::collections::BTreeMap::new();
        let mut raw: Vec<&str> = Vec::new();
        for line in body.lines().skip(1) {
            if let Some(rest) = line.strip_prefix("in\t") {
                raw.push(rest);
            } else if let Some((k, v)) = line.split_once('=') {
                // The encoder writes each key once; a repeat would silently replace the earlier value.
                if kv.insert(k, v).is_some() {
                    return Err(format!("duplicate key {k:?}"));
                }
            } else {
                return Err(format!("unreadable line {line:?}"));
            }
        }
        let get = |k: &str| kv.get(k).copied().ok_or_else(|| format!("truncated save: missing {k}"));
        let want: usize = get("inputs")?.parse().map_err(|_| "bad inputs count".to_string())?;
        if want != raw.len() {
            return Err(format!("truncated or edited save: it says {want} inputs and holds {}", raw.len()));
        }
        let given = u64::from_str_radix(sum, 16).map_err(|_| "bad end line".to_string())?;
        if given != checksum(body) {
            return Err("checksum mismatch: the save was edited, reordered or damaged".to_string());
        }
        let hex = |k: &str| get(k).and_then(|v| u64::from_str_radix(v, 16).map_err(|_| format!("bad {k}")));
        let num = |k: &str| get(k).and_then(|v| v.parse::<u64>().map_err(|_| format!("bad {k}")));
        let wide = |k: &str| -> Result<u16, String> { parts::narrow_u16(k, num(k)?) };
        let byte = |k: &str| -> Result<u8, String> { u8::try_from(num(k)?).map_err(|_| format!("bad {k}: more than {}", u8::MAX)) };
        let tempo = Tempo { time_scale: wide("time_scale")?, walk: wide("walk")?, hurry: wide("hurry")?, child: byte("child")?, old: byte("old")?, player_walk: wide("player_walk")?, player_run: wide("player_run")? };
        let (opts, scenario, without) = Options::from_pairs(&kv).map_err(|e| if e.starts_with("missing ") { format!("truncated save: {e}") } else { e })?;
        let events = {
            let (n, d) = get("events")?.split_once(':').ok_or("bad events")?;
            (n.parse::<u64>().map_err(|_| "bad events")?, u64::from_str_radix(d, 16).map_err(|_| "bad events")?)
        };
        let mut inputs: Vec<Cmd> = Vec::new();
        for (i, line) in raw.iter().enumerate() {
            let cmd = parse_input(i, line)?;
            if let Some(prev) = inputs.last() {
                if cmd.due() < prev.due() {
                    return Err(format!("inputs out of order: input {} is at {} before input {} at {}", i + 1, cmd.due(), i, prev.due()));
                }
            }
            inputs.push(cmd);
        }
        let fixture = match kv.get("fixture").copied() {
            None => None,
            Some(f) if parse_fixture(f).is_some() => Some(f.to_string()),
            Some(f) => return Err(format!("unknown fixture {f:?}")),
        };
        let data = match kv.get("data").copied() {
            None => None,
            Some(v) => Some(u64::from_str_radix(v, 16).map_err(|_| "bad data".to_string())?),
        };
        Ok(Save {
            fixture,
            data,
            without,
            engine: get("engine")?.to_string(),
            minds: get("minds")?.to_string(),
            world: hex("world")?,
            params: Params { seed: num("seed")?, size: parts::narrow_u16("size", num("size")?)?, people: parts::narrow_u16("people", num("people")?)?, scenario, tile_cm: wide("tile_cm")?, tempo },
            opts,
            at: num("at")?,
            state: hex("state")?,
            ledger: hex("ledger")?,
            terrain: hex("terrain")?,
            events,
            inputs,
        })
    }
}
