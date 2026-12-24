//! The people of the ready scenes: one drawn by number (`people.js` of `spikes/rig-2d5`), as plain data for whoever
//! builds their bodies.
use solid::math::{fixed, hash, round, whole};
use solid::Val;

/// The colours of one who is not drawn by number, by what they are of.
const COLORS: [(&str, &str); 24] = [
    ("skin", "#e2b08c"),
    ("hair", "#5b3a26"),
    ("coat", "#4d7a5a"),
    ("trousers", "#6b5a48"),
    ("boots", "#4a3428"),
    ("leather", "#7a4f2c"),
    ("metal", "#d9b45a"),
    ("steel", "#aab6c0"),
    ("wood", "#8a5f38"),
    ("basket", "#b98a4e"),
    ("straw", "#d8b365"),
    ("eyes", "#2f4a6a"),
    ("trim", "#d9b45a"),
    ("band", "#a8483e"),
    ("patch", "#6a5a86"),
    ("linen", "#d9cdb2"),
    ("canvas", "#8f7d58"),
    ("wool", "#6a5a48"),
    ("felt", "#6d5638"),
    ("ribbon", "#8a3a34"),
    ("cloth", "#4a6c94"),
    ("plume", "#e9e2d0"),
    ("fur", "#a98a68"),
    ("cloak", "#5a3040"),
];
const CLOTH: &[&str] = &["#a8483e", "#4a6c94", "#d2b27a"];
/// The colours that are drawn, in the order of the draws.
const DRAWN: [(&str, &[&str]); 8] = [
    ("skin", &["#e2b08c", "#c98f68", "#9a6545", "#f0c8a6", "#7a4c34"]),
    ("hair", &["#5b3a26", "#3a2a28", "#a8622e", "#d3a455", "#7d4630"]),
    ("coat", &["#4d7a5a", "#8a4040", "#3f618c", "#b08038", "#6c5080", "#7a6a52"]),
    ("trousers", &["#6b5a48", "#4a4a5c", "#7d6a4a"]),
    ("eyes", &["#2f4a6a", "#3b5a34", "#4a3020"]),
    ("trim", &["#d9b45a", "#c9563c", "#e6dcc4", "#3f5a7c"]),
    ("cloth", CLOTH),
    ("cloak", &["#5a3040", "#33465e", "#5c5438"]),
];
/// The shapes every one has, in the order of the draws.
const SHAPES: [(&str, &[&str]); 5] = [
    (
        "cut",
        &[
            "crop", "buzz", "bob", "ponytail", "waves", "curls", "sidePart", "pixie", "long", "bun", "closeCurls", "bowl", "undercut", "ringlets", "centrePart", "halfUp", "highTail", "braid",
            "twinBraids", "crown", "lowBun", "receding", "tonsure", "forelock", "shaved",
        ],
    ),
    ("outfit", &["tunic", "lacedShirt", "kaftan", "gown", "robe", "furCoat", "jerkin"]),
    ("eyes", &["round", "almond", "narrow", "drooping", "wide"]),
    ("nose", &["straight", "hooked", "button", "broad", "long"]),
    ("mouth", &["plain", "full", "thin", "smile", "stern"]),
];
const BEARDS: &[&str] = &["none", "stubble", "moustache", "longMoustache", "sideburns", "goatee", "trimmed", "full", "long", "braided"];
const HATS: &[&str] = &["none", "coif", "kerchief", "headscarf", "hood", "feltCap", "beret", "brimmed", "straw"];
const OVERS: &[&str] = &["none", "apron", "leatherApron", "tabard", "waistcoat", "cloak"];
const WEAVES: &[&str] = &["plain", "stripes", "check", "patches"];
const LOADS: &[&str] = &["backpack", "basket", "sack"];
const BEARINGS: &[&str] = &["plain", "guard", "labourer", "trader", "scholar", "proud"];

/// Draws by number, in a row of its own.
struct By {
    n: f64,
    drawn: f64,
}
impl By {
    fn next(&mut self) -> f64 {
        self.drawn += 1.0;
        hash(self.n * 17.3 + self.drawn * 3.1)
    }
    fn any(&mut self, list: &[&'static str]) -> &'static str {
        list[whole(self.next() * list.len() as f64) as usize]
    }
    /// One of a list with the chance `p`, else the usual one.
    fn maybe(&mut self, p: f64, list: &[&'static str], usual: &'static str) -> &'static str {
        if self.next() < p {
            self.any(list)
        } else {
            usual
        }
    }
    /// A number from `a` on, `wide` across, with two places after the point.
    fn from(&mut self, a: f64, wide: f64) -> f64 {
        fixed(a + self.next() * wide, 2)
    }
}

/// One of the people of the town by number: the same number gives the same one.
pub fn someone(n: f64) -> Val {
    let mut u = By { n, drawn: 0.0 };
    let (mut p, mut colors) = (Val::map(), Val::map());
    for (key, c) in COLORS {
        colors.set(key, c);
    }
    for (key, list) in DRAWN {
        colors.set(key, u.any(list));
    }
    colors.set("band", u.any(CLOTH));
    p.set("colors", colors);
    for (key, list) in SHAPES {
        p.set(key, u.any(list));
    }
    p.set("beard", u.maybe(0.5, BEARDS, "none")).set("hat", u.maybe(0.4, HATS, "none"));
    p.set("over", u.maybe(0.45, OVERS, "none")).set("weave", u.maybe(0.45, WEAVES, "plain"));
    // one in seven is armed
    if u.next() < 0.14 {
        p.set("outfit", u.any(&["gambeson", "mail", "mail", "plate"]));
        p.set("hat", u.any(&["none", "helmet", "kettleHat", "mailCoif", "bascinet", "greatHelm"]));
        p.set("over", u.any(&["none", "none", "tabard", "cloak"])).set("weave", "plain");
        p.set("carry", u.any(&["none", "shield", "shield"]));
    }
    p.set("age", round(18.0 + u.next() * 62.0)).set("build", u.from(0.84, 0.44)).set("brows", u.from(0.7, 0.8));
    p.set("jawline", u.from(0.86, 0.3)).set("cheeks", u.from(0.4, 1.3)).set("chin", u.from(0.5, 1.0));
    p.set("freckles", u.next() < 0.2).set("flush", u.next() < 0.25).set("scar", u.next() < 0.15).set("bandage", false);
    p.set("carry", u.maybe(0.2, LOADS, "none"));
    p.set("gait", (u.next() * 1000.0).floor()).set("skill", round(20.0 + u.next() * 80.0));
    // from broad shoulders over narrow hips to the other way round, as far as grown people differ on average
    let x = if p.is("outfit", "gown") { 0.5 + 0.5 * u.next() } else { u.next() };
    p.set("shoulders", fixed(1.03 - 0.085 * x, 2)).set("hips", fixed(0.96 + 0.13 * x, 2)).set("bearing", u.any(BEARINGS));
    p
}
