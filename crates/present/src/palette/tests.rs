use super::*;

fn luma(c: Rgb) -> i32 {
    (c.r as i32 * 30 + c.g as i32 * 59 + c.b as i32 * 11) / 100
}

#[test]
fn at_least_three_palettes_with_readable_ink() {
    assert!(PALETTES.len() >= 3);
    for p in PALETTES {
        let d = luma(p.colors[PAPER as usize]) - luma(p.colors[INK as usize]);
        assert!(d >= 120, "{}: contrast {d}", p.name);
    }
}

/// The five kinds of ground that must never be mistaken for one another.
const GROUND: [(&str, u8); 5] = [("tree", LEAF), ("water", WATER), ("grass", GRASS), ("field", FIELD), ("path", PATH)];

#[test]
fn every_palette_keeps_ground_apart_by_brightness() {
    for p in PALETTES {
        for (i, (na, a)) in GROUND.iter().enumerate() {
            for (nb, b) in &GROUND[i + 1..] {
                let d = (luma(p.colors[*a as usize]) - luma(p.colors[*b as usize])).abs();
                assert!(d >= 24, "{}: {na} and {nb} differ by only {d}", p.name);
            }
        }
        let d = (luma(p.colors[WATER as usize]) - luma(p.colors[WATER_ALT as usize])).abs();
        assert!(d >= 16, "{}: water ripples differ by only {d}", p.name);
    }
}

#[test]
fn windows_glow_warm_at_night_and_not_by_day() {
    assert!(!glows(12 * 60) && !glows(8 * 60) && glows(18 * 60 + 30) && glows(23 * 60) && glows(2 * 60));
    let (night, day) = (light(2 * 60), light(12 * 60));
    let lit = |p: &Palette| luma(p.colors[WINDOW_LIT as usize]) - luma(p.colors[WINDOW as usize]);
    assert!(lit(&night) > 80, "night glow {}", lit(&night));
    assert!(lit(&day).abs() <= 1, "day glow {}", lit(&day));
}

/// Brightness of the scene's ground, people and buildings (indexes 5 to 26) at a minute.
fn scene(minute: u32) -> i32 {
    let p = light_with(minute, 0, Sky::Clear, 1);
    (5..27).map(|k| luma(p.colors[k])).sum::<i32>()
}

/// The light changes by small steps: no colour moves by more than 6 of 255 in a minute,
/// at dawn, dusk or anywhere else, and the day closes on itself at midnight.
#[test]
fn light_is_continuous() {
    let mut worst = (0, 0);
    for m in 0..DAY_MINUTES {
        let (a, b) = (light(m), light((m + 1) % DAY_MINUTES));
        for i in 0..128 {
            let d = [(a.colors[i].r, b.colors[i].r), (a.colors[i].g, b.colors[i].g), (a.colors[i].b, b.colors[i].b)]
                .iter()
                .map(|&(x, y)| (x as i32 - y as i32).abs())
                .max()
                .unwrap_or(0);
            if d > worst.0 {
                worst = (d, m);
            }
        }
    }
    assert!(worst.0 <= 6, "largest step {} at minute {}", worst.0, worst.1);
}

#[test]
fn night_is_darker_than_noon() {
    let noon = scene(12 * 60);
    for m in [0, 2 * 60, 4 * 60, 22 * 60, 23 * 60 + 59] {
        assert!(scene(m) < noon * 3 / 4, "minute {m}: {} against noon {noon}", scene(m));
    }
    assert!(scene(6 * 60 + 30) < noon * 9 / 10, "dawn {} against noon {noon}", scene(6 * 60 + 30));
    assert!(scene(18 * 60 + 30) < noon * 9 / 10, "dusk {} against noon {noon}", scene(18 * 60 + 30));
}

/// The lifted ground is brighter than the night ground it lifts, and never brighter than the
/// same ground by day, in the palette of the night and of the day alike; water and trunks do not lift.
#[test]
fn lifted_ground_is_a_faint_lift_never_brighter_than_day() {
    let (night, day) = (light(2 * 60), light(12 * 60));
    for g in [GRASS, GRASS_ALT, DIRT, PATH, FIELD] {
        let l = lifted(g).expect("ground lifts");
        let (n, lit, d) = (luma(night.colors[g as usize]), luma(night.colors[l as usize]), luma(day.colors[g as usize]));
        assert!(lit > n, "ground {g}: lifted {lit} not brighter than the night {n}");
        assert!(lit <= d, "ground {g}: lifted {lit} brighter than the day {d}");
    }
    assert!(lifted(WATER).is_none() && lifted(TRUNK).is_none());
}

