//! A palette made of what is seen: the colours that serve the pictures best, skin, small bright things and rare hues
//! heard beside the large surfaces.
use super::lab::{chroma, far, lab_of, rgb_of, Lab};
use super::{Ready, Seen};
use crate::math::{round, whole};
use std::collections::BTreeMap;

/// Points of nearly one colour: their mean, how many, and their weight.
#[derive(Clone, Copy, Debug)]
struct Tint {
    l: Lab,
    n: f64,
    w: f64,
}

/// Points of the pictures, gathered in small boxes of OKLab, in the order the boxes were first met. A box weighs less
/// than its count, so that small things are heard.
fn gather(pictures: &[Vec<u8>]) -> Vec<Tint> {
    let total: usize = pictures.iter().map(|p| p.len() / 4).sum();
    let step = (total / 90000).max(1) | 1;
    let mut places: BTreeMap<i64, usize> = BTreeMap::new();
    let mut sums: Vec<[f64; 4]> = Vec::new();
    for picture in pictures {
        for p in picture.as_chunks::<4>().0.iter().step_by(step).filter(|p| p[3] != 0) {
            let l = lab_of([p[0], p[1], p[2]]);
            let key = whole(l[0] * 40.0 + 0.5) * 65536 + whole((l[1] + 0.5) * 70.0 + 0.5) * 256 + whole((l[2] + 0.5) * 70.0 + 0.5);
            let at = *places.entry(key).or_insert_with(|| {
                sums.push([0.0; 4]);
                sums.len() - 1
            });
            for a in 0..3 {
                sums[at][a] += l[a];
            }
            sums[at][3] += 1.0;
        }
    }
    sums.iter().map(|e| Tint { l: [e[0] / e[3], e[1] / e[3], e[2] / e[3]], n: e[3], w: e[3].sqrt() }).collect()
}

/// `count` colours for the tints, round the ones already `fixed`: started far apart, then moved to the middle of what is
/// theirs.
fn means(tints: &[Tint], count: usize, fixed: &[Lab]) -> Vec<Lab> {
    let mut out = fixed.to_vec();
    let mut gap: Vec<f64> = tints.iter().map(|p| nearest(p.l, &out, 1e9)).collect();
    while out.len() < fixed.len() + count {
        let (mut best, mut most) = (None, 0.0);
        for (p, g) in tints.iter().zip(&gap) {
            if g * p.w > most {
                (most, best) = (g * p.w, Some(p.l));
            }
        }
        let Some(c) = best else { break };
        out.push(c);
        for (p, g) in tints.iter().zip(&mut gap) {
            *g = g.min(far(p.l, c));
        }
    }
    for _ in 0..10 {
        let mut sums = vec![[0.0_f64; 4]; out.len()];
        for p in tints {
            let s = &mut sums[closest(p.l, &out)];
            for (s, v) in s.iter_mut().zip([p.l[0] * p.w, p.l[1] * p.w, p.l[2] * p.w, p.w]) {
                *s += v;
            }
        }
        for (c, s) in out.iter_mut().zip(&sums).skip(fixed.len()) {
            if s[3] != 0.0 {
                *c = [s[0] / s[3], s[1] / s[3], s[2] / s[3]];
            }
        }
    }
    out
}
/// How far the nearest of some colours is, `most` at the farthest.
fn nearest(l: Lab, colours: &[Lab], most: f64) -> f64 {
    colours.iter().fold(most, |m, &c| m.min(far(l, c)))
}
/// Which of some colours is the nearest.
fn closest(l: Lab, colours: &[Lab]) -> usize {
    let (mut at, mut best) = (0, 1e9);
    for (k, &c) in colours.iter().enumerate() {
        let d = far(l, c);
        if d < best {
            (best, at) = (d, k);
        }
    }
    at
}

