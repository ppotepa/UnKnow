//! Light that spills over: what is truly bright gives a near glow and a wide faint one, in its own colour.
use crate::math::{clamp, round, step};

/// Three box blurs across and down, close to a soft round spot of the same spread. `a`: three numbers a point.
fn soften(a: &mut [f32], w: usize, h: usize, r: usize) {
    let mut line = vec![0.0_f32; w.max(h)];
    let mut run = |a: &mut [f32], at: usize, step: usize, n: usize| {
        for i in 0..n {
            line[i] = a[at + i * step];
        }
        let mut sum = 0.0_f64;
        for v in &line[..n.min(r + 1)] {
            sum += f64::from(*v);
        }
        let k = 1.0 / (2 * r + 1) as f64;
        for i in 0..n {
            a[at + i * step] = (sum * k) as f32;
            if i + r + 1 < n {
                sum += f64::from(line[i + r + 1]);
            }
            if i >= r {
                sum -= f64::from(line[i - r]);
            }
        }
    };
    for _ in 0..3 {
        for c in 0..3 {
            for y in 0..h {
                run(a, y * w * 3 + c, 3, w);
            }
            for x in 0..w {
                run(a, x * 3 + c, w * 3, h);
            }
        }
    }
}

/// The light spilt over `w` by `h` points of `raw` (the layer's `col`), three numbers a point, or `None` when nothing
/// is bright enough. Widths follow the height of the whole picture, `full_h`.
pub(super) fn spill(raw: &[f32], w: usize, h: usize, full_h: f64, much: f64) -> Option<Vec<f32>> {
    let points = raw[..w * h * 4].as_chunks::<4>().0;
    let value = |p: &[f32; 4]| {
        let [r, g, b, a] = p.map(f64::from);
        (0.65 * (0.35 * r + 0.5 * g + 0.15 * b) + 0.35 * r.max(g).max(b)) / 255.0 * (a / 255.0)
    };
    // where bright begins: above all but the brightest few points of this picture
    let (mut hist, mut seen) = ([0_u32; 256], 0_u32);
    for p in points.iter().step_by(3).filter(|p| p[3] > 127.0) {
        hist[(value(p) * 255.0).min(255.0) as usize] += 1;
        seen += 1;
    }
    let (mut q, mut n) = (255_usize, 0_u32);
    while q > 0 && f64::from(n + hist[q]) < f64::from(seen) * 0.06 {
        n += hist[q];
        q -= 1;
    }
    let from = clamp(q as f64 / 255.0, 0.55, 0.84);
    let f = round(full_h / 220.0).max(2.0);
    let cell = f as usize;
    let (sw, sh) = (w.div_ceil(cell), h.div_ceil(cell));
    let (mut lit, mut share) = (vec![0.0_f32; sw * sh * 3], 0.0_f64);
    let edge = from * 255.0;
    for (i, p) in points.iter().enumerate() {
        if p[..3].iter().all(|&v| f64::from(v) < edge) {
            continue;
        }
        let t = step(from, from + 0.2, value(p));
        if t == 0.0 {
            continue;
        }
        let o = ((i / w / cell) * sw + i % w / cell) * 3;
        let k = t / (f * f);
        for a in 0..3 {
            lit[o + a] = (f64::from(lit[o + a]) + f64::from(p[a]) * k) as f32;
        }
        share += t;
    }
    if share == 0.0 {
        return None;
    }
    // where much of the picture is bright, as snow is, each point gives less: no grey fog
    let give = much * (0.05 * w as f64 * h as f64 / share).sqrt().min(1.0);
    let lines = full_h / f;
    let mut near = lit.clone();
    soften(&mut near, sw, sh, round(lines * 0.008).max(1.0) as usize);
    let mut far = lit;
    soften(&mut far, sw, sh, round(lines * 0.045).max(2.0) as usize);
    // a little of the weakest wide light is taken away, so that the dark far from any lamp stays dark
    for (n, wide) in near.iter_mut().zip(&far) {
        *n = (give * (f64::from(*n) * 0.4 + (f64::from(*wide) - 2.5).max(0.0) * 1.3)) as f32;
    }
    let place = |at: usize, n: usize| {
        let v = clamp((at as f64 + 0.5) / f - 0.5, 0.0, (n - 1) as f64);
        let from = v as usize;
        (from, (from + 1).min(n - 1), v - from as f64)
    };
    let columns: Vec<_> = (0..w).map(|x| place(x, sw)).collect();
    let mut map = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        let (y0, y1, ty) = place(y, sh);
        for &(x0, x1, tx) in &columns {
            for k in 0..3 {
                let at = |x: usize, y: usize| f64::from(near[(y * sw + x) * 3 + k]);
                let p = at(x0, y0) + (at(x1, y0) - at(x0, y0)) * tx;
                let s = at(x0, y1) + (at(x1, y1) - at(x0, y1)) * tx;
                map.push((p + (s - p) * ty) as f32);
            }
        }
    }
    Some(map)
}
