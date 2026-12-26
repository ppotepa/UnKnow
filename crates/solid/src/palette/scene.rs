//! A palette made of what is seen: the colours that serve the pictures best, skin, small bright things and rare hues
//! heard beside the large surfaces.
use super::lab::{chroma, lab_of, rgb_of, Known, Lab};
use super::{Ready, Seen};
use crate::crew;
use crate::math::{round, whole};

/// Points of nearly one colour: their mean, how many, and their weight.
#[derive(Clone, Copy, Debug)]
struct Tint {
    l: Known,
    n: f64,
    w: f64,
}

/// Steps of lightness, and of each axis of colour, that a box of `gather` can lie at.
const STEPS: [usize; 2] = [41, 72];

/// Points of the pictures, gathered in small boxes of OKLab, in the order the boxes were first met. A box weighs less
/// than its count, so that small things are heard.
fn gather(threads: usize, pictures: &[Vec<u8>]) -> Vec<Tint> {
    let total: usize = pictures.iter().map(|p| p.len() / 4).sum();
    let step = (total / 90000).max(1) | 1;
    let points: Vec<[u8; 3]> = pictures.iter().flat_map(|p| p.as_chunks::<4>().0.iter().step_by(step)).filter(|p| p[3] != 0).map(|p| [p[0], p[1], p[2]]).collect();
    // the colours are worked out in any order, but added up in their own
    let mut labs = vec![([0.0; 3], 0_u32); points.len()];
    let some = crew::rows_of(crew::worth(threads, points.len(), 4000), points.len());
    crew::each(threads, points.chunks(some).zip(labs.chunks_mut(some)).collect(), || (), |_, (points, labs)| {
        for (&p, to) in points.iter().zip(labs) {
            let l = lab_of(p);
            let place = |v: f64, much: f64| whole(v * much + 0.5) as usize;
            *to = (l, ((place(l[0], 40.0) * STEPS[1] + place(l[1] + 0.5, 70.0)) * STEPS[1] + place(l[2] + 0.5, 70.0)) as u32);
        }
    });
    // for each box one more than its place in the list, 0 for none
    let mut places = vec![0_u32; STEPS[0] * STEPS[1] * STEPS[1]];
    let mut sums: Vec<[f64; 4]> = Vec::new();
    for (l, key) in labs {
        let place = &mut places[key as usize];
        if *place == 0 {
            sums.push([0.0; 4]);
            *place = sums.len() as u32;
        }
        let sum = &mut sums[*place as usize - 1];
        for a in 0..3 {
            sum[a] += l[a];
        }
        sum[3] += 1.0;
    }
    sums.iter().map(|e| Tint { l: Known::of([e[0] / e[3], e[1] / e[3], e[2] / e[3]]), n: e[3], w: e[3].sqrt() }).collect()
}

/// `count` colours for the tints, round the ones already `fixed`: started far apart, then moved to the middle of what is
/// theirs.
fn means(threads: usize, tints: &[Tint], count: usize, fixed: &[Known]) -> Vec<Known> {
    let mut out = fixed.to_vec();
    let mut gap: Vec<f64> = tints.iter().map(|p| nearest(&p.l, &out, 1e9)).collect();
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
            *g = p.l.within(&c, *g).unwrap_or(*g);
        }
    }
    let threads = crew::worth(threads, tints.len() * out.len(), 60_000);
    let some = crew::rows_of(threads, tints.len());
    let mut whose = vec![0; tints.len()];
    for _ in 0..10 {
        crew::each(threads, tints.chunks(some).zip(whose.chunks_mut(some)).collect(), || (), |_, (tints, whose)| {
            for (p, k) in tints.iter().zip(whose) {
                *k = closest(&p.l, &out);
            }
        });
        let mut sums = vec![[0.0_f64; 4]; out.len()];
        for (p, &k) in tints.iter().zip(&whose) {
            let l = p.l.lab;
            for (s, v) in sums[k].iter_mut().zip([l[0] * p.w, l[1] * p.w, l[2] * p.w, p.w]) {
                *s += v;
            }
        }
        for (c, s) in out.iter_mut().zip(&sums).skip(fixed.len()) {
            if s[3] != 0.0 {
                *c = Known::of([s[0] / s[3], s[1] / s[3], s[2] / s[3]]);
            }
        }
    }
    out
}
/// How far the nearest of some colours is, `most` at the farthest.
fn nearest(l: &Known, colours: &[Known], most: f64) -> f64 {
    colours.iter().fold(most, |m, c| l.within(c, m).unwrap_or(m))
}
/// Which of some colours is the nearest.
fn closest(l: &Known, colours: &[Known]) -> usize {
    let (mut at, mut best) = (0, 1e9);
    for (k, c) in colours.iter().enumerate() {
        if let Some(d) = l.within(c, best) {
            (best, at) = (d, k);
        }
    }
    at
}

