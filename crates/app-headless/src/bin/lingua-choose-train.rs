//! Trains the weights of `lingua::english::choose` (packet 8L1).
//!
//! `lingua-choose-train BASELINE OUT PAIRS...` reads the typed lines of `languages/en/chat-english-baseline.tsv`
//! (the liked lines) and the composer lines of the `--pairs` files of packet 7L6 (the disliked ones),
//! holds out every fourth typed line, trains on the rest (seed 1, 30 epochs) and writes the weights to
//! OUT. It prints the pairwise accuracy on the held-out typed lines against composer lines, and the
//! checksum. The same files give the same bytes.

use lingua::english::choose::train;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        return Err(std::io::Error::other("usage: lingua-choose-train BASELINE OUT PAIRS..."));
    }
    let mut typed: Vec<String> = Vec::new();
    for line in std::fs::read_to_string(&args[0])?.lines().skip(1) {
        if let Some(l) = line.split('\t').nth(1) {
            if !typed.iter().any(|t| t == l) {
                typed.push(l.to_string());
            }
        }
    }
    let mut composed: Vec<String> = Vec::new();
    for path in &args[2..] {
        for line in std::fs::read_to_string(path)?.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() >= 3 && f[0] == "composer" && !composed.iter().rev().take(50).any(|c| c == f[2]) {
                composed.push(f[2].to_string());
            }
        }
    }
    let (mut train_typed, mut held) = (Vec::new(), Vec::new());
    for (i, t) in typed.iter().enumerate() {
        if i % 4 == 3 { held.push(t.clone()) } else { train_typed.push(t.clone()) }
    }
    let (mut train_comp, mut held_comp) = (Vec::new(), Vec::new());
    for (i, c) in composed.iter().enumerate() {
        if i % 4 == 3 { held_comp.push(c.clone()) } else { train_comp.push(c.clone()) }
    }
    let m = train(&train_typed, &train_comp, 1, 30);
    let (mut right, mut all) = (0u32, 0u32);
    for t in &held {
        for c in held_comp.iter().step_by(7) {
            all += 1;
            if m.score(t) > m.score(c) { right += 1 }
        }
    }
    std::fs::write(&args[1], m.to_text())?;
    println!("typed {} (held out {}), composer {} (held out {}), held-out pairs {right}/{all}", typed.len(), held.len(), composed.len(), held_comp.len());
    Ok(())
}
