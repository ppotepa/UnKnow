//! The shared immutable topology.

use core::ops::Range;
use kernel::{draw, draw_below, Fx, Hash64};

/// Stream number for every draw of this crate.
pub(crate) const STREAM: u16 = 0x4d49;

/// The ten modules, in their fixed order.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Module {
    /// Receives the inputs.
    Sensory,
    /// Selects what is attended to; its strongest unit is the focus.
    Attention,
    /// Binds sensed and remembered features.
    Association,
    /// Holds recent content.
    Working,
    /// Feeling.
    Emotion,
    /// Other people.
    Social,
    /// Expectation of what comes next.
    Prediction,
    /// Drives and wants.
    Motivation,
    /// Weighs options; the scores are read from here.
    Executive,
    /// Plans what to say.
    Language,
}

impl Module {
    /// All modules in order.
    pub const ALL: [Module; 10] = [
        Module::Sensory,
        Module::Attention,
        Module::Association,
        Module::Working,
        Module::Emotion,
        Module::Social,
        Module::Prediction,
        Module::Motivation,
        Module::Executive,
        Module::Language,
    ];
}

/// The size of a topology.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Profile {
    /// Number of units (at least 32).
    pub units: u16,
    /// Incoming recurrent edges per unit.
    pub degree: u8,
    /// Length of the input vector.
    pub inputs: u16,
    /// Number of scores read out.
    pub outputs: u16,
}

impl Profile {
    /// 64 units.
    pub const P64: Profile = Profile { units: 64, degree: 8, inputs: 32, outputs: 16 };
    /// 128 units.
    pub const P128: Profile = Profile { units: 128, degree: 10, inputs: 48, outputs: 24 };
    /// 256 units.
    pub const P256: Profile = Profile { units: 256, degree: 12, inputs: 64, outputs: 32 };
}

use Module as M;

/// Recurrent wiring: for each target module, the source modules that feed it and whether the
/// edge is inhibitory (`true`). A unit's `degree` incoming edges walk this list round-robin,
/// starting at an offset that depends on the unit, so every source is covered across the module.
///
/// | target | excitatory sources | inhibitory sources |
/// |---|---|---|
/// | Sensory | itself, Attention | |
/// | Attention | Sensory, Motivation, Working, Emotion | itself |
/// | Association | Sensory, Attention, Working, Social, itself | itself |
/// | Working | Association, Attention, itself, Executive | |
/// | Emotion | Sensory, Association, Social, Prediction | itself |
/// | Social | Sensory, Association, Emotion, Language | itself |
/// | Prediction | Association, Working, Executive, Social | Emotion |
/// | Motivation | Emotion, Prediction, Working | itself |
/// | Executive | Association, Working, Attention, Motivation, Emotion, Social, Prediction | itself |
/// | Language | Executive, Working, Social, Association | |
const WIRING: [&[(Module, bool)]; 10] = [
    &[(M::Sensory, false), (M::Attention, false)],
    &[(M::Sensory, false), (M::Motivation, false), (M::Working, false), (M::Emotion, false), (M::Attention, true)],
    &[
        (M::Sensory, false),
        (M::Attention, false),
        (M::Working, false),
        (M::Social, false),
        (M::Association, false),
        (M::Association, true),
    ],
    &[(M::Association, false), (M::Attention, false), (M::Working, false), (M::Executive, false)],
    &[(M::Sensory, false), (M::Association, false), (M::Social, false), (M::Prediction, false), (M::Emotion, true)],
    &[(M::Sensory, false), (M::Association, false), (M::Emotion, false), (M::Language, false), (M::Social, true)],
    &[(M::Association, false), (M::Working, false), (M::Executive, false), (M::Social, false), (M::Emotion, true)],
    &[(M::Emotion, false), (M::Prediction, false), (M::Working, false), (M::Motivation, true)],
    &[
        (M::Association, false),
        (M::Working, false),
        (M::Attention, false),
        (M::Motivation, false),
        (M::Emotion, false),
        (M::Social, false),
        (M::Prediction, false),
        (M::Executive, true),
    ],
    &[(M::Executive, false), (M::Working, false), (M::Social, false), (M::Association, false)],
];

/// Unit shares of the modules out of 64.
const SHARES: [usize; 10] = [8, 5, 12, 7, 5, 5, 5, 5, 8, 4];

/// Input fan-out: every input feeds two Sensory units and one unit of a secondary module.
const SECONDARY: [Module; 4] = [M::Attention, M::Emotion, M::Social, M::Motivation];

/// The structure shared by all minds. Never changes after `build`.
#[derive(Clone, Debug)]
pub struct Topology {
    pub(crate) p: Profile,
    pub(crate) bounds: [u16; 11],
    pub(crate) unit_mod: Vec<u8>,
    pub(crate) row: Vec<u32>,
    pub(crate) src: Vec<u16>,
    pub(crate) w: Vec<Fx>,
    pub(crate) inh: Vec<bool>,
    pub(crate) in_src: Vec<u16>,
    pub(crate) in_dst: Vec<u16>,
    pub(crate) in_w: Vec<Fx>,
    pub(crate) bias: Vec<Fx>,
    pub(crate) prior: Vec<Fx>,
}

