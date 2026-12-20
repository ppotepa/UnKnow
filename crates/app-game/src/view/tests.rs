use super::*;
use platform::Frame;
use world::joint::{self, Joint};

#[test]
fn the_shadow_mask_is_built_once_per_sun_step_and_camera() {
    let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
    g.sim.advance(9 * 3600);
    let mut f = Frame::new(960, 540);
    frame(&mut f, &mut g);
    assert_eq!(g.shade.builds(), 1);
    g.anim += 1;
    frame(&mut f, &mut g);
    assert_eq!(g.shade.builds(), 1, "same sun step and camera: no rebuild");
    g.sim.advance(5 * 60);
    frame(&mut f, &mut g);
    assert!(g.shade.builds() <= 2, "a step of {SUN_STEP} minutes rebuilds at most once");
    let before = g.shade.builds();
    g.sim.advance(15 * 60);
    frame(&mut f, &mut g);
    assert_eq!(g.shade.builds(), before + 1, "a later sun step rebuilds");
}

#[test]
fn the_cached_shadow_is_the_direct_shadow() {
    let g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
    let map = &g.sim.world().map;
    let t = g.tile;
    let (first, n) = ((4, 4), (14, 10));
    for minute in [9 * 60 + 7, 12 * 60, 17 * 60 + 3] {
        let cache = ShadeCache::default();
        let shade = shade_for(&cache, minute, map, first, n, t).unwrap();
        let (_, sun) = stepped_sun(minute);
        let sun = sun.unwrap();
        let height = |x: i32, y: i32| cast_height(map.get(Pos::new(x, y)));
        let mut dark = 0;
        for ty in first.1..first.1 + n.1 {
            for tx in first.0..first.0 + n.0 {
                let mask = shade.tile(tx, ty);
                for py in 0..t {
                    for px in 0..t {
                        let (wx, wy) = (tx * t + px, ty * t + py);
                        let direct = art::lighting::lit_pixel(sun.strength, wx, wy) && light::shadow_at(&sun, t, wx, wy, height);
                        let near = (ty - 3..=ty + 3).any(|y| (tx - 3..=tx + 3).any(|x| height(x, y) > 0));
                        assert_eq!(mask.contains(&((py * t + px) as u16)), direct && near, "minute {minute} pixel {wx},{wy}");
                        dark += usize::from(direct && near);
                    }
                }
            }
        }
        assert!(dark > 0, "minute {minute}: some shadow in the sample");
    }
}

#[test]
fn the_live_fence_uses_the_shared_rule() {
    // Every neighbourhood of a fence: a fence in the middle, each of the 16 patterns of its sides.
    let mut map = world::Map::new(3, Tile::Grass);
    for m in joint::MASKS {
        map.set(Pos::new(1, 1), Tile::Fence);
        for (dx, dy, bit) in joint::SIDES {
            map.set(Pos::new(1 + dx, 1 + dy), if m & bit != 0 { Tile::Fence } else { Tile::Grass });
        }
        assert_eq!(fence_mask(&map, 1, 1), m, "mask {m}");
        assert_eq!(Joint::of(fence_mask(&map, 1, 1)), Joint::of(m), "shape of mask {m}");
    }
    // An open gate and a shut gate both join the fence. Grass breaks the line.
    for (base, gate, base_mask, gate_mask) in [
        (Pos::new(0, 1), Pos::new(2, 1), joint::WEST, joint::EAST),
        (Pos::new(1, 0), Pos::new(1, 2), joint::NORTH, joint::SOUTH),
        (Pos::new(1, 0), Pos::new(2, 1), joint::NORTH, joint::EAST),
    ] {
        let mut gate_line = world::Map::new(3, Tile::Grass);
        gate_line.set(Pos::new(1, 1), Tile::Fence);
        gate_line.set(base, Tile::Fence);
        for (tile, expected) in [(Tile::Gate, base_mask | gate_mask), (Tile::GateOpen, base_mask | gate_mask), (Tile::Grass, base_mask)] {
            gate_line.set(gate, tile);
            assert_eq!(fence_mask(&gate_line, 1, 1), expected, "{gate:?} {tile:?}");
        }
    }

    // A generated town exercises a mixture of fences, gates and gaps.
    let params = world::Params { seed: 1, size: 44, people: 16, scenario: world::Scenario::Town };
    let g = Game::start(&params, 32, crate::journal::Journal::off());
    let map = &g.sim.world().map;
    let mut shapes = std::collections::BTreeSet::new();
    for y in 0..map.size() {
        for x in 0..map.size() {
            let p = Pos::new(x, y);
            if map.get(p) != Tile::Fence {
                continue;
            }
            let mask = fence_mask(map, x, y);
            let expected = joint::mask_at(map, p, |t| matches!(t, Tile::Fence | Tile::Gate | Tile::GateOpen));
            assert_eq!(mask, expected, "fence at {x},{y}");
            shapes.insert(mask);
        }
    }
    assert!(shapes.len() >= 4, "the sample town shows {} fence masks", shapes.len());
}

