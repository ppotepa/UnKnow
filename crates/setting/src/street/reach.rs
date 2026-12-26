//! Which things have to do with a part of the street's picture: those seen in it, and those that stand between it and
//! the sun, the sky or a lamp that lights it. What is left out here changes no point of the part.

use solid::math::{app, mm, rx, ry};
use solid::{Lamp, When, M3, V3};

/// The sky is asked for so far beside a place, in metres.
const SKY: f64 = 1.4;
/// No lamp of a town reaches farther, in metres.
const LAMPS: f64 = 7.5;
/// A shadow is taken to be no longer than so many times the height of its thing.
const LONGEST: f64 = 8.0;
/// People stand and walk in every part, so high.
const PEOPLE: f64 = 2.6;

/// A box of the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub lo: V3,
    pub hi: V3,
}
impl Bounds {
    fn meets(&self, o: &Bounds) -> bool {
        (0..3).all(|a| self.lo[a] <= o.hi[a] && self.hi[a] >= o.lo[a])
    }
    fn wider(&self, by: V3) -> Bounds {
        Bounds { lo: std::array::from_fn(|a| self.lo[a] - by[a]), hi: std::array::from_fn(|a| self.hi[a] + by[a]) }
    }
    /// The box round this one as the sun sees it: across, up, and toward it.
    fn turned(&self, r: &M3) -> Bounds {
        let mut out = Bounds { lo: [f64::INFINITY; 3], hi: [f64::NEG_INFINITY; 3] };
        for c in 0..8 {
            let v = app(r, std::array::from_fn(|a| if c & (1 << a) != 0 { self.hi[a] } else { self.lo[a] }));
            for (a, v) in v.into_iter().enumerate() {
                (out.lo[a], out.hi[a]) = (out.lo[a].min(v), out.hi[a].max(v));
            }
        }
        out
    }
}

/// The ground that a part of the picture shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    /// `[x0, z0, x1, z1]` in metres as the ground lies before the camera: across, and toward it. What stands nearer to the
    /// camera reaches up into it.
    pub rect: [f64; 4],
    /// The way the world is turned to lie so.
    pub way: M3,
}
impl Ground {
    /// Whether some of a box of the world is seen where the picture shows this ground.
    pub fn shows(&self, b: &Bounds) -> bool {
        shown_on(&self.rect, &b.turned(&self.way))
    }
    /// The box of the world round a box that lies before the camera.
    fn back(&self, b: &Bounds) -> Bounds {
        let w = &self.way;
        b.turned(&std::array::from_fn(|i| std::array::from_fn(|j| w[j][i])))
    }
    /// The span of the map round it, grown by so much: `[x0, z0, x1, z1]`.
    pub fn span(&self, by: f64) -> [f64; 4] {
        let [x0, z0, x1, z1] = self.rect;
        let b = self.back(&Bounds { lo: [x0, 0.0, z0], hi: [x1, 0.0, z1] });
        [b.lo[0] - by, b.lo[2] - by, b.hi[0] + by, b.hi[2] + by]
    }
    /// Whether a square of the map, given in the same way, lies in it or no farther from it than this.
    pub fn near(&self, [x0, z0, x1, z1]: [f64; 4], by: f64) -> bool {
        let b = Bounds { lo: [x0, 0.0, z0], hi: [x1, 0.0, z1] }.turned(&self.way);
        let r = &self.rect;
        b.lo[0] <= r[2] + by && b.hi[0] >= r[0] - by && b.lo[2] <= r[3] + by && b.hi[2] >= r[1] - by
    }
    /// Whether the ground of another part, which may lie turned otherwise, is all in it.
    pub fn holds(&self, o: &Ground) -> bool {
        let (r, [x0, z0, x1, z1]) = (&self.rect, o.rect);
        [[x0, z0], [x1, z0], [x0, z1], [x1, z1]].iter().all(|[x, z]| {
            let p = o.back(&Bounds { lo: [*x, 0.0, *z], hi: [*x, 0.0, *z] }).turned(&self.way).lo;
            p[0] >= r[0] && p[0] <= r[2] && p[2] >= r[1] && p[2] <= r[3]
        })
    }
}

