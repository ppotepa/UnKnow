//! The feelings kept apart from the tension axes, and the assembly of a whole `Affect` from the two.

use super::*;

/// The channels `Feelings` holds, in order: all but the three that `sim` tension holds.
pub const OWN: [Channel; FEELINGS] = [Joy, Relief, Hope, Gratitude, Pride, Fear, Surprise, Sadness, Anger, Shame, Guilt, Interest, Boredom];

/// How many channels `Feelings` holds.
pub const FEELINGS: usize = 13;

/// The part of a person's `Affect` that is not tension: mood and thirteen channels.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Feelings {
    pub valence: Fx,
    pub arousal: Fx,
    pub control: Fx,
    pub channels: [Unit; FEELINGS],
}

impl Feelings {
    /// The resting state of a temperament.
    pub fn rest(t: &Temperament) -> Feelings {
        let (valence, arousal, control) = mood_baseline(t);
        let base = baseline(t);
        let mut channels = [Unit::ZERO; FEELINGS];
        for (k, c) in OWN.iter().enumerate() {
            channels[k] = base[ix(*c)];
        }
        Feelings { valence, arousal, control, channels }
    }

    /// One channel.
    pub fn get(&self, c: Channel) -> Unit {
        OWN.iter().position(|o| *o == c).map_or(Unit::ZERO, |k| self.channels[k])
    }

    /// Sets one channel; a channel held by `sim` tension is ignored.
    pub fn set(&mut self, c: Channel, v: Unit) {
        if let Some(k) = OWN.iter().position(|o| *o == c) {
            self.channels[k] = v;
        }
    }

    /// Lets `minutes` pass, as `Affect::recover` does for the same channels.
    pub fn recover(&mut self, minutes: u32, t: &Temperament) {
        let mut a = Affect::assemble(Tension::ZERO, self);
        a.recover(minutes, t);
        *self = a.feelings();
    }

    pub fn digest(&self, h: &mut Hash64) {
        h.i32(self.valence.0).i32(self.arousal.0).i32(self.control.0);
        for c in &self.channels {
            h.u16(c.0);
        }
    }

    /// Fixed layout, little endian: three `i32`, then thirteen `u16`.
    pub fn encode(&self, out: &mut Vec<u8>) {
        for v in [self.valence.0, self.arousal.0, self.control.0] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for c in &self.channels {
            out.extend_from_slice(&c.0.to_le_bytes());
        }
    }

    /// Reads what `encode` wrote and the bytes used; `None` if short or out of range.
    pub fn decode(b: &[u8]) -> Option<(Feelings, usize)> {
        const LEN: usize = 12 + 2 * FEELINGS;
        if b.len() < LEN {
            return None;
        }
        let i = |k: usize| i32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]);
        let (valence, arousal, control) = (Fx(i(0)), Fx(i(4)), Fx(i(8)));
        if valence.abs() > Fx::ONE || control.abs() > Fx::ONE || arousal < Fx::ZERO || arousal > Fx::ONE {
            return None;
        }
        let mut channels = [Unit::ZERO; FEELINGS];
        for (k, c) in channels.iter_mut().enumerate() {
            *c = Unit(u16::from_le_bytes([b[12 + 2 * k], b[13 + 2 * k]]));
        }
        Some((Feelings { valence, arousal, control, channels }, LEN))
    }
}

impl Affect {
    /// The full state from the tension `sim` holds and the person's `Feelings`.
    pub fn assemble(tension: Tension, f: &Feelings) -> Affect {
        let mut channels = [Unit::ZERO; CHANNELS];
        channels[ix(Anxiety)] = tension.anxiety;
        channels[ix(Frustration)] = tension.irritability;
        channels[ix(Suspicion)] = tension.suspicion;
        for (k, c) in OWN.iter().enumerate() {
            channels[ix(*c)] = f.channels[k];
        }
        Affect { valence: f.valence, arousal: f.arousal, control: f.control, channels }
    }

    /// The `Feelings` part of the state.
    pub fn feelings(&self) -> Feelings {
        let mut channels = [Unit::ZERO; FEELINGS];
        for (k, c) in OWN.iter().enumerate() {
            channels[k] = self.channels[ix(*c)];
        }
        Feelings { valence: self.valence, arousal: self.arousal, control: self.control, channels }
    }

    /// The tension axes as `sim` stores them: anxiety, Frustration as irritability, suspicion.
    pub fn tension_axes(&self) -> Tension {
        Tension {
            anxiety: self.channels[ix(Anxiety)],
            irritability: self.channels[ix(Frustration)],
            suspicion: self.channels[ix(Suspicion)],
        }
    }

    /// One channel in percent, 0 to 100.
    pub fn percent(&self, c: Channel) -> u8 {
        pct(self.channels[ix(c)]) as u8
    }

    /// The two strongest channels, strongest first; ties go to the lower channel.
    pub fn top_two(&self) -> [(Channel, Unit); 2] {
        const ALL: [Channel; CHANNELS] = [Joy, Relief, Hope, Gratitude, Pride, Fear, Anxiety, Suspicion, Surprise, Sadness, Frustration, Anger, Shame, Guilt, Interest, Boredom];
        let mut best = [(Joy, Unit::ZERO); 2];
        let mut order: Vec<(Channel, Unit)> = ALL.iter().map(|&c| (c, self.channels[ix(c)])).collect();
        order.sort_by(|a, b| b.1.cmp(&a.1).then((a.0 as u8).cmp(&(b.0 as u8))));
        best[0] = order[0];
        best[1] = order[1];
        best
    }
}
