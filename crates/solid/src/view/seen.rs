//! What a palette is made from: the pictures, and the colours of who will walk in them (`seenIn` of
//! `spikes/world-2d5/draw.js`).
use crate::crew;
use crate::finish;
use crate::layer::{byte, Layer, SKIN};
use crate::math::round;
use crate::mesh::Stuff;
use crate::paint::ramp;
use crate::palette::Seen;
use crate::world::World;

/// The most points taken from one layer.
const MOST: usize = 60000;
/// The lights a skin is taken in for a palette of those seen from near (`Close::skins`): from deep shade to more than
/// full light, so that a face keeps its lips, its eyes and its shadows.
const LIGHTS: [f64; 9] = [0.1, 0.22, 0.34, 0.46, 0.58, 0.7, 0.84, 1.0, 1.16];

/// Gathers the colours of the layers as their finish shows them, and those of `who` in four lights.
pub fn seen_in(layers: &mut [&mut Layer], who: Option<&World>) -> Seen {
    let layers: Vec<&Layer> = layers.iter().map(|l| &**l).collect();
    seen_by(&layers, who, false)
}
/// `lit`: the skins of `who` are taken in light and shade (`Close::skins`), not as their plain colours. They are then
/// the palette's own for skin, and the pictures hold no skin: the other colours are made of what may use them.
pub(super) fn seen_by(layers: &[&Layer], who: Option<&World>, lit: bool) -> Seen {
    let mut out = Seen::default();
    let lit = lit && who.is_some_and(|w| w.mats.iter().any(|m| m.kind == Stuff::Skin));
    let taken = |p: &[f32; 4]| p[3] != 0.0 && !(lit && p[3] == SKIN);
    for l in layers {
        let m = l.colours().as_chunks::<4>().0.iter().filter(|p| taken(p)).count();
        let mut some: Vec<u32> = Vec::with_capacity(m.clamp(1, MOST));
        let step = f64::max(1.0, m as f64 / MOST as f64);
        let (mut next, mut s) = (0.0, 0.0);
        let colours = l.colours().as_chunks::<4>().0;
        for (p, _) in colours.iter().enumerate().filter(|(_, col)| taken(col)) {
            if some.len() >= m.clamp(1, MOST) {
                break;
            }
            s += 1.0;
            if s - 1.0 < next {
                continue;
            }
            next += step;
            some.push(p as u32);
        }
        // the mock-up's list is as long as it was meant to be, what is missing is empty
        let mut picture = vec![0; m.clamp(1, MOST) * 4];
        let part = crew::rows_of(crew::worth(l.threads, some.len(), 4000), some.len());
        let jobs = some.chunks(part).zip(picture.as_chunks_mut::<4>().0.chunks_mut(part)).collect();
        crew::each(l.threads, jobs, || (), |_, (some, picture): (&[u32], &mut [[u8; 4]])| {
            for (&p, to) in some.iter().zip(picture) {
                let (p, [r, g, b, _]) = (p as usize, colours[p as usize]);
                let mut c = [r, g, b].map(f64::from);
                finish::show(l.finish.as_ref(), None, l.colours(), &mut c, p % l.cols, p / l.cols, false);
                let [r, g, b] = c.map(byte);
                *to = [r, g, b, 255];
            }
        });
        out.pictures.push(picture);
    }
    if let Some(who) = who {
        let mut some: Vec<u8> = Vec::new();
        for m in &who.mats {
            if m.kind == Stuff::Skin && lit {
                for c in LIGHTS.map(|l| ramp(m, l, 1.0)) {
                    if !out.skins.contains(&c) {
                        out.skins.push(c);
                    }
                }
                continue;
            }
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
        out.lit = lit;
    }
    out
}
