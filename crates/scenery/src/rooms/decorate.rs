//! The walls: lanterns where they are bare, then what a household hangs up.
use super::extent::{cap, Block};
use super::place::{across, Along, Fit};
use super::Room;
use crate::plan::Side;
use solid::math::{mix, round, whole};
use solid::Val;
use Side::{Back, Front, Left, Right};

/// A thing to hang up: its kind, its settings, and the wall it is wished on.
type Hanging = (&'static str, Val, Option<Side>);

/// What a trade hangs on its walls, the most wanted first.
fn hangings(trade: &str) -> Vec<Hanging> {
    let pegs = |hung: &str, long: Option<f64>| {
        let mut o = opts! {hung: hung};
        if let Some(long) = long {
            o.set("long", long);
        }
        ("pegs", o, None)
    };
    let shelf = |long: Option<f64>| ("highShelf", long.map_or(Val::map(), |long| opts! {long: long}), None);
    let cloth = |long: Option<f64>, weave: Option<&str>| {
        let mut o = long.map_or(Val::map(), |long| opts! {long: long});
        if let Some(weave) = weave {
            o.set("weave", weave);
        }
        ("wallCloth", o, None)
    };
    let on = |h: Hanging, wall: Side| (h.0, h.1, Some(wall));
    match trade {
        "smith" => vec![
            pegs("tools", Some(1.4)),
            pegs("tools", Some(1.2)),
            on(pegs("coats", Some(0.8)), Front),
            shelf(Some(1.1)),
            pegs("tools", Some(0.9)),
            pegs("onions", Some(0.6)),
            shelf(None),
        ],
        "baker" => vec![
            pegs("pans", Some(1.2)),
            pegs("onions", None),
            shelf(Some(1.2)),
            pegs("herbs", None),
            on(pegs("coats", Some(0.8)), Front),
            shelf(None),
            pegs("pans", Some(0.9)),
            cloth(Some(0.8), None),
        ],
        "tailor" => vec![
            cloth(Some(1.3), Some("checks")),
            pegs("coats", Some(1.4)),
            cloth(None, Some("waves")),
            shelf(None),
            pegs("coats", Some(1.0)),
            cloth(Some(0.9), Some("bands")),
            pegs("herbs", Some(0.7)),
        ],
        "tavern" => vec![
            shelf(Some(1.3)),
            pegs("pans", Some(1.2)),
            pegs("herbs", None),
            on(pegs("coats", Some(1.3)), Front),
            cloth(Some(1.5), None),
            pegs("onions", None),
            shelf(Some(1.0)),
            cloth(None, None),
            pegs("coats", None),
        ],
        "store" => vec![
            pegs("onions", Some(1.1)),
            pegs("herbs", Some(1.2)),
            shelf(Some(1.3)),
            on(pegs("coats", None), Front),
            pegs("tools", None),
            pegs("pans", None),
            cloth(None, None),
            shelf(None),
        ],
        _ => vec![
            on(pegs("coats", None), Front),
            pegs("herbs", None),
            on(pegs("pans", None), Back),
            cloth(None, None),
            shelf(None),
            pegs("onions", Some(0.7)),
            cloth(Some(1.0), None),
            shelf(Some(0.7)),
        ],
    }
}

const WALLS: [Side; 4] = [Back, Left, Right, Front];

impl Room {
    /// From where to where a wall runs.
    fn span(&self, wall: Side) -> (f64, f64) {
        if across(wall) {
            (self.r.x0, self.r.x1)
        } else {
            (self.r.z0, self.r.z1)
        }
    }
    /// Hangs a thing on a wall, at a place along it or at one that is drawn.
    fn hang(&mut self, kind: &str, o: &Val, wall: Side, at: Option<f64>) -> Option<Block> {
        let (a, b) = self.span(wall);
        let mut o = o.clone();
        o.set("on", "on a wall");
        let t = self.make(kind, o);
        let at = at.unwrap_or_else(|| mix(a + 0.5, b - 0.5, self.draw.next()));
        self.wall(&t, &[wall], Along::At(at), Fit { hang: true, gap: 0.06, ..Fit::default() })
    }
    /// The stretches of a wall that are taken: tall things before it, its windows, the door.
    fn taken(&self, wall: Side) -> Vec<[f64; 2]> {
        let r = &self.r;
        let near = |b: &Block| match wall {
            Back => b.z0 < r.z0 + 0.5,
            Front => b.z1 > r.z1 - 0.5,
            Left => b.x0 < r.x0 + 0.5,
            Right => b.x1 > r.x1 - 0.5,
        };
        let mut out: Vec<[f64; 2]> = self.boxes.iter().filter(|b| near(b) && b.y1 > 1.2).map(|b| if across(wall) { [b.x0, b.x1] } else { [b.z0, b.z1] }).collect();
        out.extend(self.windows.iter().filter(|q| q.wall == wall).map(|q| [q.a, q.b]));
        if wall == Front {
            let door = &self.plan.door;
            out.push([door.x - door.wide / 2.0, door.x + door.wide / 2.0]);
        }
        out
    }
    /// A lantern at the barest place; where a shutter or a tall piece is in the way, at the next.
    fn lantern(&mut self) {
        let r = &self.r;
        let mut list = Vec::new();
        for w in WALLS {
            let ((a, b), taken) = (self.span(w), self.taken(w));
            let mut s = a + 0.3;
            while s < b - 0.3 {
                // how bare it is here: the distance to the next thing of that wall, window or door
                let mut room = (s - a + 0.3).min(b - s + 0.3);
                for [p, q] in &taken {
                    room = room.min((p - s).max(s - q).max(0.0));
                }
                for l in self.boxes.iter().filter(|b| b.kind == "wallLamp") {
                    let x = match w {
                        Left => r.x0,
                        Right => r.x1,
                        _ => s,
                    };
                    let z = match w {
                        Back => r.z0,
                        Front => r.z1,
                        _ => s,
                    };
                    room = room.min((l.x - x).hypot(l.z - z) * 0.4);
                }
                let worth = room + if w == Front { 0.15 } else { 0.0 } + if Some(w) == self.counter_side { 0.3 } else { 0.0 };
                list.push((w, s, worth));
                s += 0.2;
            }
        }
        list.sort_by(|a, b| b.2.total_cmp(&a.2));
        for (w, s, _) in list {
            if self.hang("wallLamp", &Val::map(), w, Some(s)).is_some() {
                return;
            }
        }
    }
    /// Lanterns, then what the household hangs up.
    pub fn decorate(&mut self) {
        for _ in 0..if self.area() > 19.0 { 2 } else { 1 } {
            self.lantern();
        }
        let list = hangings(self.d.s("trade"));
        let bare = self.d.is("trade", "home") && self.wealth() < 60.0;
        let mut left = round(cap((self.wide + self.deep) * 0.55, 4.0, 8.0));
        for (kind, o, wish) in list {
            if left <= 0.0 {
                break;
            }
            if kind == "wallCloth" && bare {
                continue;
            }
            let first = wish.unwrap_or_else(|| WALLS[whole(self.draw.next() * 4.0) as usize]);
            for w in std::iter::once(first).chain(WALLS.into_iter().filter(|w| *w != first)) {
                if self.hang(kind, &o, w, None).is_some() {
                    left -= 1.0;
                    break;
                }
            }
        }
    }
}
