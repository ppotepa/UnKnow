//! The last step of a frame (decision 322): the world, drawn in the colours of its materials, times the light
//! of the frame (view/lightmap.rs), and everything else in the frame's own palette, into the full-colour
//! picture the window shows (`platform::Frame::rgb`).

use super::lightmap::LightMap;
use crate::game::Game;
use present::lighting::{albedo, lit, rgb32};
use present::palette as pal;

/// The world as lit: its rectangle on the frame, the indices it was drawn in, and their lit colours.
pub(crate) struct Lit {
    v: pane::Rect,
    base: Vec<u8>,
    rgb: Vec<u32>,
}

thread_local! {
    /// The lit colours of the last world dropped, filled again next frame rather than allocated.
    static SPARE_RGB: std::cell::RefCell<Vec<u32>> = Default::default();
}

impl Drop for Lit {
    fn drop(&mut self) {
        let rgb = std::mem::take(&mut self.rgb);
        SPARE_RGB.with(|s| *s.borrow_mut() = rgb);
    }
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
/// marks and bubbles over it), `map` its light. A glowing colour (a lit window, fire) keeps its own colour.
pub(crate) fn world(g: &Game, base: Vec<u8>, map: &LightMap) -> Lit {
    let albedo = colours(g);
    // Which indices glow, read once per index: the glow test is then a table lookup per pixel.
    let glow: [bool; 256] = std::array::from_fn(|i| pal::emissive(pal::base(i as u8)));
    let mut rgb = SPARE_RGB.with(|s| std::mem::take(&mut *s.borrow_mut()));
    rgb.clear();
    rgb.extend(base.iter().zip(&map.px).map(|(&i, &l)| {
        let c = albedo[usize::from(i)];
        if glow[usize::from(i)] { rgb32(c) } else { lit(c, l) }
    }));
    Lit { v: map.v, base, rgb }
}

/// The lit world drawn small and shown `z` times larger in `real`, the way `view::frame` copies its pixels.
pub(crate) fn scaled(small: Lit, real: pane::Rect, z: i32) -> Lit {
    let (mut base, mut rgb) = (Vec::with_capacity((real.w * real.h).max(0) as usize), Vec::new());
    rgb.reserve(base.capacity());
    for y in 0..real.h {
        for x in 0..real.w {
            let (sx, sy) = (real.x + x / z - small.v.x, real.y + y / z - small.v.y);
            let i = (sx >= 0 && sy >= 0 && sx < small.v.w && sy < small.v.h).then(|| (sy * small.v.w + sx) as usize);
            base.push(i.map_or(0, |i| small.base[i]));
            rgb.push(i.map_or(0, |i| small.rgb[i]));
        }
    }
    Lit { v: real, base, rgb }
}

/// The picture of the whole frame into `frame.rgb`: a world pixel still as the world left it takes its lit colour,
/// any other pixel (the side, the panels, the marks and bubbles over the world) the frame's palette. One pass over
/// the rows: the world rectangle's rows are split into the parts outside it, which take the palette, and the part
/// inside, where each pixel takes the palette unless it is still the world's.
pub(crate) fn finish(frame: &mut platform::Frame, lit: Option<&Lit>) {
    let (w, h) = (frame.w, frame.h);
    frame.rgb.resize(w * h, 0);
    let palette: [u32; 256] = std::array::from_fn(|i| rgb32(frame.palette[i]));
    // The world rectangle clipped to the frame, as columns and rows of the frame.
    let (x0, x1, y0, y1) = match lit {
        Some(l) => (
            l.v.x.clamp(0, w as i32) as usize,
            (l.v.x + l.v.w).clamp(0, w as i32) as usize,
            l.v.y.clamp(0, h as i32) as usize,
            (l.v.y + l.v.h).clamp(0, h as i32) as usize,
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
                let start = (y as i32 - l.v.y) as usize * l.v.w as usize + (x0 as i32 - l.v.x) as usize;
                let n = x1 - x0;
                let (base, lit_row) = (&l.base[start..start + n], &l.rgb[start..start + n]);
                let inside = dst[x0..x1].iter_mut().zip(&src[x0..x1]).zip(base).zip(lit_row);
                for (((d, &p), &b), &c) in inside {
                    *d = if p == b { c } else { palette[usize::from(p)] };
                }
            }
            _ => dst.iter_mut().zip(src).for_each(|(d, &p)| *d = palette[usize::from(p)]),
        }
    }
}
