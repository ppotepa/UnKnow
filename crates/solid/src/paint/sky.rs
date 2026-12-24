//! The sky, and what falls from it (`skyInto` and `falling` of `paint.js`).
use crate::light::{Light, Moment, Weather};
use crate::math::{clamp, hash, mix, noise, rgb, round, step, V3};

/// The colour of the sky where one looks, `dir` one long: pale at the horizon, deeper above, with clouds that lie flat
/// over the land; stars at night. `x`, `y`: the point of the picture, for the stars.
pub fn sky_into(dir: V3, light: &Light, x: usize, y: usize) -> V3 {
    let (up, d) = (clamp(dir[1], 0.0, 1.0), light.day);
    let k = step(-0.02, 0.75, up).powf(0.7);
    let grey = clamp(light.fog * 2.2, 0.0, 1.0);
    let top = [mix(9.0, 96.0, d), mix(13.0, 138.0, d), mix(34.0, 186.0, d)];
    let mut c: V3 = std::array::from_fn(|i| mix(light.mist[i], mix(top[i], light.mist[i] * 0.8, grey), k));
    if up <= 0.015 {
        return c;
    }
    let (u, v) = (dir[0] / (up + 0.09), dir[2] / (up + 0.09));
    let n = noise(u * 1.1 + 3.0, v * 2.1) * 0.55 + noise(u * 2.7, v * 5.2 + 9.0) * 0.3 + noise(u * 6.3 + 5.0, v * 12.0) * 0.15;
    let t = step(mix(0.56, 0.3, grey), mix(0.78, 0.62, grey), n) * step(0.015, 0.12, up) * mix(0.75, 0.55, grey);
    let dull = if grey != 0.0 { mix(1.0, 0.8, grey) } else { 1.0 };
    for (i, white) in [250.0, 247.0, 240.0].into_iter().enumerate() {
        c[i] = mix(c[i], mix(30.0, white, d) * dull * if i == 2 { 1.0 } else { mix(0.8, 1.0, d) }, t);
    }
    if d < 0.35 && t < 0.2 {
        let (x, y) = (x as f64, y as f64);
        if hash(x * 1.37 + y * 311.7) > 0.9985 {
            let s = (1.0 - d / 0.35) * (90.0 + 120.0 * hash(x + y * 7.0));
            c = c.map(|v| v + s);
        }
    }
    c
}

/// One drop or flake on the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Streak {
    /// A flake: a square `size` points wide, its corner at a whole point.
    Flake { at: [f64; 2], size: f64 },
    /// A drop of rain: a line one point wide.
    Drop { from: [f64; 2], to: [f64; 2] },
}
/// Rain or snow over the whole picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Falling {
    /// The colour of all of it, 0 to 255.
    pub colour: V3,
    /// How much it covers, 0 to 1.
    pub much: f64,
    pub streaks: Vec<Streak>,
}
/// Rain, or snow in winter, in the air before a picture `w` by `h`; the same moment always gives the same drops.
/// `None` in any other weather. `clock` in seconds, `wind` 0 to 1.
pub fn falling(w: f64, h: f64, moment: &Moment, winter: bool, clock: f64, wind: f64) -> Option<Falling> {
    if moment.weather != Weather::Rain {
        return None;
    }
    let count = round(w * h / if winter { 2600.0 } else { 3800.0 }) as usize;
    let night = 1.0 - Light::of(&Moment { hour: moment.hour, ..Moment::default() }).day;
    let colour = match (night > 0.5, winter) {
        (true, _) => "#8f9ab8",
        (_, true) => "#f4f6fa",
        _ => "#d5e0ea",
    };
    let streaks = (0..count).map(|i| {
        let i = i as f64;
        let near = 0.5 + hash(i * 3.1);
        let y = (hash(i * 7.7) * h + clock * (if winter { 46.0 } else { 620.0 } * near)) % (h + 20.0) - 10.0;
        let aside = if winter { (clock * 1.3 + i).sin() * 9.0 } else { 0.0 };
        let x = ((hash(i * 5.3) * w + aside - clock * wind * if winter { 30.0 } else { 90.0 } * near) % w + w) % w;
        if winter {
            Streak::Flake { at: [round(x), round(y)], size: if near > 1.1 { 2.0 } else { 1.0 } }
        } else {
            Streak::Drop { from: [x, y], to: [x + wind * 3.4 * near, y - 13.0 * near] }
        }
    });
    Some(Falling { colour: rgb(colour), much: if winter { 0.8 } else { 0.34 }, streaks: streaks.collect() })
}
