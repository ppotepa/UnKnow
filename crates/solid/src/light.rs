//! The light of a moment: sun, sky and what the ground gives back, by the hour and the weather (`lightOf` and
//! `WEATHER` of `spikes/world-2d5/draw.js`), and a lamp that is lit.
use crate::math::{clamp, mix, mixv, mul, step, unit, RAD, V3};
use crate::mesh::Lamp;
use crate::shade::Shade;
use std::f64::consts::PI;

/// The weather of a moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weather {
    #[default]
    Clear,
    Cloudy,
    Rain,
    Fog,
}
impl Weather {
    pub const ALL: [Weather; 4] = [Weather::Clear, Weather::Cloudy, Weather::Rain, Weather::Fog];
    /// The mock-up's row of `WEATHER`: name, label, strength of the sun, strength of the sky, fog.
    fn row(self) -> (&'static str, &'static str, [f64; 3]) {
        match self {
            Weather::Clear => ("clear", "Clear", [1.0, 1.0, 0.16]),
            Weather::Cloudy => ("cloudy", "Cloudy", [0.5, 1.28, 0.12]),
            Weather::Rain => ("rain", "Rain", [0.14, 1.12, 0.4]),
            Weather::Fog => ("fog", "Fog", [0.2, 1.05, 1.6]),
        }
    }
    /// The name a scene writes.
    pub fn name(self) -> &'static str {
        self.row().0
    }
    /// The word a person reads.
    pub fn label(self) -> &'static str {
        self.row().1
    }
    pub fn named(name: &str) -> Option<Weather> {
        Weather::ALL.into_iter().find(|w| w.name() == name)
    }
    /// How strong the sun is.
    pub fn sun(self) -> f64 {
        self.row().2[0]
    }
    /// How strong the light of the sky is.
    pub fn sky(self) -> f64 {
        self.row().2[1]
    }
    /// How thick the air is.
    pub fn fog(self) -> f64 {
        self.row().2[2]
    }
}

/// An hour of the day (0 to 24), the weather, and how much of its fog is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub hour: f64,
    pub weather: Weather,
    pub haze: f64,
}
impl Default for Moment {
    fn default() -> Moment {
        Moment { hour: 15.0, weather: Weather::Clear, haze: 1.0 }
    }
}

/// The light of a moment: what `lightOf` gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// Toward the sun, or toward the moon by night.
    pub dir: V3,
    /// The colour of the sun (moon), about 0 to 1.
    pub sun: V3,
    /// The colour of the light of the sky.
    pub sky: V3,
    /// What the ground gives back.
    pub back: V3,
    /// 0 by day, 1 by night.
    pub night: f64,
    /// 1 by day, 0 by night.
    pub day: f64,
    /// How thick the air is.
    pub fog: f64,
    /// The colour of far air, each part 0 to 255.
    pub mist: V3,
    /// The sun is up; else `dir` and `sun` are the moon's.
    pub up: bool,
}
impl Default for Light {
    fn default() -> Light {
        Light::of(&Moment::default())
    }
}
impl Light {
    /// `lightOf`: the light of an hour and a weather.
    pub fn of(m: &Moment) -> Light {
        let hour = m.hour;
        let t = (hour - 6.0) / 12.0;
        let day = step(5.2, 7.6, hour) * (1.0 - step(18.4, 20.8, hour));
        let high = (clamp(t, 0.0, 1.0) * PI).sin();
        let low = 1.0 - step(0.05, 0.45, high);
        // the sun goes from the east over the south to the west, the moon stands in the south-west
        let up = day > 0.04;
        let a = if up { mix(-78.0, 78.0, clamp(t, 0.0, 1.0)) } else { 28.0 };
        let e = if up { mix(9.0, 56.0, high) } else { 48.0 };
        let dir = unit([-(a * RAD).sin() * (e * RAD).cos(), (e * RAD).sin(), (a * RAD).cos() * (e * RAD).cos()]);
        let strength = m.weather.sun();
        let sun = if up { mul(mixv([0.66, 0.6, 0.5], [0.8, 0.52, 0.32], low), strength * step(0.0, 0.35, day)) } else { mul([0.13, 0.17, 0.27], strength) };
        let sky = m.weather.sky();
        Light {
            dir,
            sun,
            sky: mul(mixv([0.185, 0.225, 0.37], mixv([0.5, 0.535, 0.62], [0.5, 0.47, 0.55], low * 0.7), day), sky),
            back: mul(mixv([0.03, 0.035, 0.06], [0.16, 0.15, 0.12], day), sky),
            night: 1.0 - day,
            day,
            fog: m.weather.fog() * m.haze,
            mist: mixv([22.0, 27.0, 48.0], mixv([188.0, 203.0, 214.0], [226.0, 164.0, 120.0], low * 0.8), day),
            up,
        }
    }
}

/// A lamp that gives light at this moment: an entry of the mock-up's `View.lamps`, strongest first.
#[derive(Clone, Debug, Default)]
pub struct LitLamp {
    /// Place, colour, reach and when it is lit.
    pub lamp: Lamp,
    /// How strong it is now.
    pub k: f64,
    /// What stands round it, seen to the six sides (+x, -x, +y, -y, +z, -z). Empty when it throws no shadows
    /// (`maps` missing in the mock-up). Written by `View::set_world`.
    pub maps: Vec<Shade>,
    /// Those who move, each seen from the lamp by itself. Empty when none is near (`live` null). Written by
    /// `View::draw_live`.
    pub live: Vec<Shade>,
    /// Which lump of the world of movers each of `live` shows.
    pub who: Vec<usize>,
    /// The bit of the layer's mask that says a shadow of a mover from this lamp may lie there: 2, 4 or 8. Only good
    /// while `live` is not empty.
    pub bit: u8,
}
