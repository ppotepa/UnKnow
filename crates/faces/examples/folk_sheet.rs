//! A sheet of the people as solids: `cargo run --release -p faces --example folk_sheet -- OUT.png`.
//!
//! Above, twelve people in six stances seen from above at 45 degrees; below, the same people, two in each stance, at
//! the height of the eyes. Those who talk are in pairs, each where they stand: friends, strangers, one afraid, one
//! hostile, one with a grudge, and two who are half turned to each other. Under them people on and at real furniture, from a room's camera and from above: four at a
//! table on stools, one on a bench, two asleep, one at an anvil and one behind a counter. Prints how long thirty
//! people take with every pose new and with every pose kept.
use art::people::{Action, Person};
use faces::folk::{Bond, Crowd, Folk, Known, On, Shown, With};
use faces::Stance;
use solid::looks::start;
use scenery::{build, plain_of};
use solid::{Camera, Kit, Mesh, Moment, Show, Styles, Take, View, ViewKind, World};
use std::sync::Arc;
use std::time::Instant;

const PEOPLE: u32 = 12;
/// The size of the sheet; the upper part is the view from above.
const SIZE: (usize, usize) = (1200, 760);
const UPPER: usize = 500;
/// What they do, and whether they carry a load.
const STANCES: [(Action, bool); 6] = [(Action::Idle, false), (Action::Walk, false), (Action::Talk, false), (Action::Hammer, false), (Action::Walk, true), (Action::Attack, false)];

/// Person `id` in stance `row` of `STANCES`, at a place.
fn one(id: u32, who: &Known, row: usize, at: [f64; 3]) -> Shown<'_> {
    let (action, hauls) = STANCES[row];
    let mut stance = Stance::at(0, action);
    stance.now.picture = 6;
    let pair = action == Action::Talk;
    let plain = Bond::default();
    let friend = Bond { familiarity: 80.0, liking: 80.0, trust: 70.0, ..plain };
    // what the first and the second of each pair hold toward the other
    let ties = [
        [friend; 2],
        [plain; 2],
        [Bond { fear: 80.0, liking: -20.0, ..plain }, plain],
        [plain, Bond { hostility: 80.0, liking: -60.0, ..plain }],
        [Bond { resentment: 80.0, liking: -30.0, familiarity: 60.0, ..plain }, friend],
        [friend; 2],
    ];
    let (n, second) = ((id % PEOPLE / 2) as usize, (id % 2) as usize);
    Shown {
        id,
        who,
        stance,
        at,
        turn: f64::from(id % PEOPLE % 3) * 40.0 - 40.0,
        passed: f64::from(id) * 0.37,
        clock: 3.0,
        hauls,
        with: pair.then_some(With { id: id ^ 1, bond: ties[n][second], share: if n == 5 { 0.5 } else { 1.0 } }),
        on: None,
    }
}

/// The ground the people stand on.
fn ground() -> Arc<World> {
    let mut kit = Kit::new();
    let earth = kit.mat("#8a7a5c", solid::Stuff::Earth, None);
    kit.block("ground", earth, [0.0, -0.25, 0.0], [40.0, 0.25, 40.0], Default::default());
    let mut world = World::new();
    world.take(&kit.mesh, &Take { ground: true, ..Take::default() });
    Arc::new(world)
}

fn picture(under: Arc<World>, folk: &Folk, h: usize, kind: ViewKind, camera: &Camera) -> Vec<u8> {
    let mut view = View::new(SIZE.0, h);
    view.styled(&Styles::of(&mut start(), kind), false);
    let show = Show { inside: camera.eye.is_some(), ..Show::default() };
    view.set_world(under, &Moment { hour: 13.0, ..Moment::default() }, &show);
    view.look(camera);
    let mut work = view.start(usize::MAX, Some(Arc::clone(&folk.world)));
    while view.advance(&mut work).is_some() {}
    view.draw_live(Some(Arc::clone(&folk.world)), 0.0);
    view.compose()
}

/// The highest place under `most` that a line straight down at (x, z) meets.
fn top_at(mesh: &Mesh, x: f64, z: f64, most: f64) -> f64 {
    let mut best = 0.0_f64;
    for t in mesh.i.as_chunks::<3>().0 {
        let [a, b, c] = [0, 1, 2].map(|n| mesh.place(t[n] as usize));
        let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        let area = u[0] * v[2] - u[2] * v[0];
        if area.abs() < 1e-9 {
            continue;
        }
        let (px, pz) = (x - a[0], z - a[2]);
        let (s, t) = ((px * v[2] - pz * v[0]) / area, (u[0] * pz - u[2] * px) / area);
        let y = a[1] + u[1] * s + v[1] * t;
        if s >= 0.0 && t >= 0.0 && s + t <= 1.0 && y <= most {
            best = best.max(y);
        }
    }
    best
}

