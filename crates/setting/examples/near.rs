//! People as a talk face to face shows them, to judge their look from near: `near OUT_DIR [options]`.
//!
//! Each of a fixed cast of twelve stands before a door of a town, or in one of its rooms, and the picture is what the
//! player sees of them through the game's own path: the figure of the library as a mesh of the world, the two as a pair
//! (`Shown::with`), the camera of `app-game/src/view/stage.rs`, the game's world style, the light of a talk's picture
//! (`setting::MET`, `MET_INSIDE`) and a palette made with the one seen. One PNG a person, in points of the picture, cut
//! to a window round the one seen; the times of the two layers are printed.
//!
//! Options (all `--name value`). Where: `town` its seed (7); `place` which of its places with a door (0); `round`
//! metres of the town built round the two (30); `hour` (12.6); `inside 1` in a room, with `place` which of the buildings,
//! `zone` which of its set cameras, `cells` between the two (1) and `side` where the player stands. The two: `far`
//! metres between them (1.2); `bearing` degrees where the player stands, 0 south of the other, 90 east (270); `clock`
//! seconds (0); `action` talk, listen or idle (listen); `mood` neutral, smile, frown, tired or sad; `bond` stranger,
//! friend or none (stranger; none: no pair, the other turned straight to the player); `people` numbers of the cast,
//! with commas (all); `cloth`, `headcolor`, `skin` the same for all. The picture: `size WxH` points (288x176); `crop`
//! points kept across (128); `seen`, `under`, `beside`, `fov A,B`, `eyes` the framing of `stage.rs` (0.87, 0.16, 0.1,
//! 28,52 and the player's own head); `few` lamps asked per body, or `all` (3); `look` a ready look for the people;
//! `live key=value,...` numbers of the people's style and `still key=value,...` of the background's; `count` colours of
//! the palette; `above SPAN` all of them in two rows as the street shows them, SPAN metres across.
//! To compare with: `close 0` draws the people as the street from above does, `folk 0` makes the palette without them,
//! `met 0` lets the other stand as with anybody and not as with the player (`With::met`), `palette 0` draws without a
//! palette, `bare 1` writes the same picture without the person too, and `whole 1` the uncut one.
#[path = "rooms/png.rs"]
mod png;

use art::people::{Accessory, Action, Age, BodyWear, Build, Cut, FacialHair, Garment, Gear, Held, Mood, Outfit, Person};
use faces::folk::{Bond, Crowd, Known, Shown, Watch, With};
use faces::Stance;
use solid::looks::WORLD_LOOKS;
use solid::styles::{Rendering, Set};
use setting::{Floor, Setting, Spot};
use world::built::Cell;
use solid::{style_for, Camera, Moment, Renderer, Show, Styles, Styling, Val, View, ViewKind, World};
use std::collections::HashMap;
use std::sync::Arc;

/// The style of the drawing as the game has it.
const STYLE: &str = include_str!("../../app-game/src/world-style.json");

