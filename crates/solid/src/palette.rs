//! Palettes (`palette.js`): what colours there are at all, and how a colour of the picture finds its own.
//!
//! Nearness is judged in OKLab: a change of hue costs more than one of lightness, so brown stays brown and grey does
//! not turn violet. `Mapper` looks colours up, `scene` makes a palette out of what is seen, `ready` holds the named ones.
use crate::math::{clamp, rgb};
use std::sync::Arc;

mod lab;
mod mapper;
mod ready;
mod scene;

use lab::{chroma, hue, lab_of, suits_skin};
pub use mapper::Mapper;
pub use ready::{Ready, READY};

/// Where the colours of a palette come from: `use` of the mock-up's setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteUse {
    /// `none`: all colours there are.
    None,
    /// `scene`: made from what is seen.
    Scene,
    /// `own`: a list of one's own.
    Own,
    /// A ready palette, by its key in `READY`.
    Ready(&'static str),
}
impl PaletteUse {
    /// The word in the style file.
    pub fn name(self) -> &'static str {
        match self {
            PaletteUse::None => "none",
            PaletteUse::Scene => "scene",
            PaletteUse::Own => "own",
            PaletteUse::Ready(key) => key,
        }
    }
    /// The use a word of the style file stands for.
    pub fn named(name: &str) -> Option<PaletteUse> {
        match name {
            "none" => Some(PaletteUse::None),
            "scene" => Some(PaletteUse::Scene),
            "own" => Some(PaletteUse::Own),
            _ => Ready::named(name).map(|r| PaletteUse::Ready(r.key)),
        }
    }
}

/// What can be set of a palette. The plain one (`freshPalette`) uses none.
#[derive(Clone, Debug, PartialEq)]
pub struct PaletteChoice {
    /// Where the colours come from.
    pub from: PaletteUse,
    /// How many colours are made from a scene, 2 to 256.
    pub count: f64,
    /// How freely two colours are mixed point by point, 0 to 1.
    pub mixing: f64,
    /// One's own colours, each `#rrggbb`.
    pub own: Vec<String>,
}
impl Default for PaletteChoice {
    fn default() -> PaletteChoice {
        PaletteChoice { from: PaletteUse::None, count: 64.0, mixing: 0.5, own: Vec::new() }
    }
}

/// What a palette is made from (`seenIn` of the mock-up's view); only `PaletteUse::Scene` reads it.
#[derive(Clone, Debug, Default)]
pub struct Seen {
    /// `pictures`: RGBA of points after the finish and before any palette, one list a layer and one of those who move;
    /// a point of opacity 0 is passed over.
    pub pictures: Vec<Vec<u8>>,
    /// `skins`: the colours of the skins of those who are seen, 0 to 255, each once.
    pub skins: Vec<[f64; 3]>,
    /// The skins are given in light and shade (`Close::skins`): the palette keeps of them what lies farthest apart,
    /// and makes no tones of its own between them. They are for people alone: the other colours are spread as if they
    /// were not there, and what stands still takes none of them (`Point`), or a wall of their hue would be speckled
    /// with them.
    pub lit: bool,
}

/// Whose point a colour is, for a palette that keeps colours for skin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    /// What stands still: where the skins are those of who is seen from near (`Seen::lit`) it gets none of their
    /// colours.
    Still,
    /// Skin: one of the colours kept for it.
    Skin,
    /// Of one who moves and no skin: any colour, those of skin too, as thin hair shows the skin under it.
    Body,
}

/// A palette at work. A copy shares what was looked up.
#[derive(Clone, Debug)]
pub struct Palette {
    /// The colours, in the order they were given or made.
    pub colours: Vec<[u8; 3]>,
    /// Which of them are kept for skin.
    pub skin: Vec<usize>,
    mapper: Arc<Mapper>,
}

impl Palette {
    /// The palette a setting asks for; `None` when it asks for none or for fewer than two colours of
    /// one's own (`makePalette`). A scene of one colour gives a palette of one.
    pub fn new(choice: &PaletteChoice, seen: &Seen) -> Option<Palette> {
        Palette::made(1, choice, seen)
    }
    /// The same palette, made on at most `threads` threads.
    pub fn made(threads: usize, choice: &PaletteChoice, seen: &Seen) -> Option<Palette> {
        let (colours, skin) = match choice.from {
            PaletteUse::None => return None,
            PaletteUse::Scene => scene::from_scene(threads, seen, clamp(choice.count.trunc(), 2.0, 256.0) as usize),
            PaletteUse::Own if choice.own.len() < 2 => return None,
            PaletteUse::Own => {
                let colours: Vec<[u8; 3]> = choice.own.iter().map(|c| hex(c)).collect();
                let skin = like_skin(&colours);
                (colours, if skin.len() < 3 { Vec::new() } else { skin })
            }
            PaletteUse::Ready(key) => {
                let ready = Ready::named(key)?;
                let (colours, mut skin) = (ready.colours(), ready.skin());
                if skin.is_empty() {
                    skin = like_skin(&colours);
                }
                (colours, skin)
            }
        };
        let alone = choice.from == PaletteUse::Scene && seen.lit;
        let mapper = Arc::new(Mapper::new(&colours, &skin, clamp(choice.mixing, 0.0, 1.0), alone));
        Some(Palette { colours, skin, mapper })
    }

