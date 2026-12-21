//! The last step of a frame (decision 322): the world, drawn in the colours of its materials, times the light
//! of the frame (view/lightmap.rs), and everything else in the frame's own palette, into the full-colour
//! picture the window shows (`platform::Frame::rgb`).

use super::lightmap::{LightMap, LEVEL, LIT};
use crate::game::Game;
use present::lighting::{albedo, lit as lit_colour, rgb32, Light};
use present::palette as pal;

/// The world as lit, kept until the frame is finished: the indices it was drawn in, the light's codes (`LightMap`),
/// the colour of each code and index (`table`: five codes of 256 indices; a glowing index keeps its own colour),
/// and the day colours of the indices, for the pixels a lamp reaches.
pub(crate) struct Lit {
    indices: Vec<u8>,
    map: LightMap,
    table: Vec<u32>,
    glow: [bool; 256],
    albedo: [platform::Rgb; 256],
}

thread_local! {
    /// The day colours of the world for the last sky and season.
    static ALBEDO: std::cell::RefCell<Option<((u8, u8), [platform::Rgb; 256])>> = const { std::cell::RefCell::new(None) };
}

/// The sky of the game's weather and the season's number, as the palette reads them.
pub(crate) fn sky_of(g: &Game) -> (pal::Sky, u8) {
    let sky = match g.sim.weather() {
        sim::weather::Weather::Clear => pal::Sky::Clear,
        sim::weather::Weather::Cloudy => pal::Sky::Cloudy,
        sim::weather::Weather::Rain => pal::Sky::Rain,
        sim::weather::Weather::Snow => pal::Sky::Snow,
        sim::weather::Weather::Fog => pal::Sky::Fog,
    };
    let season = match g.sim.now().season() {
        kernel::time::Season::Spring => 0,
        kernel::time::Season::Summer => 1,
        kernel::time::Season::Autumn => 2,
        kernel::time::Season::Winter => 3,
    };
    (sky, season)
}

fn colours(g: &Game) -> [platform::Rgb; 256] {
    let (sky, season) = sky_of(g);
    let key = (sky as u8, season);
    ALBEDO.with(|a| {
        let mut a = a.borrow_mut();
        match &*a {
            Some((k, c)) if *k == key => *c,
            _ => {
                let c = albedo(sky, season);
                *a = Some((key, c));
                c
            }
        }
    })
}

/// The world as lit: `base` are the indices of the world rectangle `map.v` once the world was drawn (before the
/// marks and bubbles over it). The colours of the codes are made here, once per frame; `finish` reads them.
pub(crate) fn world(g: &Game, base: Vec<u8>, map: LightMap) -> Lit {
    let albedo = colours(g);
    // Which indices glow (a lit window, fire): they keep their own colour under any light.
    let glow: [bool; 256] = std::array::from_fn(|i| pal::emissive(pal::base(i as u8)));
    let mut table = Vec::with_capacity(5 * 256);
    for level in map.level {
        for b in 0..256 {
            table.push(if glow[b] { rgb32(albedo[b]) } else { lit_colour(albedo[b], level) });
        }
    }
    Lit { indices: base, map, table, glow, albedo }
}

/// The lit world drawn small and shown `z` times larger in `real`, the way `view::frame` copies its pixels.
pub(crate) fn scaled(small: Lit, real: pane::Rect, z: i32) -> Lit {
    let sv = small.map.v;
    let n = (real.w * real.h).max(0) as usize;
    let lit = !small.map.lamp.is_empty();
    let (mut indices, mut code) = (Vec::with_capacity(n), Vec::with_capacity(n));
    let mut lamp = if lit { vec![Light::default(); n] } else { Vec::new() };
    for y in 0..real.h {
        for x in 0..real.w {
            let (sx, sy) = (real.x + x / z - sv.x, real.y + y / z - sv.y);
            let inside = sx >= 0 && sy >= 0 && sx < sv.w && sy < sv.h;
            let i = if inside { (sy * sv.w + sx) as usize } else { 0 };
            indices.push(if inside { small.indices[i] } else { 0 });
            code.push(if inside { small.map.code[i] } else { 0 });
            if lit {
                lamp[(y * real.w + x) as usize] = small.map.lamp_at(sx, sy);
            }
        }
    }
    let lamp_box = if lit { (0, 0, real.w, real.h) } else { (0, 0, 0, 0) };
    let map = LightMap { v: real, code, level: small.map.level, lamp, lamp_box };
    Lit { indices, map, table: small.table, glow: small.glow, albedo: small.albedo }
}

/// The picture of the whole frame into `frame.rgb`: a world pixel still as the world left it takes its lit colour,
/// any other pixel (the side, the panels, the marks and bubbles over the world) the frame's palette. One pass over
/// the rows: the parts of a row outside the world rectangle take the palette; inside it, a pixel the world left
/// takes its colour from the table of its code (a pixel a lamp reaches sums the lamp's light), the rest the palette.
pub(crate) fn finish(frame: &mut platform::Frame, lit: Option<&Lit>) {
    let (w, h) = (frame.w, frame.h);
    frame.rgb.resize(w * h, 0);
    let palette: [u32; 256] = std::array::from_fn(|i| rgb32(frame.palette[i]));
    // The world rectangle clipped to the frame, as columns and rows of the frame.
    let (x0, x1, y0, y1) = match lit {
        Some(l) => (
            l.map.v.x.clamp(0, w as i32) as usize,
            (l.map.v.x + l.map.v.w).clamp(0, w as i32) as usize,
            l.map.v.y.clamp(0, h as i32) as usize,
            (l.map.v.y + l.map.v.h).clamp(0, h as i32) as usize,
        ),
        None => (0, 0, 0, 0),
    };
    let platform::Frame { pixels, rgb, .. } = &mut *frame;
    for y in 0..h {
        let row = y * w..(y + 1) * w;
        let (src, dst) = (&pixels[row.clone()], &mut rgb[row]);
        match lit {
            Some(l) if (y0..y1).contains(&y) && x1 > x0 => {
                dst[..x0].iter_mut().zip(&src[..x0]).for_each(|(d, &p)| *d = palette[usize::from(p)]);
                dst[x1..].iter_mut().zip(&src[x1..]).for_each(|(d, &p)| *d = palette[usize::from(p)]);
                let v = l.map.v;
                let (ly, lx0) = ((y as i32 - v.y) as usize, (x0 as i32 - v.x) as usize);
                let start = ly * v.w as usize + lx0;
                let n = x1 - x0;
                let inside = dst[x0..x1].iter_mut().zip(&src[x0..x1]).zip(&l.indices[start..start + n]).zip(&l.map.code[start..start + n]);
                for (k, (((d, &p), &b), &c)) in inside.enumerate() {
                    *d = if p != b {
                        palette[usize::from(p)]
                    } else if c & LIT == 0 {
                        l.table[usize::from(c) * 256 + usize::from(b)]
                    } else {
                        let light = l.map.level[usize::from(c & LEVEL)].add(l.map.lamp_at((lx0 + k) as i32, ly as i32));
                        if l.glow[usize::from(b)] {
                            rgb32(l.albedo[usize::from(b)])
                        } else {
                            lit_colour(l.albedo[usize::from(b)], light)
                        }
                    };
                }
            }
            _ => dst.iter_mut().zip(src).for_each(|(d, &p)| *d = palette[usize::from(p)]),
        }
    }
}
