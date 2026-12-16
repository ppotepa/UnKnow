# Dialog lab repair specs

One file per item, written from the transcripts of `dialogs --suite docs/dialogs/basic.txt --profile dev-talk` (59 scenarios, 78 cracked cells) and the code, read-only. Every file has: symptom and lab cases, exact cause (file, function, line), the change in words and as a sketch, new tests with the strings to assert, what may move, the lab command, size.

## Findings that change the repair list in `docs/state/dialogs.md`

- F2 (And you?) is acceptable talk; the crack is the lab's indicator. F5e (night) is correct behaviour (the resident sleeps from about 22:00); lab only. F4 (cheese, smith, make) is not a lexicon fault: it is the vocabulary design (`rare`, `trade_words`) and the repair question; no word is to be added. These three change the lab, not the game.
- F1 is real: the facts are in `Chat.facts`, never passed to `reply.rs`.
- F5a: "I don't know." for a price is "I don't have bread." for every seller without stock (only the host and the cook hold bread on seed 1).
- F3: only the reader half is mechanical; "cheaper" cannot be carried by `Content`, so the answer is about stock (stated in F3).
- F5c step 3 and F6 are the weak items: F5c step 3 is design; F6 changes the state hash for little gain.

## Order and conflicts

Items that touch the same file must run one after another (one worker at a time per file).

| step | item | files | size | model |
|---|---|---|---|---|
| 1 | F2 | `app-headless/src/dialogs/judge.rs`, `dialogs/mod.rs` (test) | small | Haiku |
| 2 | F4 | `judge.rs`, `docs/dialogs/basic.txt`, `dialogs/mod.rs` (test) | small | Haiku |
| 3 | F5e | `judge.rs`, `basic.txt`, `dialogs/mod.rs` (test) | small | Haiku |
| any time | F3 | `lingua/src/english/reference.rs`, `reference_tests.rs` | small/medium | Haiku (owner reads the "honest limit") |
| 4 | F5a | `town/src/reply.rs` (`price`), goldens | small | Haiku |
| 5 | F5d | `reply.rs` (`unquoted`) | small | Haiku |
| 6 | F5c steps 1, 2 | `reply.rs` | medium | Haiku; step 3 is design: do not assign |
| 7 | F1 | `reply.rs` (`Trade`, arms), `speech.rs` (two `Trade` constructors, tests) | medium | Haiku; step 3 (know/remember my name) may need a bigger model if the content has no Name field |
| 8 | F5b | `speech.rs` (`Conv`, `speak`), goldens | medium | Haiku, review the golden diff |
| 9 | F6 | `speech.rs` | small | optional; owner's call |

Conflict groups: `judge.rs`: F2, F4, F5e. `basic.txt`: F4, F5e. `reply.rs`: F5a, F5d, F5c, F1. `speech.rs`: F1, F5b, F6. `reference.rs`: F3 alone. F3 and the judge group and the reply group are independent of each other and may run in parallel as three lines of workers; inside a group, in the order of the table. Goldens (`golden/town-*.txt`) are moved by F5a, F5b, F5c, F1, F5d, F6: run those one at a time and re-record each time (`UPDATE_GOLDEN=1 cargo test -p town`), so each diff is one cause.

After the batch: rerun the whole suite, update the table in `docs/measures/dialogs.md` and the repair list in `docs/state/dialogs.md` from the new numbers (not from the predictions in the files).

## Brief for a Haiku worker

You change only what your file F<n>.md names, in the order it gives. Before any edit run the lab case it names (`uknown-headless dialogs --suite docs/dialogs/basic.txt --only NAME --out <dir>`, built with `CARGO_TARGET_DIR` on D:) and keep the "before" lines. Make the change from the sketch, add the tests with the exact strings the file gives (where the file says "print it first", print the real text once and assert exactly that text, never a weaker `contains` unless the file says so), run `cargo test -p <crate>` for the crate you touched and the lab case again, and compare with "Expected after". If a golden test moves, do not re-record until you have read `git diff` of the golden and it shows only the change the file calls acceptable; otherwise stop and report what moved. If the code does not look like the file says (a line number moved, a name differs), find it by name, and if the cause differs from the one written, stop and report instead of improvising. Never open `crates/lingua/src/english/b2c1_reserved.rs`, never run `cargo fmt`, never edit a file outside your item's list.
