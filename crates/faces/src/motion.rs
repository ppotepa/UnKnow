//! How a portrait moves: a few frames a second, each one of a small set, so that a face is drawn once for each and
//! then only shown: a new picture takes some 10 ms, a kept one nothing. Everything is a function of the frame count and the words said.

use procedural_characters::character::Pose;
use procedural_characters::speech::{phrase_timeline, Language, Viseme};

/// Steps of the game (60 a second) that one picture of a moving face stays.
pub const HOLD: u64 = 8;

/// The shape of a speaking mouth.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mouth {
    /// Not speaking: the mood's own mouth.
    #[default]
    Rest,
    /// Pressed lips: m, b, p, and between words.
    Shut,
    /// A little open: most consonants.
    Small,
    Wide,
    Open,
    Round,
}

/// What of the face is moved from its rest.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Motion {
    pub mouth: Mouth,
    /// 0 open, 1 half shut, 2 shut.
    pub lids: u8,
    /// Where the eyes look: -1 the viewer's left, 1 right.
    pub gaze: i8,
    /// The head is a pixel lower.
    pub nod: bool,
}

fn mix(seed: u64, n: u64) -> u64 {
    let mut z = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(n).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 29)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 32)
}

impl Motion {
    /// A face at step `at` of the game: blinks and looks aside at its own times. `said` is the line the person is
    /// saying with the steps since it began; a face that speaks looks at the listener.
    pub fn at(seed: u64, at: u64, said: Option<(&str, u64)>) -> Motion {
        let beat = at / HOLD + seed % 64;
        // One blink in every stretch of 28 beats (3.7 s), at a beat of its own.
        const STRETCH: u64 = 28;
        let into = beat % STRETCH;
        let blink = 2 + mix(seed, beat / STRETCH) % (STRETCH - 5);
        let lids = match into.wrapping_sub(blink) {
            0 | 2 => 1,
            1 => 2,
            _ => 0,
        };
        let mouth = said.map_or(Mouth::Rest, |(text, since)| mouth_at(text, since / HOLD * HOLD));
        if mouth != Mouth::Rest {
            // The head goes down with an open vowel now and then, not with each.
            let nod = mouth == Mouth::Open && mix(seed ^ 5, beat / 3).is_multiple_of(2);
            return Motion { mouth, lids, gaze: 0, nod };
        }
        // A look aside in one of four stretches of 18 beats, for a third of it.
        let (glance, part) = (mix(seed ^ 9, beat / 18), beat % 18);
        let gaze = if glance.is_multiple_of(4) && part < 6 { if glance & 8 == 0 { -1 } else { 1 } } else { 0 };
        Motion { mouth, lids, gaze, nod: false }
    }

    /// Puts the motion on the pose of a mood. `pixel` is one pixel of the picture in portrait units.
    pub(crate) fn apply(self, mood: Pose, pixel: f64) -> Pose {
        let mut pose = mood;
        pose.blink = pose.blink.max(f64::from(self.lids) / 2.0);
        if self.gaze != 0 {
            pose.gaze = f64::from(self.gaze) * 70.0;
        }
        if self.nod {
            pose.nod = pixel;
        }
        let (open, round, spread, seal) = match self.mouth {
            Mouth::Rest => return pose,
            Mouth::Shut => (0.0, 0.0, 0.0, 100.0),
            Mouth::Small => (30.0, 10.0, 20.0, 0.0),
            Mouth::Wide => (44.0, -10.0, 60.0, 0.0),
            Mouth::Open => (64.0, 14.0, 0.0, 0.0),
            Mouth::Round => (62.0, 95.0, 0.0, 0.0),
        };
        (pose.open, pose.jaw, pose.round, pose.spread, pose.seal) = (open, Some(open), round, spread, seal);
        pose.smile *= 0.5;
        pose
    }
}

/// The mouth `since` steps into a line, from the sounds of its spelling; at rest once it is said.
fn mouth_at(text: &str, since: u64) -> Mouth {
    let line = phrase_timeline(text, false, Language::English);
    let ms = since as f64 * 1000.0 / 60.0;
    // The last cue is the mouth coming to rest.
    let spoken = line.cues.len().saturating_sub(1);
    let now = line.cues[..spoken].iter().position(|c| ms < c.start + c.duration);
    now.map_or(Mouth::Rest, |i| match line.captions[i].viseme {
        Viseme::Rest | Viseme::Closed | Viseme::Breath => Mouth::Shut,
        Viseme::Open => Mouth::Open,
        Viseme::Wide => Mouth::Wide,
        Viseme::Round | Viseme::Pucker | Viseme::Hush => Mouth::Round,
        Viseme::Bite | Viseme::Narrow | Viseme::Teeth | Viseme::Tongue => Mouth::Small,
    })
}