    /// Changes the colour `c` (0 to 255 a part) of the point (`x`, `y`) into one of the palette's; `skin`: the point is
    /// skin and gets one of the colours kept for it. What was looked up is remembered.
    pub fn map(&self, c: &mut [f64; 3], x: usize, y: usize, skin: bool) {
        self.put(c, x, y, if skin { Point::Skin } else { Point::Still });
    }
    /// The same for a point of whom it may be.
    pub fn put(&self, c: &mut [f64; 3], x: usize, y: usize, point: Point) {
        self.mapper.map(c, x, y, point);
    }

    /// The colours as `#rrggbb` in a pleasant order: greys first, then round the wheel of hues from red, each group
    /// from dark to light; up to eight colours only from dark to light (`paletteStrip`).
    pub fn strip(&self) -> Vec<String> {
        let many = self.colours.len() > 8;
        let mut keyed: Vec<([f64; 2], [u8; 3])> = self
            .colours
            .iter()
            .map(|&c| {
                let l = lab_of(c);
                let group = if !many || chroma(l) < 0.028 { 0.0 } else { 1.0 + (((hue(l) - 5.0 + 360.0) % 360.0) / 45.0).trunc() };
                ([group, l[0]], c)
            })
            .collect();
        keyed.sort_by(|(a, _), (b, _)| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        keyed.iter().map(|(_, [r, g, b])| format!("#{r:02x}{g:02x}{b:02x}")).collect()
    }
}

fn hex(c: &str) -> [u8; 3] {
    rgb(c).map(|v| v as u8)
}
/// The places of the colours that could be skin.
fn like_skin(colours: &[[u8; 3]]) -> Vec<usize> {
    (0..colours.len()).filter(|&i| suits_skin(lab_of(colours[i]))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_palette_holds_the_skin_of_those_seen_in_light_and_shade() {
        // a wall of two greys, and one skin from deep shade to more than full light
        let picture: Vec<u8> = (0..4000).flat_map(|i| if i % 2 == 0 { [90, 96, 110, 255] } else { [150, 140, 120, 255] }).collect();
        let skin = [214.0_f64, 160.0, 128.0];
        let lights = [0.1, 0.22, 0.34, 0.46, 0.58, 0.7, 0.84, 1.0, 1.16];
        let skins: Vec<[f64; 3]> = lights.iter().map(|l| skin.map(|c| (c * l).min(255.0).round())).collect();
        let choice = PaletteChoice { from: PaletteUse::Scene, count: 64.0, ..PaletteChoice::default() };
        let kept = |p: &Palette| -> Vec<[u8; 3]> { p.skin.iter().map(|&i| p.colours[i]).collect() };
        let lit = Palette::new(&choice, &Seen { pictures: vec![picture.clone()], skins: skins.clone(), lit: true }).unwrap();
        // each of the nine has its place, from dark to pale, as it was given (a colour may come back one step off)
        let got = kept(&lit);
        assert_eq!(got.len(), 9, "{got:?}");
        for (c, s) in got.iter().zip(&skins) {
            assert!((0..3).all(|k| (f64::from(c[k]) - s[k]).abs() <= 1.0), "{c:?} for {s:?}");
        }
        let light = |c: [u8; 3]| lab::lab_of(c)[0];
        assert!(light(got[0]) < 0.45 && light(got[8]) > 0.8, "{} {}", light(got[0]), light(got[8]));
        // more of them than places: those that lie farthest apart stay, the darkest and the palest among them
        let few = Palette::new(&PaletteChoice { count: 24.0, ..choice.clone() }, &Seen { pictures: vec![picture.clone()], skins: skins.clone(), lit: true }).unwrap();
        let got = kept(&few);
        assert_eq!(got.len(), 4, "{got:?}");
        assert!(light(got[0]) < 0.25 && light(got[3]) > 0.8);
        // the plain colour of a skin gives the tones it gave: as many as the places, made between dark and pale
        let plain = Palette::new(&choice, &Seen { pictures: vec![picture], skins: vec![skin], lit: false }).unwrap();
        assert_eq!(kept(&plain).len(), 11);
    }

    #[test]
    fn skins_in_light_and_shade_are_kept_from_what_stands_still() {
        // walls from the hue of the skin to a cool grey and a green one, each from dim to bright, and the skin from deep
        // shade to more than full light
        let wall = |i: usize| {
            let (l, k) = (0.25 + 0.7 * (i % 50) as f64 / 50.0, i / 50 % 16);
            let (cool, green) = ((k % 4) as f64 / 3.0, (k / 4) as f64 / 3.0);
            [(210.0 - 110.0 * cool) * l, (150.0 + 60.0 * green) * l, (120.0 + 110.0 * cool) * l]
        };
        let picture: Vec<u8> = (0..4000).flat_map(|i| { let [r, g, b] = wall(i).map(|v| v as u8); [r, g, b, 255] }).collect();
        let skin = [214.0_f64, 160.0, 128.0];
        let lights = [0.1, 0.22, 0.34, 0.46, 0.58, 0.7, 0.84, 1.0, 1.16];
        let skins: Vec<[f64; 3]> = lights.iter().map(|l| skin.map(|c| (c * l).min(255.0).round())).collect();
        let choice = PaletteChoice { from: PaletteUse::Scene, count: 64.0, ..PaletteChoice::default() };
        let made = |lit: bool| Palette::new(&choice, &Seen { pictures: vec![picture.clone()], skins: if lit { skins.clone() } else { vec![skin] }, lit }).unwrap();
        let kept = |p: &Palette| -> Vec<[u8; 3]> { p.skin.iter().map(|&i| p.colours[i]).collect() };
        let shown = |p: &Palette, c: [f64; 3], at: usize, skin: bool| {
            let mut c = c;
            p.map(&mut c, at % 4, at / 4 % 4, skin);
            c.map(|v| v as u8)
        };
        let lit = made(true);
        let own = kept(&lit);
        assert_eq!(own.len(), 9);
        // what is no skin takes none of them, be it the wall or a point of the very colour of the skin; skin takes
        // nothing else
        for at in 0..200 {
            assert!(!own.contains(&shown(&lit, wall(at), at, false)), "the wall at {at}");
            assert!(own.contains(&shown(&lit, wall(at), at, true)), "skin of the wall's colour at {at}");
        }
        for (at, s) in skins.iter().enumerate() {
            assert!(!own.contains(&shown(&lit, *s, at, false)), "{s:?}");
            assert!(own.contains(&shown(&lit, *s, at, true)), "{s:?}");
            // who moves has them all: thin hair shows the skin under it in the skin's own colours
            let mut c = *s;
            lit.put(&mut c, at % 4, at / 4 % 4, Point::Body);
            assert!(own.contains(&c.map(|v| v as u8)), "{s:?} under hair");
        }
        // the walls have the places that are left, and are followed about as closely as with a palette whose tones of
        // skin are for all (the three parts of a colour added up, 0 to 255 each)
        assert_eq!(lit.colours.len(), 64);
        let off = |p: &Palette| (0..800).map(|at| { let (c, got) = (wall(at), shown(p, wall(at), at, false)); (0..3).map(|k| (c[k] - f64::from(got[k])).abs()).sum::<f64>() }).sum::<f64>() / 800.0;
        let plain = made(false);
        assert!(off(&lit) < off(&plain) * 1.15 + 1.0, "{} {}", off(&lit), off(&plain));
        // a plain skin is as it was: its tones are among the colours of all
        let tones = kept(&plain);
        assert!(tones.iter().any(|c| shown(&plain, c.map(f64::from), 0, false) == *c), "{tones:?}");
    }

    #[test]
    fn every_ready_palette_gives_only_its_colours() {
        for ready in READY {
            let choice = PaletteChoice { from: PaletteUse::Ready(ready.key), ..PaletteChoice::default() };
            let p = Palette::new(&choice, &Seen::default()).unwrap();
            for i in 0..600_usize {
                let mut c = [(i * 37 % 256) as f64, (i * 91 % 256) as f64, (i * 13 % 256) as f64];
                p.map(&mut c, i % 16, i / 16, i % 5 == 0);
                assert!(p.colours.contains(&c.map(|v| v as u8)), "{}", ready.key);
            }
            assert_eq!(p.strip().len(), p.colours.len());
        }
    }

    #[test]
    fn a_colour_of_the_palette_stays_itself() {
        let choice = PaletteChoice { from: PaletteUse::Ready("town32"), ..PaletteChoice::default() };
        let p = Palette::new(&choice, &Seen::default()).unwrap();
        for colour in p.colours.clone() {
            let mut c = colour.map(f64::from);
            p.map(&mut c, 1, 2, false);
            assert_eq!(c, colour.map(f64::from));
        }
    }

    #[test]
    fn too_few_colours_are_no_palette() {
        let choice = PaletteChoice { from: PaletteUse::Own, own: vec!["#a05030".into()], ..PaletteChoice::default() };
        assert!(Palette::new(&choice, &Seen::default()).is_none());
        assert!(Palette::new(&PaletteChoice::default(), &Seen::default()).is_none());
    }
}