/// The cast: a name for the file and the person.
fn cast() -> Vec<(&'static str, Person)> {
    #[allow(clippy::too_many_arguments)]
    fn one(seed: u64, woman: bool, years: u8, build: Build, skin: u8, hair: u8, grey: u8, cut: Cut, garment: Garment, cloth: u8, outfit: Outfit, gear: Gear, body: BodyWear, facial: FacialHair) -> Person {
        let age = match years {
            0..=15 => Age::Child,
            16..=59 => Age::Adult,
            _ => Age::Old,
        };
        let wrinkles = match years {
            0..=39 => 0,
            40..=57 => 1,
            _ => 2,
        };
        Person { woman, years, age, build, skin, hair, grey, cut, garment, cloth, outfit, gear, body, facial, wrinkles, head_color: (cloth + 3) % 8, held: Held::Nothing, accessory: Accessory::Nothing, carrying: false, mood: Mood::Neutral, ..Person::from_seed(seed) }
    }
    use {BodyWear as B, Build::*, Cut as C, FacialHair as F, Garment as G, Gear as H, Outfit as O};
    vec![
        ("w45-stocky-apron", one(11, true, 45, Stocky, 0, 3, 0, C::Bun, G::Gown, 0, O::Apron, H::None, B::Nothing, F::None)),
        ("w62-dark-grey", one(12, true, 62, Average, 3, 6, 2, C::Crop, G::Gown, 3, O::Plain, H::None, B::Nothing, F::None)),
        ("w22-slight", one(13, true, 22, Slight, 1, 1, 0, C::Long, G::Gown, 5, O::Plain, H::None, B::Nothing, F::None)),
        ("w34-kerchief", one(14, true, 34, Average, 2, 2, 0, C::Braid, G::Gown, 2, O::Smock, H::Kerchief, B::Nothing, F::None)),
        ("w70-stocky-scarf", one(15, true, 70, Stocky, 0, 7, 3, C::LowBun, G::Gown, 6, O::Plain, H::Headscarf, B::Nothing, F::None)),
        ("m30-average", one(21, false, 30, Average, 1, 2, 0, C::Crop, G::Tunic, 4, O::Plain, H::None, B::Nothing, F::None)),
        ("m50-stocky-beard", one(22, false, 50, Stocky, 0, 4, 1, C::SidePart, G::Tunic, 1, O::LeatherApron, H::None, B::Nothing, F::Beard)),
        ("m70-slight-robe", one(23, false, 70, Slight, 1, 7, 3, C::Receding, G::Robe, 7, O::Plain, H::None, B::Nothing, F::LongBeard)),
        ("m40-dark-hood", one(24, false, 40, Average, 3, 0, 0, C::CloseCurls, G::Kaftan, 3, O::Plain, H::Hood, B::Nothing, F::Moustache)),
        ("m35-guard", one(25, false, 35, Stocky, 2, 1, 0, C::Buzz, G::Tunic, 2, O::Plain, H::Helmet, B::Mail, F::Stubble)),
        ("m25-jerkin", one(26, false, 25, Average, 0, 5, 0, C::Tousled, G::Shirt, 6, O::Plain, H::None, B::Jerkin, F::None)),
        ("child8", one(27, false, 8, Average, 1, 3, 0, C::Bowl, G::Tunic, 5, O::Plain, H::None, B::Nothing, F::None)),
    ]
}

/// The styling of the world as `app-game/src/looks_on.rs` makes it, with a look for the people put on if one is named.
fn styling(look: Option<&str>) -> Styling {
    let mut s = Val::parse(STYLE).ok().and_then(|v| Styling::read(&v).ok()).unwrap_or_else(solid::looks::start);
    for live in [Renderer::AboveLive, Renderer::RoomLive] {
        if let Some(of) = s.of(live).from {
            let mut apart = s.of(of).clone();
            apart.own.extend(s.of(live).own.iter().copied());
            *s.of_mut(live) = apart;
        }
    }
    if let Some(look) = look.and_then(|key| WORLD_LOOKS.iter().find(|l| l.key == key)) {
        for layer in [Renderer::AboveLive, Renderer::RoomLive] {
            *s.of_mut(layer) = Rendering::fresh(look);
        }
    }
    let lines = style_for(&s, Renderer::RoomStill).lines;
    s.set(Renderer::RoomLive, "lines", Set::Number(lines));
    s
}

