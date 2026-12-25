//! A camera, and the lens it gives for a picture of a size (`lens` and `lensOf` of `spikes/world-2d5/draw.js`).
use crate::json::Val;
use crate::math::{add, app, clamp, len, mm, mul, rx, ry, rz, sub, unit, M3, RAD, V3};

/// A camera: the place it looks at, yaw (degrees round it, 0 from the south, 90 from the east), pitch (degrees above
/// the ground), roll, span (how many metres are seen from top to bottom at that place; 0: not said) and fov (degrees; 0:
/// flat, as a map is, without perspective). A camera may instead say where its eye stands, which gives yaw, pitch and span.
#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    pub at: V3,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
    pub span: f64,
    pub fov: f64,
    pub eye: Option<V3>,
    /// Moves the picture sideways, in metres at the place looked at.
    pub shift: f64,
}
impl Default for Camera {
    fn default() -> Camera {
        Camera { at: [0.0; 3], yaw: 0.0, pitch: 45.0, roll: 0.0, span: 0.0, fov: 0.0, eye: None, shift: 0.0 }
    }
}
impl Camera {
    /// A camera as a scene describes it: `{at, yaw, pitch, roll, span, fov, eye, shift}`.
    pub fn read(c: &Val) -> Camera {
        let plain = Camera::default();
        Camera {
            at: c.at("at").row(),
            yaw: c.at("yaw").num_or(plain.yaw),
            pitch: c.at("pitch").num_or(plain.pitch),
            roll: c.at("roll").num_or(0.0),
            span: c.at("span").num_or(plain.span),
            fov: c.at("fov").num_or(0.0),
            eye: (!c.at("eye").is_null()).then(|| c.at("eye").row()),
            shift: c.at("shift").list().first().and_then(Val::num).unwrap_or(0.0),
        }
    }
    /// How wide the finer map of the sun is made (`View.span` of the mock-up): the span as it was said, else what the eye
    /// sees at the place looked at, else 6 metres. The lens itself goes by the eye before the span, and by 14 metres
    /// where neither was said.
    pub fn seen(&self) -> f64 {
        match self.eye {
            _ if self.span != 0.0 => self.span,
            Some(eye) => self.eye_sees(len(sub(eye, self.at))),
            None => 6.0,
        }
    }
    /// How many metres an eye sees from top to bottom, so far away.
    fn eye_sees(&self, far: f64) -> f64 {
        2.0 * far * ((if self.fov != 0.0 { self.fov } else { 40.0 }) * RAD / 2.0).tan()
    }
}

/// So many parts of a point corners fall on in a window of a wider picture (`Lens::snap`).
pub const SNAP: f64 = 64.0;

/// View: x right, y up, z toward the eye. A key is what a map keeps for each point; larger is nearer.
#[derive(Clone, Debug, PartialEq)]
pub struct Lens {
    pub r: M3,
    pub at: V3,
    /// Points of the picture to a metre at the place looked at.
    pub s: f64,
    pub cx: f64,
    pub cy: f64,
    pub dist: f64,
    pub flat: bool,
    /// Nothing nearer to the eye than this is drawn.
    pub near: f64,
    pub eye: V3,
    pub to_eye: V3,
    /// Corners jump from point to point, as on machines that counted in whole points: how much, and the size of a point.
    pub jump: f64,
    pub grid: f64,
    /// Corners fall on whole parts of a point, so many to one; 0: where they fall. Two windows of one picture whose
    /// middles lie whole points apart then cover the same points, whatever the size of their numbers.
    pub snap: f64,
}

impl Lens {
    /// The lens of a camera for a picture `w` by `h` on the screen; `k`: how many finer points go to one point of the screen.
    pub fn of(c: &Camera, w: f64, h: f64, k: f64) -> Lens {
        let (mut yaw, mut pitch, mut span, mut dist) = (c.yaw, c.pitch, if c.span != 0.0 { c.span } else { 14.0 }, 0.0);
        if let Some(eye) = c.eye {
            let d = sub(eye, c.at);
            let l = len(d);
            yaw = d[0].atan2(d[2]) / RAD;
            pitch = clamp(d[1] / l, -1.0, 1.0).asin() / RAD;
            dist = l;
            span = c.eye_sees(l);
        }
        let flat = c.eye.is_none() && c.fov < 1.0;
        let r = mm(&rz(c.roll * RAD), &mm(&rx(pitch * RAD), &ry(-yaw * RAD)));
        let s = h / span * k;
        if c.eye.is_none() {
            dist = if flat { 400.0 } else { span / 2.0 / (c.fov * RAD / 2.0).tan() };
        }
        Lens::new(r, c.at, s, w / 2.0 * k + c.shift * s, h / 2.0 * k, dist, flat)
    }
    pub fn new(r: M3, at: V3, s: f64, cx: f64, cy: f64, dist: f64, flat: bool) -> Lens {
        let back = add(at, mul([r[0][2], r[1][2], r[2][2]], dist));
        Lens { r, at, s, cx, cy, dist, flat, near: 0.12, eye: back, to_eye: unit(sub(back, at)), jump: 0.0, grid: 1.0, snap: 0.0 }
    }
    /// A place of the world in the space of the view: the one transform, for corners and for maps of the light alike.
    #[inline]
    pub fn view(&self, p: V3) -> V3 {
        app(&self.r, sub(p, self.at))
    }
    /// Picture point and key -> place in the world.
    pub fn place(&self, x: f64, y: f64, key: f64) -> V3 {
        let (r, at) = (&self.r, self.at);
        let depth = if self.flat { 0.0 } else { 1.0 / key };
        let z = if self.flat { key } else { self.dist - depth };
        let f = if self.flat { 1.0 / self.s } else { depth / (self.s * self.dist) };
        let (a, b) = ((x - self.cx) * f, (self.cy - y) * f);
        [r[0][0] * a + r[0][1] * b + r[0][2] * z + at[0], r[1][0] * a + r[1][1] * b + r[1][2] * z + at[1], r[2][0] * a + r[2][1] * b + r[2][2] * z + at[2]]
    }
    /// World -> (x, y, key), or nothing behind the eye.
    pub fn see(&self, p: V3) -> Option<V3> {
        let v = self.view(p);
        if self.flat {
            return Some([self.cx + v[0] * self.s, self.cy - v[1] * self.s, v[2]]);
        }
        let d = self.dist - v[2];
        if d < 0.05 {
            return None;
        }
        let f = self.s * self.dist / d;
        Some([self.cx + v[0] * f, self.cy - v[1] * f, 1.0 / d])
    }
    /// How far from the eye a key lies.
    pub fn depth(&self, key: f64) -> f64 {
        if self.flat {
            self.dist - key
        } else {
            1.0 / key
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_camera_may_say_eye_and_span_or_neither() {
        // as `look` and `lens` of the mock-up: the lens goes by the eye, the finer map of the sun by the span
        let (none, eye) = (Camera::default(), Camera { eye: Some([0.0, 0.0, 5.0]), fov: 90.0, ..Camera::default() });
        let both = Camera { span: 3.0, ..eye.clone() };
        let metres = |c: &Camera| 100.0 / Lens::of(c, 160.0, 100.0, 1.0).s;
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        assert_eq!((none.seen(), both.seen()), (6.0, 3.0));
        assert!(near(metres(&none), 14.0) && near(eye.seen(), 10.0) && near(metres(&eye), 10.0) && near(metres(&both), 10.0));
    }
}
