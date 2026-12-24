//! The world out of doors in a frame: what stands in it put into the depth list, the shadows of all of it,
//! the ground and the flat tiles, the water. Moved out of `view::game_lit` (domain 2, wave 0).

use super::layers::tile_here;
use super::lighting::{in_footprint, lit_places};
use super::{fence_mask, lights::Lights, scene, shadows, tall, Layer, What};
use crate::game::Game;
use kernel::draw;
use kernel::rng::stream;
use present::canvas::Canvas;
use present::tiles;
use world::{Pos, Tile};

/// Puts the post, the beasts, the pictures and the standing tiles of the view into `list`, draws the ground,
/// the flat tiles and what moves on the water, and gives the shadows of the list (view/shadows.rs).
#[allow(clippy::too_many_arguments)]
pub(super) fn outdoor(
    c: &mut Canvas,
    g: &Game,
    v: pane::Rect,
    (cam_x, cam_y): (i32, i32),
    (first_x, first_y): (i32, i32),
    (nx, ny): (i32, i32),
    local: &Lights,
    list: &mut Vec<Layer>,
) -> shadows::Shadows {
    let t = g.tile;
    let world = g.sim.world();
    let lit = lit_places(g);
    let post = (g.board.at.x * t, g.board.at.y * t);
    list.push(Layer { base: post.1 + t, rank: 2, x: post.0, what: What::Post });
    for (i, b) in g.beasts.iter().enumerate() {
        let pose = crate::beasts::pose_of(g, i);
        if !b.alive && pose != crate::beasts::BeastPose::Dead {
            continue;
        }
        let what = What::Beast(b.beast, pose, g.anim + 31 * i as u64, crate::beasts::seed_of(g, i));
        let (kx, ky) = crate::combat::knock(g, i);
        // A beast's layer stands at the middle of its tile, where its shadow starts.
        list.push(Layer { base: b.at.y * t + t + ky, rank: 2, x: b.at.x * t + t / 2 + kx, what });
    }
    // Buildings, trees, yard props and lamps are pictures of their own, always in the depth order (decision 342).
    let burning: Vec<(i32, i32)> = local.lamps().iter().map(|l| (l.x, l.y)).collect();
    list.extend(scene::sprites(g, (first_x, first_y), (nx, ny), &burning));
    // The standing tiles (rocks, fences, gates, the well, stalls) stand in the list too, all of them: each is
    // drawn once, in its depth, and casts its shadow.
    let masks: Vec<(u32, u8)> = (first_y..first_y + ny)
        .flat_map(|ty| (first_x..first_x + nx).map(move |tx| (tx, ty)))
        .map(|(tx, ty)| {
            let variant = draw(world.params.seed, stream::TERRAIN, tx as i64 as u64, ty as i64 as u64, 0) as u32;
            let here = world.map.get(Pos::new(tx, ty));
            let mask = match here {
                Tile::Fence | Tile::Gate | Tile::GateOpen => fence_mask(&world.map, tx, ty),
                Tile::Wall if lit.iter().any(|p| in_footprint(p, tx, ty)) => tiles::LIT,
                _ => 0,
            };
            (variant, mask)
        })
        .collect();
    let tile_of = |tx: i32, ty: i32| masks[((ty - first_y) * nx + (tx - first_x)) as usize];
    for ty in first_y..first_y + ny {
        for tx in first_x..first_x + nx {
            let here = world.map.get(Pos::new(tx, ty));
            if tall(here) > 0 && !scene::in_chunk(here) && !scene::drawn_by_sprite(g, tx, ty, here) {
                let (variant, mask) = tile_of(tx, ty);
                list.push(Layer { base: ty * t + t, rank: 0, x: tx * t, what: What::Tile(here, variant, mask, ty * t) });
            }
        }
    }
    // The shadows on the ground of all of it, by the sun, the moon and each lamp (view/shadows.rs).
    let sh = { let sc = super::sources::outdoor_scene(g, local); shadows::shadows(g, list, &sc, (cam_x + v.x, cam_y + v.y, v.w, v.h), shadows::outdoor_statics(g, &sc)) };
    // The ground in chunks drawn once (view/ground_cache.rs); only what moves or joins is drawn tile by tile.
    scene::ground(c, g, v, (cam_x, cam_y), (first_x, first_y), (nx, ny));
    for ty in first_y..first_y + ny {
        for tx in first_x..first_x + nx {
            let here = world.map.get(Pos::new(tx, ty));
            let (variant, mask) = tile_of(tx, ty);
            let at = (tx * t - cam_x, ty * t - cam_y);
            let by_sprite = scene::drawn_by_sprite(g, tx, ty, here);
            let standing = tall(here) > 0 && !scene::in_chunk(here) && !by_sprite;
            // Roads, water and bridges are part of the chunk's picture too.
            let held = scene::in_chunk(here) || matches!(here, Tile::Path | Tile::Water | Tile::Bridge);
            // A flat tile the chunks do not hold (an open gate) is drawn here.
            if !held && !by_sprite && !standing {
                tile_here(c, at.0, at.1, t, here, variant, g.anim, mask);
            }
        }
    }
    scene::water(c, g, v, (cam_x, cam_y), ((first_x, first_y), (nx, ny)), local.windows(), local.lamps());
    sh
}