/// Skin in light and shade: `n` tones (2 or more) out of what the skins show, evenly from dark to pale.
fn skin_tones(skins: &[[f64; 3]], n: usize) -> Vec<Lab> {
    let mut labs: Vec<Lab> = if skins.is_empty() {
        Ready::named("town32").map_or(Vec::new(), |r| r.skin_colours().into_iter().map(lab_of).collect())
    } else {
        skins.iter().map(|c| lab_of(c.map(|v| (whole(v) & 255) as u8))).collect()
    };
    labs.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let wide = labs.len() >> 4;
    let at = |u: f64| {
        let i = ((u * labs.len() as f64) as usize).min(labs.len() - 1);
        let some = &labs[i.saturating_sub(wide + 1)..(i + wide + 2).min(labs.len())];
        let mut s = [0.0_f64; 3];
        for l in some {
            for a in 0..3 {
                s[a] += l[a] / some.len() as f64;
            }
        }
        s
    };
    let steps = (n - 1) as f64;
    let mut out: Vec<Lab> = (0..n).map(|i| at(0.02 + 0.96 * i as f64 / steps)).collect();
    // too little difference between light and shade is opened up
    let (dark, pale) = (out[0][0], out[n - 1][0]);
    let need = (0.09 * steps).min(0.34);
    if pale - dark < need {
        let mid = (pale + dark) / 2.0;
        for (i, c) in out.iter_mut().enumerate() {
            c[0] = (mid + (i as f64 / steps - 0.5) * need).clamp(0.2, 0.92);
        }
    }
    out
}

/// The first tint, going through them in this order, with which so great a part of all points is reached.
fn edge<'a>(tints: impl Iterator<Item = &'a Tint>, enough: f64) -> Option<Lab> {
    let mut s = 0.0;
    for p in tints {
        s += p.n;
        if s >= enough {
            return Some(p.l);
        }
    }
    None
}

/// `count` colours (2 to 256) out of what is seen, and which of them are for skin.
pub(super) fn from_scene(seen: &Seen, count: usize) -> (Vec<[u8; 3]>, Vec<usize>) {
    let tints = gather(&seen.pictures);
    if tints.is_empty() {
        let ready = Ready::named("town32").map_or(Vec::new(), Ready::colours);
        return (ready.into_iter().take(count).collect(), Vec::new());
    }
    let tones = if count >= 16 {
        count.div_ceil(6)
    } else if count >= 8 && !seen.skins.is_empty() {
        2
    } else {
        0
    };
    let mut fixed = if tones > 0 { skin_tones(&seen.skins, tones) } else { Vec::new() };
    // the blackest and the brightest of the picture stay
    let mut by_light = tints.clone();
    by_light.sort_by(|a, b| a.l[0].total_cmp(&b.l[0]));
    let total: f64 = tints.iter().map(|p| p.n).sum();
    if count - fixed.len() >= 4 {
        fixed.extend(edge(by_light.iter(), total * 0.002));
        fixed.extend(edge(by_light.iter().rev(), total * 0.002));
    }
    // small bright things keep a colour of their own: strong colours, far from all that is large
    let loud: Vec<(Lab, f64)> = tints.iter().filter(|p| p.n >= 2.0 && chroma(p.l) > 0.085).map(|p| (p.l, chroma(p.l) * p.n.powf(0.15))).collect();
    let most = (count - fixed.len()).min(if count >= 8 { count.div_ceil(10) } else { 0 });
    for _ in 0..most {
        let (mut best, mut high) = (None, 0.0);
        for &(l, v) in &loud {
            let d = nearest(l, &fixed, 1.0);
            let s = if d > 0.004 { v * d.sqrt() } else { 0.0 };
            if s > high {
                (high, best) = (s, Some(l));
            }
        }
        let Some(l) = best else { break };
        fixed.push(l);
    }
    let left = count - fixed.len();
    let kept = if count >= 16 { round(left as f64 * 0.25) as usize } else { 0 };
    let mut out = means(&tints, left - kept, &fixed);
    // what has a hue none of them gives (a coat, a shutter) gets one; `off` is how wrong its strength and hue would be
    let off = |l: Lab, c: Lab| (l[1] - c[1]).powi(2) + (l[2] - c[2]).powi(2);
    let small: Vec<Tint> = tints.iter().filter(|p| p.n >= 3.0 && chroma(p.l) > 0.025).copied().collect();
    let mut miss: Vec<f64> = small.iter().map(|p| off(p.l, out[closest(p.l, &out)])).collect();
    while out.len() < count {
        let (mut best, mut high) = (None, 0.0);
        for (p, &m) in small.iter().zip(&miss).filter(|(_, m)| **m >= 0.00012) {
            let v = m * p.n.powf(0.45);
            if v > high {
                (high, best) = (v, Some(p.l));
            }
        }
        let Some(c) = best else { break };
        out.push(c);
        for (p, m) in small.iter().zip(&mut miss).filter(|(p, _)| far(p.l, c) < 0.02) {
            *m = m.min(off(p.l, c));
        }
    }
    if out.len() < count {
        out = means(&tints, count - out.len(), &out);
    }
    (out.into_iter().map(rgb_of).collect(), (0..tones.min(count)).collect())
}