fn numbers(text: &str) -> Vec<f64> {
    text.split([',', 'x']).filter_map(|n| n.trim().parse().ok()).collect()
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(out) = args.first() else { return Err("near OUT_DIR [--name value ...]".into()) };
    let mut options: HashMap<String, String> = HashMap::new();
    for pair in args[1..].chunks(2) {
        let [name, value] = pair else { return Err(format!("{}: no value", pair[0])) };
        options.insert(name.trim_start_matches("--").to_string(), value.clone());
    }
    let text = |name: &str| options.get(name).map(String::as_str);
    let number = |name: &str, plain: f64| text(name).and_then(|v| v.parse().ok()).unwrap_or(plain);
    let size = text("size").map(numbers).filter(|s| s.len() == 2).unwrap_or(vec![288.0, 176.0]);
    let (w, h) = (size[0] as usize, size[1] as usize);
    let crop = (number("crop", 128.0) as usize).min(w);
    let (far, bearing, clock, hour) = (number("far", 1.2), number("bearing", 270.0).to_radians(), number("clock", 0.0), number("hour", 12.6));
    let (seen, under, beside) = (number("seen", 0.87), number("under", 0.16), number("beside", 0.1));
    let fov = text("fov").map(numbers).filter(|f| f.len() == 2).unwrap_or(vec![28.0, 52.0]);
    let inside = number("inside", 0.0) != 0.0;
    let close = number("close", 1.0) != 0.0;
    let (folk_known, met) = (number("folk", if close { 1.0 } else { 0.0 }) != 0.0, number("met", 1.0) != 0.0);
    let action = match text("action") {
        Some("talk") => Action::Talk,
        Some("idle") => Action::Idle,
        _ => Action::Listen,
    };
    let mood = match text("mood") {
        Some("smile") => Mood::Smile,
        Some("frown") => Mood::Frown,
        Some("tired") => Mood::Tired,
        Some("sad") => Mood::Sad,
        _ => Mood::Neutral,
    };
    let bond = match text("bond") {
        Some("none") => None,
        Some("friend") => Some(Bond { familiarity: 70.0, liking: 60.0, trust: 50.0, respect: 20.0, ..Bond::default() }),
        _ => Some(Bond::default()),
    };
    let cast = cast();
    let chosen: Vec<usize> = text("people").map_or((0..cast.len()).collect(), |p| numbers(p).into_iter().map(|n| n as usize).filter(|n| *n < cast.len()).collect());
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;

    let mut styling = styling(text("look"));
    let kind = if inside { ViewKind::Room } else { ViewKind::Above };
    for (layer, name) in [(Renderer::of(kind, solid::LayerKind::Live), "live"), (Renderer::of(kind, solid::LayerKind::Still), "still")] {
        for set in text(name).unwrap_or("").split(',').filter(|s| !s.is_empty()) {
            let (key, value) = set.split_once('=').ok_or(format!("{set}: key=value"))?;
            let value: f64 = value.parse().map_err(|e| format!("{set}: {e}"))?;
            if !styling.set(layer, key, Set::Number(value)) {
                return Err(format!("{key}: no such number of a style"));
            }
        }
    }
    let mut styles = Styles::of(&mut styling, kind);
    for p in &mut styles.palettes {
        if number("palette", 1.0) == 0.0 {
            p.from = solid::PaletteUse::None;
        }
        if let Some(count) = text("count").and_then(|c| c.parse::<f64>().ok()) {
            p.count = count;
        }
    }
    let mut view = View::new(w, h);
    view.few = match text("few") {
        Some("all") => None,
        other => Some(other.and_then(|n| n.parse().ok()).unwrap_or(3)),
    };
    view.threads(std::thread::available_parallelism().map_or(4, usize::from) * 3 / 4).styled(&styles, false);
    if close {
        view.sight.close = if inside { setting::MET_INSIDE } else { setting::MET };
    }
    let town = genesis::generate(&genesis::prototype_params(number("town", 7.0) as u64));
    let mut setting = Setting::new(&town, styling.clone());
    let unit = world::built::UNIT;
    let (solids, base, stand): (World, [f64; 3], Option<[f64; 3]>) = if inside {
        let b = town.built.iter().filter(|b| b.levels.iter().any(|l| l.nr == 0)).nth(number("place", 0.0) as usize).ok_or("no such building")?;
        let level = b.levels.iter().find(|l| l.nr == 0).ok_or("no ground floor")?;
        let floor = Floor::In { place: b.place, level: 0 };
        let solids = setting.level_world(b.place, 0).ok_or("no world of the level")?;
        let lattice = level.lattice(i32::from(town.params.tile_cm));
        let zones: Vec<_> = setting.cameras(b.place, 0).iter().map(|s| s.zone).collect();
        let z = *zones.get(number("zone", 0.0) as usize).ok_or("no such zone")?;
        let mid = Cell::new((z.x0 + z.x1) / 2, (z.y0 + z.y1) / 2);
        let off = |c: &Cell| (c.x - mid.x).pow(2) + (c.y - mid.y).pow(2);
        let them = (z.y0..z.y1).flat_map(|y| (z.x0..z.x1).map(move |x| Cell::new(x, y))).filter(|c| lattice.free(*c)).min_by_key(off).ok_or("no free cell")?;
        let apart = number("cells", 1.0) as i32;
        let sides = [(0, 1), (1, 0), (0, -1), (-1, 0)];
        let free = |(dx, dy): &(i32, i32)| (1..=apart).all(|k| lattice.free(Cell::new(them.x + dx * k, them.y + dy * k)));
        let (dx, dy) = sides.into_iter().filter(free).nth(number("side", 0.0) as usize).ok_or("no free side")?;
        let me = Cell::new(them.x + dx * apart, them.y + dy * apart);
        let metres = |c: Cell| setting.metres(Spot { floor, x: c.middle().0, y: c.middle().1 });
        println!("in the {:?} (place {}), side {dx} {dy}", town.places[b.place.index()].kind, b.place.index());
        (solids, metres(them), Some(metres(me)))
    } else {
        let place = town.places.iter().filter(|p| p.indoor).nth(number("place", 0.0) as usize).ok_or("no such place")?;
        let door = Spot { floor: Floor::Out, x: place.entry.x * unit + unit / 2, y: (place.entry.y + 1) * unit + unit / 2 };
        let base = setting.metres(door);
        println!("before the {:?} (place {}), at {base:?}", place.kind, place.id.index());
        (setting.street_world(door, number("round", 30.0), hour, setting::Season::Summer), base, None)
    };
    view.set_world(Arc::new(solids), &Moment { hour, ..Moment::default() }, &Show { inside, ..Show::default() });
    println!("picture {w} by {h}, live layer: {} by {} points, {} finer each way, style lines {}", view.live.cols, view.live.rows, view.live.q, view.live.style.lines);

    let me = Known::new(&cast[5].1, 5);
    let (mine, theirs) = (stand.unwrap_or([base[0] + far * bearing.sin(), base[1], base[2] + far * bearing.cos()]), base);
    let far = (mine[0] - theirs[0]).hypot(mine[2] - theirs[2]);
    // `above SPAN`: all of the chosen stand in two rows and are seen as the street is, from above
    let above = number("above", 0.0);
    if above > 0.0 {
        let known: Vec<Known> = chosen.iter().map(|&n| Known::new(&cast[n].1, 100 + n as u64)).collect();
        let row = known.len().div_ceil(2);
        let shown: Vec<Shown> = known
            .iter()
            .enumerate()
            .map(|(k, who)| {
                let at = [base[0] + ((k % row) as f64 - (row as f64 - 1.0) / 2.0) * 1.1, base[1], base[2] + (k / row) as f64 * 1.6 - 0.2];
                Shown { id: k as u32, who, stance: Stance::at(0, Action::Idle), at, turn: [0.0, 35.0, -40.0, 180.0, 90.0, -90.0][k % 6], passed: 0.0, clock, hauls: false, with: None, on: None }
            })
            .collect();
        let folk = Crowd::new().folk(&shown, usize::MAX);
        let with_folk = folk_known.then(|| Arc::clone(&folk.world));
        view.look(&Camera { at: [base[0], base[1] + 0.8, base[2] + 0.6], span: above, ..Camera::default() }).draw(with_folk);
        view.draw_live(Some(Arc::clone(&folk.world)), clock);
        std::fs::write(std::path::Path::new(out).join("above.png"), png::png(&view.compose(), w, h)).map_err(|e| e.to_string())?;
        println!("above.png: {} people, span {above}", shown.len());
        return Ok(());
    }
    let to_me = (mine[0] - theirs[0]).atan2(mine[2] - theirs[2]).to_degrees();
    for n in chosen {
        let (name, who) = &cast[n];
        let mut who = Person { mood, ..*who };
        if let Some(cloth) = text("cloth").and_then(|c| c.parse::<u8>().ok()) {
            who.cloth = cloth;
        }
        if let Some(head) = text("headcolor").and_then(|c| c.parse::<u8>().ok()) {
            who.head_color = head;
        }
        if let Some(skin) = text("skin").and_then(|c| c.parse::<u8>().ok()) {
            who.skin = skin;
        }
        let known = Known::new(&who, 100 + n as u64);
        // only the other one is met: the player looks through their own eyes
        let with = |id: u32| bond.map(|bond| With { id, bond, share: 1.0, met: met && id == 0 });
        let player = Shown { id: 0, who: &me, stance: Stance::at(0, Action::Idle), at: mine, turn: to_me + 180.0, passed: 0.0, clock, hauls: false, with: with(1), on: None };
        let other = Shown { id: 1, who: &known, stance: Stance::at(0, action), at: theirs, turn: to_me, passed: 0.0, clock, hauls: false, with: with(0), on: None };
        let mut crowd = Crowd::new();
        let folk = crowd.folk_for(&[player, other], &Watch { player: 0, far: 1e9, complete: true, own_eyes: true });
        let head = folk.anchors.iter().find(|a| a.id == 1).map(|a| a.head).ok_or("no head")?;
        let own = folk.anchors.iter().find(|a| a.id == 0).map_or(1.58, |a| a.head[1]);
        let eyes = number("eyes", own);
        let at = [theirs[0], head[1] - under, theirs[2]];
        let angle = (2.0 * (seen / 2.0 / far).atan().to_degrees()).clamp(fov[0], fov[1]);
        // the palette of the scene is made of the people as well, not of the still picture alone
        let with_folk = folk_known.then(|| Arc::clone(&folk.world));
        let from = std::time::Instant::now();
        view.look(&Camera { at, eye: Some([mine[0], eyes, mine[2]]), fov: angle, shift: beside, ..Camera::default() }).draw(with_folk);
        let still = from.elapsed().as_secs_f64() * 1000.0;
        let from = std::time::Instant::now();
        view.draw_live(Some(Arc::clone(&folk.world)), clock);
        let live = from.elapsed().as_secs_f64() * 1000.0;
        let from = std::time::Instant::now();
        for _ in 0..5 {
            view.draw_live(Some(Arc::clone(&folk.world)), clock);
        }
        let again = from.elapsed().as_secs_f64() * 200.0;
        let rgba = view.compose();
        let across = view.see(head).map_or(w as f64 / 2.0, |p| p[0]);
        let left = (across.round() as i64 - crop as i64 / 2).clamp(0, (w - crop) as i64) as usize;
        let mut cut = Vec::with_capacity(crop * h * 4);
        for row in rgba.chunks(w * 4).take(h) {
            cut.extend_from_slice(&row[left * 4..(left + crop) * 4]);
        }
        let file = format!("{n:02}-{name}.png");
        std::fs::write(std::path::Path::new(out).join(&file), png::png(&cut, crop, h)).map_err(|e| e.to_string())?;
        if number("bare", 0.0) != 0.0 {
            view.draw_live(None, clock);
            let bare = view.compose();
            let mut cut = Vec::with_capacity(crop * h * 4);
            for row in bare.chunks(w * 4).take(h) {
                cut.extend_from_slice(&row[left * 4..(left + crop) * 4]);
            }
            std::fs::write(std::path::Path::new(out).join(format!("bare-{file}")), png::png(&cut, crop, h)).map_err(|e| e.to_string())?;
        }
        if number("whole", 0.0) != 0.0 {
            std::fs::write(std::path::Path::new(out).join(format!("whole-{file}")), png::png(&rgba, w, h)).map_err(|e| e.to_string())?;
        }
        let top = folk.anchors.iter().find(|a| a.id == 1).map_or(0.0, |a| a.top);
        println!("{file}: head middle {:.3} m, top {top:.3} m, eyes of the player {eyes:.3} m, fov {angle:.1}, {far:.2} m apart, still layer {still:.0} ms, live layer first {live:.1} ms, then {again:.1} ms", head[1]);
    }
    Ok(())
}
