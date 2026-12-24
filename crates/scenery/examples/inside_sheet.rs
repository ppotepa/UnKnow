//! Draws the kinds of the inside into one picture: `cargo run -p scenery --example inside_sheet -- OUT.ppm`.
//!
//! One row a kind (and one for a house whose floors have wells): three seeds, each from the front and from above, with
//! what lives by itself. Flat triangles in the plain colour of their material with a simple light: it shows shapes,
//! not how the game looks.
use scenery::plan::{house_plan, Well};
use scenery::usable::parts_of;
use scenery::{build, houses::house_with, plain_of};
use solid::math::{add, app, cross, dot, mm, rx, ry, sub, unit, RAD, V3};
use solid::{Draw, Kit, Mesh, Val};

const CELL: usize = 440;

struct Sheet {
    w: usize,
    rgb: Vec<u8>,
    near: Vec<f64>,
}
impl Sheet {
    /// Draws triangles into the cell (cx, cy) as large as it lets them, seen from `yaw` and from above by `pitch`.
    fn draw(&mut self, meshes: &[(Mesh, V3)], (cx, cy): (usize, usize), yaw: f64, pitch: f64, hide: &[&str]) {
        let eye = mm(&rx(pitch * RAD), &ry(-yaw * RAD));
        let mut all: Vec<([V3; 3], [f64; 3])> = Vec::new();
        for (m, at) in meshes {
            for t in 0..m.nt() {
                if hide.contains(&m.tag_of[usize::from(m.tp[t])].as_str()) {
                    continue;
                }
                let p = [0, 1, 2].map(|c| add(m.place(m.i[t * 3 + c] as usize), *at));
                let n = unit(cross(sub(p[1], p[0]), sub(p[2], p[0])));
                let light = 0.42 + 0.58 * dot(n, unit([0.45, 0.8, 0.6])).abs();
                all.push((p.map(|q| app(&eye, q)), m.mats[usize::from(m.tm[t])].c.map(|c| c * light)));
            }
        }
        let (mut lo, mut hi) = ([1e9; 2], [-1e9; 2]);
        for p in all.iter().flat_map(|t| &t.0) {
            for a in 0..2 {
                (lo[a], hi[a]) = (f64::min(lo[a], p[a]), f64::max(hi[a], p[a]));
            }
        }
        let size = (CELL as f64 - 14.0) / (hi[0] - lo[0]).max(hi[1] - lo[1]);
        let mid = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
        let (ox, oy) = ((cx * CELL) as f64 + CELL as f64 / 2.0, (cy * CELL) as f64 + CELL as f64 / 2.0);
        for (p, c) in &all {
            let q = p.map(|p| [ox + (p[0] - mid[0]) * size, oy - (p[1] - mid[1]) * size, p[2]]);
            let area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
            if area.abs() < 1e-9 {
                continue;
            }
            let span = |a: usize| (q.iter().fold(1e9, |m: f64, p| m.min(p[a])).floor() as usize, q.iter().fold(0.0, |m: f64, p| m.max(p[a])).ceil() as usize);
            let ((x0, x1), (y0, y1)) = (span(0), span(1));
            for y in y0..y1 {
                for x in x0..x1.min(self.w) {
                    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                    let part = |a: V3, b: V3| ((b[0] - a[0]) * (py - a[1]) - (px - a[0]) * (b[1] - a[1])) / area;
                    let (u, v, w) = (part(q[1], q[2]), part(q[2], q[0]), part(q[0], q[1]));
                    let z = u * q[0][2] + v * q[1][2] + w * q[2][2];
                    let i = y * self.w + x;
                    if u >= 0.0 && v >= 0.0 && w >= 0.0 && i < self.near.len() && z > self.near[i] {
                        self.near[i] = z;
                        self.rgb[i * 3..i * 3 + 3].copy_from_slice(&c.map(|c| c.clamp(0.0, 255.0) as u8));
                    }
                }
            }
        }
    }
}

/// A thing with the parts that live by themselves.
fn whole(d: &Val) -> Vec<(Mesh, V3)> {
    let mut all = vec![(build(d).expect("a kind").mesh, [0.0; 3])];
    all.extend(parts_of(d).iter().map(|p| (build(p).expect("a kind").mesh, p.at("at").row())));
    all
}

