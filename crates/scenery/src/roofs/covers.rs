//! What a roof is covered with, and the materials made for one roof.
use solid::math::{clamp, hash, mix, noise, rgb};
use solid::mesh::{tex, Tex};
use solid::tex::{self as t, Rough, Wood};
use solid::{Draw, Kit, Stuff, Val};

/// The measures of one kind of covering. Each covering comes in several colours, far enough apart that two houses of
/// one street are not twins.
#[derive(Clone, Copy, Debug)]
pub struct Cover {
    /// Thickness of the slab under it.
    pub t: f64,
    /// Length of a course down the slope.
    pub high: f64,
    /// Width of one piece.
    pub wide: f64,
    /// Gap between pieces.
    pub gap: f64,
    /// How far the lower end of a piece rounds out.
    pub round: f64,
    /// How high a piece stands over its bed.
    pub lift: f64,
    /// How much the three shades are drawn back to the base colour.
    pub even: f64,
    /// The colours one of which a roof takes.
    pub colors: &'static [&'static str],
}

const TILES: Cover = Cover { t: 0.09, high: 0.28, wide: 0.24, gap: 0.01, round: 0.07, lift: 0.032, even: 0.3, colors: &["#a3563d", "#86493a", "#a96e45", "#6f463d", "#9a4438", "#8a6a52"] };
const SHINGLES: Cover = Cover { t: 0.08, high: 0.27, wide: 0.2, gap: 0.016, round: 0.0, lift: 0.05, even: 0.0, colors: &["#8a7458", "#6f665a", "#7c5d43", "#96876c", "#5f5348"] };
const SLATE: Cover = Cover { t: 0.08, high: 0.26, wide: 0.28, gap: 0.014, round: 0.025, lift: 0.046, even: 0.0, colors: &["#636973", "#55505c", "#586665", "#747073"] };
const THATCH: Cover = Cover { t: 0.3, high: 0.0, wide: 0.0, gap: 0.0, round: 0.0, lift: 0.0, even: 0.0, colors: &["#a8946a", "#9c8c68", "#b09a68", "#948665"] };

/// The materials of one roof.
pub struct RoofMats {
    /// The measures of its covering.
    pub cover: Cover,
    /// `tiles`, `shingles`, `slate` or `thatch`.
    pub kind: String,
    /// The season it is seen in.
    pub season: String,
    /// Three shades of the covering.
    pub shade: [usize; 3],
    /// A softer, darker straw or piece.
    pub soft: usize,
    /// The darkest.
    pub deep: usize,
    /// Where someone has mended.
    pub new: usize,
    /// Moss.
    pub moss: usize,
    /// The boards seen from under.
    pub under: usize,
    /// Timber at the edges.
    pub board: usize,
    /// The ridge.
    pub ridge: usize,
    /// Snow.
    pub snow: usize,
    /// Icicles.
    pub ice: usize,
    /// Fallen leaves.
    pub leaves: [usize; 3],
}

/// Straw: stalks in bundles running down the slope (u runs along the ridge). The drawing keeps few tones, so a stalk
/// that must be seen is one of another colour: `dark` and `light` are materials.
fn straw(dark: usize, light: usize, much: f64) -> Tex {
    tex(move |u, w, q| {
        let x = u / 0.07 + (noise(u * 3.0, w * 1.3) - 0.5) * 1.8;
        let c = x.floor();
        let y = w / 0.42 + hash(c * 3.7) * 5.0;
        let n = hash(c * 7.13 + y.floor() * 3.31);
        if t::seen_at(0.07, q.px) > 0.4 {
            if n < 0.2 * much && x - c < 0.7 {
                q.m = dark;
            } else if n > 1.0 - 0.13 * much && x - c < 0.6 {
                q.m = light;
            }
        }
        q.l += (n - 0.5) * 0.3 + (noise(u * 4.0, w * 0.7) - 0.5) * 0.14;
    })
}

