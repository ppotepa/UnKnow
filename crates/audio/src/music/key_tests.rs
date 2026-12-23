//! A stinger and a speech blip are in the key of the theme under them.

use super::*;

fn cue(theme: ThemeId, intensity: u8) -> Cue {
    Cue { theme, intensity }
}

/// The notes the stinger sounds now, as MIDI notes (both ends of a slide).
fn stinger_notes(m: &Music) -> Vec<i32> {
    let active = m.stinger.as_ref().and_then(|st| st.active);
    active.map(|a| crate::themes::harmony::pitches_of(a.cell).into_iter().map(|p| a.root + p).collect()).unwrap_or_default()
}

/// Every stinger over every theme has no note outside that theme's scale, with the seed's
/// shift of the roots in force; with nothing sounding it plays as written.
#[test]
fn a_stinger_plays_in_the_key_of_the_theme_under_it() {
    let seed = 3;
    for over in ThemeId::ALL {
        let scale = scale_of(theme(over));
        let root = i32::from(theme(over).root) + (seed % 5) as i32;
        for from in ThemeId::ALL {
            if !pitched(&theme(from).stinger) {
                continue;
            }
            let mut m = Music::new(seed);
            m.cue(cue(over, 1));
            m.render(&mut [0i16; 4000]);
            m.stinger(from);
            let mut heard = 0;
            while m.stinger.is_some() {
                for midi in stinger_notes(&m) {
                    assert!(scale.has(midi - root), "the {} stinger over {}: MIDI {midi} is outside the scale", from.name(), over.name());
                    heard += 1;
                }
                m.render(&mut [0i16; 256]);
            }
            assert!(heard > 0, "the {} stinger over {} was not heard", from.name(), over.name());
        }
    }
    // Tension's stinger starts on the flat second of E, an F: outside Hearth's D major.
    let written = theme(ThemeId::Tension).stinger.rows[0];
    let first = |m: &Music| m.stinger.as_ref().and_then(|st| st.active).map(|a| a.cell);
    let mut m = Music::new(seed);
    m.cue(cue(ThemeId::Hearth, 1));
    m.stinger(ThemeId::Tension);
    assert!(first(&m).is_some_and(|c| c != written), "{:?}", first(&m));
    // Alone, and over music that rests, it plays as written.
    let mut m = Music::new(seed);
    m.stinger(ThemeId::Tension);
    assert_eq!(first(&m), Some(written));
    let mut m = Music::new(seed);
    m.cue(cue(ThemeId::Hearth, 1));
    m.rest(true);
    m.stinger(ThemeId::Tension);
    assert_eq!(first(&m), Some(written));
}

/// A speech blip is a note of the scale of the theme under it, from MIDI 64 to 76, and the
/// seed gives at least 3 different pitches; with no theme it is in C major. It is soft and short.
#[test]
fn a_speech_blip_is_a_soft_note_of_the_playing_scale() {
    let distinct = |pitches: &[u8]| {
        let mut d = pitches.to_vec();
        d.sort_unstable();
        d.dedup();
        d.len()
    };
    for id in ThemeId::ALL {
        let scale = scale_of(theme(id));
        for shift in 0..5 {
            let root = i32::from(theme(id).root) + shift;
            let pitches: Vec<u8> = (0..64).map(|seed| blip_pitch(root, &scale, seed)).collect();
            for &p in &pitches {
                assert!((64..=76).contains(&p), "{id:?}: a blip at MIDI {p}");
                assert!(scale.has(i32::from(p) - root), "{id:?} shift {shift}: the blip {p} is outside the scale");
            }
            assert!(distinct(&pitches) >= 3, "{id:?}: {} blip pitches", distinct(&pitches));
        }
    }
    let alone: Vec<u8> = (0..64).map(|seed| blip_pitch(60, &Scale::MAJOR, seed)).collect();
    assert!(alone.iter().all(|p| [72, 74, 64, 67, 69].contains(p)), "{alone:?}");
    assert!(distinct(&alone) >= 3);
    // The note itself: a triangle of at most volume 60 that is over in about 900 samples.
    let mut m = Music::new(0);
    m.blip(5);
    let mut out = vec![0i16; 2000];
    m.render(&mut out);
    let top = out.iter().map(|&x| i32::from(x).abs()).max().unwrap();
    assert!(top > 300 && top <= 2600, "{top}");
    assert!(out[1000..].iter().all(|&x| x.unsigned_abs() <= 8), "the blip is over");
}