#[test]
fn a_sign_grows_holds_and_shrinks_away() {
    let up: Vec<i32> = (0..POP).map(|t| sign_size(t, 0)).collect();
    assert!(up[0] <= 3 && up[..8].windows(2).all(|w| w[0] <= w[1]) && up[7] == 9, "{up:?}");
    for phase in [0, 11, 40] {
        assert!((POP..400).all(|t| (8..=9).contains(&sign_size(t, phase))));
    }
    let down: Vec<i32> = (0..GONE).map(sign_fade).collect();
    assert!(down.windows(2).all(|w| w[0] >= w[1]) && down[0] < 8 && down[GONE as usize - 1] == 0, "{down:?}");
}

#[test]
fn the_timer_of_a_sign_follows_it_in_and_out() {
    let who = 900;
    // Already there when first seen: full size at once.
    assert!(matches!(track(who, 2, 5000), Some((2, 8..=9))));
    // It goes: shrinking, then nothing.
    assert!(matches!(track(who, 0, 5001), Some((2, e)) if e < 8));
    assert_eq!(track(who, 0, 5001 + GONE), None);
    // A new one grows from small.
    assert!(matches!(track(who, 3, 5100), Some((3, e)) if e <= 3));
    assert!(matches!(track(who, 3, 5100 + POP + 2), Some((3, 8..=9))));
}

#[test]
fn a_sign_seen_in_the_first_frames_is_full_size() {
    assert!(matches!(track(901, 1, 0), Some((1, 8..=9))));
    assert!(matches!(track(902, 1, 40), Some((1, 8..=9))));
}

#[test]
fn walkers_cycle_through_four_frames() {
    assert_eq!((0..4).map(|a| stride(a * 6, 0)).collect::<Vec<_>>(), [1, 2, 3, 4]);
    assert_ne!(stride(0, 0), stride(0, 1), "people are out of step by id");
}

/// Writes the signs growing and going to `target-A/shots/signs.ppm` to look at.
#[test]
#[ignore]
fn write_the_strip_of_signs() {
    let mut fr = Frame::new(640, 480);
    pal::apply(&pal::PALETTES[0], &mut fr);
    let mut c = Canvas::new(&mut fr);
    c.clear(pal::GRASS);
    let sizes: Vec<i32> = (0..POP).map(|t| sign_size(t, 0)).chain([8, 9, 8, 9]).chain((0..GONE).map(sign_fade)).collect();
    for (i, e) in sizes.iter().enumerate() {
        let mark = mark(Expression::Worried).unwrap();
        sign_box(&mut c, 20 + i as i32 * 36, 60, 2, mark, pal::INK, pal::INK, *e);
    }
    let mut out = b"P6\n640 480\n255\n".to_vec();
    for &p in fr.pixels.iter() {
        let rgb = fr.palette[p as usize];
        out.extend([rgb.r, rgb.g, rgb.b]);
    }
    std::fs::write("../../target-A/shots/signs.ppm", out).unwrap();
}

fn street() -> Game {
    let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
    g.sim.advance(6 * 3600);
    g
}

#[test]
fn zoom_reuses_and_clears_the_scratch_frame() {
    let mut g = street();
    g.zoom = 2;
    g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
    let mut display = platform::Frame::new(960, 540);
    frame(&mut display, &mut g);
    let first = display.pixels.clone();
    let scratch = g.zoom_frame.as_mut().unwrap();
    let allocation = scratch.pixels.as_ptr();
    scratch.pixels.fill(255);
    frame(&mut display, &mut g);
    assert_eq!(g.zoom_frame.as_ref().unwrap().pixels.as_ptr(), allocation);
    assert_eq!(display.pixels, first);
}