#[test]
fn full_day_is_the_day_palette_and_full_night_the_night_one() {
    assert!(light(12 * 60).colors == DAYLIGHT, "by day the lifted ground is black, so the palette is the same as before");
    // A moonless night scales the tinted colours by MOONLESS; the interface, the emissive window and the
    // people keep theirs. Indexes 0 to 27 hold no people.
    let night = light_with(2 * 60, 0, Sky::Clear, 1);
    for i in 0..LIT_GRASS as usize {
        let tinted = i >= 5 && i != WINDOW_LIT as usize;
        let want = if tinted { scaled(NIGHT[i], MOONLESS) } else { NIGHT[i] };
        assert!(night.colors[i] == want, "night colour {i}");
    }
}

#[test]
fn night_is_darker_than_day_but_the_interface_keeps_its_colours() {
    let sum = |i: usize| (5..27).map(|k| luma(PALETTES[i].colors[k])).sum::<i32>();
    assert!(sum(3) < sum(0) * 3 / 4 && sum(4) < sum(0) && sum(4) > sum(3));
    for p in PALETTES.iter().skip(3) {
        for k in [INK, PAPER, SHADE, ACCENT] {
            assert_eq!(p.colors[k as usize], PALETTES[0].colors[k as usize]);
        }
    }
}

#[test]
fn mono_has_six_shades() {
    let mut seen: Vec<Rgb> = Vec::new();
    for c in PALETTES[2].colors {
        if !seen.contains(&c) {
            seen.push(c);
        }
    }
    assert!(seen.len() <= 6);
}

#[test]
fn apply_sets_128_colours_and_their_128_shadows() {
    let mut f = Frame::new(640, 480);
    for s in f.palette.iter_mut() {
        *s = Rgb { r: 9, g: 9, b: 9 };
    }
    apply(&PALETTES[0], &mut f);
    for i in 0..128 {
        assert_eq!(f.palette[i], PALETTES[0].colors[i]);
        assert_eq!(f.palette[i + 128], shadow_rgb(PALETTES[0].colors[i], is_day(&PALETTES[0].colors)));
    }
}

/// A night at 02:00 without a moon, and with the full moon, under a clear sky.
const NIGHT_MINUTE: u32 = 2 * 60;
/// Noon, the middle of the day.
const NOON: u32 = 12 * 60;

#[test]
fn a_moonless_night_is_darker_than_a_full_moon_night() {
    // The palette's share of decision D4: the full moon lifts the mean luma of the ground and things (indexes 5
    // to 26) at 22:00 by at least 3%, as far as the legibility bounds allow (measured 4.1%). The rest of the
    // difference is drawn by the view: moonless darkness away from lamps (fidelity round 3).
    // Compared in sums over the same 22 indexes: full * 100 >= dark * 103.
    let sum = |moon: u32| (5..27).map(|k| luma(light_with(22 * 60, moon, Sky::Clear, 1).colors[k])).sum::<i32>();
    let (dark, full) = (sum(0), sum(256));
    assert!(full * 100 >= dark * 103, "moonless {dark} against full moon {full}");
}

#[test]
fn emissive_colours_keep_their_day_value_at_night() {
    assert!(emissive(WINDOW_LIT) && (FIRE..=FIRE + 2).all(emissive) && !emissive(FIRE + 3));
    let night = light(NIGHT_MINUTE);
    let dusk = light(18 * 60 + 30);
    for i in FIRE..=FIRE + 2 {
        assert_eq!(NIGHT[i as usize], DAYLIGHT[i as usize], "night of {i}");
        assert_eq!(DUSK[i as usize], DAYLIGHT[i as usize], "dusk of {i}");
        assert_eq!(night.colors[i as usize], DAYLIGHT[i as usize], "lit night of {i}");
        assert_eq!(dusk.colors[i as usize], DAYLIGHT[i as usize], "lit dusk of {i}");
    }
}