/// The materials of a roof of `kind`, drawing its colour; `d` gives the age and the season.
pub fn roof_mats(k: &mut Kit, kind: &str, d: &Val, rnd: &mut Draw) -> RoofMats {
    let cover = match kind {
        "shingles" => SHINGLES,
        "slate" => SLATE,
        "thatch" => THATCH,
        _ => TILES,
    };
    let base = rgb(rnd.of(cover.colors));
    let grey = d.at("age").num_or(35.0) / 100.0 * 0.3;
    let old = |c: [f64; 3]| {
        let to = [126.0, 118.0, 104.0];
        std::array::from_fn::<f64, 3, _>(|i| mix(c[i], to[i], grey))
    };
    let by = |f: f64, warm: f64| {
        let w = [warm, 0.0, -warm];
        std::array::from_fn::<f64, 3, _>(|i| clamp(base[i] * f + w[i], 0.0, 255.0))
    };
    let thatched = kind == "thatch";
    let surface: Option<Tex> = (!thatched).then(|| t::both(vec![t::rough(Rough { size: 0.09, much: 0.12, ..Rough::default() }), t::rough(Rough { size: 0.9, much: 0.08, ..Rough::default() })]));
    let stuff = if thatched { Stuff::Thatch } else { Stuff::Tile };
    let shades = if thatched { [base, base, base] } else { [base, by(0.86, -3.0), by(1.13, 4.0)] };
    let shades = shades.map(|c| std::array::from_fn::<f64, 3, _>(|i| mix(c[i], base[i], cover.even)));
    let season = match d.s("season") {
        "" => "summer",
        s => s,
    };
    let shade = shades.map(|c| k.mat(old(c), stuff, surface.clone()));
    let soft = k.mat(old(by(0.88, 0.0)), stuff, surface.clone());
    let deep = k.mat(old(by(0.58, 0.0)), stuff, surface.clone());
    let new = k.mat(by(1.07, 3.0), stuff, surface);
    let mossy = old(base);
    let green = [102.0, 108.0, 70.0];
    let mossy: [f64; 3] = std::array::from_fn(|i| mix(mossy[i], green[i], 0.6));
    let moss = k.mat(mossy, stuff, t::both(vec![t::rough(Rough { size: 0.05, much: 0.2, ..Rough::default() }), t::rough(Rough { size: 0.3, much: 0.12, ..Rough::default() })]));
    let under = k.mat("#6a5138", Stuff::Wood, t::wood(Wood { board: 0.2, ..Wood::default() }));
    let board = k.mat("#5c4430", Stuff::Wood, t::wood(Wood::default()));
    let ridge_colour = match kind {
        "slate" => rgb("#666a70"),
        "shingles" => rgb("#66523d"),
        "thatch" => old(by(0.9, 4.0)),
        _ => by(0.84, 0.0),
    };
    let ridge_stuff = if kind == "slate" {
        Stuff::Metal
    } else if thatched {
        Stuff::Thatch
    } else if kind == "tiles" {
        Stuff::Tile
    } else {
        Stuff::Wood
    };
    let ridge = k.mat(ridge_colour, ridge_stuff, t::rough(Rough { size: 0.1, much: 0.12, ..Rough::default() }));
    let snow = k.mat("#c0c5ca", Stuff::Stone, None);
    let ice = k.mat("#b7cbd9", Stuff::Stone, None);
    let leaves = ["#b0793a", "#95532f", "#b59a45"].map(|c| k.mat(c, Stuff::Leaf, None));
    let grain = k.mat("#b9bec5", Stuff::Stone, None);
    k.mesh.mats[snow].tex = Some(tex(move |u, w, q| {
        if noise(u * 0.8, w * 0.8) + (noise(u * 19.0, w * 19.0) - 0.5) * 0.35 > 0.62 {
            q.m = grain;
        }
    }));
    if thatched {
        let dk = k.mat(old(by(0.8, -2.0)), Stuff::Thatch, None);
        let lt = k.mat(old(by(1.13, 3.0)), Stuff::Thatch, None);
        let low = k.mat(old(by(0.62, 0.0)), Stuff::Thatch, None);
        for i in shade {
            k.mesh.mats[i].tex = Some(straw(dk, lt, 1.0));
        }
        k.mesh.mats[soft].tex = Some(straw(low, shade[0], 2.0));
        k.mesh.mats[deep].tex = Some(straw(low, dk, 1.6));
        k.mesh.mats[new].tex = Some(straw(shade[0], lt, 1.5));
        k.mesh.mats[ridge].tex = Some(straw(dk, shade[0], 1.5));
    }
    RoofMats { cover, kind: kind.to_string(), season: season.to_string(), shade, soft, deep, new, moss, under, board, ridge, snow, ice, leaves }
}
