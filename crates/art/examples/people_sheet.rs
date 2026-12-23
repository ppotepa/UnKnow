//! Writes a sheet of 32 people as a PNG: each person's figure (native size 48) beside its portrait
//! (96 pixels square), people made from seeds 1 to 32, scaled twice. Prints how many figures and
//! how many portraits differ. Usage: people_sheet <out.png>.
//!
//! With a feature, a sheet of each of its values in a row, enlarged 6 times, a row for each of the
//! four facings: people_sheet <out.png> <cut|gear|facial|garment|trade|mark|sleep|hurt> <size> [hair colour].

use art::people::{self, Healing, Hurt, HurtKind, HurtPart, Accessory, BodyWear, Cut, Dirt, FacialHair, Facing, Garment, Gear, Held, Marks, Outfit, Person};
use art::scene::put;
use platform::Frame;
use present::{palette, Canvas};
use std::collections::HashSet;

const SIZE: i32 = 48;
const COLS: i32 = 8;
const PEOPLE: i32 = 32;
const SCALE: usize = 2;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "people-sheet.png".to_string());
    if let Some(feature) = std::env::args().nth(2) {
        let size = std::env::args().nth(3).and_then(|a| a.parse().ok()).unwrap_or(48);
        let hair = std::env::args().nth(4).and_then(|a| a.parse().ok()).unwrap_or(2);
        feature_sheet(&path, &feature, size, hair);
        return;
    }
    let (fw, fh) = people::figure_size(SIZE);
    let (pw, ph) = (2 * SIZE, 2 * SIZE);
    let cell_w = fw + pw + 12;
    let cell_h = ph.max(fh) + 16;
    let (w, h) = (COLS * cell_w + 8, (PEOPLE / COLS) * cell_h + 8);
    let mut frame = Frame::new(w as usize, h as usize);
    palette::apply(&palette::PALETTES[0], &mut frame);
    let mut figures = HashSet::new();
    let mut portraits = HashSet::new();
    {
        let mut c = Canvas::new(&mut frame);
        c.clear(palette::GRASS);
        for i in 0..PEOPLE {
            let seed = i as u64 + 1;
            let who = Person::from_seed(seed);
            let fig = people::figure(&who, Facing::Down, 0, seed, SIZE);
            let por = people::portrait(&who, seed, 2 * SIZE);
            figures.insert(fig.px.clone());
            portraits.insert(por.px.clone());
            let (x, y) = (4 + (i % COLS) * cell_w, 4 + (i / COLS) * cell_h);
            put(&mut c, &fig, x, y + ph.max(fh) - fh);
            put(&mut c, &por, x + fw + 4, y);
            c.text(x, y + ph.max(fh) + 4, &format!("seed {seed}"), palette::INK, 1);
        }
    }
    println!("32 people: {} different figures, {} different portraits", figures.len(), portraits.len());
    write(&path, &frame, SCALE);
}

fn write(path: &str, frame: &Frame, scale: usize) {
    let rgb = rgb_scaled(frame, scale);
    let png = art::png::encode_rgb((frame.w * scale) as u32, (frame.h * scale) as u32, &rgb);
    std::fs::write(path, png).expect("write the sheet");
    println!("wrote {path}");
}