fn main() {
    let Some(out) = std::env::args().nth(1) else {
        eprintln!("usage: inside_sheet OUT.ppm");
        std::process::exit(2);
    };
    let rows = [
        r#"{"kind":"partition","long":4.4,"open":[1,0],"doors":[{"at":-1.1,"wide":0.85},{"at":1.2,"wide":0.95,"hinge":"right"}]}"#,
        r#"{"kind":"partition","long":3.2,"doors":[{"at":0.4,"wide":0.9}],"open":0.6}"#,
        r#"{"kind":"stairs","rail":"both"}"#,
        r#"{"kind":"stairs","long":2.4,"under":"closed"}"#,
        r#"{"kind":"hatch"}"#,
        r#"{"kind":"cellar","well":{"x0":0.6,"x1":1.5,"z0":-1.8,"z1":-0.6}}"#,
        r#"{"kind":"rack"}"#,
    ];
    // what each of the three pictures of a row changes
    let turns: [[&str; 3]; 7] = [
        [r#"{"walls":"timber"}"#, r#"{"walls":"plaster"}"#, r#"{"walls":"stone","thick":0.3}"#],
        [r#"{"walls":"log","thick":0.26}"#, r#"{"walls":"brick"}"#, r#"{"walls":"timber","age":90,"wealth":10}"#],
        [r#"{"way":"straight"}"#, r#"{"way":"quarter left","long":2.8}"#, r#"{"way":"quarter right","long":2.8,"under":"closed"}"#],
        [r#"{"rail":"left"}"#, r#"{"wood":"dark","long":1.5}"#, r#"{"wood":"pine","rail":"none"}"#],
        [r#"{"open":0}"#, r#"{"open":1}"#, r#"{"open":0.5,"wide":1.2,"long":1.2}"#],
        [r#"{"over":"beams"}"#, r#"{"over":"vault","floor":"flags"}"#, r#"{"over":"vault","wide":3.4,"deep":5.4,"damp":95}"#],
        [r#"{"load":"mixed"}"#, r#"{"load":"casks","long":2.6,"rows":2}"#, r#"{"load":"mixed","rows":4,"high":2.2,"long":2.4}"#],
    ];
    let w = 6 * CELL;
    let high = (rows.len() + 2) * CELL;
    let mut s = Sheet { w, rgb: vec![0x2c; w * high * 3], near: vec![-1e9; w * high] };
    for (y, (row, turns)) in rows.iter().zip(turns).enumerate() {
        for (n, more) in turns.iter().enumerate() {
            let mut d = Val::parse(row).expect("json").with(&Val::parse(more).expect("json"));
            d.set("seed", n as f64 + 1.0);
            let all = whole(&d);
            if d.is("kind", "cellar") {
                // looked into from the front, then from below at what is overhead
                s.draw(&all, (n * 2, y), 0.0, 24.0, &["front", "roof"]);
                s.draw(&all, (n * 2 + 1, y), 25.0, -32.0, &["front", ""]);
                s.draw(&all, (n * 2, rows.len() + 1), 12.0, 4.0, &["front"]);
                continue;
            }
            s.draw(&all, (n * 2, y), 22.0, 12.0, &[]);
            s.draw(&all, (n * 2 + 1, y), if n == 2 { 205.0 } else { 38.0 }, 48.0, &[]);
        }
    }
    for n in 0..3 {
        let mut d = plain_of("house");
        d.set("seed", n as f64 + 1.0).set("storeys", 2.0).set("wealth", 30.0 * (n + 1) as f64);
        let mut p = house_plan(&d);
        p.wells = vec![Well { storey: 1, x0: -0.5, x1: 0.5, z0: -1.2, z1: 1.3 }, Well { storey: 0, x0: 1.6, x1: 2.4, z0: -0.4, z1: 0.5 }];
        let mut k = Kit::new();
        house_with(&mut k, &d, &p, &mut Draw::new(d.n("seed")));
        s.draw(&[(k.mesh.clone(), [0.0; 3])], (n * 2, rows.len()), 0.0, 50.0, &["roof", "front"]);
        s.draw(&[(k.mesh, [0.0; 3])], (n * 2 + 1, rows.len()), 15.0, 40.0, &["roof", "front", "upper"]);
    }
    let mut file = format!("P6\n{w} {high}\n255\n").into_bytes();
    file.extend(&s.rgb);
    std::fs::write(&out, file).expect("the picture cannot be written");
    println!("{out}: {w} by {high}");
}
