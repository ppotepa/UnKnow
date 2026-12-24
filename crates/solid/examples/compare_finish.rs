//! Compares the finish, the palettes, the styles and the looks with what the mock-up makes of the same input.
//!
//!   node spikes/world-2d5/fixtures-finish.mjs OUT
//!   cargo run -p solid --example compare_finish -- OUT
//!
//! Styles and palettes must be the same numbers within 1e-9; a picture is equal when no point differs by more than 1 of
//! 255 in any channel.
use solid::finish::{develop, Finish, Frame, Glow, SKIN};
use solid::fixtures::{read_json, Bin};
use solid::looks::{start, WORLD_LOOKS};
use solid::palette::{Palette, PaletteChoice, PaletteUse, Seen, READY};
use solid::styles::{self, palette_for, palette_val, style_for, style_from, style_val, wrong_styling, LayerKind, PaletteScope, Renderer, Set, Styling, ViewKind};
use solid::{Drawing, Edges, Style, Val};
use std::path::Path;

/// How many cases were compared and how many differ, and what is known of the points of pictures.
#[derive(Default)]
struct Count {
    cases: usize,
    differ: usize,
    pictures: usize,
    points: usize,
    other: usize,
    worst: u8,
}
impl Count {
    fn case(&mut self, name: &str, gap: Option<String>) {
        self.cases += 1;
        if let Some(gap) = gap {
            self.differ += 1;
            if self.differ <= 12 {
                println!("  {name}: {}", gap.chars().take(300).collect::<String>());
            }
        }
    }
    /// Two pictures; what differs too much is given back in words.
    fn picture(&mut self, got: &[u8], want: &[u8]) -> Option<String> {
        self.pictures += 1;
        if got.len() != want.len() {
            return Some(format!("{} bytes for {}", got.len(), want.len()));
        }
        let (mut far, mut worst) = (0, 0);
        for (a, b) in got.as_chunks::<4>().0.iter().zip(want.as_chunks::<4>().0) {
            let d = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
            self.points += 1;
            self.other += usize::from(d > 0);
            far += usize::from(d > 1);
            worst = worst.max(d);
        }
        self.worst = self.worst.max(worst);
        (far > 0).then(|| format!("{far} points differ by more than 1, by {worst} at most"))
    }
    fn report(&self, what: &str) {
        print!("  {what}: {} of {} cases equal", self.cases - self.differ, self.cases);
        if self.pictures > 0 {
            print!("; {} pictures, {} of {} points differ at all, by {} at most", self.pictures, self.other, self.points, self.worst);
        }
        println!();
    }
}