/// A room with its furniture, and the people on and at it.
fn furnished(known: &[Known]) -> (Arc<World>, Folk) {
    let mut world = World::new();
    world.take(&floor().mesh, &Take { ground: true, ..Take::default() });
    let mut set = |kind: &str, more: &[(&str, f64)], at: [f64; 3], turn: f64| {
        let mut d = plain_of(kind);
        for (key, x) in more {
            d.set(key, *x);
        }
        let mesh = build(&d).expect("a kind of the furniture").mesh;
        world.take(&mesh, &Take { at, turn, ..Take::default() });
        mesh
    };
    let mut people: Vec<Shown> = Vec::new();
    let mut add = |action: Action, at: [f64; 3], turn: f64, on: On| {
        let id = people.len() as u32;
        people.push(Shown { id, who: &known[if id == 8 { 11 } else { id as usize }], stance: Stance::at(0, action), at, turn, passed: 0.0, clock: 1.3 + f64::from(id) * 0.9, hauls: false, with: None, on: Some(on) });
    };

    set("table", &[("long", 1.4), ("wide", 0.8)], [-3.3, 0.0, 0.0], 0.0);
    for (n, (x, z, turn)) in [(-3.65, -0.6, 0.0), (-2.95, -0.6, 0.0), (-3.65, 0.6, 180.0), (-2.95, 0.6, 180.0)].into_iter().enumerate() {
        let stool = set("stool", &[], [x, 0.0, z], turn);
        let action = [Action::Idle, Action::Talk, Action::Listen, Action::Idle][n];
        add(action, [x, 0.0, z], turn, On::Seat { top: top_at(&stool, 0.0, 0.0, 0.62), table: Some(0.77), eats: n % 3 == 0 });
    }
    let bench = set("benchIn", &[], [-1.5, 0.0, 0.0], 0.0);
    add(Action::Idle, [-1.5, 0.0, 0.0], 0.0, On::Seat { top: top_at(&bench, 0.0, 0.0, 0.62), table: None, eats: false });

    for x in [0.0, 1.35] {
        let bed = set("bed", &[], [x, 0.0, 0.0], 0.0);
        let ends = [f64::MAX, f64::MIN];
        let [lo, hi] = (0..bed.nv()).map(|n| bed.place(n)[2]).fold(ends, |[a, b], z| [a.min(z), b.max(z)]);
        let head = lo + 0.17 * (hi - lo);
        let top = top_at(&bed, 0.0, lo + 0.6 * (hi - lo), 0.9);
        let pillow = top_at(&bed, 0.0, head, 0.9).max(top);
        add(Action::Sleep, [x, 0.0, head], 0.0, On::Bed { top, pillow });
    }

    set("anvil", &[], [3.3, 0.0, 0.0], 0.0);
    add(Action::Hammer, [2.76, 0.0, 0.0], 90.0, On::Work);
    set("counter", &[("long", 1.4)], [4.8, 0.0, 0.0], 0.0);
    add(Action::Idle, [4.8, 0.0, -0.53], 0.0, On::Work);

    let folk = Crowd::new().folk(&people, usize::MAX);
    (Arc::new(world), folk)
}

