use std::fs::File;
use std::io::{self, BufWriter, Write};

use kernel::Hash64;
use world::Params;

pub(crate) struct RunWriter {
    out: BufWriter<File>,
    digest: Hash64,
    count: u64,
    seed: u64,
    size: u16,
    people: u16,
    days: u32,
    world: u64,
    group_conversations: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct Receipt {
    pub seed: u64,
    pub size: u16,
    pub people: u16,
    pub days: u32,
    pub world: u64,
    pub state: u64,
    pub choices: u64,
    pub digest: u64,
    pub group_conversations: bool,
}

impl Receipt {
    pub fn recorded_line(self) -> String {
        let line = format!(
            "recorded run seed:{} size:{} people:{} days:{} world:{:016x} state:{:016x} choices:{} digest:{:016x} policy:town-rules-1",
            self.seed, self.size, self.people, self.days, self.world, self.state, self.choices, self.digest
        );
        if self.group_conversations { format!("{line} group-conversations:on") } else { line }
    }
}

impl RunWriter {
    pub fn new(file: File, params: &Params, days: u32, world: u64, group_conversations: bool) -> io::Result<Self> {
        let header = if group_conversations {
            format!("TOWN-RUN-2|{}|{}|{}|{}|{:016x}|town-rules-1|group-conversations-1\n", params.seed, params.size, params.people, days, world)
        } else {
            format!("TOWN-RUN-2|{}|{}|{}|{}|{:016x}|town-rules-1\n", params.seed, params.size, params.people, days, world)
        };
        let mut out = BufWriter::new(file);
        out.write_all(header.as_bytes())?;
        let mut digest = Hash64::new();
        digest.bytes(header.as_bytes());
        Ok(Self { out, digest, count: 0, seed: params.seed, size: params.size, people: params.people, days, world, group_conversations })
    }

    pub fn row(&mut self, row: &str) -> io::Result<()> {
        if !row.starts_with("TOWN-CHOICE-1|") || row.contains(['\n', '\r']) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "noncanonical town decision row"));
        }
        self.out.write_all(row.as_bytes())?;
        self.out.write_all(b"\n")?;
        self.digest.bytes(row.as_bytes()).u8(b'\n');
        self.count = self.count.checked_add(1).ok_or_else(|| io::Error::other("decision count overflow"))?;
        Ok(())
    }

    pub fn finish(mut self, state: u64) -> io::Result<Receipt> {
        let digest = self.digest.u64(state).finish();
        writeln!(self.out, "TOWN-END-2|{}|{:016x}|{:016x}", self.count, digest, state)?;
        self.out.flush()?;
        Ok(Receipt { seed: self.seed, size: self.size, people: self.people, days: self.days, world: self.world, state, choices: self.count, digest, group_conversations: self.group_conversations })
    }
}
