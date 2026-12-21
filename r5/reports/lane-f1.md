# F1 — compile fixes (wave 6)

Result: `cargo check --workspace --all-targets` green. Two runs: check-f1-1.log (39 errors, all in `town` lib test), check-f1-2.log (0 errors; downstream crates compiled cleanly). Compile fixes only; no behaviour changed; organic: n/a (no string matching added).

| Class | File:line | Fix |
|---|---|---|
| E0252 `Role` imported twice | town/src/overhear/tests.rs:442 | `use crate::floor::Role as Part;` and uses at :525, :566 now `Part::Addressee` / `Part::Bystander` (the floor role; `lingua::mcl::Role` keeps its name) |
| E0659/E0433 `Coin` ambiguous (Concept::Coin vs repertoire::Coin) | town/src/repertoire/names_tests.rs:5 | explicit `use super::names::Coin;` (explicit import shadows both globs) |
| `murmur` resolved to the tests' own `mod murmur` | town/src/motive/tests/organic.rs:386-389 | call `crate::motive::murmur::telling_relevance` |
| `Modality` undeclared | town/src/player_facts.rs:375 | `lingua::mcl::Modality::Can` |
| E0716 temporary dropped | town/src/memory/tests.rs:408 | bound the collected Vec to `parts` first |
| E0502 borrow | town/src/speech/expect.rs:387 | closure `of` now takes `&[Open]` instead of capturing `opens` |

Judgement calls: none affecting behaviour. Warnings (unused imports, dead code in motive/extension.rs etc.) left untouched.
