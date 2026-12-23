//! A sheet of portraits as the game shows them: `portraits <out.ppm> [first-seed]`, each pixel three times its size.
//! Rows: the card (42x60), the You page (48 and 72 square), the chat's face, the five moods, and things in hand.
use art::people::{Held, Mood, Person};
use faces::{portrait, Shot};
use present::palette::PALETTES;

const ZOOM: usize = 3;
const W: usize = 640;

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().expect("an output file");
    let first: u64 = args.next().map_or(1, |s| s.parse().expect("a seed"));
    let mut sheet = Sheet { px: Vec::new(), x: 4, y: 4, row: 0 };
    let start = std::time::Instant::now();
    let mut n = 0;
    for (shot, w, h, count) in [(Shot::Bust, 42, 60, 26), (Shot::Bust, 48, 48, 12), (Shot::Bust, 72, 72, 8), (Shot::Bust, 96, 96, 6), (Shot::Face, 10, 10, 26), (Shot::Face, 12, 12, 26), (Shot::Face, 14, 14, 26), (Shot::Face, 22, 22, 26)] {
        for seed in first..first + count {
            sheet.put(&portrait(&Person::from_seed(seed), seed, shot, w, h), w as usize);
            n += 1;
        }
        sheet.next();
    }
    for seed in [first, first + 1] {
        for mood in [Mood::Neutral, Mood::Smile, Mood::Frown, Mood::Surprise, Mood::Wary] {
            sheet.put(&portrait(&Person { mood, ..Person::from_seed(seed) }, seed, Shot::Bust, 48, 48), 48);
            n += 1;
        }
    }
    sheet.next();
    for held in [Held::Axe, Held::Spear, Held::Knife, Held::Bow, Held::Basket] {
        for (w, h) in [(42, 60), (72, 72)] {
            sheet.put(&portrait(&Person { held, ..Person::from_seed(first + 1) }, first + 1, Shot::Bust, w, h), w as usize);
            n += 1;
        }
    }
    sheet.next();
    println!("{n} portraits in {:.1?}", start.elapsed());
    let h = sheet.px.len() / W;
    let mut file = format!("P6\n{} {}\n255\n", W * ZOOM, h * ZOOM).into_bytes();
    for y in 0..h * ZOOM {
        for x in 0..W * ZOOM {
            let c = PALETTES[0].colors[sheet.px[y / ZOOM * W + x / ZOOM] as usize];
            file.extend([c.r, c.g, c.b]);
        }
    }
    std::fs::write(out, file).expect("the sheet is written");
}

struct Sheet {
    px: Vec<u8>,
    x: usize,
    y: usize,
    row: usize,
}

impl Sheet {
    fn put(&mut self, picture: &[u8], w: usize) {
        if self.x + w > W {
            self.next();
        }
        let h = picture.len() / w;
        self.px.resize(self.px.len().max((self.y + h + 4) * W), present::palette::PAPER);
        for (j, row) in picture.chunks(w).enumerate() {
            self.px[(self.y + j) * W + self.x..][..w].copy_from_slice(row);
        }
        self.x += w + 4;
        self.row = self.row.max(h);
    }

    fn next(&mut self) {
        (self.x, self.y, self.row) = (4, self.y + self.row + 4, 0);
    }
}