/// Where two values differ by more than 1e-9, or have other words or keys, or keys in another order.
fn gap(got: &Val, want: &Val) -> Option<String> {
    let inside = |at: String, a: &Val, b: &Val| gap(a, b).map(|g| format!("{at}{g}"));
    match (got, want) {
        (Val::Num(a), Val::Num(b)) if (a - b).abs() <= 1e-9 => None,
        (Val::List(a), Val::List(b)) if a.len() == b.len() => a.iter().zip(b).enumerate().find_map(|(n, (a, b))| inside(format!("[{n}] "), a, b)),
        (Val::Map(a), Val::Map(b)) if a.iter().map(|e| &e.0).eq(b.iter().map(|e| &e.0)) => a.iter().zip(b).find_map(|((k, a), (_, b))| inside(format!(".{k} "), a, b)),
        (a, b) if a == b => None,
        (a, b) => Some(format!("is {}, wanted {}", a.write(), b.write())),
    }
}
fn map(entries: impl IntoIterator<Item = (&'static str, Val)>) -> Val {
    Val::Map(entries.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}
fn list(parts: impl IntoIterator<Item = Val>) -> Val {
    Val::List(parts.into_iter().collect())
}
fn set_val(s: Set) -> Val {
    match s {
        Set::Number(n) => n.into(),
        Set::Draw(d) => d.name().into(),
        Set::Edges(e) => e.name().into(),
    }
}
fn hexes(colours: &[[u8; 3]]) -> Val {
    list(colours.iter().map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}").into()))
}

/// The tables: numbers and limits, choices, names, looks, ready palettes.
fn tables(json: &Val, count: &mut Count) {
    let groups = styles::GROUPS.map(|g| {
        let rows = styles::NUMBERS.iter().filter(|n| n.group == g).map(|n| {
            let mut row = vec![Val::from(n.name), n.plain.into(), n.least.into(), n.most.into(), n.step.into()];
            row.extend(n.only.map(|l| l.name().into()));
            (n.key, Val::List(row))
        });
        (g, map(rows))
    });
    count.case("table of numbers", gap(&map(groups), json.at("table")));
    let choices = map([
        ("draw", list([Drawing::Pixels.name().into(), map(styles::DRAWINGS.map(|(d, what)| (d.name(), what.into())))])),
        ("edges", list([Edges::Smart.name().into(), map(styles::EDGES.map(|(e, what)| (e.name(), what.into())))])),
    ]);
    count.case("choices", gap(&choices, json.at("choices")));
    count.case("renderers", gap(&map(Renderer::ALL.map(|r| (r.name(), r.label().into()))), json.at("renderers")));
    count.case("views", gap(&map(ViewKind::ALL.map(|v| (v.name(), v.label().into()))), json.at("views")));
    count.case("layers", gap(&map(LayerKind::ALL.map(|l| (l.name(), l.label().into()))), json.at("layers")));
    count.case("scopes", gap(&map(PaletteScope::ALL.map(|s| (s.name(), s.label().into()))), json.at("scopes")));
    let looks = WORLD_LOOKS.iter().map(|l| (l.key, list([l.name.into(), l.about.into(), map(l.numbers.iter().map(|&(k, v)| (k, set_val(v))))])));
    count.case("looks", gap(&map(looks), json.at("looks")));
    let ready = READY.iter().map(|r| (r.key, list([r.name.into(), r.about.into(), hexes(&r.colours()), hexes(&r.skin_colours())])));
    count.case("ready palettes", gap(&map(ready), json.at("ready")));
    count.case("plain style", gap(&style_val(&Style::plain()), json.at("plain")));
    count.case("start", gap(&start().write(), json.at("start")));
}

fn the_styles(dir: &Path) -> Result<Count, String> {
    let json = read_json(&dir.join("styles.json"))?;
    let mut count = Count::default();
    tables(&json, &mut count);
    for case in json.at("cases").list() {
        let result = Styling::read(case.at("given")).and_then(|mut styling| {
            let given = styling.write();
            if given.write() != case.at("given").write() {
                return Err(format!("is written back as {}", given.write()));
            }
            let of_style = map(Renderer::ALL.map(|id| (id.name(), style_val(&style_for(&styling, id)))));
            let of_palette = map(Renderer::ALL.map(|id| (id.name(), palette_val(palette_for(&mut styling, id)))));
            let wrong = [(of_style, "styles"), (of_palette, "palettes"), (styling.write(), "after")].iter().find_map(|(got, what)| gap(got, case.at(what)).map(|g| format!("{what} {g}")));
            wrong.map_or(Ok(()), Err)
        });
        count.case(case.s("name"), result.err());
    }
    let mut styling = start();
    for step in json.at("steps").list() {
        let [id, key, value] = step.at("move").list() else { return Err("a step has three parts".into()) };
        let word = value.text().unwrap_or("");
        let value = value.num().map(Set::Number).or(Drawing::named(word).map(Set::Draw)).or(Edges::named(word).map(Set::Edges));
        let (Some(id), Some(value)) = (id.text().and_then(Renderer::named), value) else { return Err("a step is not known".into()) };
        styling.set(id, key.text().unwrap_or(""), value);
        count.case("a number set", gap(styling.write().at("renderers"), step.at("after")));
    }
    for bad in json.at("bad").list() {
        let said = wrong_styling(bad.at("given")).unwrap_or_default();
        count.case("a wrong styling", (said != bad.s("wrong")).then(|| format!("says \"{said}\", wanted \"{}\"", bad.s("wrong"))));
    }
    Ok(count)
}

/// A picture as light gives it.
struct Picture {
    w: usize,
    h: usize,
    col: Vec<f32>,
}
fn picture(json: &Val, bin: &Bin, name: &str) -> Picture {
    let p = json.at("pics").at(name);
    Picture { w: p.n("w") as usize, h: p.n("h") as usize, col: bin.f32s(p.at("col")) }
}

fn the_finish(dir: &Path) -> Result<Count, String> {
    let (json, bin) = (read_json(&dir.join("finish.json"))?, Bin::read(&dir.join("finish.bin"))?);
    let mut count = Count::default();
    for case in json.at("cases").list() {
        let p = picture(&json, &bin, case.s("pic"));
        let live = case.at("live");
        let glow: Option<Glow> = if live.is_null() {
            None
        } else {
            let from = picture(&json, &bin, live.s("from"));
            Finish::new(&style_from(live.at("style")), &from.col, from.w, from.h, Frame::default()).for_live(live.n("standOut"))
        };
        let (off, full): ([f64; 2], [f64; 2]) = (case.at("off").row(), case.at("full").row());
        let frame = Frame { glow, weight: case.n("weight"), off: off.map(|v| v as i32), full: Some(full.map(|v| v as usize)) };
        let finish = Finish::new(&style_from(case.at("style")), &p.col, p.w, p.h, frame);
        let mut out = vec![0; p.col.len()];
        develop(Some(&finish), None, &p.col, p.w, &mut out);
        let wrong = count.picture(&out, &bin.u8s(case.at("out")));
        count.case(case.s("name"), wrong);
    }
    Ok(count)
}

fn the_palettes(dir: &Path) -> Result<Count, String> {
    let (json, bin) = (read_json(&dir.join("palettes.json"))?, Bin::read(&dir.join("palettes.bin"))?);
    let mut count = Count::default();
    for case in json.at("cases").list() {
        let (set, seen) = (case.at("set"), json.at("seen").at(case.s("seen")));
        let choice = PaletteChoice {
            from: PaletteUse::named(set.s("use")).ok_or("a palette of no known name")?,
            count: set.n("count"),
            mixing: set.n("mixing"),
            own: set.at("own").list().iter().filter_map(Val::text).map(str::to_string).collect(),
        };
        let pictures: Vec<Vec<u8>> = seen.at("pictures").list().iter().map(|p| bin.u8s(p)).collect();
        let skins: Vec<[f64; 3]> = seen.at("skins").list().iter().map(Val::row).collect();
        let made = Palette::new(&choice, Seen { pictures: &pictures, skins: &skins });
        let Some(mut palette) = made else {
            count.case(case.s("name"), (!case.at("none").truthy()).then(|| "gives no palette".to_string()));
            continue;
        };
        let colours = list(palette.colours.iter().flatten().map(|&c| f64::from(c).into()));
        let skin = list(palette.skin.iter().map(|&k| (k as f64).into()));
        let mut wrong = [(colours, "colours"), (skin, "skin"), (palette.strip().into(), "strip")].iter().find_map(|(got, what)| gap(got, case.at(what)).map(|g| format!("{what} {g}")));
        for over in case.at("pictures").list() {
            let mut p = picture(&json, &bin, over.s("pic"));
            let finish = Finish::new(&style_from(case.at("style")), &p.col, p.w, p.h, Frame::default());
            if !over.at("skin").truthy() {
                p.col.as_chunks_mut::<4>().0.iter_mut().filter(|p| p[3] == SKIN).for_each(|p| p[3] = 255.0);
            }
            let mut out = vec![0; p.col.len()];
            develop(Some(&finish), Some(&mut palette), &p.col, p.w, &mut out);
            let other = count.picture(&out, &bin.u8s(over.at("out")));
            wrong = wrong.or(other.map(|g| format!("{}: {g}", over.s("pic"))));
        }
        count.case(case.s("name"), wrong);
    }
    Ok(count)
}

fn main() {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: compare_finish FIXTURES   (the folder fixtures-finish.mjs wrote)");
        std::process::exit(2);
    };
    let dir = Path::new(&dir);
    let (mut cases, mut differ) = (0, 0);
    for (name, step) in [("styles", the_styles as fn(&Path) -> Result<Count, String>), ("finish", the_finish), ("palettes", the_palettes)] {
        match step(dir) {
            Ok(count) => {
                count.report(name);
                cases += count.cases;
                differ += count.differ;
            }
            Err(e) => {
                println!("  {name} cannot be compared: {e}");
                differ += 1;
            }
        }
    }
    println!("compare finish: {cases} cases, {differ} differ");
    std::process::exit(i32::from(differ > 0));
}