#[test]
fn every_new_ramp_runs_dark_to_light() {
    // (first, last) index of each ramp that goes from dark to light.
    let ramps = [(WOOD, WOOD + 2), (PLASTER, PLASTER + 3), (THATCH, THATCH + 3), (SLATE, SLATE + 3), (LEAF_BIRCH, LEAF_BIRCH + 1), (PINE, PINE + 3), (SNOW, SNOW + 3)];
    for p in [&PALETTES[0], &PALETTES[1], &PALETTES[3]] {
        for (first, last) in ramps {
            for i in first..last {
                let (a, b) = (luma(p.colors[i as usize]), luma(p.colors[i as usize + 1]));
                assert!(b > a, "{}: ramp {i} ({a}) to {} ({b}) does not brighten", p.name, i + 1);
            }
        }
    }
}

#[test]
fn light_with_is_continuous_by_the_minute() {
    let mut worst = (0, 0);
    for m in 0..DAY_MINUTES {
        let (a, b) = (light_with(m, 200, Sky::Rain, 1), light_with((m + 1) % DAY_MINUTES, 200, Sky::Rain, 1));
        for i in 0..128 {
            let d = [(a.colors[i].r, b.colors[i].r), (a.colors[i].g, b.colors[i].g), (a.colors[i].b, b.colors[i].b)]
                .iter()
                .map(|&(x, y)| (x as i32 - y as i32).abs())
                .max()
                .unwrap_or(0);
            if d > worst.0 {
                worst = (d, m);
            }
        }
    }
    assert!(worst.0 <= 6, "largest step {} at minute {}", worst.0, worst.1);
}

#[test]
fn light_is_light_with_a_clear_summer_full_moon() {
    for m in (0..DAY_MINUTES).step_by(30) {
        assert!(light(m).colors == light_with(m, 256, Sky::Clear, 1).colors, "minute {m}");
    }
}

#[test]
fn every_sky_differs_from_a_clear_one() {
    for sky in [Sky::Cloudy, Sky::Rain, Sky::Snow, Sky::Fog] {
        for m in [NOON, NIGHT_MINUTE] {
            let (under, clear) = (light_with(m, 256, sky, 1), light_with(m, 256, Sky::Clear, 1));
            assert!(under.colors != clear.colors, "{sky:?} at minute {m} is the clear sky");
        }
    }
}

#[test]
fn winter_grass_is_greyer_than_summer_grass() {
    // Seasons keep each colour's luma, so winter shows as less colour: the spread of the channels narrows.
    let chroma = |c: Rgb| c.r.max(c.g).max(c.b) as i32 - c.r.min(c.g).min(c.b) as i32;
    let (winter, summer) = (light_with(NOON, 256, Sky::Clear, 3), light_with(NOON, 256, Sky::Clear, 1));
    for g in [GRASS, FIELD] {
        let (w, s) = (chroma(winter.colors[g as usize]), chroma(summer.colors[g as usize]));
        assert!(w < s, "ground {g} in winter {w} against summer {s}");
    }
}