fn centred(v: u64) -> i32 {
    (v >> 48) as i32 - 32768
}

impl Topology {
    /// Builds the topology; a pure function of the profile and the seed.
    pub fn build(p: Profile, seed: u64) -> Topology {
        let n = p.units as usize;
        let d = p.degree as usize;
        let mut sizes = [0i64; 10];
        for (s, share) in sizes.iter_mut().zip(SHARES) {
            *s = ((share * n / 64) as i64).max(1);
        }
        sizes[2] += n as i64 - sizes.iter().sum::<i64>();
        let mut bounds = [0u16; 11];
        for i in 0..10 {
            bounds[i + 1] = bounds[i] + sizes[i] as u16;
        }
        let mut unit_mod = Vec::with_capacity(n);
        for (i, s) in sizes.iter().enumerate() {
            unit_mod.extend(core::iter::repeat_n(i as u8, *s as usize));
        }
        let mut t = Topology {
            p,
            bounds,
            unit_mod,
            row: vec![0],
            src: Vec::new(),
            w: Vec::new(),
            inh: Vec::new(),
            in_src: Vec::new(),
            in_dst: Vec::new(),
            in_w: Vec::new(),
            bias: Vec::with_capacity(n),
            prior: Vec::new(),
        };
        for u in 0..n {
            let list = WIRING[t.unit_mod[u] as usize];
            for e in 0..d {
                let (sm, inhib) = list[(e + u) % list.len()];
                let r = t.range(sm);
                let size = r.len();
                let tag = ((u as u64) << 8) | e as u64;
                let mut pick = draw_below(seed, STREAM, 1, tag, 0, size as u32) as usize;
                if r.start + pick == u && size > 1 {
                    pick = (pick + 1) % size;
                }
                let raw = 16384 + (draw(seed, STREAM, 2, tag, 0) >> 49) as i32;
                t.src.push((r.start + pick) as u16);
                t.w.push(Fx(raw * 2 / d as i32));
                t.inh.push(inhib);
            }
            t.row.push(t.src.len() as u32);
            t.bias.push(Fx(centred(draw(seed, STREAM, 3, u as u64, 0)) >> 4));
        }
        let sens = t.range(M::Sensory);
        for i in 0..p.inputs as usize {
            let sec = t.range(SECONDARY[i % 4]);
            for f in 0..3u64 {
                let r = if f < 2 { sens.clone() } else { sec.clone() };
                let tag = ((i as u64) << 8) | f;
                let dst = r.start + draw_below(seed, STREAM, 4, tag, 0, r.len() as u32) as usize;
                let mag = 16384 + (draw(seed, STREAM, 5, tag, 0) >> 49) as i32;
                let neg = draw_below(seed, STREAM, 6, tag, 0, 4) == 0;
                t.in_src.push(i as u16);
                t.in_dst.push(dst as u16);
                t.in_w.push(Fx(if neg { -mag } else { mag }));
            }
        }
        let count = p.outputs as usize * t.range(M::Executive).len();
        for k in 0..count {
            t.prior.push(Fx(centred(draw(seed, STREAM, 7, k as u64, 0)) >> 2));
        }
        t
    }

    /// Number of units.
    pub fn units(&self) -> usize {
        self.p.units as usize
    }

    /// Number of recurrent edges, the cost of one sweep (units times degree).
    pub fn edges(&self) -> usize {
        self.src.len()
    }

    /// The profile this topology was built from.
    pub fn profile(&self) -> Profile {
        self.p
    }

    /// The unit range of a module.
    pub fn range(&self, m: Module) -> Range<usize> {
        self.bounds[m as usize] as usize..self.bounds[m as usize + 1] as usize
    }

    pub(crate) fn module_of(&self, unit: usize) -> Module {
        Module::ALL[self.unit_mod[unit] as usize]
    }

    /// A hash of the profile, structure, biases and readout prior; any change alters it.
    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        h.u16(self.p.units).u8(self.p.degree).u16(self.p.inputs).u16(self.p.outputs);
        for b in self.bounds {
            h.u16(b);
        }
        for r in &self.row {
            h.u32(*r);
        }
        for i in 0..self.src.len() {
            h.u16(self.src[i]).i32(self.w[i].0).u8(self.inh[i] as u8);
        }
        for i in 0..self.in_src.len() {
            h.u16(self.in_src[i]).u16(self.in_dst[i]).i32(self.in_w[i].0);
        }
        for b in &self.bias {
            h.i32(b.0);
        }
        for b in &self.prior {
            h.i32(b.0);
        }
        h.finish()
    }
}
