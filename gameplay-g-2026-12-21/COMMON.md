# COMMON: read first by S, G and L (Gameplay wave, 2026-12-21)

Repository: `E:\Git\uknown-lingua`, branch `main`. Every worker edits the working tree of `main` directly (no worktree, no branch); the lead commits. Model: Sonnet, medium effort.

## Goal of the wave
The player must be able to do every social act of trade and work both through the interface and by typing an English sentence, over one shared state. Source: the owner's "Gameplay, Interaction & World Affordances" review (G01-G25). This wave covers G01-G10, G18, G21 only. G11-G17, G19-G20, G22-G25 (inspection item cards, journal, contacts book, navigation, orders and reservations, NPC competition for work in the world, overhead icons, notices) are the next round. Do not start them.

## Hold on builds (owner's order, memory `hold-builds-until-asked`)
Write code and tests. Do NOT run `cargo build`, `cargo test`, `cargo clippy`, `gate.ps1` or any program that compiles or runs the game. Re-read your own code against the types you used (open each type with `codegraph_explore` before using a field). In the report list every test you wrote as "written, not run". The lead compiles after the owner says "sprawdź".

## Required tools (AGENTS.md)
- Use CodeGraph first: `codegraph_explore` with `projectPath` `E:\Git\uknown-lingua`, or `rtk proxy codegraph explore "<names>"`. Treat the source it returns as read. Use Read/Grep only for docs and unindexed files.
- Shell through `rtk`. Never run `cargo fmt`. No external crates. No new documents.
- Read before writing: `AGENTS.md`; `docs/FOUNDATION.md` section 1; `docs/gameplay.md` sections 1, 2 (requirements 12, 17, 18) and 9 (faults); your packet; `CONTRACTS.md` in this folder.

## Core rules (crates `town`, `overmind`, `world`, `kernel`, `lingua`, `talk`, `phrase`, `sim`)
No floating point. No iteration over HashMap/HashSet. No wall clock, threads, files, network. Chance only through `kernel::draw`. Money and prices are integers; percentages are integer arithmetic as in `overmind/src/trade.rs` (`scale`). Anything that enters a hash gets a `hash_into` and is listed in your report (the lead re-records goldens once; you never do).
The model never decides: a spoken or typed line becomes an intent, and the engine decides outcomes, prices and memory.

## Ownership (no two agents edit one file)
| Agent | Owns |
|---|---|
| S | `crates/kernel/src/` (additive: `CityId` only), `crates/world/src/items.rs` (additive), `crates/overmind/src/trade.rs`, new `crates/town/src/interaction.rs`, `opportunity.rs`, `commerce.rs`, edits to `town/src/board.rs`, `board/`, `request.rs`, `shift.rs`, `commitment.rs`, `lib.rs` (mod lines), `life_*.rs`, `answers/` is NOT S (see L) |
| G | `crates/pane/src/` (new `icons.rs`, `widgets/*` new files, `widgets.rs` and `lib.rs` mod lines), `crates/art/src/` (only if an icon needs it; prefer none), `crates/app-game/src/` EXCEPT the L files below: `shop.rs`, `converse.rs`, `converse/*`, `board_screen.rs`, `board_screen/*`, `pointer.rs`, `pointer/*`, `windows.rs`, `hover.rs`, `side/*`, new `trade_screen.rs`, `trade_screen/*` |
| L | `crates/lingua/src/**`, `crates/phrase/src/**`, `crates/talk/src/**`, `crates/town/src/speech/**`, `crates/town/src/answers/**`, `crates/town/src/hear/**`, `crates/app-game/src/game/organic_talk.rs`, new `crates/app-game/src/qa_tests/gameplay.rs` |
Registering a new module is allowed as ONE appended `mod x;` line in a file another agent owns (`town/src/lib.rs`, `pane/src/lib.rs`, `pane/src/widgets.rs`, `app-game/src/main.rs` or `lib.rs`, `app-game/src/qa_tests.rs`). Say so in the report. Anything else in another agent's file: do not edit; describe the needed change in the report.
If an interface in `CONTRACTS.md` is wrong (a field the type lacks, a signature that cannot work), do the right thing in your own files and name the deviation in the report.

## Style of the code
Follow the neighbours: doc comment on every item (one or two plain sentences), test names are sentences (`a_friend_is_asked_less_than_a_stranger`), English text in game strings ("cannot", not "can not"). Game text goes through existing word tables where they exist.

## Report (at most 150 words, no questions back)
Files touched; each public item added; tests written (names), "not run"; any hash-bearing state you added; deviations from CONTRACTS.md; anything left undone; any tool fallback and why.

## Progress line
The lead's report to the owner always carries: "Wykonano X% całości (zostało Y%)" with a table by stage.
