//! A sheet of portraits as the game shows them: `portraits <out.ppm> [first-seed]`, each pixel three times its size.
//! Rows: the card (42x60), the You page (48 and 72 square), the chat's face, the five moods, things in hand, the motions,
//! and the figures of the street at tiles of 32 and 48: every action from four sides.
//! With a line of text as the third argument it writes the frames of that line instead, 96 pixels square, for a film.
use art::people::{Held, Mood, Person, ACTIONS};
use faces::{Mode, Moment, Motion, Mouth, Shot, Stance, HOLD};
use present::palette::PALETTES;

fn portrait(who: &Person, seed: u64, shot: Shot, w: i32, h: i32) -> Vec<u8> {
    faces::portrait(mode(), who, seed, shot, w, h, Motion::default())
}

/// `FACES_LOOK=solid` draws everything as solid heads.
fn mode() -> Mode {
    if std::env::var("FACES_LOOK").is_ok_and(|v| v == "solid") { Mode::Solid } else { Mode::Flat }
}

const ZOOM: usize = 3;
const W: usize = 640;

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().expect("an output file");
    let first: u64 = args.next().map_or(1, |s| s.parse().expect("a seed"));
    if let Some(line) = args.next() {
        return film(&out, first, &line);
    }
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
    for held in [Held::Spear, Held::Knife, Held::Bow] {
        for (w, h) in [(42, 60), (72, 72)] {
            sheet.put(&portrait(&Person { held, ..Person::from_seed(first + 1) }, first + 1, Shot::Bust, w, h), w as usize);
            n += 1;
        }
    }
    sheet.next();
    for m in [Motion::default(), Motion { lids: 1, ..Motion::default() }, Motion { lids: 2, ..Motion::default() }, Motion { gaze: -1, ..Motion::default() }, Motion { gaze: 1, ..Motion::default() }] {
        sheet.put(&faces::portrait(mode(), &Person::from_seed(first + 1), first + 1, Shot::Bust, 72, 72, m), 72);
    }
    for mouth in [Mouth::Shut, Mouth::Small, Mouth::Wide, Mouth::Open, Mouth::Round] {
        for seed in [first + 1, first + 13] {
            sheet.put(&faces::portrait(mode(), &Person::from_seed(seed), seed, Shot::Bust, 72, 72, Motion { mouth, nod: mouth == Mouth::Open, ..Motion::default() }), 72);
        }
    }
    sheet.next();
    for seed in [first + 1, first + 4, first + 7, first + 16] {
        for wrinkles in [0, 2] {
            sheet.put(&portrait(&Person { wrinkles, ..Person::from_seed(seed) }, seed, Shot::Bust, 72, 72), 72);
        }
    }
    sheet.next();
    for (k, action) in ACTIONS.into_iter().enumerate() {
        let seed = first + k as u64;
        for t in [32, 48] {
            for turn in [0, 2, 4, 6] {
                let stance = Stance { now: Moment { action, picture: turn.into() }, ..Stance::at(turn, action) };
                let cell = faces::figure(&Person::from_seed(seed), seed, &stance, t).cell;
                sheet.put(&cell.px, cell.w as usize);
                n += 1;
            }
        }
    }
    sheet.next();
    println!("{n} pictures in {:.1?}", start.elapsed());
    // What one new picture of a moving face costs, for a person already drawn.
    for (w, h) in [(42, 60), (72, 72), (96, 96)] {
        let mut times: Vec<_> = (0..60_u64)
            .map(|k| {
                let (seed, motion) = (first + k / 10, Motion { mouth: [Mouth::Open, Mouth::Round][k as usize % 2], ..Motion::default() });
                let start = std::time::Instant::now();
                faces::portrait(mode(), &Person::from_seed(seed), seed, Shot::Bust, w, h, motion);
                start.elapsed()
            })
            .collect();
        times.sort_unstable();
        println!("{w}x{h}: median {:.1?}, 95% {:.1?}, worst {:.1?}", times[30], times[56], times[59]);
    }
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

/// Raw RGB frames of six people, each saying the line in turn: 288 by 192 pixels, one frame each `HOLD` steps.
fn film(out: &str, first: u64, line: &str) {
    const SIDE: usize = 96;
    let mut file = Vec::new();
    let mut worst = std::time::Duration::ZERO;
    for beat in 0..6 * 24_u64 {
        let mut row = vec![0u8; SIDE * 3 * SIDE * 2];
        for k in 0..6_u64 {
            let seed = first + k;
            let since = (beat / 24 == k).then(|| (line, beat % 24 * HOLD));
            let start = std::time::Instant::now();
            let px = faces::portrait(mode(), &Person::from_seed(seed), seed, Shot::Bust, SIDE as i32, SIDE as i32, Motion::at(seed, beat * HOLD, since));
            worst = worst.max(start.elapsed());
            let (cx, cy) = (k as usize % 3 * SIDE, k as usize / 3 * SIDE);
            for (y, line) in px.chunks(SIDE).enumerate() {
                row[(cy + y) * SIDE * 3 + cx..][..SIDE].copy_from_slice(line);
            }
        }
        for p in row {
            let c = PALETTES[0].colors[p as usize];
            file.extend([c.r, c.g, c.b]);
        }
    }
    println!("{}x{} frames, the slowest portrait took {worst:.1?}", SIDE * 3, SIDE * 2);
    std::fs::write(out, file).expect("the film is written");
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
        for (k, &p) in picture.iter().enumerate().filter(|(_, &p)| p != art::CLEAR) {
            self.px[(self.y + k / w) * W + self.x + k % w] = p;
        }
        self.x += w + 4;
        self.row = self.row.max(h);
    }

    fn next(&mut self) {
        (self.x, self.y, self.row) = (4, self.y + self.row + 4, 0);
    }
}