/// What eyes at a person's height see of a ground: all that lies before them, wider with every metre, and all that is
/// near them. The ground lies so that they look toward its far side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wedge {
    /// Where the eyes are, as the ground lies: across, and toward the far side.
    pub at: [f64; 2],
    /// How far to a side they see for each metre before them.
    pub wide: f64,
    /// So far round them everything counts, behind them too.
    pub near: f64,
}
impl Wedge {
    /// Whether some of a box, as it lies on the ground, is in it or no farther from it than `by`.
    fn meets(&self, b: &Bounds, by: f64) -> bool {
        let [x, z] = self.at;
        let beside = (b.lo[0] - x).max(x - b.hi[0]).max(0.0);
        let apart = (b.lo[2] - z).max(z - b.hi[2]).max(0.0);
        beside.hypot(apart) <= self.near + by || b.hi[2] >= z && beside <= (b.hi[2] - z) * self.wide + by
    }
}

/// What a part of the picture has to do with. All boxes in it lie as they do before the camera.
pub struct Reach {
    /// The ground it shows.
    pub ground: Ground,
    /// It serves every turn of the camera, not that of `ground` alone: things reach into it from all sides.
    pub round: bool,
    /// The box of all places whose light is asked.
    lit: Bounds,
    /// The way to the sun at each hour it serves, as turns, with `lit` seen from there.
    suns: Vec<(M3, Bounds)>,
    /// Lamps burn by night at one of these hours.
    dark: bool,
    /// What stands round the lamps that reach into `lit`.
    lamps: Vec<Bounds>,
    /// Only this much of the ground is seen: what stands elsewhere counts only while its shadow can reach there.
    seen: Option<Wedge>,
    /// How long the longest shadow of these suns is for each metre of height, 1 at the least and `LONGEST` at the most.
    long: f64,
}
impl Reach {
    /// `suns`: the ways to the sun at the hours it shall serve; `dark`: it is dark enough for lamps at one of them.
    pub fn of(ground: Ground, round: bool, suns: &[V3], dark: bool) -> Reach {
        let r = |d: &V3| {
            let d = app(&ground.way, *d);
            mm(&rx(d[1].clamp(-1.0, 1.0).asin()), &ry(-d[0].atan2(d[2])))
        };
        let empty = Bounds { lo: [0.0; 3], hi: [0.0; 3] };
        let long = suns.iter().map(|d| d[0].hypot(d[2]) / d[1].max(1e-6)).fold(1.0_f64, f64::max).min(LONGEST);
        let mut out = Reach { ground, round, lit: empty, suns: suns.iter().map(|d| (r(d), empty)).collect(), dark, lamps: Vec::new(), seen: None, long };
        out.raise(0.0, PEOPLE);
        out
    }
    /// The same for eyes that see only this much of the ground.
    pub fn before(mut self, seen: Wedge) -> Reach {
        self.seen = Some(seen);
        self
    }
    /// The places between two heights that the part shows.
    fn raise(&mut self, low: f64, high: f64) {
        self.lit = self.box_of(low - 0.1, high);
        for (r, b) in &mut self.suns {
            *b = self.lit.turned(r);
        }
    }
    /// The box of the places between two heights that are seen where the ground is.
    fn box_of(&self, low: f64, high: f64) -> Bounds {
        let [x0, z0, x1, z1] = self.ground.rect;
        if self.round {
            let by = high.max(-low);
            return Bounds { lo: [x0 - by, low, z0 - by], hi: [x1 + by, high, z1 + by] };
        }
        Bounds { lo: [x0, low, z0 + low], hi: [x1, high, z1 + high] }
    }
    /// The box of the world round all places whose light is asked.
    pub fn lit(&self) -> Bounds {
        self.ground.back(&self.lit)
    }
    /// Whether a thing no wider and no higher than this may have to do with the part, before `learn`.
    pub fn may(&self, at: [f64; 2], wide: f64, tall: f64) -> bool {
        let b = Bounds { lo: [at[0] - wide, -1.0, at[1] - wide], hi: [at[0] + wide, tall, at[1] + wide] }.turned(&self.ground.way);
        let lit = self.box_of(-1.0, tall);
        b.meets(&lit.wider([2.0 * LAMPS; 3])) || self.suns.iter().any(|(r, _)| shades(&b.turned(r), &lit.turned(r)))
    }
    /// Takes in the boxes of all things that may count, and their lamps.
    pub fn learn(&mut self, all: impl Iterator<Item = Bounds>, lamps: Vec<Lamp>) {
        let (low, high) = all.filter(|b| self.shows(b)).fold((0.0_f64, PEOPLE), |(low, high), b| (low.min(b.lo[1]), high.max(b.hi[1])));
        self.raise(low, high);
        let round = |l: &Lamp| {
            let p = app(&self.ground.way, l.p);
            Bounds { lo: p.map(|v| v - l.reach), hi: p.map(|v| v + l.reach) }
        };
        let burns = |l: &&Lamp| l.when == When::Always || l.when == When::Night && self.dark;
        self.lamps = lamps.iter().filter(burns).map(round).filter(|b| b.meets(&self.lit)).collect();
    }
    /// Whether the part shows some of a box.
    pub fn shows(&self, b: &Bounds) -> bool {
        let b = b.turned(&self.ground.way);
        if self.round {
            return b.meets(&self.box_of(b.lo[1].min(0.0), b.hi[1].max(0.0)));
        }
        shown_on(&self.ground.rect, &b)
    }
    /// Whether something in a box may change a point of the part. Good after `learn`.
    pub fn needs(&self, b: &Bounds) -> bool {
        let b = &b.turned(&self.ground.way);
        // a shadow is no longer than its thing is high, times `long`
        let seen = self.seen.is_none_or(|w| w.meets(b, SKY + b.hi[1].max(0.0) * self.long));
        seen && (b.meets(&self.lit.wider([SKY, 100.0, SKY])) || self.lamps.iter().any(|l| l.meets(b)) || self.suns.iter().any(|(r, lit)| shades(&b.turned(r), lit)))
    }
}
/// Whether some of a box is seen where the picture shows this ground, both as they lie before the camera.
fn shown_on([x0, z0, x1, z1]: &[f64; 4], b: &Bounds) -> bool {
    b.lo[0] <= *x1 && b.hi[0] >= *x0 && b.lo[2] - b.hi[1] <= *z1 && b.hi[2] - b.lo[1] >= *z0
}
/// Whether what is in `b` may stand between the sun and a place in `lit`, both as the sun sees them.
fn shades(b: &Bounds, lit: &Bounds) -> bool {
    let near = 0.1;
    (0..2).all(|a| b.lo[a] <= lit.hi[a] + near && b.hi[a] >= lit.lo[a] - near) && b.hi[2] >= lit.lo[2]
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid::math::RAD;

    fn north(rect: [f64; 4]) -> Ground {
        Ground { rect, way: ry(0.0) }
    }

    #[test]
    fn a_turned_ground_holds_what_lies_in_it_and_shows_what_reaches_into_it() {
        // the camera looks west: what is east of a place stands nearer to it
        let west = Ground { rect: [-5.0, 10.0, 0.0, 15.0], way: ry(-90.0 * RAD) };
        let post = |x: f64, z: f64, tall: f64| Bounds { lo: [x, 0.0, z], hi: [x + 0.1, tall, z + 0.1] };
        assert!(west.shows(&post(12.0, 2.0, 0.1)) && !west.shows(&post(2.0, 12.0, 0.1)));
        assert!(west.shows(&post(17.0, 2.0, 3.0)) && !west.shows(&post(17.0, 2.0, 1.0)) && !west.shows(&post(7.0, 2.0, 3.0)));
        let wide = north([9.0, -1.0, 16.0, 6.0]);
        assert!(wide.holds(&west) && !west.holds(&wide) && !north([11.0, -1.0, 16.0, 6.0]).holds(&west));
        assert!(west.near([10.0, 0.0, 11.0, 1.0], 0.0) && !west.near([0.0, 10.0, 1.0, 11.0], 0.0));
    }
    #[test]
    fn a_reach_for_all_turns_takes_in_what_one_turn_does() {
        let sun = [0.6, 0.5, -0.6245];
        let mut round = Reach::of(north([-20.0, -20.0, 20.0, 20.0]), true, &[sun], false);
        let things: Vec<Bounds> = (0..60).flat_map(|i| (0..60).map(move |j| (i, j))).map(|(i, j)| [f64::from(i) - 30.0, f64::from(j) - 30.0]).map(|[x, z]| Bounds { lo: [x, 0.0, z], hi: [x + 0.8, 5.0, z + 0.8] }).collect();
        round.learn(things.iter().copied(), Vec::new());
        for turn in [0.0, 30.0, 45.0, 135.0, 270.0] {
            let mut one = Reach::of(Ground { rect: [-10.0, -10.0, 10.0, 10.0], way: ry(-turn * RAD) }, false, &[sun], false);
            one.learn(things.iter().copied(), Vec::new());
            assert!(things.iter().all(|b| round.needs(b) || !one.needs(b)) && things.iter().all(|b| round.shows(b) || !one.shows(b)), "turn {turn}");
        }
    }
    #[test]
    fn a_house_far_toward_a_low_sun_counts_and_one_behind_does_not() {
        let e = 10.0_f64.to_radians();
        // the sun in the west
        let sun = [-e.cos(), e.sin(), 0.0];
        let mut reach = Reach::of(north([0.0, 0.0, 5.0, 7.0]), false, &[sun], false);
        reach.learn(std::iter::empty(), Vec::new());
        let house = |x: f64| Bounds { lo: [x, 0.0, 2.0], hi: [x + 6.0, 8.0, 7.0] };
        assert!(reach.needs(&house(-40.0)) && reach.may([-37.0, 4.5], 4.0, 8.0));
        assert!(!reach.needs(&house(-90.0)) && !reach.needs(&house(30.0)));
        assert!(reach.shows(&Bounds { lo: [1.0, 0.0, 9.0], hi: [2.0, 4.0, 10.0] }) && !reach.shows(&Bounds { lo: [1.0, 0.0, 9.0], hi: [2.0, 1.0, 10.0] }));
    }
    #[test]
    fn a_lamp_brings_what_stands_in_its_light() {
        let mut reach = Reach::of(north([0.0, 0.0, 5.0, 5.0]), false, &[[0.0, 1.0, 0.0]], true);
        let lamp = Lamp { p: [-5.0, 2.0, 2.0], reach: 6.0, ..Lamp::default() };
        reach.learn(std::iter::empty(), vec![lamp]);
        assert!(reach.needs(&Bounds { lo: [-9.0, 0.0, 1.0], hi: [-8.0, 2.0, 2.0] }));
        assert!(!reach.needs(&Bounds { lo: [-19.0, 0.0, 1.0], hi: [-18.0, 2.0, 2.0] }));
    }
    #[test]
    fn eyes_need_what_lies_before_them_or_near_them_or_throws_a_shadow_there() {
        let post = |x: f64, z: f64, tall: f64| Bounds { lo: [x, 0.0, z], hi: [x + 0.2, tall, z + 0.2] };
        let ground = north([-30.0, -6.0, 30.0, 30.0]);
        let seen = Wedge { at: [0.0, 0.0], wide: 1.0, near: 6.0 };
        let made = |sun: V3| {
            let (mut all, mut eyes) = (Reach::of(ground, true, &[sun], false), Reach::of(ground, true, &[sun], false).before(seen));
            all.learn(std::iter::empty(), Vec::new());
            eyes.learn(std::iter::empty(), Vec::new());
            (all, eyes)
        };
        // a high sun in the south: a shadow is no longer than its thing is high
        let (all, eyes) = made([0.0, 0.8, -0.6]);
        assert!(eyes.needs(&post(0.0, 20.0, 2.0)) && eyes.needs(&post(-12.0, 20.0, 2.0)) && eyes.needs(&post(-3.0, -3.0, 2.0)));
        assert!(all.needs(&post(-25.0, 5.0, 2.0)) && !eyes.needs(&post(-25.0, 5.0, 2.0)) && !eyes.needs(&post(0.0, -12.0, 2.0)));
        assert!(eyes.needs(&post(-25.0, 5.0, 20.0)) && !eyes.needs(&post(-25.0, 5.0, 5.0)));
        // a low one: the same post throws its shadow five times as far
        let (_, eyes) = made([0.0, 0.2, -0.98]);
        assert!(eyes.needs(&post(-25.0, 5.0, 5.0)) && !eyes.needs(&post(-25.0, 5.0, 2.0)));
    }
}
