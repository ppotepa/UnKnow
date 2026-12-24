//! Draws a scene to a PNG and tells how long each step took:
//! `cargo run --release -p scenery --example shot -- SCENE OUT.png [options]`.
//!
//! SCENE is a ready scene (`street`, `market`, `farm`, `winter`, `room`, `tavern`) or a JSON file of a scene as the
//! mock-up's page saves it. Options: `--hour H`, `--weather W`, `--camera above|room:N|JSON`, `--styling FILE.json` (the
//! file of the page, or its `styling` part), `--look NAME` (every renderer takes this ready look), `--size WxH` and
//! `--people` (the plain walker of the test yard stands where each person is: the people's figures are drawn elsewhere).
#[path = "shot/png.rs"]
mod png;
#[path = "shot/stage.rs"]
mod stage;

use scenery::scene::{place_of, solid_of};
use scenery::{kind_of, town};
use solid::fixtures::read_json;
use solid::looks::{start, Look, WORLD_LOOKS};
use solid::styles::Rendering;
use solid::{yard, Camera, Kit, Renderer, Styling, Take, Val, View, ViewKind, Weather, World};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

const USAGE: &str = "usage: shot SCENE OUT.png [--hour H] [--weather W] [--camera above|room:N|JSON] [--styling FILE.json] [--look NAME] [--size WxH] [--people]";

struct Ask {
    scene: Val,
    out: String,
    hour: Option<f64>,
    weather: Option<String>,
    camera: Option<String>,
    styling: Styling,
    size: (usize, usize),
    people: bool,
}

fn ask(args: &[String]) -> Result<Ask, String> {
    let [name, out, rest @ ..] = args else {
        return Err(USAGE.to_string());
    };
    let scene = match town::scene(name) {
        Some(s) => s,
        None => read_json(Path::new(name)).map_err(|e| format!("no ready scene and no file: {e}"))?,
    };
    let mut a = Ask { scene, out: out.clone(), hour: None, weather: None, camera: None, styling: start(), size: (1200, 760), people: false };
    let mut look = None;
    let mut rest = rest.iter();
    while let Some(option) = rest.next() {
        if option == "--people" {
            a.people = true;
            continue;
        }
        let value = rest.next().ok_or(USAGE)?;
        match option.as_str() {
            "--hour" => a.hour = Some(value.parse().map_err(|_| format!("no hour: {value}"))?),
            "--weather" => a.weather = Some(Weather::named(value).ok_or_else(|| format!("no such weather: {value}"))?.name().to_string()),
            "--camera" => a.camera = Some(value.clone()),
            "--styling" => {
                let file = read_json(Path::new(value))?;
                a.styling = Styling::read(if file.has("styling") { file.at("styling") } else { &file })?;
            }
            "--look" => look = Some(Look::named(value).or_else(|| WORLD_LOOKS.iter().find(|l| l.name == value)).ok_or_else(|| format!("no such look: {value}"))?),
            "--size" => {
                let (w, h) = value.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or_else(|| format!("no size: {value}"))?;
                a.size = (w, h);
            }
            _ => return Err(USAGE.to_string()),
        }
    }
    if let Some(look) = look {
        for id in Renderer::ALL {
            *a.styling.of_mut(id) = Rendering::fresh(look);
        }
    }
    Ok(a)
}

/// The camera asked for; a set camera of a room furnishes the house first.
fn camera(scene: &mut Val, asked: Option<&str>) -> Result<Camera, String> {
    match asked {
        None => Ok(Camera::read(scene.at("camera"))),
        Some("above") => Ok(Camera::read(&Val::parse(town::STREET_VIEW)?)),
        Some(text) => match text.strip_prefix("room:") {
            Some(n) => {
                let house = stage::first_house(scene).ok_or("the scene has no house")?;
                stage::furnished(scene, house);
                stage::room_camera(scene, house, n.parse().map_err(|_| format!("no camera number: {n}"))?)
            }
            None => Ok(Camera::read(&Val::parse(text)?)),
        },
    }
}

/// The plain walker where each person of the scene is.
fn folk(scene: &Val) -> World {
    let (mut walker, mut world) = (Kit::new(), World::new());
    yard::walker(&mut walker);
    for p in scene.at("people").list() {
        let [x, z]: [f64; 2] = p.at("at").row();
        let mut there = Val::map();
        there.set("at", [x, p.at("y").num_or(0.0), z]).set("turn", p.n("turn"));
        if !p.at("inside").is_null() {
            there.set("inside", p.n("inside"));
        }
        let (at, turn) = place_of(scene, &there);
        world.take(&walker.mesh, &Take { at, turn, thing: -1, ..Take::default() });
    }
    world
}

/// The steps of the still picture one by one, in milliseconds: still layer, live layer, finish.
fn paint(view: &mut View, who: &Arc<World>) -> [f64; 3] {
    let mut took = [0.0; 3];
    let mut work = view.start(usize::MAX, Some(Arc::clone(who)));
    let mut t = Instant::now();
    while let Some(done) = view.advance(&mut work) {
        let step = if done >= 1.0 {
            2
        } else {
            usize::from(done == 0.05 || done == 0.9)
        };
        took[step] += ms(t);
        t = Instant::now();
    }
    took
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

fn run(args: &[String]) -> Result<(), String> {
    let mut a = ask(args)?;
    let camera = camera(&mut a.scene, a.camera.as_deref())?;
    let kind = if camera.eye.is_some() { ViewKind::Room } else { ViewKind::Above };
    let mut light = a.scene.at("light").clone();
    if let Some(hour) = a.hour {
        light.set("hour", hour);
    }
    if let Some(weather) = &a.weather {
        light.set("weather", weather.as_str());
    }
    let unknown: Vec<&str> = a.scene.at("things").list().iter().map(|t| t.s("kind")).filter(|k| kind_of(k).is_none()).collect();
    if !unknown.is_empty() {
        println!("left out, no such kind: {}", unknown.join(" "));
    }

    let t = Instant::now();
    for thing in a.scene.at("things").list() {
        std::hint::black_box(solid_of(thing));
    }
    let things = ms(t);
    // the first making of the world builds the ground and keeps it, the second only takes what is kept
    let who = || if a.people { folk(&a.scene) } else { World::new() };
    let t = Instant::now();
    drop(stage::worlds(&a.scene, 0.0, who()));
    let first = ms(t);
    let t = Instant::now();
    let (world, movers) = stage::worlds(&a.scene, 0.0, who());
    let take = ms(t);
    let building = things + (first - take).max(0.0);

    let (w, h) = a.size;
    let mut view = stage::styled(w, h, &mut a.styling, kind);
    let t = Instant::now();
    stage::set(&mut view, &world, &stage::moment(&light), &camera);
    let maps = ms(t);
    let [still, live, finish] = paint(&mut view, &movers);
    let t = Instant::now();
    view.draw_live(Some(Arc::clone(&movers)), 0.0);
    let moving = ms(t);
    let t = Instant::now();
    let frame = view.compose();
    let compose = ms(t);
    std::fs::write(&a.out, png::png(&frame, w, h)).map_err(|e| format!("{}: {e}", a.out))?;
    println!("{w}x{h}, {} triangles still and {} moving", world.nt(), movers.nt());
    println!("building the solids {building:.1} ms; into the world {take:.1} ms; maps and light {maps:.1} ms; still layer {still:.1} ms; live layer {live:.1} + {moving:.1} ms; finish {finish:.1} ms; compose {compose:.1} ms");
    println!("{}", a.out);
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args) {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