/// Skin in light and shade: `n` tones (2 or more) out of what the skins show, evenly from dark to pale. `lit`: the
/// skins are those of who will be seen, each in light and shade already; then at most `n` of them are kept as they
/// are, those that lie farthest apart, so that lips, the white of an eye and a dark shade each keep a place.
fn skin_tones(skins: &[[f64; 3]], n: usize, lit: bool) -> Vec<Lab> {
    if lit && !skins.is_empty() {
        let all: Vec<Lab> = skins.iter().map(|c| lab_of(c.map(|v| (whole(v) & 255) as u8))).collect();
        // how strong a colour is counts four times what its lightness does: a lip is not a shade of the cheek
        let far = |a: &Lab, b: &Lab| (a[0] - b[0]).powi(2) + 4.0 * ((a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2));
        let mut at = (0..all.len()).fold(0, |best, i| if all[i][0] < all[best][0] { i } else { best });
        let mut out = vec![all[at]];
        let mut least: Vec<f64> = all.iter().map(|l| far(l, &all[at])).collect();
        while out.len() < n.min(all.len()) {
            // the first of those that are as far
            at = (0..all.len()).fold(0, |best, i| if least[i] > least[best] { i } else { best });
            out.push(all[at]);
            for (l, d) in all.iter().zip(&mut least) {
                *d = d.min(far(l, &all[at]));
            }
        }
        out.sort_by(|a, b| a[0].total_cmp(&b[0]));
        return out;
    }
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
fn edge<'a>(tints: impl Iterator<Item = &'a Tint>, enough: f64) -> Option<Known> {
    let mut s = 0.0;
    for p in tints {
        s += p.n;
        if s >= enough {
            return Some(p.l);
        }
    }
    None
}

/// `count` colours (2 to 256) out of what is seen, and which of them are for skin; on at most `threads` threads.
pub(super) fn from_scene(threads: usize, seen: &Seen, count: usize) -> (Vec<[u8; 3]>, Vec<usize>) {
    let tints = gather(threads, &seen.pictures);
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
    let mut fixed: Vec<Known> = if tones > 0 { skin_tones(&seen.skins, tones, seen.lit).into_iter().map(Known::of).collect() } else { Vec::new() };
    // skins given in light and shade may be fewer than the places kept for them
    let tones = fixed.len();
    // and they are for people alone (`Mapper`): the other colours are spread as if they were not there, or a wall of
    // their hue would be left to them and take their red
    let (own, count) = if seen.lit { (std::mem::take(&mut fixed), count - tones) } else { (Vec::new(), count) };
    // the blackest and the brightest of the picture stay
    let mut by_light = tints.clone();
    by_light.sort_by(|a, b| a.l.lab[0].total_cmp(&b.l.lab[0]));
    let total: f64 = tints.iter().map(|p| p.n).sum();
    if count - fixed.len() >= 4 {
        fixed.extend(edge(by_light.iter(), total * 0.002));
        fixed.extend(edge(by_light.iter().rev(), total * 0.002));
    }
    // small bright things keep a colour of their own: strong colours, far from all that is large
    let loud: Vec<(Known, f64)> = tints.iter().filter(|p| p.n >= 2.0 && chroma(p.l.lab) > 0.085).map(|p| (p.l, chroma(p.l.lab) * p.n.powf(0.15))).collect();
    let most = (count - fixed.len()).min(if count >= 8 { count.div_ceil(10) } else { 0 });
    for _ in 0..most {
        let (mut best, mut high) = (None, 0.0);
        for (l, v) in &loud {
            let d = nearest(l, &fixed, 1.0);
            let s = if d > 0.004 { v * d.sqrt() } else { 0.0 };
            if s > high {
                (high, best) = (s, Some(*l));
            }
        }
        let Some(l) = best else { break };
        fixed.push(l);
    }
    let left = count - fixed.len();
    let kept = if count >= 16 { round(left as f64 * 0.25) as usize } else { 0 };
    let mut out = means(threads, &tints, left - kept, &fixed);
    // what has a hue none of them gives (a coat, a shutter) gets one; `off` is how wrong its strength and hue would be
    let off = |l: Lab, c: Lab| (l[1] - c[1]).powi(2) + (l[2] - c[2]).powi(2);
    let small: Vec<Tint> = tints.iter().filter(|p| p.n >= 3.0 && chroma(p.l.lab) > 0.025).copied().collect();
    let mut miss: Vec<f64> = small.iter().map(|p| off(p.l.lab, out[closest(&p.l, &out)].lab)).collect();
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
        for (p, m) in small.iter().zip(&mut miss).filter(|(p, _)| p.l.within(&c, 0.02).is_some()) {
            *m = m.min(off(p.l.lab, c.lab));
        }
    }
    if out.len() < count {
        out = means(threads, &tints, count - out.len(), &out);
    }
    let all = own.len() + count;
    (own.into_iter().chain(out).map(|c| rgb_of(c.lab)).collect(), (0..tones.min(all)).collect())
}