#[test]
fn zoom_preserves_pixels_and_hits_when_the_frame_is_resized() {
    let mut g = street();
    let expected = (g.x, g.y);
    let target = g.hit(expected.0, expected.1);
    for (width, height) in [(640, 360), (960, 540), (640, 480)] {
        g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, width, height).unwrap();
        let world = g.screen.world;
        for zoom in 1..=ZOOM_MAX {
            g.zoom = zoom;
            let (camera_x, camera_y) = g.camera();
            let origin = (expected.0 - camera_x, expected.1 - camera_y);
            let pointer = platform::Mouse {
                x: world.x + (origin.0 - world.x + 1) * zoom - 1,
                y: world.y + (origin.1 - world.y + 1) * zoom - 1,
                over: true,
                ..Default::default()
            };
            let mouse = g.zoomed_mouse(pointer);
            assert_eq!((mouse.x, mouse.y), origin, "{width}x{height}, {zoom}x");
            let actual = g.to_world(mouse.x, mouse.y);
            assert_eq!(actual, Some(expected));
            assert_eq!(actual.map(|(x, y)| g.hit(x, y)), Some(target));

            let mut display = Frame::new(width as usize, height as usize);
            frame(&mut display, &mut g);
            if zoom == 1 {
                continue;
            }
            let scratch = g.zoom_frame.as_mut().unwrap();
            assert_eq!(scratch.size(), display.size());
            let backing = scratch.pixels.as_ptr();
            scratch.pixels.fill(255);
            let mut reused = Frame::new(width as usize, height as usize);
            frame(&mut reused, &mut g);
            assert_eq!(g.zoom_frame.as_ref().unwrap().pixels.as_ptr(), backing);
            g.zoom_frame = None;
            let mut fresh = Frame::new(width as usize, height as usize);
            frame(&mut fresh, &mut g);
            assert_eq!(reused.pixels, fresh.pixels, "{width}x{height}, {zoom}x");
            let mouse = g.zoomed_mouse(pointer);
            assert_eq!(g.to_world(mouse.x, mouse.y), Some(expected));
        }
    }
}

#[test]
fn zoom_is_whole_steps() {
    let mut g = street();
    assert_eq!(g.zoom, 1);
    let mut seen = vec![g.zoom];
    for _ in 0..5 {
        g.zoom_by(1);
        seen.push(g.zoom);
    }
    for _ in 0..5 {
        g.zoom_by(-1);
        seen.push(g.zoom);
    }
    assert_eq!(seen, [1, 2, 3, 3, 3, 3, 2, 1, 1, 1, 1]);
    g.zoom_by(1);
    assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("Zoom 2x"));
    // The view always holds a whole share of the world, and a frame pixel is `zoom` square pixels.
    for z in 1..=ZOOM_MAX {
        g.zoom = z;
        let (v, w) = (g.view(), g.screen.world);
        assert!(v.w * z >= w.w && (v.w - 1) * z < w.w && v.h * z >= w.h && (v.h - 1) * z < w.h, "zoom {z}");
    }
    // The pointer over the world is read in the zoomed view, never at a fraction.
    g.zoom = 2;
    let w = g.screen.world;
    let m = g.zoomed_mouse(platform::Mouse { x: w.x + 101, y: w.y + 51, over: true, ..Default::default() });
    assert_eq!((m.x, m.y), (w.x + 50, w.y + 25));
}

#[test]
fn camera_never_overshoots() {
    let mut cam = Cam::default();
    let (t, room) = (32, (200, 120));
    let max = t * CAM_STEP / 16;
    let mut at = (1000, 1000);
    cam.follow(at, t, room, false);
    let mut centre = |cam: &Cam, at: (i32, i32)| (at.0 + cam.off.0, at.1 + cam.off.1);
    let mut last = centre(&cam, at);
    // Walk right and then down, fast and slow, stop, walk back.
    let legs = [((2, 0), 90), ((0, 4), 40), ((0, 0), 60), ((-2, 0), 70), ((0, 0), 80)];
    for (step, frames) in legs {
        for i in 0..frames as u32 {
            at = (at.0 + step.0, at.1 + step.1);
            let before = cam.off;
            cam.follow(at, t, room, false);
            let now = centre(&cam, at);
            assert!((now.0 - last.0).abs() <= max && (now.1 - last.1).abs() <= max, "moved too far at {step:?} {i}");
            assert!(cam.off.0.abs() <= room.0 && cam.off.1.abs() <= room.1);
            // Standing still, the offset goes straight to its goal and never crosses it.
            if step == (0, 0) && i >= LEAD_HOLD {
                assert!(cam.off.0.abs() <= before.0.abs() && cam.off.1.abs() <= before.1.abs(), "backed off {before:?} -> {:?}", cam.off);
                assert!(cam.off.0 * before.0 >= 0 && cam.off.1 * before.1 >= 0, "crossed zero {before:?} -> {:?}", cam.off);
            }
            last = now;
        }
    }
    let _ = &mut centre;
    assert_eq!(cam.off, (0, 0), "settled on the player");
}

