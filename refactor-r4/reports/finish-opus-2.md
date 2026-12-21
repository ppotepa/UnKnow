# Finish report: opus-2 (simulation and world data)

## Item 1: failing tests of my crates (lead's run, test-1.log)
- `worldgraph --test addon_pack` `a_trade_with_no_legend_line_is_legal_and_has_no_mcl_name`: the test's guard `!GAME.contains("legend")` matched the fixture's own comment ("one trade with no legend line"). Cause in the test, not the data: it now checks only the read lines (no non-comment line starts with `legend`). File: `crates/worldgraph/tests/addon_pack.rs`.
- Run: `cargo test -p worldgraph` (slot, target F:\Build\uknown-lingua\r4\opus-2): exit 0, 71 passed (plus 0 doctests), 0 failed, 0 ignored (addon_pack 3/3, streams 4/4). Log `E:\uknown-lingua-evidence\refactor-r4\final\opus-2\worldgraph-1.log`.

## Item 2: A45 rest (meanings and hints split)
- `crates/worldgraph/src/source.rs`: `kind` accepts `meanings.txt`/`hints.txt` and the parts `meanings-1.txt`..`meanings-9.txt` (one digit, so name order = part order; `-10`, `-0`, `-`, other suffixes are refused). `order` unchanged.
- `world/packs/core/en/meanings.txt` (1025 lines) -> `meanings-1.txt` (545, up to `# --- item`) + `meanings-2.txt` (480, from `# --- item`). `hints.txt` (992, no section lines in it) -> `hints-1.txt` (490) + `hints-2.txt` (502, from `porridge`, the start of the cooked food). Joined bytes checked with `cmp` before the originals were removed, in one step with the `kind` change.
- Test `crates/worldgraph/tests/streams.rs::the_split_meanings_and_hints_make_the_stream_of_the_single_files`: bytes/lines/FNV-1a of the single files (50815/1025/0x6987abff50af6479, 88409/992/0x6db9014b5239ba45), read order of the folder, `kind` accept/refuse table, and Source + Graph (meanings, meaning_stems, meant, denied, hinted) of the compiled parts equal to those of the joined single files.
- Doc wording for K (world/FORMAT.md lines 17-18, not my file): "packs/<pack>/en/meanings.txt (or meanings-1.txt ... meanings-9.txt, read in name order)", same for hints.