/// A floor of boards to stand the furniture on.
fn floor() -> Kit {
    let mut kit = Kit::new();
    let wood = kit.mat("#8b6f52", solid::Stuff::Wood, None);
    kit.block("floor", wood, [0.0, -0.25, 0.0], [20.0, 0.25, 12.0], Default::default());
    kit
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

fn main() {
    let Some(out) = std::env::args().nth(1) else {
        eprintln!("usage: folk_sheet OUT.png");
        std::process::exit(2);
    };
    let known: Vec<Known> = (0..30).map(|i| Known::new(&Person::from_seed(i * 7 + 1), i)).collect();

    let all: Vec<Shown> = (0..PEOPLE * 6)
        .map(|n| {
            let (i, row) = (n % PEOPLE, n / PEOPLE);
            // those who talk stand near each other
            let near = if STANCES[row as usize].0 == Action::Talk { 0.1 - 0.2 * f64::from(i % 2) } else { 0.0 };
            let at = [(f64::from(i) - 5.5) * 1.4 + near, 0.0, (f64::from(row) - 2.5) * 1.5];
            one(row * PEOPLE + i, &known[i as usize], row as usize, at)
        })
        .collect();
    let above = Crowd::new().folk(&all, usize::MAX);
    let camera = Camera { at: [0.0, 0.6, 0.0], pitch: 45.0, span: 8.5, ..Camera::default() };
    let mut sheet = picture(ground(), &above, UPPER, ViewKind::Above, &camera);

    let row: Vec<Shown> = (0..PEOPLE)
        .map(|i| {
            let stance = (i / 2) as usize;
            let near = if STANCES[stance].0 == Action::Talk { 0.1 - 0.2 * f64::from(i % 2) } else { 0.0 };
            one(i, &known[i as usize], stance, [(f64::from(i) - 5.5) * 1.3 + near, 0.0, 0.0])
        })
        .collect();
    let level = Crowd::new().folk(&row, usize::MAX);
    let camera = Camera { at: [0.0, 1.0, 0.0], eye: Some([0.0, 1.6, 14.0]), fov: 16.0, ..Camera::default() };
    sheet.extend(picture(ground(), &level, SIZE.1 - UPPER, ViewKind::Room, &camera));
    let (room, folk) = furnished(&known);
    let camera = Camera { at: [0.6, 0.6, 0.0], eye: Some([0.6, 3.4, 8.6]), fov: 34.0, ..Camera::default() };
    sheet.extend(picture(Arc::clone(&room), &folk, UPPER, ViewKind::Room, &camera));
    let camera = Camera { at: [0.6, 0.4, 0.0], pitch: 62.0, span: 4.6, ..Camera::default() };
    sheet.extend(picture(room, &folk, UPPER, ViewKind::Above, &camera));

    std::fs::write(&out, png::png(&sheet, SIZE.0, SIZE.1 + 2 * UPPER)).expect("the picture is written");

    let thirty: Vec<Shown> = (0..30).map(|i| one(i, &known[i as usize], (i % 6) as usize, [f64::from(i), 0.0, 0.0])).collect();
    let mut crowd = Crowd::new();
    let t = Instant::now();
    let first = crowd.folk(&thirty, usize::MAX);
    let fresh = ms(t);
    let t = Instant::now();
    for _ in 0..20 {
        std::hint::black_box(crowd.folk(&thirty, usize::MAX));
    }
    let kept = ms(t) / 20.0;
    println!("{} people, {} triangles: every pose new {fresh:.1} ms; every pose kept {kept:.2} ms", thirty.len(), first.world.nt());
    println!("{out}");
}

/// The PNG writer of the scenery examples: the picture stored as it is.
mod png {

    /// The largest piece one stored deflate block holds.
    const BLOCK: usize = 0xffff;

    fn crc32(bytes: &[u8]) -> u32 {
        !bytes.iter().fold(!0_u32, |c, &b| (0..8).fold(c ^ u32::from(b), |c, _| (c >> 1) ^ (0xedb8_8320 & (c & 1).wrapping_neg())))
    }

    fn adler32(bytes: &[u8]) -> u32 {
        let (mut a, mut b) = (1_u32, 0_u32);
        for piece in bytes.chunks(5000) {
            for &x in piece {
                a += u32::from(x);
                b += a;
            }
            (a, b) = (a % 65521, b % 65521);
        }
        (b << 16) | a
    }

    fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        out.extend((data.len() as u32).to_be_bytes());
        let from = out.len();
        out.extend(kind);
        out.extend(data);
        let crc = crc32(&out[from..]);
        out.extend(crc.to_be_bytes());
    }

    /// A PNG of `w` by `h` points, four bytes a point (red, green, blue, opacity).
    pub fn png(rgba: &[u8], w: usize, h: usize) -> Vec<u8> {
        let raw: Vec<u8> = rgba.chunks(w * 4).take(h).flat_map(|row| std::iter::once(0).chain(row.iter().copied())).collect();
        let mut stream = vec![0x78, 0x01];
        let count = raw.len().div_ceil(BLOCK);
        for (n, piece) in raw.chunks(BLOCK).enumerate() {
            let len = piece.len() as u16;
            stream.push(u8::from(n + 1 == count));
            stream.extend(len.to_le_bytes());
            stream.extend((!len).to_le_bytes());
            stream.extend(piece);
        }
        stream.extend(adler32(&raw).to_be_bytes());
        let mut head = Vec::new();
        head.extend((w as u32).to_be_bytes());
        head.extend((h as u32).to_be_bytes());
        head.extend([8, 6, 0, 0, 0]);
        let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
        chunk(&mut out, b"IHDR", &head);
        chunk(&mut out, b"IDAT", &stream);
        chunk(&mut out, b"IEND", &[]);
        out
    }
}