#[test]
fn camera_leads_the_walk_and_settles() {
    let mut cam = Cam::default();
    let (t, room) = (32, (200, 120));
    let mut at = (500, 500);
    cam.follow(at, t, room, false);
    assert_eq!(cam.off, (0, 0));
    for _ in 0..60 {
        at.0 += 2;
        cam.follow(at, t, room, false);
    }
    assert!(cam.off.0 > t, "led only {} px walking right", cam.off.0);
    assert_eq!(cam.off.1, 0);
    for _ in 0..200 {
        cam.follow(at, t, room, false);
    }
    assert_eq!(cam.off, (0, 0));
    // The same walk twice gives the same camera, and a door jump takes it with the player.
    let again = |n: i32| {
        let mut c = Cam::default();
        let mut a = (0, 0);
        for _ in 0..n {
            a.1 -= 3;
            c.follow(a, t, room, false);
        }
        c.off
    };
    assert_eq!(again(30), again(30));
    assert!(again(30).1 < -t);
    cam.follow((at.0 + 900, at.1), t, room, false);
    assert_eq!(cam.off, (0, 0));
}

#[test]
fn wider_screen_shows_more_tiles_not_stretched() {
    let count = |w: i32, h: i32| {
        let mut g = street();
        g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
        let v = g.view();
        // Whole and partial tiles across and down; a tile is `g.tile` pixels square at every shape.
        ((v.w + g.tile - 1) / g.tile, (v.h + g.tile - 1) / g.tile, g.tile)
    };
    let (a, b, c) = (count(960, 540), count(960, 600), count(1260, 540));
    let wide = count(2520, 1080);
    // 16:10 at the same width is taller; 21:9 is wider than 16:9; the tile never changes.
    assert_eq!((a.2, b.2, c.2, wide.2), (32, 32, 32, 32));
    assert!(b.1 > a.1 && b.0 == a.0, "16:10 shows more rows: {a:?} {b:?}");
    assert!(c.0 > a.0 && c.1 == a.1, "21:9 shows more columns: {a:?} {c:?}");
    assert!(wide.0 > a.0 && wide.1 > a.1, "{a:?} {wide:?}");
    // Zoomed by 2, a screen of the same shape shows half the tiles across, never a fraction of a pixel.
    let mut g = street();
    g.zoom = 2;
    g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
    assert_eq!(g.view().w, g.screen.world.w / 2);
}

/// Advances the town to a game hour of the day, however far that is ahead.
fn clock_at(g: &mut Game, hour: u64) {
    let now = g.sim.now().0 % kernel::GameTime::DAY;
    let want = hour * kernel::GameTime::HOUR;
    g.sim.advance(((want + kernel::GameTime::DAY - now) % kernel::GameTime::DAY) as u32);
}

#[test]
fn a_window_glows_when_its_people_are_home_at_night() {
    let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
    let mut seen = 0;
    for hour in [19, 20, 21, 22] {
        clock_at(&mut g, hour);
        let lit = lit_places(&g);
        for b in g.sim.bodies() {
            let Some(place) = b.inside else { continue };
            let p = g.sim.world().place(place);
            if !p.indoor || b.activity == Activity::Sleep {
                continue;
            }
            seen += 1;
            assert!(lit.iter().any(|q| q.id == p.id), "{} awake at {hour}:00 and not lit", p.name);
        }
    }
    assert!(seen > 0, "nobody awake indoors at night on seed 1");
    // Asleep: a house whose only people are asleep is dark at 2 o'clock.
    clock_at(&mut g, 2);
    let lit = lit_places(&g);
    let mut asleep_alone = 0;
    for p in g.sim.world().places.iter().filter(|p| p.indoor && !g.public_open(p.id)) {
        let inside: Vec<_> = g.sim.bodies().iter().filter(|b| b.inside == Some(p.id)).collect();
        if !inside.is_empty() && inside.iter().all(|b| b.activity == Activity::Sleep) {
            asleep_alone += 1;
            assert!(!lit.iter().any(|q| q.id == p.id), "{} asleep at 2:00 and lit", p.name);
        }
    }
    assert!(asleep_alone > 0, "nobody asleep indoors at 2:00 on seed 1");
}

#[test]
fn the_inn_glows_while_open() {
    let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
    let inn = g.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("an inn").id;
    let name = g.sim.world().place(inn).name.clone();
    let shown = |g: &Game| lit_places(g).iter().any(|q| q.id == inn);
    clock_at(&mut g, 19);
    assert!(g.public_open(inn) && shown(&g), "open at 19:00 and not lit");
    clock_at(&mut g, 23);
    assert!(!g.public_open(inn), "shut at 23:00");
    let awake_inside = g.sim.bodies().iter().any(|b| b.inside == Some(inn) && b.activity != Activity::Sleep);
    assert_eq!(shown(&g), awake_inside, "{name} shut at 23:00 lit by the hours");
}
