//! A talk through the player's eyes, to judge it and to time it: `eye SEED OUT_DIR [PLACE]`. In one building of each kind
//! of place (or only in PLACE) somebody stands on the ground floor, and the picture is what a person four cells away
//! sees of them, from each side there is room on.
#[path = "rooms/png.rs"]
mod png;

use art::people::{Action, Person};
use faces::folk::{Crowd, Known, Shown};
use faces::Stance;
use setting::{Floor, Setting, Spot};
use solid::looks::start;
use solid::{Camera, Moment, Show, Styles, View, ViewKind};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Instant;
use world::built::Cell;

/// The picture, the eyes over the floor, how far apart in cells, how much is seen from top to bottom (degrees), and how
/// far the partner stands beside the middle, in metres.
const SIZE: (usize, usize) = (704, 540);
const EYES: f64 = 1.58;
const APART: i32 = 4;
const FOV: f64 = 40.0;
const BESIDE: f64 = 0.1;

fn ms(from: Instant) -> f64 {
    from.elapsed().as_secs_f64() * 1000.0
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [seed, out, more @ ..] = args.as_slice() else { return Err("eye SEED OUT_DIR [PLACE]".into()) };
    let seed: u64 = seed.parse().map_err(|e| format!("{seed}: {e}"))?;
    let only: Option<u16> = more.first().and_then(|p| p.parse().ok());
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let world = genesis::generate(&genesis::prototype_params(seed));
    let tile_cm = i32::from(world.params.tile_cm);
    let styles = Styles::of(&mut start(), ViewKind::Room);
    let mut kinds = BTreeSet::new();
    let (mut stills, mut lives) = (Vec::new(), Vec::new());
    for b in &world.built {
        let kind = format!("{:?}", world.places[b.place.index()].kind).to_lowercase();
        if only.map_or(!kinds.insert(kind.clone()), |p| usize::from(p) != b.place.index()) {
            continue;
        }
        let Some(level) = b.levels.iter().find(|l| l.nr == 0) else { continue };
        let floor = Floor::In { place: b.place, level: 0 };
        let mut setting = Setting::new(&world, start());
        let Some(solids) = setting.level_world(b.place, 0) else { continue };
        let lattice = level.lattice(tile_cm);
        let mut view = View::new(SIZE.0, SIZE.1);
        view.few = Some(3);
        view.threads(std::thread::available_parallelism().map_or(4, usize::from) * 3 / 4).styled(&styles, false);
        let from = Instant::now();
        view.set_world(Arc::new(solids), &Moment { hour: 14.0, ..Moment::default() }, &Show { inside: true, ..Show::default() });
        println!("{kind} (place {}): the light of the level in {:.0} ms", b.place.index(), ms(from));
        let who = Known::new(&Person::from_seed(seed + b.place.index() as u64), 1);
        for (n, set) in setting.cameras(b.place, 0).iter().enumerate() {
            let z = set.zone;
            let mid = Cell::new((z.x0 + z.x1) / 2, (z.y0 + z.y1) / 2);
            let far = |c: &Cell| (c.x - mid.x).pow(2) + (c.y - mid.y).pow(2);
            let free = (z.y0..z.y1).flat_map(|y| (z.x0..z.x1).map(move |x| Cell::new(x, y))).filter(|c| lattice.free(*c));
            let Some(them) = free.min_by_key(far) else { continue };
            for (side, (dx, dy)) in [(0, 1), (1, 0), (0, -1), (-1, 0)].into_iter().enumerate() {
                let way = (1..=APART).map(|k| Cell::new(them.x + dx * k, them.y + dy * k));
                if !way.clone().all(|c| lattice.free(c)) {
                    continue;
                }
                let me = Cell::new(them.x + dx * APART, them.y + dy * APART);
                let metres = |c: Cell| setting.metres(Spot { floor, x: c.middle().0, y: c.middle().1 });
                let (a, b3) = (metres(me), metres(them));
                let turn = (a[0] - b3[0]).atan2(a[2] - b3[2]).to_degrees();
                let shown = Shown { id: 0, who: &who, stance: Stance::at(0, Action::Idle), at: b3, turn, passed: 0.0, clock: std::env::var("EYE_CLOCK").ok().and_then(|c| c.parse().ok()).unwrap_or(0.0), hauls: false, with: None, on: None };
                let folk = Crowd::new().folk(&[shown], usize::MAX);
                let head = folk.anchors[0].head;
                // chest up: the middle of the picture is under the chin
                let camera = Camera { at: [head[0], head[1] - 0.16, head[2]], eye: Some([a[0], a[1] + EYES, a[2]]), fov: FOV, shift: BESIDE, ..Camera::default() };
                let from = Instant::now();
                view.look(&camera).draw(None);
                let still = ms(from);
                let from = Instant::now();
                view.draw_live(Some(Arc::clone(&folk.world)), 0.0);
                let live = ms(from);
                let name = format!("{kind}_{n}_{side}.png");
                std::fs::write(std::path::Path::new(out).join(&name), png::png(&view.compose(), SIZE.0, SIZE.1)).map_err(|e| e.to_string())?;
                println!("  {name}: still {still:.0} ms, live {live:.1} ms, {:.2} m apart", (a[0] - b3[0]).hypot(a[2] - b3[2]));
                stills.push(still);
                lives.push(live);
            }
        }
    }
    // the street: before the door of each of those buildings, from the four sides, with so many metres of the town round
    let by: f64 = std::env::var("EYE_ROUND").ok().and_then(|c| c.parse().ok()).unwrap_or(30.0);
    // the hour on the street, `EYE_HOUR`
    let hour: f64 = std::env::var("EYE_HOUR").ok().and_then(|c| c.parse().ok()).unwrap_or(14.0);
    let above = Styles::of(&mut start(), ViewKind::Above);
    let setting = Setting::new(&world, start());
    let mut kinds = BTreeSet::new();
    for place in &world.places {
        let kind = format!("{:?}", place.kind).to_lowercase();
        if !place.indoor || only.map_or(!kinds.insert(kind.clone()), |p| usize::from(p) != place.id.index()) {
            continue;
        }
        let unit = world::built::UNIT;
        let them = Spot { floor: Floor::Out, x: place.entry.x * unit + unit / 2, y: (place.entry.y + 1) * unit + unit / 2 };
        let from = Instant::now();
        let solids = setting.street_world(them, by, hour, setting::Season::Summer);
        let built = ms(from);
        let mut view = View::new(SIZE.0, SIZE.1);
        view.threads(std::thread::available_parallelism().map_or(4, usize::from) * 3 / 4).styled(&above, false);
        let from = Instant::now();
        let triangles = solids.nt();
        view.set_world(Arc::new(solids), &Moment { hour, ..Moment::default() }, &Show::default());
        println!("street before the {kind} (place {}): {by} m round, {triangles} triangles, built in {built:.0} ms, its light in {:.0} ms", place.id.index(), ms(from));
        let who = Known::new(&Person::from_seed(seed + place.id.index() as u64), 1);
        let b3 = setting.metres(them);
        for (side, (dx, dz)) in [(0.0, 1.2), (1.2, 0.0), (0.0, -1.2), (-1.2, 0.0)].into_iter().enumerate() {
            let a = [b3[0] + dx, b3[1], b3[2] + dz];
            let shown = Shown { id: 0, who: &who, stance: Stance::at(0, Action::Idle), at: b3, turn: f64::atan2(dx, dz).to_degrees(), passed: 0.0, clock: 0.0, hauls: false, with: None, on: None };
            let folk = Crowd::new().folk(&[shown], usize::MAX);
            let head = folk.anchors[0].head;
            let camera = Camera { at: [head[0], head[1] - 0.16, head[2]], eye: Some([a[0], a[1] + EYES, a[2]]), fov: FOV, shift: BESIDE, ..Camera::default() };
            let from = Instant::now();
            view.look(&camera).draw(None);
            let still = ms(from);
            let from = Instant::now();
            view.draw_live(Some(Arc::clone(&folk.world)), 0.0);
            let live = ms(from);
            // the same through a world of what lies before these eyes only
            let eye = setting::Eye { from: [a[0], a[1] + EYES, a[2]], at: camera.at, fov: FOV, beside: BESIDE };
            let from = Instant::now();
            let seen = setting.street_seen(&eye, [SIZE.0, SIZE.1], hour, setting::Season::Summer);
            let (built, triangles) = (ms(from), seen.nt());
            let mut near = View::new(SIZE.0, SIZE.1);
            let from = Instant::now();
            near.threads(std::thread::available_parallelism().map_or(4, usize::from) * 3 / 4).styled(&above, false).set_world(Arc::new(seen), &Moment { hour, ..Moment::default() }, &Show::default());
            near.look(&camera).draw(None);
            let drawn = ms(from);
            near.draw_live(Some(Arc::clone(&folk.world)), 0.0);
            let (one, other) = (view.compose(), near.compose());
            let apart = one.iter().zip(&other).filter(|(a, b)| a != b).count();
            println!("  before the eyes: {triangles} triangles, built in {built:.0} ms, light and picture in {drawn:.0} ms; {apart} of {} bytes differ", one.len());
            std::fs::write(std::path::Path::new(out).join(format!("street_{kind}_{side}_seen.png")), png::png(&other, SIZE.0, SIZE.1)).map_err(|e| e.to_string())?;
            let name = format!("street_{kind}_{side}.png");
            std::fs::write(std::path::Path::new(out).join(&name), png::png(&view.compose(), SIZE.0, SIZE.1)).map_err(|e| e.to_string())?;
            println!("  {name}: still {still:.0} ms, live {live:.1} ms");
        }
    }
    for (what, mut t) in [("still", stills), ("live", lives)] {
        t.sort_by(f64::total_cmp);
        if let (Some(a), Some(z)) = (t.first(), t.last()) {
            println!("{what}: {} pictures of {} by {}, {a:.1} to {z:.1} ms, middle {:.1} ms", t.len(), SIZE.0, SIZE.1, t[t.len() / 2]);
        }
    }
    Ok(())
}
