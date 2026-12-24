//! What a palette is made from: the pictures, and the colours of who will walk in them (`seenIn` of
//! `spikes/world-2d5/draw.js`).
use crate::layer::{byte, Layer};
use crate::math::{round, V3};
use crate::mesh::Stuff;
use crate::paint::ramp;
use crate::world::World;

/// The most points taken from one layer.
const MOST: usize = 60000;

/// Colours a palette is made from.
#[derive(Clone, Debug, Default)]
pub struct Pictures {
    /// Lists of points, four bytes each: one list a layer, and one of those who move.
    pub pictures: Vec<Vec<u8>>,
    /// The colours of the skins among those who move, each once.
    pub skins: Vec<V3>,
}

/// Gathers the colours of the layers as their finish shows them, and those of `who` in four lights.
pub fn seen_in(layers: &mut [&mut Layer], who: Option<&World>) -> Pictures {
    let mut out = Pictures::default();
    for l in layers {
        let palette = l.palette.take();
        let m = l.colours().as_chunks::<4>().0.iter().filter(|p| p[3] != 0.0).count();
        let mut picture = Vec::with_capacity(m.clamp(1, MOST) * 4);
        let step = f64::max(1.0, m as f64 / MOST as f64);
        let (mut next, mut s) = (0.0, 0.0);
        for p in 0..l.cols * l.rows {
            if picture.len() >= m.clamp(1, MOST) * 4 {
                break;
            }
            let col = &l.colours()[p * 4..p * 4 + 4];
            if col[3] == 0.0 {
                continue;
            }
            s += 1.0;
            if s - 1.0 < next {
                continue;
            }
            next += step;
            let mut c = [col[0], col[1], col[2]].map(f64::from);
            l.show(&mut c, p % l.cols, p / l.cols, false);
            picture.extend(c.map(byte));
            picture.push(255);
        }
        // the mock-up's list is as long as it was meant to be, what is missing is empty
        picture.resize(m.clamp(1, MOST) * 4, 0);
        l.palette = palette;
        out.pictures.push(picture);
    }
    if let Some(who) = who {
        let mut some: Vec<u8> = Vec::new();
        for m in &who.mats {
            if m.kind == Stuff::Skin && !out.skins.contains(&m.c) {
                out.skins.push(m.c);
            }
            for l in [0.25, 0.45, 0.62, 0.85] {
                // the mock-up takes the plain colour of the shade here, whatever the style
                some.extend(ramp(m, l, 1.0).map(byte));
                some.push(255);
            }
        }
        let times = if some.is_empty() { 0 } else { f64::max(1.0, round(9000.0 / (some.len() / 4) as f64)) as usize };
        out.pictures.push(some.repeat(times));
    }
    out
}