/// Every sky and season, at noon, at 22:00 and at 04:00, under no moon, a half and a full one, keeps
/// the ground apart as the palettes do: the five kinds by 24 of brightness, the water ripples by 16
/// from the water and by 24 from the grass, and the five kinds by 1.5 to 1 in contrast.
#[test]
fn every_sky_and_season_keeps_the_ground_apart() {
    let mut bad = Vec::new();
    for sky in [Sky::Clear, Sky::Cloudy, Sky::Rain, Sky::Snow, Sky::Fog] {
        for season in 0..4 {
            for (m, moon) in [NOON, 22 * 60, 4 * 60].into_iter().flat_map(|m| [0, 128, 256].map(move |moon| (m, moon))) {
                let p = light_with(m, moon, sky, season);
                let c = |i: u8| p.colors[i as usize];
                let kinds = [("tree", LEAF), ("water", WATER), ("grass", GRASS), ("field", FIELD), ("path", PATH)];
                for (i, (na, a)) in kinds.iter().enumerate() {
                    for (nb, b) in &kinds[i + 1..] {
                        let d = (luma(c(*a)) - luma(c(*b))).abs();
                        if d < 24 {
                            bad.push(format!("{sky:?} season {season} minute {m}: {na} and {nb} differ by {d}"));
                        }
                        let pair = [(*na, *nb, c(*a), c(*b))];
                        for f in failing(&pair, 1500) {
                            bad.push(format!("{sky:?} season {season} minute {m}: {f}"));
                        }
                    }
                }
                let ripple = (luma(c(WATER_ALT)) - luma(c(WATER))).abs();
                if ripple < 16 {
                    bad.push(format!("{sky:?} season {season} minute {m}: ripples and water differ by {ripple}"));
                }
                let grass_ripple = (luma(c(WATER_ALT)) - luma(c(GRASS))).abs();
                if grass_ripple < 24 {
                    bad.push(format!("{sky:?} season {season} minute {m}: ripples and grass differ by {grass_ripple}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} failures: {:?}", bad.len(), &bad[..bad.len().min(12)]);
}

/// WCAG 2.x linearisation of an 8-bit sRGB channel, times 100000 and rounded: the value of
/// `((c / 255 + 0.055) / 1.055) ^ 2.4`, or `c / 255 / 12.92` up to 0.04045. Generated once with
/// those formulas; the contrast test below uses integers only.
const LINEAR: [u32; 256] = [
    0, 30, 61, 91, 121, 152, 182, 212, 243, 273, 304, 335, 368, 402, 439, 478, 518, 561, 605, 651, 700, 750, 802, 857, 913, 972,
    1033, 1096, 1161, 1229, 1298, 1370, 1444, 1521, 1600, 1681, 1764, 1850, 1938, 2029, 2122, 2217, 2315, 2416, 2519, 2624,
    2732, 2843, 2956, 3071, 3190, 3310, 3434, 3560, 3689, 3820, 3955, 4092, 4231, 4374, 4519, 4667, 4817, 4971, 5127, 5286,
    5448, 5613, 5781, 5951, 6125, 6301, 6480, 6663, 6848, 7036, 7227, 7421, 7619, 7819, 8022, 8228, 8438, 8650, 8866, 9084,
    9306, 9531, 9759, 9990, 10224, 10462, 10702, 10946, 11193, 11444, 11697, 11954, 12214, 12477, 12744, 13014, 13287,
    13563, 13843, 14126, 14413, 14703, 14996, 15293, 15593, 15896, 16203, 16513, 16827, 17144, 17465, 17789, 18116, 18447,
    18782, 19120, 19462, 19807, 20156, 20508, 20864, 21223, 21586, 21953, 22323, 22697, 23074, 23455, 23840, 24228, 24620,
    25016, 25415, 25818, 26225, 26636, 27050, 27468, 27889, 28315, 28744, 29177, 29614, 30054, 30499, 30947, 31399, 31855,
    32314, 32778, 33245, 33716, 34191, 34670, 35153, 35640, 36131, 36625, 37124, 37626, 38133, 38643, 39157, 39676, 40198,
    40724, 41254, 41789, 42327, 42869, 43415, 43966, 44520, 45079, 45641, 46208, 46778, 47353, 47932, 48515, 49102, 49693,
    50289, 50888, 51492, 52100, 52712, 53328, 53948, 54572, 55201, 55834, 56471, 57112, 57758, 58408, 59062, 59720, 60383,
    61050, 61721, 62396, 63076, 63760, 64448, 65141, 65837, 66539, 67244, 67954, 68669, 69387, 70110, 70838, 71569, 72306,
    73046, 73791, 74540, 75294, 76052, 76815, 77582, 78354, 79130, 79910, 80695, 81485, 82279, 83077, 83880, 84687, 85499,
    86316, 87137, 87962, 88792, 89627, 90466, 91310, 92158, 93011, 93869, 94731, 95597, 96469, 97345, 98225, 99110, 100000,
];

/// Relative luminance times 100000: the channels weighted 2126, 7152 and 722 (WCAG's
/// 0.2126, 0.7152 and 0.0722), each divided by 10000 at the end.
fn luminance(c: Rgb) -> u32 {
    (2126 * LINEAR[c.r as usize] + 7152 * LINEAR[c.g as usize] + 722 * LINEAR[c.b as usize]) / 10000
}

/// The contrast ratio of two colours times 1000, rounded down: (lighter + 0.05) / (darker + 0.05).
/// The 0.05 is 5000 in the units of `luminance`.
fn contrast_x1000(a: Rgb, b: Rgb) -> u32 {
    let (p, q) = (luminance(a), luminance(b));
    let (hi, lo) = if p > q { (p, q) } else { (q, p) };
    (hi + 5000) * 1000 / (lo + 5000)
}

/// Lists every pair whose contrast is under `min` (times 1000), by palette and names.
fn failing(pairs: &[(&str, &str, Rgb, Rgb)], min: u32) -> Vec<String> {
    let mut out = Vec::new();
    for (a, b, x, y) in pairs {
        let r = contrast_x1000(*x, *y);
        if r < min {
            out.push(format!("{a} on {b}: {}.{:03}", r / 1000, r % 1000));
        }
    }
    out
}

#[test]
fn contrast_function_matches_the_known_extremes() {
    let black = Rgb { r: 0, g: 0, b: 0 };
    let white = Rgb { r: 255, g: 255, b: 255 };
    assert_eq!(contrast_x1000(black, white), 21000);
    assert_eq!(contrast_x1000(white, white), 1000);
}

/// Text is read at 4.5 to 1 (WCAG AA for normal text); the accent is a picture of its own,
/// so it needs 3 to 1 against the side (WCAG's graphic objects).
#[test]
fn text_and_the_accent_have_enough_contrast_in_every_palette() {
    let mut bad = Vec::new();
    for p in PALETTES {
        let c = |i: u8| p.colors[i as usize];
        let pairs = [("text ink", "paper", c(INK), c(PAPER)), ("accent", "side", c(ACCENT), c(PAPER))];
        for f in failing(&pairs[..1], 4500).into_iter().chain(failing(&pairs[1..], 3000)) {
            bad.push(format!("{}: {f}", p.name));
        }
    }
    assert!(bad.is_empty(), "contrast below the bound: {bad:?}");
}

/// The five kinds of ground that must never be mistaken for one another, and the colour of
/// each: tree (its canopy), water, grass, field and path. Every pair needs 1.5 to 1, so that
/// they differ in brightness and not only in hue.
#[test]
fn terrain_colours_differ_in_brightness_in_every_palette() {
    let mut bad = Vec::new();
    for p in PALETTES {
        let kinds = [("tree", LEAF), ("water", WATER), ("grass", GRASS), ("field", FIELD), ("path", PATH)];
        for (i, (na, a)) in kinds.iter().enumerate() {
            for (nb, b) in &kinds[i + 1..] {
                let pair = [(*na, *nb, p.colors[*a as usize], p.colors[*b as usize])];
                for f in failing(&pair, 1500) {
                    bad.push(format!("{}: {f}", p.name));
                }
            }
        }
    }
    assert!(bad.is_empty(), "terrain pairs under 1.5 to 1: {bad:?}");
}

/// The ripples of water are a tone of their own: their brightness differs from grass by at
/// least the bound the palettes keep for the ground (24). This is the mono fault: the ripples
/// had the tone of grass, so in mono water read as grass with dark gaps.
#[test]
fn water_ripples_differ_from_grass_in_every_palette() {
    let mut bad = Vec::new();
    for p in PALETTES {
        let d = (luma(p.colors[WATER_ALT as usize]) - luma(p.colors[GRASS as usize])).abs();
        if d < 24 {
            bad.push(format!("{}: ripples and grass differ by {d}", p.name));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// A figure's shadow is one step darker than the ground under it, in every palette and at
/// every light of the day, and each ground has its own shadow index.
#[test]
fn every_shadow_is_a_step_darker_than_its_ground() {
    let mut palettes: Vec<Palette> = PALETTES.iter().map(|p| Palette { name: p.name, colors: p.colors }).collect();
    for minute in (0..24 * 60).step_by(37) {
        palettes.push(light(minute));
    }
    for p in &palettes {
        for g in [GRASS, GRASS_ALT, DIRT, PATH, FIELD] {
            let s = shaded(g).expect("ground has a shadow");
            let (gl, sl) = (luma(p.colors[g as usize]), luma(p.colors[s as usize]));
            assert!(sl < gl && sl * 4 >= gl, "{}: ground {g} luma {gl}, shadow {s} luma {sl}", p.name);
        }
        // Lifted ground (black by day) shades as the ground it lifts.
        for (lit, g) in [(LIT_GRASS, GRASS), (LIT_DIRT, DIRT), (LIT_PATH, PATH), (LIT_FIELD, FIELD)] {
            assert_eq!(shaded(lit), shaded(g));
        }
        assert!(shaded(WATER).is_none() && shaded(TRUNK).is_none());
        assert_ne!(shaded(GRASS), shaded(PATH));
    }
}

#[test]
fn lamp_light_ignores_sky_season_and_moon() {
    for lit in [LIT_GRASS, LIT_DIRT, LIT_PATH, LIT_FIELD] {
        let want = light_with(2 * 60, 256, Sky::Clear, 1).colors[lit as usize];
        for sky in [Sky::Clear, Sky::Cloudy, Sky::Rain, Sky::Snow, Sky::Fog] {
            for season in 0..4 {
                for moon in [0, 128, 256] {
                    let got = light_with(2 * 60, moon, sky, season).colors[lit as usize];
                    assert!(got == want, "lit {lit} under {sky:?}, season {season}, moon {moon}");
                }
            }
        }
    }
}

/// The dominant channel of a colour, the red first among equals.
fn dominant(c: Rgb) -> usize {
    let v = [c.r, c.g, c.b];
    (0..3).max_by_key(|&k| (v[k], std::cmp::Reverse(k))).expect("three channels")
}

#[test]
fn every_colour_has_its_shadow_copy() {
    for i in 0..128u8 {
        assert_eq!(in_shadow(i), i + SHADOW);
        assert_eq!(base(in_shadow(i)), i);
    }
    for i in 128..=255u8 {
        assert_eq!(in_shadow(i), i);
    }
    let mut f = Frame::new(64, 64);
    apply(&PALETTES[0], &mut f);
    let day = is_day(&PALETTES[0].colors);
    for i in 0..128 {
        assert_eq!(f.palette[i + 128], shadow_rgb(PALETTES[0].colors[i], day), "shadow {i}");
    }
}

#[test]
fn a_shadow_keeps_the_hue() {
    for p in PALETTES {
        for i in 5..128 {
            let c = p.colors[i];
            let mut channels = [c.r, c.g, c.b];
            channels.sort_unstable();
            // Colours with two channels a step apart may trade the lead when scaled; the test skips them.
            if luma(c) < 30 || channels[2] - channels[1] < 8 {
                continue;
            }
            let s = shadow_rgb(c, false);
            assert_eq!(dominant(s), dominant(c), "{}: colour {i} changes its hue", p.name);
            let ratio = luma(s) * 100 / luma(c);
            assert!((55..=70).contains(&ratio), "{}: colour {i} has shadow ratio {ratio}", p.name);
        }
    }
}

#[test]
fn dark_level_zero_is_identity() {
    let shades = Shades::of(&full_colours(&PALETTES[0]));
    for i in 0..=255u8 {
        assert_eq!(shades.dark(i, 0), i);
        assert_eq!(shades.warm(i, 0), i);
    }
}

#[test]
fn darker_levels_never_get_brighter() {
    let full = full_colours(&PALETTES[0]);
    let shades = Shades::of(&full);
    for i in 0..=255u8 {
        for level in 1..DARK_LEVELS {
            let now = full[shades.dark(i, level) as usize];
            let before = full[shades.dark(i, level - 1) as usize];
            assert!(luma(now) <= luma(before), "index {i} at level {level} is brighter than at {}", level - 1);
        }
    }
}

/// The green cloth never turns blue under warm light, and its red less blue does not fall. It may turn to red
/// or beige at the warmest levels: the palette holds no green of that brightness (see the report).
#[test]
fn warm_light_never_turns_green_cloth_blue() {
    let full = full_colours(&PALETTES[0]);
    let shades = Shades::of(&full);
    let green = CLOTH + 3;
    let c = full[green as usize];
    for level in 1..WARM_LEVELS {
        let w = full[shades.warm(green, level) as usize];
        assert_ne!(dominant(w), 2, "green cloth turns blue at warm {level}");
        assert!(w.r as i32 - w.b as i32 >= c.r as i32 - c.b as i32, "green cloth turns bluer at warm {level}");
    }
}

/// On the night palette, warm light brightens no colour by more than half again its luma.
#[test]
fn warm_light_brightens_at_most_one_and_a_half() {
    let full = full_colours(&light(22 * 60));
    let shades = Shades::of(&full);
    for i in 0..=255u8 {
        if base(i) >= 120 || luma(full[i as usize]) == 0 {
            continue;
        }
        for level in 1..WARM_LEVELS {
            let w = full[shades.warm(i, level) as usize];
            assert!(luma(w) * 2 <= 3 * luma(full[i as usize]), "index {i} at warm {level}: {} from {}", luma(w), luma(full[i as usize]));
        }
    }
}

/// On the night palette, warm light never turns a colour to blue: the hue moves to red or yellow, or stays.
#[test]
fn warm_light_turns_only_towards_red_and_yellow() {
    let full = full_colours(&light(22 * 60));
    let shades = Shades::of(&full);
    for i in [PATH, GRASS, DIRT].into_iter().chain(CLOTH..CLOTH + 8) {
        let c = full[i as usize];
        for level in 1..WARM_LEVELS {
            let w = full[shades.warm(i, level) as usize];
            assert!(dominant(w) == dominant(c) || dominant(w) != 2, "index {i} turns blue at warm {level}");
        }
    }
}

/// On the night palette, warm light takes only the own lit ground of a ground (or the ground itself), never
/// another lamp or fire colour, and never darkens: a warm level is at least nine tenths of its luma.
#[test]
fn lamp_light_warms_a_ground_only_to_its_own_lit_ground() {
    let full = full_colours(&light(22 * 60));
    let shades = Shades::of(&full);
    for (i, lit) in [(PATH, LIT_PATH), (GRASS, LIT_GRASS), (GRASS_ALT, LIT_GRASS), (DIRT, LIT_DIRT), (FIELD, LIT_FIELD)] {
        let c = full[i as usize];
        for level in 1..WARM_LEVELS {
            let w = shades.warm(i, level);
            assert!(base(w) == i || base(w) == lit, "index {i} at warm {level} takes {w}, not its own lit ground");
            assert!(luma(full[w as usize]) * 10 >= 9 * luma(c), "index {i} at warm {level} darkens: {} from {}", luma(full[w as usize]), luma(c));
        }
    }
}

/// On the night and dusk palettes, warm light climbs with the level: no warm level is darker than the one
/// before it.
#[test]
fn warm_levels_climb() {
    for minute in [22 * 60, 19 * 60] {
        let full = full_colours(&light(minute));
        let shades = Shades::of(&full);
        for i in 0..=255u8 {
            if base(i) >= 120 {
                continue;
            }
            for level in 1..WARM_LEVELS {
                let (now, before) = (luma(full[shades.warm(i, level) as usize]), luma(full[shades.warm(i, level - 1) as usize]));
                assert!(now >= before, "minute {minute}: index {i} darkens from warm {} to {level}", level - 1);
            }
        }
    }
}

#[test]
fn the_interface_darkens_at_the_darkest() {
    let full = full_colours(&PALETTES[0]);
    let shades = Shades::of(&full);
    for i in (0..=4u8).chain(128..=132) {
        let d = shades.dark(i, 7);
        assert!(luma(full[d as usize]) <= luma(full[i as usize]), "interface {i} gets brighter at the darkest");
        if luma(full[i as usize]) > 0 {
            assert_ne!(d, i, "interface {i} does not darken");
        }
    }
}

#[test]
fn the_spares_stay() {
    let shades = Shades::of(&full_colours(&PALETTES[0]));
    for i in (120..=127u8).chain(248..=255) {
        for level in 0..8 {
            assert_eq!(shades.dark(i, level), i, "dark {i} at {level}");
            assert_eq!(shades.warm(i, level), i, "warm {i} at {level}");
        }
    }
}

#[test]
fn shades_are_the_same_for_the_same_palette() {
    let a = full_colours(&PALETTES[0]);
    let (first, second) = (Shades::of(&a), Shades::of(&a));
    assert_eq!(first.key(), second.key());
    assert!(first == second);
    assert_ne!(Shades::of(&full_colours(&PALETTES[3])).key(), first.key());
}