/// The values of one feature, each as a change of one plain adult.
fn values(feature: &str, hair: u8) -> Vec<(String, Person)> {
    let base = Person { skin: 1, hair, cloth: 5, head_color: 0, held: Held::Nothing, body: BodyWear::Nothing, accessory: Accessory::Nothing, outfit: Outfit::Plain, ..Person::from_seed(3) };
    let mut base = base.with_cut(Cut::Crop).with_gear(Gear::None).with_garment(Garment::Shirt).with_facial(FacialHair::None);
    (base.age, base.build, base.marks, base.posture, base.pattern, base.freckles) = (people::Age::Adult, people::Build::Average, Marks::default(), people::Posture::Straight, people::Pattern::Plain, false);
    use Cut as C;
    match feature {
        "cut" => [C::Buzz, C::Crop, C::SidePart, C::Tousled, C::CloseCurls, C::Curls, C::Bowl, C::ShavedSides, C::Long, C::Waves, C::Ringlets, C::CentrePart, C::HalfUp, C::Bob, C::Ponytail, C::HighTail, C::Braid, C::TwinBraids, C::Crown, C::LowBun, C::Bun, C::Receding, C::Tonsure, C::Forelock, C::Shaved]
            .iter()
            .map(|&c| (format!("{c:?}"), base.with_cut(c)))
            .collect(),
        "gear" => [Gear::None, Gear::Coif, Gear::Kerchief, Gear::Headscarf, Gear::Hood, Gear::FeltCap, Gear::Beret, Gear::Brimmed, Gear::Straw, Gear::Helmet]
            .iter()
            .map(|&g| (format!("{g:?}"), base.with_cut(Cut::Long).with_gear(g)))
            .collect(),
        "facial" => {
            use FacialHair as F;
            [F::None, F::Stubble, F::Beard, F::Moustache, F::LongMoustache, F::Sideburns, F::Goatee, F::Trimmed, F::LongBeard, F::BraidedBeard].iter().map(|&f| (format!("{f:?}"), base.with_facial(f))).collect()
        }
        "garment" => [Garment::Shirt, Garment::Tunic, Garment::LacedShirt, Garment::Kaftan, Garment::Gown, Garment::Robe, Garment::FurCoat].iter().map(|&g| (format!("{g:?}"), base.with_garment(g))).collect(),
        "trade" => vec![
            ("plain".into(), base),
            ("waistcoat".into(), Person { outfit: Outfit::Waistcoat, ..base }),
            ("apron".into(), Person { outfit: Outfit::Apron, ..base }),
            ("leather".into(), Person { outfit: Outfit::LeatherApron, ..base }),
            ("tabard".into(), Person { outfit: Outfit::Tabard, ..base }),
            ("smock".into(), Person { outfit: Outfit::Smock, ..base }),
            ("tape".into(), Person { accessory: Accessory::Tape, ..base }),
            ("chain".into(), Person { accessory: Accessory::Chain, ..base }),
            ("scarf".into(), Person { accessory: Accessory::Scarf, ..base }),
        ],
        "sleep" => {
            let lies = Person { action: people::Action::Sleep, ..base };
            vec![("long".into(), lies.with_cut(Cut::Long)), ("braid".into(), lies.with_cut(Cut::Braid)), ("bun".into(), lies.with_cut(Cut::Bun)), ("hood".into(), lies.with_gear(Gear::Hood)), ("straw".into(), lies.with_gear(Gear::Straw)), ("beard".into(), lies.with_facial(FacialHair::LongBeard)), ("hurt".into(), Person { marks: Marks { bandage: 3, ..Marks::default() }, ..lies })]
        }
        "hurt" => {
            let with = |part, healing| {
                let mut marks = Marks::default();
                marks.hurts[0] = Hurt { kind: HurtKind::Cut, part, right: true, depth: 3, healing };
                Person { marks, action: people::Action::Idle, ..base }
            };
            let mut out = vec![("none".to_string(), Person { action: people::Action::Idle, ..base })];
            for part in [HurtPart::Brow, HurtPart::Cheek, HurtPart::Jaw, HurtPart::Arm, HurtPart::Body, HurtPart::Leg] {
                for healing in [Healing::Fresh, Healing::Dressed] {
                    out.push((format!("{part:?}{}", &format!("{healing:?}")[..1]), with(part, healing)));
                }
            }
            out
        }
        "mark" => {
            let m = Marks::default();
            let mut out = vec![("none".to_string(), base)];
            let marks = [("bandage", Marks { bandage: 3, ..m }), ("scar", Marks { scar: 3, ..m }), ("bruise", Marks { bruise: 3, ..m }), ("soot", Marks { dirt: 3, ..m }), ("flour", Marks { dirt: 3, dirt_kind: Dirt::Flour, ..m }), ("pallor", Marks { pallor: 3, ..m }), ("flush", Marks { flush: 3, ..m })];
            out.extend(marks.iter().map(|&(n, marks)| (n.to_string(), Person { marks, ..base })));
            out
        }
        _ => panic!("unknown feature {feature}"),
    }
}

fn feature_sheet(path: &str, feature: &str, size: i32, hair: u8) {
    let all = values(feature, hair);
    let (fw, fh) = people::figure_size(size);
    let cols = all.len().min(13) as i32;
    let bands = (all.len() as i32 + cols - 1) / cols;
    let (cw, band) = (fw.max(44) + 2, 4 * fh + 10);
    let mut frame = Frame::new((cols * cw + 2) as usize, (bands * band) as usize);
    palette::apply(&palette::PALETTES[0], &mut frame);
    {
        let mut c = Canvas::new(&mut frame);
        c.clear(palette::PATH);
        for (i, (name, who)) in all.iter().enumerate() {
            let (x, y) = (2 + (i as i32 % cols) * cw, (i as i32 / cols) * band);
            c.text(x, y + 1, &name[..name.len().min(7)], palette::INK, 1);
            for (k, facing) in [Facing::Down, Facing::Left, Facing::Right, Facing::Up].into_iter().enumerate() {
                put(&mut c, &people::figure(who, facing, 0, 3, size), x + (cw - fw) / 2, y + 9 + k as i32 * fh);
            }
        }
    }
    write(path, &frame, 6);
}

/// The frame as RGB bytes, each pixel repeated `scale` times in both directions.
fn rgb_scaled(frame: &Frame, scale: usize) -> Vec<u8> {
    let (w, h) = (frame.w * scale, frame.h * scale);
    let mut out = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        for x in 0..w {
            let c = frame.palette[frame.pixels[(y / scale) * frame.w + x / scale] as usize];
            out.extend_from_slice(&[c.r, c.g, c.b]);
        }
    }
    out
}
