# State: organic-speech lab (2026-12-16)

What exists: `docs/dialogs/intents.txt` (61 intents, each with an oracle), `crates/app-headless/src/dialogs/{oracle,gen,organic}.rs`, the flag `dialogs --generate --intents FILE --seed S --n N [--profile P,P2] [--out DIR] [--sample K] [--verify]`, and the baseline in `docs/measures/organic.md` (score 28.2 of 100 on seed 1, n 2000, both profiles).
Lab only: `play.rs` got `setup()` (split out of `play()`) and `Played.facts`; no game crate was touched. The oracles read the world and never change it.
Tested by: `cargo test -p app-headless` (oracle rules, catalogue parser, noise and slots, and three intents generated and played twice with the same text, the same report).
Output: report, per-exchange tsv (verdict and reason), transcripts, blind sample 30 with key.
Left: more oracles with real facts as the game gains them (family, origin, the way need world facts the game does not hold yet); a stricter ellipsis oracle; the owner's grades of the blind sample; run the matrix again after each change of the reader or the answers (`docs/measures/organic.md` is the table to beat).
