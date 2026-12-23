//! Writes the themes, a scripted walk, the stingers, the effects and the timbres as 16-bit mono
//! WAV files.

use audio::{table, themes::theme, Cue, Instrument, Music, Synth, ThemeId, Wave, RATE};
use std::path::{Path, PathBuf};

/// Writes samples as a mono 16-bit WAV file.
fn write_wav(path: &Path, samples: &[i16]) {
    let data = samples.len() as u32 * 2;
    let mut b = Vec::with_capacity(44 + data as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&RATE.to_le_bytes());
    b.extend_from_slice(&(RATE * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data.to_le_bytes());
    for s in samples {
        b.extend_from_slice(&s.to_le_bytes());
    }
    std::fs::write(path, b).expect("write wav");
}

/// Renders `secs` seconds onto the end of `out`.
fn seconds(m: &mut Music, out: &mut Vec<i16>, secs: usize) {
    let at = out.len();
    out.resize(at + secs * RATE as usize, 0);
    m.render(&mut out[at..]);
}

fn cue(theme: ThemeId, intensity: u8) -> Cue {
    Cue { theme, intensity }
}

/// Renders `bars` bars of a theme at an intensity, from its start.
fn render_bars(id: ThemeId, intensity: u8, bars: u64) -> Vec<i16> {
    let t = theme(id);
    let bar = u64::from(RATE) * 60 * u64::from(t.beats_per_bar) / u64::from(t.bpm);
    let mut m = Music::new(0);
    m.cue(cue(id, intensity));
    let mut out = vec![0i16; (bar * bars) as usize];
    m.render(&mut out);
    out
}

/// The intensity the game plays each theme at (see `music::intensity` in app-game).
fn game_level(id: ThemeId) -> u8 {
    match id {
        ThemeId::Day | ThemeId::Night | ThemeId::Tension => 1,
        ThemeId::Fear => 3,
        ThemeId::Tavern | ThemeId::Friend | ThemeId::Stranger | ThemeId::Hearth => 2,
    }
}

/// Renders a short rising phrase for each wave kind, with half a second of silence between kinds.
/// Each note is held for a quarter second on voice 0, then released.
fn timbres() -> Vec<i16> {
    const PHRASE: [u8; 4] = [60, 64, 67, 72];
    const BASS: [u8; 4] = [40, 43, 47, 52];
    const NOISE: [u8; 4] = [115; 4];
    const METAL: [u8; 4] = [110; 4];
    let kinds: [(Wave, u8, [u8; 4]); 12] = [
        (Wave::Square, 2, PHRASE),
        (Wave::Square, 0, PHRASE),
        (Wave::Triangle, 0, PHRASE),
        (Wave::Noise, 0, NOISE),
        (Wave::Metal, 0, METAL),
        (Wave::Table(table::ORGAN), 0, PHRASE),
        (Wave::Table(table::FLUTE), 0, PHRASE),
        (Wave::Table(table::BASS), 0, BASS),
        (Wave::Table(table::STRING), 0, PHRASE),
        (Wave::Table(table::REED), 0, PHRASE),
        (Wave::Pluck, 0, PHRASE),
        (Wave::Bell, 0, PHRASE),
    ];
    let note = RATE as usize / 4;
    let gap = RATE as usize / 2;
    let mut s = Synth::new();
    let mut out = Vec::new();
    for (wave, duty, notes) in kinds {
        for midi in notes {
            let ins = Instrument {
                wave,
                duty,
                attack: 200,
                decay: 3000,
                sustain: 150,
                release: 2000,
                volume: 200, sweep: 0 };
            s.note_on(0, ins, u16::from(midi) * 16);
            let at = out.len();
            out.resize(at + note, 0);
            s.render(&mut out[at..]);
            s.note_off(0);
        }
        let at = out.len();
        out.resize(at + gap, 0);
        s.render(&mut out[at..]);
    }
    out
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut dir: Option<PathBuf> = None;
    while let Some(a) = args.next() {
        if a == "--out" {
            dir = args.next().map(PathBuf::from);
        }
    }
    let Some(dir) = dir else {
        eprintln!("usage: listen --out DIR");
        std::process::exit(2);
    };
    std::fs::create_dir_all(&dir).expect("create dir");

    for id in ThemeId::ALL {
        for i in 0..4u8 {
            write_wav(
                &dir.join(format!("theme-{}-i{}.wav", id.name(), i)),
                &render_bars(id, i, 8),
            );
        }
    }

    for id in ThemeId::ALL {
        let name = format!("game-{}.wav", id.name());
        // Two passes of the loop (rows, then alt), and never less than 16 bars.
        let t = theme(id);
        let bar = usize::from(t.rows_per_beat) * usize::from(t.beats_per_bar);
        let loop_bars = t.layers.iter().map(|l| l.rows.len() / bar.max(1)).max().unwrap_or(8) as u64;
        write_wav(&dir.join(name), &render_bars(id, game_level(id), (2 * loop_bars).max(16)));
    }

    let mut m = Music::new(0);
    let mut out = Vec::new();
    m.cue(cue(ThemeId::Day, 1));
    seconds(&mut m, &mut out, 8);
    m.cue(cue(ThemeId::Fear, 3));
    seconds(&mut m, &mut out, 8);
    m.cue(cue(ThemeId::Day, 1));
    seconds(&mut m, &mut out, 6);
    m.cue(cue(ThemeId::Friend, 1));
    seconds(&mut m, &mut out, 8);
    m.cue(cue(ThemeId::Day, 1));
    seconds(&mut m, &mut out, 6);
    m.cue(cue(ThemeId::Night, 0));
    seconds(&mut m, &mut out, 10);
    write_wav(&dir.join("walk.wav"), &out);

    // Every stinger over a theme at the level the game plays it: each is moved into that theme's key.
    for (name, under) in [("stingers.wav", ThemeId::Day), ("stingers-night.wav", ThemeId::Night)] {
        let mut m = Music::new(0);
        let mut out = Vec::new();
        m.cue(cue(under, game_level(under)));
        for id in ThemeId::ALL {
            seconds(&mut m, &mut out, 2);
            m.stinger(id);
            seconds(&mut m, &mut out, 3);
        }
        write_wav(&dir.join(name), &out);
    }

    // Each stinger alone, as written, for exactly its own length (120 beats a minute, 4 rows a
    // beat), and each effect alone for its own length: the files to measure their levels on.
    for id in ThemeId::ALL {
        let mut m = Music::new(0);
        m.stinger(id);
        let mut out = vec![0i16; theme(id).stinger.rows.len() * RATE as usize / 8];
        m.render(&mut out);
        write_wav(&dir.join(format!("stinger-{}.wav", id.name())), &out);
    }
    for (name, note) in [("effect-step.wav", audio::footstep(false)), ("effect-step-hurried.wav", audio::footstep(true))] {
        let mut m = Music::new(0);
        m.effect(0, note);
        let mut out = vec![0i16; note.frames as usize];
        m.render(&mut out);
        write_wav(&dir.join(name), &out);
    }
    let mut m = Music::new(0);
    m.blip(0);
    let mut out = vec![0i16; 900];
    m.render(&mut out);
    write_wav(&dir.join("effect-blip.wav"), &out);

    // Speech and steps over the music: two seconds of a theme, then four with a speech blip
    // about every tenth of a second and a step every third of a second.
    let mut out = Vec::new();
    for under in [ThemeId::Day, ThemeId::Night, ThemeId::Tavern, ThemeId::Hearth] {
        let mut m = Music::new(0);
        m.cue(cue(under, game_level(under)));
        seconds(&mut m, &mut out, 2);
        for i in 0..(4 * RATE / 2205) {
            m.blip(i);
            if i % 3 == 0 {
                m.effect(0, audio::footstep(false));
            }
            let at = out.len();
            out.resize(at + 2205, 0);
            m.render(&mut out[at..]);
        }
    }
    write_wav(&dir.join("talk.wav"), &out);

    let path = dir.join("timbres.wav");
    write_wav(&path, &timbres());
    println!("{}", path.display());
}
